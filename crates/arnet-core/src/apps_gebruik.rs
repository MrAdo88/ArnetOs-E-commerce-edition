//! App-koppelingen gebruiken (B71): één inbox en één agenda over Google en Microsoft heen,
//! antwoorden en samenvattingen door de Assistent, bestanden en Notion-pagina's naar de Learning
//! Studio, en voorstellen (mail, afspraak) die op goedkeuring wachten.
//!
//! Een koppeling die niet werkt, stopt de rest niet: de andere tellen wel, en de app zegt eerlijk
//! welke niet meedeed.

use crate::ai::Endpoints;
use crate::apps::{self, Action, EventItem, FileItem, MailItem, Performer};
use crate::store::{Paths, Settings};
use crate::{google_werk, meta_posts, microsoft, notion};
use rusqlite::Connection;
use serde::Serialize;
use serde_json::json;

pub const AGENT_ID: &str = "assistent";

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Listed<T> {
    pub items: Vec<T>,
    /// Koppelingen die niet meededen, met de reden.
    pub warnings: Vec<String>,
}

fn mail_apps(conn: &Connection) -> Result<Vec<&'static str>, String> {
    Ok(["google", "microsoft"].into_iter().filter(|a| apps::account(conn, a).ok().flatten().is_some()).collect())
}

/// Alleen de koppelingen waarvan dit onderdeel aan staat (B99); staat het overal uit, dan een
/// eerlijke melding in plaats van een lege lijst.
fn turned_on(settings: &Settings, linked: Vec<&'static str>, feature: &str, label: &str) -> Result<Vec<&'static str>, String> {
    let on: Vec<&'static str> = linked.into_iter().filter(|a| settings.app_on(a, feature)).collect();
    if on.is_empty() {
        return Err(format!("{label} staat uit bij Koppelingen. Zet het daar weer aan als ARNET dit mag lezen."));
    }
    Ok(on)
}

fn files_on(settings: &Settings, app: &str) -> Result<(), String> {
    if settings.app_on(app, "bestanden") {
        Ok(())
    } else {
        Err("Bestanden lezen staat uit bij Koppelingen. Zet het daar weer aan als ARNET dit mag lezen.".into())
    }
}

fn google_token(settings: &Settings, endpoints: &Endpoints) -> Result<String, String> {
    google_werk::token(settings, endpoints)
}

fn ms_token(settings: &Settings, endpoints: &Endpoints) -> Result<String, String> {
    microsoft::token(settings, endpoints)
}

/// Ongelezen mail uit Gmail en Outlook samen.
pub fn inbox(conn: &Connection, settings: &Settings, endpoints: &Endpoints) -> Result<Listed<MailItem>, String> {
    let linked = mail_apps(conn)?;
    if linked.is_empty() {
        return Err("Koppel eerst Gmail of Outlook (pagina Apps)".into());
    }
    let linked = turned_on(settings, linked, "mail", "Mail lezen")?;
    let mut items = Vec::new();
    let mut warnings = Vec::new();
    for app in linked {
        let r = match app {
            "google" => google_token(settings, endpoints).and_then(|t| google_werk::inbox(&endpoints.youtube, &t, 20)),
            _ => ms_token(settings, endpoints).and_then(|t| microsoft::inbox(&endpoints.graph, &t, 20)),
        };
        match r {
            Ok(m) => items.extend(m),
            Err(e) => warnings.push(e),
        }
    }
    Ok(Listed { items, warnings })
}

pub fn mail_text(settings: &Settings, endpoints: &Endpoints, app: &str, id: &str) -> Result<String, String> {
    match app {
        "google" => google_werk::message_text(&endpoints.youtube, &google_token(settings, endpoints)?, id),
        "microsoft" => microsoft::message_text(&endpoints.graph, &ms_token(settings, endpoints)?, id),
        _ => Err("Kies een mail uit Gmail of Outlook".into()),
    }
}

const REPLY_SYSTEM: &str = "Je schrijft een antwoord op een e-mail namens de ondernemer, in de taal van de mail. Kort, vriendelijk en concreet. Verzin geen afspraken, prijzen, levertijden of beloften: zet [tussen haken] wat de ondernemer zelf moet invullen. Geef alleen de tekst van het antwoord, zonder onderwerpregel.";

/// Conceptantwoord door de Assistent (met zijn rechten en budget). Wordt niet verstuurd.
pub fn draft_reply(conn: &Connection, settings: &Settings, endpoints: &Endpoints, mail: &MailItem, instruction: &str) -> Result<String, String> {
    let text = mail_text(settings, endpoints, &mail.app, &mail.id)?;
    let prompt = format!(
        "Van: {}\nOnderwerp: {}\n\n{}\n\nWat het antwoord moet zeggen: {}",
        mail.from,
        mail.subject,
        text,
        if instruction.trim().is_empty() { "(geen extra instructie)" } else { instruction.trim() }
    );
    crate::agentconfig::generate(conn, settings, endpoints, AGENT_ID, REPLY_SYSTEM, &prompt)
}

const SUMMARY_SYSTEM: &str = "Je vat de ongelezen mail van een ondernemer samen in het Nederlands: per mail één regel (afzender: waar gaat het over, wat moet er gebeuren). Zet bovenaan wat vandaag aandacht nodig heeft. Verzin niets.";

pub fn summarize(conn: &Connection, settings: &Settings, endpoints: &Endpoints, mails: &[MailItem]) -> Result<String, String> {
    if mails.is_empty() {
        return Err("Er is geen ongelezen mail om samen te vatten".into());
    }
    let list: Vec<String> = mails.iter().take(30).map(|m| format!("- {} | {} | {}", m.from, m.subject, m.snippet.chars().take(300).collect::<String>())).collect();
    crate::agentconfig::generate(conn, settings, endpoints, AGENT_ID, SUMMARY_SYSTEM, &list.join("\n"))
}

/// Voorstel: mail versturen (wacht op goedkeuring). `reply`: de mail waarop dit een antwoord is.
pub fn propose_mail(conn: &Connection, paths: &Paths, app: &str, to: &str, subject: &str, body: &str, reply: Option<&MailItem>) -> Result<Action, String> {
    propose_mail_door(conn, paths, AGENT_ID, None, app, to, subject, body, reply)
}

/// Zoals `propose_mail`, maar namens een andere agent en eventueel met een eigen kaarttitel (bijv. een concept van een
/// routine, B409). Zelfde controles, zelfde goedkeuringskaart: er gaat niets weg zonder goedkeuring.
#[allow(clippy::too_many_arguments)]
pub fn propose_mail_door(
    conn: &Connection,
    paths: &Paths,
    agent_id: &str,
    title: Option<&str>,
    app: &str,
    to: &str,
    subject: &str,
    body: &str,
    reply: Option<&MailItem>,
) -> Result<Action, String> {
    let account = apps::require(conn, app)?;
    if app != "google" && app != "microsoft" {
        return Err("Mail gaat via Gmail of Outlook".into());
    }
    let to = apps::email(to)?;
    let subject = apps::one_line(subject, "Onderwerp", 200)?;
    let body = body.trim();
    if body.is_empty() || body.chars().count() > 50_000 {
        return Err("Tekst: 1 tot 50.000 tekens".into());
    }
    if crate::growth_content::has_placeholder(body) {
        return Err("Vul eerst de woorden tussen [haken] in".into());
    }
    let payload = json!({
        "to": to, "subject": subject, "body": body,
        "thread": reply.map(|r| r.thread.clone()).unwrap_or_default(),
        "reply_to": reply.filter(|r| r.app == "microsoft").map(|r| r.id.clone()).unwrap_or_default(),
    });
    let detail = format!("Van {} aan {to}: \"{subject}\" — {}", account.account, body.chars().take(300).collect::<String>());
    let title = title.map(str::to_string).unwrap_or_else(|| format!("Mail versturen aan {to}"));
    apps::propose(conn, paths, agent_id, app, "mail_versturen", &title, &detail, &payload, None)
}

// --- Agenda ---

pub fn agenda(conn: &Connection, settings: &Settings, endpoints: &Endpoints, days: i64) -> Result<Listed<EventItem>, String> {
    let linked = mail_apps(conn)?;
    if linked.is_empty() {
        return Err("Koppel eerst Google of Microsoft (pagina Apps)".into());
    }
    let linked = turned_on(settings, linked, "agenda", "Agenda lezen")?;
    let start = chrono::Local::now().date_naive().and_hms_opt(0, 0, 0).and_then(|d| d.and_local_timezone(chrono::Local).earliest()).map(|d| d.with_timezone(&chrono::Utc)).unwrap_or_else(chrono::Utc::now);
    let end = start + chrono::Duration::days(days.clamp(1, 31));
    let (from, to) = (start.format("%Y-%m-%dT%H:%M:%SZ").to_string(), end.format("%Y-%m-%dT%H:%M:%SZ").to_string());
    let mut items = Vec::new();
    let mut warnings = Vec::new();
    for app in linked {
        let r = match app {
            "google" => google_token(settings, endpoints).and_then(|t| google_werk::events(&endpoints.youtube, &t, &from, &to)),
            _ => ms_token(settings, endpoints).and_then(|t| microsoft::events(&endpoints.graph, &t, &from, &to)),
        };
        match r {
            Ok(e) => items.extend(e),
            Err(e) => warnings.push(e),
        }
    }
    items.sort_by(|a, b| a.start.cmp(&b.start));
    Ok(Listed { items, warnings })
}

/// Agenda van vandaag als tekst (voor de dagbriefing); None als er geen agenda gekoppeld is.
pub fn agenda_today_text(conn: &Connection, settings: &Settings, endpoints: &Endpoints) -> Option<String> {
    let l = agenda(conn, settings, endpoints, 1).ok()?;
    let today = chrono::Local::now().format("%Y-%m-%d").to_string();
    let lines: Vec<String> = l
        .items
        .iter()
        .map(|e| {
            let when = if e.all_day {
                "hele dag".to_string()
            } else {
                chrono::DateTime::parse_from_rfc3339(&e.start).map(|t| t.with_timezone(&chrono::Local).format("%H:%M").to_string()).unwrap_or_else(|_| e.start.clone())
            };
            format!("- {when}: {}{}", e.title, if e.location.is_empty() { String::new() } else { format!(" ({})", e.location) })
        })
        .collect();
    Some(if lines.is_empty() { format!("Agenda {today}: geen afspraken.") } else { format!("Agenda {today} (echte gegevens):\n{}", lines.join("\n")) })
}

#[allow(clippy::too_many_arguments)]
pub fn propose_event(conn: &Connection, paths: &Paths, app: &str, title: &str, start_local: &str, end_local: &str, location: &str, description: &str) -> Result<Action, String> {
    let account = apps::require(conn, app)?;
    if app != "google" && app != "microsoft" {
        return Err("Afspraken gaan via Google Agenda of de Outlook-agenda".into());
    }
    let title = apps::one_line(title, "Titel", 200)?;
    let (start, end) = (apps::local_to_utc(start_local)?, apps::local_to_utc(end_local)?);
    if end <= start {
        return Err("Het einde ligt na het begin".into());
    }
    if location.chars().count() > 300 || description.chars().count() > 5_000 {
        return Err("Plaats max. 300 tekens, beschrijving max. 5.000".into());
    }
    let payload = json!({ "title": title, "start": start, "end": end, "location": location.trim(), "description": description.trim() });
    let detail = format!("In de agenda van {}: \"{title}\" van {} tot {}", account.account, start_local.replace('T', " "), end_local.replace('T', " "));
    apps::propose(conn, paths, AGENT_ID, app, "afspraak_maken", &format!("Afspraak maken: {title}"), &detail, &payload, None)
}

// --- Bestanden en Notion naar de Learning Studio ---

pub fn search_files(conn: &Connection, settings: &Settings, endpoints: &Endpoints, app: &str, query: &str) -> Result<Vec<FileItem>, String> {
    apps::require(conn, app)?;
    files_on(settings, app)?;
    let q = apps::one_line(query, "Zoekwoord", 100)?;
    match app {
        "google" => google_werk::search_files(&endpoints.youtube, &google_token(settings, endpoints)?, &q),
        "microsoft" => microsoft::search_files(&endpoints.graph, &ms_token(settings, endpoints)?, &q),
        _ => Err("Bestanden zoeken kan in Google Drive of OneDrive".into()),
    }
}

#[allow(clippy::too_many_arguments)]
pub fn import_file(conn: &Connection, paths: &Paths, settings: &Settings, endpoints: &Endpoints, app: &str, id: &str, scope: &str, agents: &[String]) -> Result<crate::leren::Source, String> {
    apps::require(conn, app)?;
    files_on(settings, app)?;
    let (origin, (name, text)) = match app {
        "google" => ("Google Drive", google_werk::file_text(paths, &endpoints.youtube, &google_token(settings, endpoints)?, id)?),
        "microsoft" => ("OneDrive", microsoft::file_text(paths, &endpoints.graph, &ms_token(settings, endpoints)?, id)?),
        _ => return Err("Bestanden komen uit Google Drive of OneDrive".into()),
    };
    apps::import_text(conn, paths, origin, &name, &text, scope, agents)
}

pub fn notion_search(conn: &Connection, endpoints: &Endpoints, query: &str) -> Result<Vec<notion::Page>, String> {
    apps::require(conn, "notion")?;
    notion::search(&endpoints.notion, &notion::token()?, query)
}

pub fn notion_import(conn: &Connection, paths: &Paths, endpoints: &Endpoints, id: &str, scope: &str, agents: &[String]) -> Result<crate::leren::Source, String> {
    apps::require(conn, "notion")?;
    let (title, text) = notion::page_text(&endpoints.notion, &notion::token()?, id)?;
    apps::import_text(conn, paths, "Notion", &title, &text, scope, agents)
}

/// De juiste uitvoerder voor een goedgekeurde actie (agent-runtime).
pub fn performer(settings: &Settings, endpoints: &Endpoints, app: &str) -> Result<Box<dyn Performer>, String> {
    Ok(match app {
        "google" => Box::new(google_werk::client(settings, endpoints)?),
        "microsoft" => Box::new(microsoft::client(settings, endpoints)?),
        "meta" => Box::new(meta_posts::client(settings, endpoints)?),
        "notion" => Box::new(notion::NotionClient { api: endpoints.notion.clone(), token: notion::token()? }),
        "webhook" => Box::new(apps::webhook_client()),
        // B202: alleen "product als concept" (vaste mutatie), na goedkeuring.
        "shopify" => Box::new(crate::shopify_schrijven::writer(settings)?),
        // B206: prijs en voorraad op bol.com (Offer API v11), na goedkeuring of als routine.
        "bol" => Box::new(crate::bol::client()?),
        // B207: prijs, voorraad en publiceren in WooCommerce (REST API v3), na goedkeuring of als routine.
        "woo" => Box::new(crate::woo::client()?),
        // B312: prijs en voorraad op Amazon (SP-API), met voorcontrole door Amazon, na goedkeuring of als routine.
        "amazon" => Box::new(crate::amazon::client()?),
        other => return Err(format!("Onbekende app: {other}")),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::apps::tests::setup;

    fn mail(app: &str) -> MailItem {
        MailItem { app: app.into(), id: "m1".into(), thread: "t1".into(), from: "Jan <jan@x.nl>".into(), from_address: "jan@x.nl".into(), subject: "Vraag".into(), date: String::new(), snippet: "Hoi".into() }
    }

    #[test]
    fn zonder_koppeling_een_duidelijke_melding() {
        let (_d, _p, conn) = setup();
        let s = Settings::default();
        let e = Endpoints::default();
        assert!(inbox(&conn, &s, &e).unwrap_err().contains("Koppel eerst Gmail of Outlook"));
        assert!(agenda(&conn, &s, &e, 7).unwrap_err().contains("Koppel eerst"));
        assert!(agenda_today_text(&conn, &s, &e).is_none(), "zonder agenda niets in de briefing");
        assert!(notion_search(&conn, &e, "x").is_err());
    }

    #[test]
    fn een_kapotte_koppeling_stopt_de_rest_niet() {
        let (_d, p, conn) = setup();
        apps::set_account(&conn, &p, "google", "a@gmail.com", "").unwrap();
        // Geen client-ID: Google doet niet mee, met een uitleg in plaats van een lege lijst zonder reden.
        let r = inbox(&conn, &Settings::default(), &Endpoints::default()).unwrap();
        assert!(r.items.is_empty() && r.warnings[0].contains("client-ID"), "{:?}", r.warnings);
    }

    /// B99: een uitgezet onderdeel wordt echt niet gelezen (geen netwerkverzoek), met een eerlijke melding.
    #[test]
    fn uitgezette_onderdelen_worden_niet_gelezen() {
        let (_d, p, conn) = setup();
        apps::set_account(&conn, &p, "google", "a@gmail.com", "").unwrap();
        let s = Settings { apps_off: vec!["google.mail".into(), "google.agenda".into(), "google.bestanden".into()], ..Settings::default() };
        let e = Endpoints::default();
        assert!(inbox(&conn, &s, &e).unwrap_err().contains("Mail lezen staat uit"));
        assert!(agenda(&conn, &s, &e, 7).unwrap_err().contains("Agenda lezen staat uit"));
        assert!(agenda_today_text(&conn, &s, &e).is_none(), "uitgezet = niet in de briefing");
        assert!(search_files(&conn, &s, &e, "google", "prijslijst").unwrap_err().contains("Bestanden lezen staat uit"));
        assert!(import_file(&conn, &p, &s, &e, "google", "x", "algemeen", &[]).unwrap_err().contains("Bestanden lezen staat uit"));
        // Een tweede koppeling met het onderdeel aan doet gewoon mee.
        apps::set_account(&conn, &p, "microsoft", "ik@outlook.com", "").unwrap();
        let r = inbox(&conn, &s, &e).unwrap();
        assert!(r.warnings.iter().all(|w| !w.contains("staat uit")), "{:?}", r.warnings);
        // Onbekende onderdelen worden geweigerd.
        assert!(Settings { apps_off: vec!["google.alles".into()], ..Settings::default() }.validate().is_err());
        assert!(s.validate().is_ok());
        assert!(!s.app_on("google", "mail") && s.app_on("microsoft", "mail"));
    }

    #[test]
    fn mail_en_afspraak_voorstellen() {
        let (_d, p, conn) = setup();
        assert!(propose_mail(&conn, &p, "google", "jan@x.nl", "Re: Vraag", "Hoi", None).unwrap_err().contains("Koppel eerst"));
        apps::set_account(&conn, &p, "microsoft", "ik@outlook.com", "").unwrap();
        assert!(propose_mail(&conn, &p, "microsoft", "jan@x.nl", "Re: Vraag", "Levering op [datum]", None).unwrap_err().contains("haken"));
        let a = propose_mail(&conn, &p, "microsoft", "jan@x.nl", "Re: Vraag", "Komt morgen.", Some(&mail("microsoft"))).unwrap();
        assert_eq!((a.payload["reply_to"].as_str(), a.kind.as_str()), (Some("m1"), "mail_versturen"));
        assert!(propose_event(&conn, &p, "microsoft", "Bel Jan", "2026-11-02T10:00", "2026-11-02T09:00", "", "").unwrap_err().contains("einde"));
        let e = propose_event(&conn, &p, "microsoft", "Bel Jan", "2026-11-02T10:00", "2026-11-02T10:30", "", "").unwrap();
        assert!(e.payload["start"].as_str().unwrap().ends_with('Z'));
        assert_eq!(crate::approvals::get(&conn, e.approval_id).unwrap().status, crate::approvals::WACHT);
    }

    #[test]
    fn uitvoerder_per_app() {
        assert!(performer(&Settings::default(), &Endpoints::default(), "webhook").is_ok());
        assert!(performer(&Settings::default(), &Endpoints::default(), "google").is_err(), "zonder koppeling geen uitvoerder");
        assert!(performer(&Settings::default(), &Endpoints::default(), "onbekend").is_err());
    }
}
