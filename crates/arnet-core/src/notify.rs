//! Executive Assistant: meldingen via WhatsApp (CallMeBot) en het bureaublad.
//!
//! Werkwijze per ronde van de agent-runtime:
//!   1. `collect` zet nieuwe gebeurtenissen in de wachtrij (tabel `notifications`).
//!      Elke gebeurtenis heeft een vaste sleutel, zodat niets twee keer gemeld wordt.
//!   2. `deliver` bundelt wat wacht tot één bericht en verstuurt dat — niet tijdens de
//!      stille uren, niet vaker dan eens per `MIN_GAP_MINS` en hooguit `MAX_PER_DAY` per dag.
//!
//! De assistent stuurt alleen berichten naar de eigen gebruiker. Hij kan niets goedkeuren,
//! uitgeven of wijzigen, en net als alle agents doet hij niets tijdens de noodstop.

use crate::agents;
use crate::approvals::{self, GEBLOKKEERD, WACHT};
use crate::ceo;
use crate::db::{err, euro, today, Cents};
use crate::secrets;
use crate::shopify;
use crate::store::{append_log, mask, now, Paths, Settings};
use crate::tasks;
use chrono::{Local, Timelike};
use rusqlite::{params, Connection, OptionalExtension};
use serde::Serialize;
use std::time::Duration;

pub const ASSISTANT: &str = "Executive Assistant";
pub const CALLMEBOT_URL: &str = "https://api.callmebot.com";
pub const DESKTOP_PROGRAM: &str = "notify-send";
/// Minimale tijd tussen twee berichten.
pub const MIN_GAP_MINS: i64 = 10;
/// Nooit meer berichten per dag dan dit (beschermt tegen een stortvloed).
pub const MAX_PER_DAY: i64 = 20;
/// Zoveel meldingen passen in één bericht; de rest gaat mee met het volgende.
pub const MAX_PER_MESSAGE: usize = 8;
/// Na zoveel mislukte pogingen geeft de assistent een melding op.
pub const MAX_ATTEMPTS: i64 = 5;
/// Budgetmelding vanaf dit percentage van de harde daglimiet.
pub const BUDGET_WARN_PCT: i64 = 80;
/// Omzetdaling: gisteren minder dan dit percentage van het gemiddelde van de 5 dagen ervoor.
pub const SALES_DROP_PCT: i64 = 70;
/// Geen omzetmelding als het gemiddelde lager is dan dit (te weinig om iets over te zeggen).
pub const SALES_MIN_AVG: Cents = 1_000;

/// Waarlangs de assistent berichten verstuurt.
#[derive(Clone, Debug, Default)]
pub struct Channels {
    pub whatsapp: Option<WhatsApp>,
    /// Meta WhatsApp Business Cloud API (tweerichtingskoppeling, heeft voorrang boven CallMeBot).
    pub meta_whatsapp: Option<MetaWhatsApp>,
    /// Programma voor bureaubladmeldingen (normaal `DESKTOP_PROGRAM`).
    pub desktop: Option<String>,
}

#[derive(Clone, Debug)]
pub struct WhatsApp {
    pub base: String,
    pub phone: String,
    pub api_key: String,
}

#[derive(Clone, Debug)]
pub struct MetaWhatsApp {
    pub endpoints: crate::whatsapp::WhatsAppEndpoints,
    pub phone_number_id: String,
    pub access_token: String,
    pub to_phone: String,
}

impl Channels {
    pub fn any(&self) -> bool {
        self.whatsapp.is_some() || self.meta_whatsapp.is_some() || self.desktop.is_some()
    }
}

/// Kanalen volgens de instellingen. Ondersteunt zowel Meta WhatsApp Cloud API (tweerichting)
/// als CallMeBot (bestaande eenrichtingsmeldingen) en bureaubladmeldingen.
pub fn channels(settings: &Settings, callmebot_base: &str, desktop_program: &str) -> Result<Channels, String> {
    let wa_cfg = crate::whatsapp_aria::WhatsAppAriaConfig::from_settings_env_and_keyring(settings);
    let target_phone = if !settings.whatsapp_phone.is_empty() {
        normalize_phone(&settings.whatsapp_phone).ok()
    } else {
        wa_cfg.allowed_numbers.iter().next().cloned()
    };
    let meta_whatsapp = if wa_cfg.has_cloud_api_credentials() {
        target_phone.clone().map(|to_phone| MetaWhatsApp {
            endpoints: wa_cfg.endpoints.clone(),
            phone_number_id: wa_cfg.phone_number_id.clone(),
            access_token: wa_cfg.access_token.clone(),
            to_phone,
        })
    } else {
        None
    };
    let whatsapp = if meta_whatsapp.is_some() || settings.whatsapp_phone.is_empty() {
        None
    } else {
        secrets::get("callmebot_api_key")?.map(|api_key| WhatsApp {
            base: callmebot_base.into(),
            phone: normalize_phone(&settings.whatsapp_phone).unwrap_or_default(),
            api_key,
        })
    };
    let desktop = settings.notify_desktop.then(|| desktop_program.to_string());
    Ok(Channels { whatsapp, meta_whatsapp, desktop })
}

/// "+31 6 1234 5678" → "+31612345678". Landcode verplicht.
pub fn normalize_phone(input: &str) -> Result<String, String> {
    let compact: String = input.chars().filter(|c| !matches!(c, ' ' | '-' | '(' | ')')).collect();
    let digits = compact.strip_prefix('+').ok_or("WhatsApp-nummer moet beginnen met + en de landcode, bijv. +31612345678")?;
    if !(8..=15).contains(&digits.len()) || !digits.chars().all(|c| c.is_ascii_digit()) {
        return Err("Ongeldig WhatsApp-nummer: gebruik + en de landcode, bijv. +31612345678".into());
    }
    Ok(compact)
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Notification {
    pub id: i64,
    pub kind: String,
    pub text: String,
    pub created_at: String,
    /// wacht | verstuurd | mislukt | vervallen
    pub status: String,
    pub sent_at: Option<String>,
    pub channels: Option<String>,
    pub attempts: i64,
    pub error: Option<String>,
}

fn row(r: &rusqlite::Row) -> rusqlite::Result<Notification> {
    Ok(Notification {
        id: r.get(0)?,
        kind: r.get(1)?,
        text: r.get(2)?,
        created_at: r.get(3)?,
        status: r.get(4)?,
        sent_at: r.get(5)?,
        channels: r.get(6)?,
        attempts: r.get(7)?,
        error: r.get(8)?,
    })
}

const COLUMNS: &str = "id, kind, text, created_at, status, sent_at, channels, attempts, error";

pub fn list(conn: &Connection, limit: usize) -> Result<Vec<Notification>, String> {
    let mut stmt = conn.prepare(&format!("SELECT {COLUMNS} FROM notifications ORDER BY id DESC LIMIT ?1")).map_err(err)?;
    let rows = stmt.query_map([limit as i64], row).map_err(err)?;
    rows.collect::<Result<_, _>>().map_err(err)
}

fn pending(conn: &Connection) -> Result<Vec<Notification>, String> {
    let mut stmt = conn.prepare(&format!("SELECT {COLUMNS} FROM notifications WHERE status = 'wacht' ORDER BY id")).map_err(err)?;
    let rows = stmt.query_map([], row).map_err(err)?;
    rows.collect::<Result<_, _>>().map_err(err)
}

/// Zet een melding in de wachtrij. Bestaat de sleutel al, dan gebeurt er niets.
/// Geeft true terug als de melding nieuw is.
pub fn enqueue(conn: &Connection, kind: &str, key: &str, text: &str) -> Result<bool, String> {
    let n = conn
        .execute(
            "INSERT OR IGNORE INTO notifications (kind, dedup_key, text, created_at) VALUES (?1, ?2, ?3, ?4)",
            params![kind, key, text, now()],
        )
        .map_err(err)?;
    Ok(n == 1)
}

/// Zoekt nieuwe gebeurtenissen en zet ze in de wachtrij. Geeft het aantal nieuwe meldingen.
pub fn collect(conn: &Connection, settings: &Settings) -> Result<usize, String> {
    let day = today();
    let mut new = 0;
    let mut add = |kind: &str, key: String, text: String| -> Result<(), String> {
        if enqueue(conn, kind, &key, &text)? {
            new += 1;
        }
        Ok(())
    };

    if settings.notify_approvals {
        for a in approvals::list(conn, Some(WACHT), 100)? {
            let amount = a.amount_cents.map(|c| format!(" ({})", euro(c))).unwrap_or_default();
            let demo = if tasks::get(conn, a.task_id)?.demo { " [demo]" } else { "" };
            add("goedkeuring", format!("goedkeuring:{}", a.id), format!("Goedkeuring nodig — {}: {}{amount}{demo}", a.agent_name, a.title))?;
        }
        // B398: geblokkeerde opdrachten die op de gebruiker wachten (zonder aparte goedkeuring).
        for w in crate::werk::needs_user(conn, 20)? {
            if w.approval_id.is_some() {
                continue;
            }
            let reason = if w.next_action.trim().is_empty() {
                "heeft jouw input nodig".to_string()
            } else {
                w.next_action.chars().take(160).collect()
            };
            add("werk", format!("werk_wacht:{}", w.id), format!("Opdracht wacht op jou — {}: {} ({reason})", w.agent_name, w.title))?;
        }
        // B498: geblokkeerde automatiseringen of mislukte/onzekere laatste uitvoeringen eenmalig melden.
        for a in crate::planner::list(conn)? {
            if a.status == "geblokkeerd" {
                let why = if a.blocked_reason.trim().is_empty() {
                    "staat geblokkeerd bij Automatiseringen".to_string()
                } else {
                    a.blocked_reason.chars().take(160).collect()
                };
                add(
                    "werk",
                    format!("auto_geblokkeerd:{}", a.id),
                    format!("Automatisering geblokkeerd — {}: {} ({why})", a.agent_name, a.title),
                )?;
            } else if let Some(r) = &a.last_run {
                if r.state == "mislukt" || r.state == "onzeker" {
                    let wat = if r.state == "mislukt" { "Automatisering mislukt" } else { "Automatisering onzeker" };
                    let err_txt: String = r.error.trim().chars().take(160).collect();
                    let extra = if err_txt.is_empty() { String::new() } else { format!(" ({err_txt})") };
                    add(
                        "werk",
                        format!("auto_run:{}", r.id),
                        format!("{wat} — {}: {}{extra}", a.agent_name, a.title),
                    )?;
                }
            }
        }
    }

    // B397: een goedgekeurde actie die mislukte of onzeker is (teruglezen klopte niet), van vandaag: één melding per actie.
    if settings.notify_approvals {
        // Twee dagen terug: een actie die vlak voor middernacht mislukte, wordt zo toch gemeld (de sleutel voorkomt dubbel).
        let since = crate::store::minutes_ago(2 * 24 * 60);
        let mut stmt = conn
            .prepare("SELECT id, app, title, status, COALESCE(error, '') FROM app_actions WHERE status IN ('mislukt', 'onzeker') AND updated_at >= ?1 ORDER BY id")
            .map_err(err)?;
        let rows: Vec<(i64, String, String, String, String)> =
            stmt.query_map([since], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?))).map_err(err)?.collect::<Result<_, _>>().map_err(err)?;
        for (id, app, title, status, error) in rows {
            let wat = if status == "mislukt" { "Actie mislukt" } else { "Actie onzeker" };
            let fout: String = error.chars().take(200).collect();
            add("actie", format!("actie:{id}"), format!("{wat} — {}: {title}{}", crate::apps::app_name(&app), if fout.is_empty() { String::new() } else { format!(" ({fout})") }))?;
        }
    }

    if settings.notify_budget {
        let since = crate::db::local_day_start();
        for a in approvals::list(conn, Some(GEBLOKKEERD), 100)? {
            if a.created_at < since && a.decided_at.as_deref().unwrap_or("") < since.as_str() {
                continue; // Alleen blokkades van vandaag (tijdstempels zijn UTC).
            }
            let why = a.reason.as_deref().unwrap_or("harde limiet bereikt");
            add("budget", format!("geblokkeerd:{}", a.id), format!("Uitgave geblokkeerd — {}: {} ({why})", a.agent_name, a.title))?;
        }
        for ag in agents::list(conn)? {
            if let Some(limit) = ag.hard_limit_cents.filter(|l| *l > 0) {
                if let Some(text) = budget_text(&ag.name, ag.kpi.spent_today_cents, limit) {
                    add("budget", format!("budget:{}:{day}", ag.id), text)?;
                }
            }
        }
        for p in agents::platforms(conn)? {
            if let Some(limit) = p.hard_limit_cents.filter(|l| *l > 0) {
                if let Some(text) = budget_text(&p.label, p.spent_today_cents, limit) {
                    add("budget", format!("budget-platform:{}:{day}", p.platform), text)?;
                }
            }
        }
    }

    let shop = shopify::summary(conn)?;
    if shop.last_sync.is_some() {
        if settings.notify_sales {
            if let Some(text) = sales_drop_text(&shop.revenue_last_7_days) {
                add("omzet", format!("omzet:{day}"), text)?;
            }
        }
        if settings.notify_stock && !shop.low_stock.is_empty() {
            add("voorraad", format!("voorraad:{day}"), format!("Bijna uitverkocht: {}", shop.low_stock.join(", ")))?;
        }
    }

    if settings.notify_support {
        let mut stmt = conn
            .prepare("SELECT id, from_name, from_addr, subject FROM support_messages WHERE status = 'concept' AND created_at >= ?1")
            .map_err(err)?;
        let since = (chrono::Utc::now() - chrono::Duration::days(1)).to_rfc3339_opts(chrono::SecondsFormat::Secs, true);
        let rows: Vec<(i64, String, String, String)> = stmt
            .query_map([since], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))
            .map_err(err)?
            .collect::<Result<_, _>>()
            .map_err(err)?;
        for (id, name, addr, subject) in rows {
            let who = if name.is_empty() { addr } else { name };
            add("klantvraag", format!("klant:{id}"), format!("Klantvraag van {who}: {subject} — conceptantwoord staat klaar bij Klantenservice"))?;
        }
        // B458: onzekere verzendingen (time-out/herstart tijdens versturen, B93) eenmalig melden zodat ze niet stil blijven hangen.
        let mut stmt_unc = conn
            .prepare("SELECT id, from_name, from_addr, subject FROM support_messages WHERE status = 'onzeker' ORDER BY id")
            .map_err(err)?;
        let uncertain_rows: Vec<(i64, String, String, String)> = stmt_unc
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))
            .map_err(err)?
            .collect::<Result<_, _>>()
            .map_err(err)?;
        for (id, name, addr, subject) in uncertain_rows {
            let who = if name.is_empty() { addr } else { name };
            add(
                "klantvraag",
                format!("klant_onzeker:{id}"),
                format!("Verzending onzeker — klantvraag van {who}: {subject}. Kijk eerst in je verzonden mail voordat je opnieuw stuurt (Klantenservice)."),
            )?;
        }
    }

    if settings.notify_stream {
        for (key, text) in crate::stream::reminders(conn)? {
            add("livestream", key, text)?;
        }
        if let Some((key, text)) = crate::stream::obs_alert(conn)? {
            add("livestream", key, text)?;
        }
    }

    if settings.notify_dropship {
        for (key, text) in crate::dropshipping::alerts(conn, settings)? {
            add("dropshipping", key, text)?;
        }
    }

    if settings.notify_marketing {
        let mut stmt = conn.prepare("SELECT campaign_id, text FROM marketing_advice WHERE day = ?1").map_err(err)?;
        let day = crate::db::today();
        let rows: Vec<(String, String)> =
            stmt.query_map([&day], |r| Ok((r.get(0)?, r.get(1)?))).map_err(err)?.collect::<Result<_, _>>().map_err(err)?;
        for (campaign, text) in rows {
            add("advertentie", format!("advies:{day}:{campaign}"), format!("{text} (alleen advies — aanpassen doe je zelf in Meta)"))?;
        }
    }

    if settings.notify_tax {
        if let Some((key, text)) = crate::boekhouding::reminder(conn)? {
            add("btw", key, text)?;
        }
    }

    if settings.notify_briefing || settings.notify_tax {
        // B431: goedgekeurde regels die langer dan 90 dagen niet zijn nagekeken (hooguit één melding per regel + datum).
        for m in crate::geheugen::stale_rules(conn)? {
            let checked = m.checked_at.as_deref().unwrap_or("");
            add(
                "regel",
                format!("regel_verlopen:{}:{checked}", m.id),
                format!(
                    "Regel verlopen — {}: bron voor het laatst nagekeken op {checked} (langer dan {} dagen geleden). Kijk de bron na bij Geheugen voordat agents hem weer gebruiken.",
                    m.title,
                    crate::geheugen::RULE_STALE_DAYS
                ),
            )?;
        }
        // B458: verlopen offertes en geaccepteerde offertes die nog niet gefactureerd zijn (hooguit één melding per offerte).
        let q_summary = crate::offertes::open_quotes_summary(conn)?;
        for q in q_summary.expired {
            add(
                "offerte",
                format!("offerte_verlopen:{}:{}", q.id, q.valid_until),
                format!(
                    "Offerte verlopen — {} ({}): geldig t/m {} ({}). Volg op of pas de status aan bij Offertes.",
                    q.number,
                    q.relation_name,
                    q.valid_until,
                    euro(q.totals.total_cents)
                ),
            )?;
        }
        for q in q_summary.accepted_uninvoiced {
            add(
                "offerte",
                format!("offerte_factureren:{}", q.id),
                format!(
                    "Offerte geaccepteerd — {} ({}, {}): klaar om een conceptfactuur van te maken bij Offertes.",
                    q.number,
                    q.relation_name,
                    euro(q.totals.total_cents)
                ),
            )?;
        }
        // B461: te late onbetaalde inkoopfacturen (hooguit één melding per factuur + vervaldatum; ARNET betaalt nooit zelf).
        for p in crate::inkoop::list(conn, true)?.into_iter().filter(|p| p.overdue) {
            add(
                "inkoop",
                format!("inkoop_te_laat:{}:{}", p.id, p.due_date),
                format!(
                    "Inkoopfactuur te laat — {} ({}, {}): vervaldatum {}. Controleer en betaal zelf (Geld → Inkoop).",
                    p.supplier,
                    p.number,
                    euro(p.total_cents),
                    p.due_date
                ),
            )?;
        }
    }

    if settings.notify_sales || settings.notify_briefing {
        // B398: prestatiesignalen van de CEO-agent (onderpresterende agents) ook in de meldingswachtrij.
        let mut stmt = conn.prepare("SELECT agent_id, message FROM signals WHERE day = ?1 ORDER BY agent_id").map_err(err)?;
        let rows: Vec<(String, String)> = stmt.query_map([&day], |r| Ok((r.get(0)?, r.get(1)?))).map_err(err)?.collect::<Result<_, _>>().map_err(err)?;
        for (agent_id, message) in rows {
            add("prestatie", format!("signaal:{agent_id}:{day}"), message)?;
        }
        // B427: evaluatie-achteruitgang per agent (hooguit één melding per achteruitgaande testronde).
        for s in crate::evaluatie::team_overview(conn)? {
            if let (Some(reg), Some(run_id)) = (s.regression, s.latest_run_id) {
                add("prestatie", format!("eval_regressie:{}:{run_id}", s.agent_id), format!("Evaluatie — {}: {reg}", s.agent_name))?;
            }
        }
    }

    if settings.notify_briefing {
        if let Some(b) = ceo::latest_briefing(conn)?.filter(|b| b.day == day) {
            add("briefing", format!("briefing:{day}"), format!("Briefing van de CEO-agent:\n{}", b.text))?;
        }
    }
    Ok(new)
}

/// B398: legt een echte budget- of limietwijziging vast als melding wanneer budgetmeldingen aan staan.
/// Geeft true terug als er een nieuwe melding in de wachtrij is gezet.
pub fn record_budget_change(conn: &Connection, settings: &Settings, label: &str, detail: &str) -> Result<bool, String> {
    if !settings.notify_budget {
        return Ok(false);
    }
    let day = today();
    let key = format!("budget-wijziging:{day}:{label}:{detail}");
    let text = format!("Budget gewijzigd — {label}: {detail}");
    enqueue(conn, "budget", &key, &text)
}

/// B414: eenmalige melding zodra een eerder werkende koppeling stuk gaat (`werkt` → `werkt_niet`).
/// Bezorging verloopt altijd via de bestaande meldingswachtrij (noodstop, stille uren en daglimiet blijven gelden).
pub fn record_connection_broken(conn: &Connection, name: &str, detail: &str, action: &str) -> Result<bool, String> {
    let day = today();
    let key = format!("koppeling-kapot:{day}:{name}");
    let d: String = detail.chars().take(180).collect();
    let mut text = if d.trim().is_empty() {
        format!("Koppeling werkt niet meer — {name}")
    } else {
        format!("Koppeling werkt niet meer — {name}: {d}")
    };
    if !action.trim().is_empty() {
        text.push_str(&format!(". Oplossen: {}", action.trim()));
    }
    enqueue(conn, "koppeling", &key, &text)
}

/// B415 (vervolg B397): eenmalige melding wanneer een uitgestelde nacontrole of eind-van-de-dagcontrole
/// ziet dat een eerder uitgevoerde winkelactie afwijkt of niet te lezen is. Herhaalt nooit de schrijfactie.
pub fn record_recheck_mismatch(conn: &Connection, action_id: i64, app: &str, title: &str, reason: &str) -> Result<bool, String> {
    let key = format!("nacontrole:{action_id}");
    let r: String = reason.chars().take(200).collect();
    let text = format!("Nacontrole afwijking ({app}) — {title}: {r}");
    enqueue(conn, "actie", &key, &text)
}

fn budget_text(name: &str, spent: Cents, limit: Cents) -> Option<String> {
    let pct = spent * 100 / limit;
    (pct >= BUDGET_WARN_PCT).then(|| format!("Budget {name}: {} van {} vandaag gebruikt ({pct}%)", euro(spent), euro(limit)))
}

/// `days`: omzet van de laatste 7 dagen, oudste eerst, de laatste is vandaag.
/// Vergelijkt gisteren met het gemiddelde van de 5 dagen daarvoor.
pub fn sales_drop_text(days: &[Cents]) -> Option<String> {
    if days.len() != 7 {
        return None;
    }
    let yesterday = days[5];
    let avg = days[..5].iter().sum::<Cents>() / 5;
    if avg < SALES_MIN_AVG || yesterday * 100 >= avg * SALES_DROP_PCT {
        return None;
    }
    let drop = 100 - yesterday * 100 / avg;
    Some(format!("Omzet gisteren {} — {drop}% lager dan gemiddeld ({} per dag)", euro(yesterday), euro(avg)))
}

/// Valt dit uur binnen de stille uren? Ook over middernacht heen (bijv. 22 → 8).
pub fn in_quiet_hours(settings: &Settings, hour: u8) -> bool {
    let (from, until) = (settings.quiet_from, settings.quiet_until);
    if from == until {
        false
    } else if from < until {
        (from..until).contains(&hour)
    } else {
        hour >= from || hour < until
    }
}

#[derive(Debug, Default, PartialEq)]
pub struct Delivery {
    pub sent: usize,
    /// Waarom er niets verstuurd is (stille uren, te kort geleden, daglimiet).
    pub waiting: Option<&'static str>,
}

/// Verstuurt wat in de wachtrij staat als één gebundeld bericht.
pub fn deliver(conn: &Connection, paths: &Paths, settings: &Settings, ch: &Channels) -> Result<Delivery, String> {
    deliver_at(conn, paths, settings, ch, Local::now().hour() as u8)
}

pub fn deliver_at(conn: &Connection, paths: &Paths, settings: &Settings, ch: &Channels, hour: u8) -> Result<Delivery, String> {
    expire_decided(conn)?;
    let queue = pending(conn)?;
    if queue.is_empty() || !ch.any() {
        return Ok(Delivery::default());
    }
    if in_quiet_hours(settings, hour) {
        return Ok(Delivery { sent: 0, waiting: Some("stille uren") });
    }
    if let Some(last) = last_sent(conn)? {
        let last = chrono::DateTime::parse_from_rfc3339(&last).map_err(|e| e.to_string())?;
        if (chrono::Utc::now() - last.with_timezone(&chrono::Utc)).num_minutes() < MIN_GAP_MINS {
            return Ok(Delivery { sent: 0, waiting: Some("te kort na het vorige bericht") });
        }
    }
    if batches_today(conn)? >= MAX_PER_DAY {
        return Ok(Delivery { sent: 0, waiting: Some("daglimiet bereikt") });
    }

    let batch: Vec<&Notification> = queue.iter().take(MAX_PER_MESSAGE).collect();
    let rest = queue.len() - batch.len();
    let body = compose(&batch, rest);
    let title = if batch.len() == 1 { "ARNET OS".to_string() } else { format!("ARNET OS — {} meldingen", batch.len()) };

    let results = send(paths, ch, &title, &body);
    let ok: Vec<&str> = results.iter().filter(|r| r.ok).map(|r| r.channel).collect();
    let errors: Vec<String> = results.iter().filter(|r| !r.ok).map(|r| format!("{}: {}", r.channel, r.message)).collect();
    let error = (!errors.is_empty()).then(|| errors.join("; "));
    let ids: Vec<i64> = batch.iter().map(|n| n.id).collect();

    if ok.is_empty() {
        for id in &ids {
            conn.execute(
                "UPDATE notifications SET attempts = attempts + 1, error = ?2,
                 status = CASE WHEN attempts + 1 >= ?3 THEN 'mislukt' ELSE status END WHERE id = ?1",
                params![id, error, MAX_ATTEMPTS],
            )
            .map_err(err)?;
        }
        append_log(paths, ASSISTANT, "Melding versturen mislukt", error.as_deref().unwrap_or(""))?;
        return Ok(Delivery::default());
    }

    let sent_at = now();
    let via = ok.join(", ");
    for id in &ids {
        conn.execute(
            "UPDATE notifications SET status = 'verstuurd', sent_at = ?2, channels = ?3, attempts = attempts + 1, error = ?4 WHERE id = ?1",
            params![id, sent_at, via, error],
        )
        .map_err(err)?;
    }
    let mut detail = format!("{} melding(en) via {via}", ids.len());
    if let Some(e) = &error {
        detail.push_str(&format!(" (mislukt: {e})"));
    }
    if ok.contains(&"WhatsApp") {
        let recipient = ch
            .meta_whatsapp
            .as_ref()
            .map(|m| m.to_phone.as_str())
            .or_else(|| ch.whatsapp.as_ref().map(|w| w.phone.as_str()));
        if let Some(phone) = recipient {
            let _ = crate::whatsapp_aria::record_outbound_notification(
                conn,
                paths,
                phone,
                &format!("{title}\n{body}"),
            );
        }
    }
    append_log(paths, ASSISTANT, "Melding verstuurd", &detail)?;
    Ok(Delivery { sent: ids.len(), waiting: None })
}

/// Goedkeuringen die al beslist zijn of opdrachten die niet meer geblokkeerd zijn terwijl de melding
/// nog wachtte, hoeven niet meer gemeld.
fn expire_decided(conn: &Connection) -> Result<(), String> {
    conn.execute(
        "UPDATE notifications SET status = 'vervallen', error = 'Al beslist voordat de melding verstuurd werd'
         WHERE status = 'wacht' AND kind = 'goedkeuring'
           AND CAST(substr(dedup_key, length('goedkeuring:') + 1) AS INTEGER)
               IN (SELECT id FROM approvals WHERE status != ?1)",
        [WACHT],
    )
    .map_err(err)?;
    conn.execute(
        "UPDATE notifications SET status = 'vervallen', error = 'Opdracht is inmiddels hervat of afgerond'
         WHERE status = 'wacht' AND kind = 'werk'
           AND dedup_key LIKE 'werk_wacht:%'
           AND CAST(substr(dedup_key, length('werk_wacht:') + 1) AS INTEGER)
               IN (SELECT id FROM work_items WHERE state != ?1)",
        [crate::werk::BLOCKED],
    )
    .map_err(err)?;
    conn.execute(
        "UPDATE notifications SET status = 'vervallen', error = 'Automatisering is inmiddels hervat of aangepast'
         WHERE status = 'wacht' AND kind = 'werk'
           AND dedup_key LIKE 'auto_geblokkeerd:%'
           AND CAST(substr(dedup_key, length('auto_geblokkeerd:') + 1) AS INTEGER)
               IN (SELECT id FROM automations WHERE status != 'geblokkeerd')",
        [],
    )
    .map_err(err)?;
    Ok(())
}

fn compose(batch: &[&Notification], rest: usize) -> String {
    let mut lines: Vec<String> = if batch.len() == 1 {
        vec![batch[0].text.clone()]
    } else {
        batch.iter().map(|n| format!("• {}", n.text)).collect()
    };
    if rest > 0 {
        lines.push(format!("…en nog {rest} in het volgende bericht."));
    }
    lines.push("Bekijk en beslis in het ARNET Command Center.".into());
    lines.join("\n")
}

fn last_sent(conn: &Connection) -> Result<Option<String>, String> {
    conn.query_row("SELECT MAX(sent_at) FROM notifications WHERE status = 'verstuurd'", [], |r| r.get(0))
        .optional()
        .map_err(err)
        .map(Option::flatten)
}

/// Aantal verstuurde berichten (bundels) vandaag.
fn batches_today(conn: &Connection) -> Result<i64, String> {
    let since = Local::now()
        .date_naive()
        .and_hms_opt(0, 0, 0)
        .and_then(|d| d.and_local_timezone(Local).single())
        .map(|d| d.with_timezone(&chrono::Utc).to_rfc3339_opts(chrono::SecondsFormat::Secs, true))
        .unwrap_or_default();
    conn.query_row("SELECT COUNT(DISTINCT sent_at) FROM notifications WHERE status = 'verstuurd' AND sent_at >= ?1", [since], |r| r.get(0))
        .map_err(err)
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct ChannelResult {
    pub channel: &'static str,
    pub ok: bool,
    pub message: String,
}

fn send(paths: &Paths, ch: &Channels, title: &str, body: &str) -> Vec<ChannelResult> {
    let mut results = Vec::new();
    if let Some(m) = &ch.meta_whatsapp {
        let r = crate::whatsapp::send_whatsapp_text(
            paths,
            &m.endpoints,
            &m.phone_number_id,
            &m.access_token,
            &m.to_phone,
            &format!("**{title}**\n{body}"),
        );
        results.push(ChannelResult { channel: "WhatsApp", ok: r.is_ok(), message: r.err().unwrap_or_else(|| "Verstuurd".into()) });
    } else if let Some(w) = &ch.whatsapp {
        let r = send_whatsapp(w, &format!("*{title}*\n{body}"));
        results.push(ChannelResult { channel: "WhatsApp", ok: r.is_ok(), message: r.err().unwrap_or_else(|| "Verstuurd".into()) });
    }
    if let Some(program) = &ch.desktop {
        let r = send_desktop(program, title, body);
        results.push(ChannelResult { channel: "bureaublad", ok: r.is_ok(), message: r.err().unwrap_or_else(|| "Getoond".into()) });
    }
    results
}

/// Stuurt meteen een testbericht (ook tijdens stille uren) en meldt per kanaal of het lukte.
pub fn send_test(paths: &Paths, ch: &Channels) -> Result<Vec<ChannelResult>, String> {
    if !ch.any() {
        return Err("Er is geen kanaal ingesteld: vul je WhatsApp-nummer en CallMeBot-sleutel in, of zet bureaubladmeldingen aan".into());
    }
    let results = send(paths, ch, "ARNET OS", "Testbericht: meldingen van de Executive Assistant werken.");
    let summary: Vec<String> = results.iter().map(|r| format!("{}: {}", r.channel, if r.ok { "gelukt" } else { &r.message })).collect();
    append_log(paths, "gebruiker", "Testmelding verstuurd", &summary.join("; "))?;
    Ok(results)
}

/// B398: resultaat van een directe signaalcontrole op verzoek van de gebruiker.
#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct SignalCheckReport {
    pub collected: usize,
    pub sent: usize,
    pub pending: usize,
    pub waiting: Option<String>,
    pub channels_configured: bool,
    pub emergency_stop: bool,
    pub highlights: Vec<String>,
}

/// B398: zoekt direct naar alle belangrijke signalen (goedkeuringen, budget, omzetdaling, voorraad,
/// onderpresterende agents, mislukte acties, geblokkeerde opdrachten) en verstuurt wat mag volgens
/// stille uren en daglimiet. Respecteert altijd de noodstop.
pub fn check_and_deliver(
    conn: &Connection,
    paths: &Paths,
    settings: &Settings,
    ch: &Channels,
) -> Result<SignalCheckReport, String> {
    check_and_deliver_at(conn, paths, settings, ch, Local::now().hour() as u8)
}

pub fn check_and_deliver_at(
    conn: &Connection,
    paths: &Paths,
    settings: &Settings,
    ch: &Channels,
    hour: u8,
) -> Result<SignalCheckReport, String> {
    if crate::store::emergency_active(paths) {
        let pending_items = pending(conn)?;
        return Ok(SignalCheckReport {
            collected: 0,
            sent: 0,
            pending: pending_items.len(),
            waiting: Some("noodstop is actief".into()),
            channels_configured: ch.any(),
            emergency_stop: true,
            highlights: pending_items.into_iter().take(5).map(|n| n.text).collect(),
        });
    }
    ceo::evaluate(conn, paths)?;
    let collected = collect(conn, settings)?;
    let delivery = if ch.any() {
        deliver_at(conn, paths, settings, ch, hour)?
    } else {
        expire_decided(conn)?;
        Delivery::default()
    };
    let still_pending = pending(conn)?;
    let waiting = if let Some(w) = delivery.waiting {
        Some(w.to_string())
    } else if !ch.any() && !still_pending.is_empty() {
        Some("geen kanaal ingesteld".into())
    } else {
        None
    };
    let day_start = crate::db::local_day_start();
    let highlights: Vec<String> = list(conn, 25)?
        .into_iter()
        .filter(|n| (n.status == "wacht" || n.status == "verstuurd") && n.created_at >= day_start)
        .take(5)
        .map(|n| n.text)
        .collect();
    append_log(
        paths,
        ASSISTANT,
        "Signalen gecontroleerd",
        &format!("{collected} nieuw, {} verstuurd, {} wachtend", delivery.sent, still_pending.len()),
    )?;
    Ok(SignalCheckReport {
        collected,
        sent: delivery.sent,
        pending: still_pending.len(),
        waiting,
        channels_configured: ch.any(),
        emergency_stop: false,
        highlights,
    })
}

/// B398: resultaat van het direct versturen van de actuele briefing naar de ingestelde kanalen.
#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct BriefingSendReport {
    pub briefing: ceo::Briefing,
    pub channels: Vec<ChannelResult>,
}

/// B398: vernieuwt de briefing van vandaag en verstuurt die direct op verzoek van de gebruiker
/// (ook tijdens stille uren, net als `send_test`, maar nooit tijdens de noodstop).
pub fn send_briefing_now(
    conn: &Connection,
    paths: &Paths,
    settings: &Settings,
    endpoints: &crate::ai::Endpoints,
    ch: &Channels,
) -> Result<BriefingSendReport, String> {
    if crate::store::emergency_active(paths) {
        return Err("Noodstop is actief: er worden geen berichten verstuurd zolang de noodstop aan staat.".into());
    }
    if !ch.any() {
        return Err("Er is geen kanaal ingesteld: vul je WhatsApp-nummer en CallMeBot-sleutel in, of zet bureaubladmeldingen aan".into());
    }
    let briefing = ceo::refresh_briefing(conn, paths, settings, endpoints)?;
    let results = send(paths, ch, "ARNET OS — Dagelijkse briefing", &briefing.text);
    let ok: Vec<&str> = results.iter().filter(|r| r.ok).map(|r| r.channel).collect();
    if ok.contains(&"WhatsApp") {
        let recipient = ch
            .meta_whatsapp
            .as_ref()
            .map(|m| m.to_phone.as_str())
            .or_else(|| ch.whatsapp.as_ref().map(|w| w.phone.as_str()));
        if let Some(phone) = recipient {
            let _ = crate::whatsapp_aria::record_outbound_notification(
                conn,
                paths,
                phone,
                &format!("ARNET OS — Dagelijkse briefing\n{}", briefing.text),
            );
        }
    }
    let errors: Vec<String> = results.iter().filter(|r| !r.ok).map(|r| format!("{}: {}", r.channel, r.message)).collect();
    let error = (!errors.is_empty()).then(|| errors.join("; "));
    let sent_at = now();
    let status = if ok.is_empty() { "mislukt" } else { "verstuurd" };
    let via = (!ok.is_empty()).then(|| ok.join(", "));
    let next_id: i64 = conn.query_row("SELECT COALESCE(MAX(id), 0) + 1 FROM notifications", [], |r| r.get(0)).map_err(err)?;
    let dedup_key = format!("briefing-handmatig:{sent_at}:{next_id}");
    conn.execute(
        "INSERT INTO notifications (kind, dedup_key, text, created_at, status, sent_at, channels, attempts, error)
         VALUES ('briefing', ?1, ?2, ?3, ?4, ?5, ?6, 1, ?7)",
        params![
            dedup_key,
            format!("Briefing van de CEO-agent:\n{}", briefing.text),
            sent_at,
            status,
            (!ok.is_empty()).then_some(sent_at.as_str()),
            via,
            error,
        ],
    )
    .map_err(err)?;
    let summary: Vec<String> = results.iter().map(|r| format!("{}: {}", r.channel, if r.ok { "gelukt" } else { &r.message })).collect();
    append_log(paths, "gebruiker", "Briefing handmatig verstuurd", &summary.join("; "))?;
    Ok(BriefingSendReport { briefing, channels: results })
}

/// WhatsApp via CallMeBot: een simpele GET met nummer, tekst en sleutel.
pub fn send_whatsapp(w: &WhatsApp, text: &str) -> Result<(), String> {
    let resp = crate::http::agent(Duration::from_secs(30))
        .get(&format!("{}/whatsapp.php", w.base.trim_end_matches('/')))
        .query("phone", &w.phone)
        .query("text", text)
        .query("apikey", &w.api_key)
        .call()
        .map_err(|e| match e {
            ureq::Error::Status(code, _) => format!("CallMeBot gaf foutcode {code}"),
            ureq::Error::Transport(t) => format!("CallMeBot is niet bereikbaar — controleer je internet (technisch: {})", t.kind()),
        })?;
    // CallMeBot antwoordt ook bij fouten met een 2xx-code (bijv. 203); de tekst zegt wat er gebeurde.
    let body = resp.into_string().unwrap_or_default().to_lowercase();
    if body.contains("queued") || body.contains("message sent") {
        return Ok(());
    }
    if body.contains("apikey is invalid") || body.contains("invalid apikey") {
        return Err(format!("CallMeBot weigert de sleutel voor {} — controleer nummer en API-sleutel", mask(&w.phone)));
    }
    if body.contains("error") {
        return Err("CallMeBot kon het bericht niet versturen (probeer het later opnieuw)".into());
    }
    Ok(())
}

const DESKTOP_TIMEOUT: Duration = Duration::from_secs(10);

#[cfg(target_os = "windows")]
const WINDOWS_TOAST_SCRIPT: &str = r#"
$ErrorActionPreference = 'Stop'
[Windows.UI.Notifications.ToastNotificationManager, Windows.UI.Notifications, ContentType = WindowsRuntime] | Out-Null
[Windows.Data.Xml.Dom.XmlDocument, Windows.Data.Xml.Dom.XmlDocument, ContentType = WindowsRuntime] | Out-Null
$t = [System.Security.SecurityElement]::Escape($env:ARNET_NOTIFY_TITLE)
$b = [System.Security.SecurityElement]::Escape($env:ARNET_NOTIFY_BODY)
$xml = [Windows.Data.Xml.Dom.XmlDocument]::new()
$xml.LoadXml("<toast><visual><binding template='ToastText02'><text id='1'>$t</text><text id='2'>$b</text></binding></visual></toast>")
$toast = [Windows.UI.Notifications.ToastNotification]::new($xml)
[Windows.UI.Notifications.ToastNotificationManager]::CreateToastNotifier('ARNET OS').Show($toast)
"#;

pub fn send_desktop(program: &str, title: &str, body: &str) -> Result<(), String> {
    #[cfg(test)]
    match program {
        TEST_DESKTOP_OK => return Ok(()),
        TEST_DESKTOP_FAIL => return Err("Bureaubladmelding niet mogelijk".into()),
        _ => {}
    }
    // B249: op Windows een echte stille toastmelding via WinRT/PowerShell (tekst alleen via
    // omgevingsvariabelen + XML-escaping, geen scriptinjectie en harde tijdgrens via proces::output_binnen).
    #[cfg(target_os = "windows")]
    if program == DESKTOP_PROGRAM {
        let mut cmd = crate::proces::stil("powershell.exe");
        cmd.args(["-NoProfile", "-NonInteractive", "-WindowStyle", "Hidden", "-Command", WINDOWS_TOAST_SCRIPT])
            .env("ARNET_NOTIFY_TITLE", title)
            .env("ARNET_NOTIFY_BODY", body);
        let out = crate::proces::output_binnen(&mut cmd, DESKTOP_TIMEOUT)
            .map_err(|e| format!("Bureaubladmelding niet mogelijk: {e}"))?;
        return if out.status.success() { Ok(()) } else { Err("Bureaubladmelding niet mogelijk".into()) };
    }
    let mut cmd = crate::proces::stil(program);
    cmd.args(["--app-name=ARNET OS", "--icon=arnet-command-center", title, body]);
    let out = crate::proces::output_binnen(&mut cmd, DESKTOP_TIMEOUT)
        .map_err(|e| format!("Bureaubladmelding niet mogelijk: {e}"))?;
    if out.status.success() {
        Ok(())
    } else {
        Err("Bureaubladmelding niet mogelijk".into())
    }
}

#[cfg(test)]
const TEST_DESKTOP_OK: &str = "__arnet_test_desktop_ok__";
#[cfg(test)]
const TEST_DESKTOP_FAIL: &str = "__arnet_test_desktop_fail__";

/// Platformonafhankelijk testkanaal voor bureaubladmeldingen (B249); bestaat alleen onder `#[cfg(test)]`.
#[cfg(test)]
pub(crate) fn test_desktop_program(ok: bool) -> String {
    if ok { TEST_DESKTOP_OK } else { TEST_DESKTOP_FAIL }.into()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::approvals::{Request, UITGAVE};
    use crate::db::open_in_memory;
    use crate::store::{read_log, Settings};

    fn setup() -> (tempfile::TempDir, Paths, Connection) {
        let d = tempfile::tempdir().unwrap();
        let p = Paths { config_dir: d.path().join("c"), data_dir: d.path().join("d") };
        (d, p, open_in_memory().unwrap())
    }

    fn desktop(ok: bool) -> Channels {
        Channels { whatsapp: None, meta_whatsapp: None, desktop: Some(test_desktop_program(ok)) }
    }

    fn spend(conn: &Connection, p: &Paths, cents: Cents) -> approvals::Approval {
        spend_in(conn, p, cents, true)
    }

    /// `demo`: voorbeeldtaak (eigen limieten, "[demo]" in meldingen) of een echte uitgave.
    fn spend_in(conn: &Connection, p: &Paths, cents: Cents, demo: bool) -> approvals::Approval {
        let t = tasks::create(conn, "marketing", "Campagne", "", demo).unwrap();
        let req = Request { task_id: t.id, agent_id: "marketing", kind: UITGAVE, title: "Meta Ads verhogen", detail: "", amount_cents: Some(cents), platform: Some("meta_ads") };
        approvals::request(conn, p, req).unwrap()
    }

    #[test]
    fn phone_numbers_need_a_country_code() {
        assert_eq!(normalize_phone("+31 6 1234 5678").unwrap(), "+31612345678");
        assert!(normalize_phone("0612345678").is_err());
        assert!(normalize_phone("+31abc").is_err());
        assert_eq!(mask("+31612345678"), "+316•••••678");
    }

    #[test]
    fn quiet_hours_also_over_midnight() {
        let s = Settings::default(); // 22 → 8
        assert!(in_quiet_hours(&s, 23) && in_quiet_hours(&s, 3) && !in_quiet_hours(&s, 8) && !in_quiet_hours(&s, 21));
        let day = Settings { quiet_from: 12, quiet_until: 13, ..Settings::default() };
        assert!(in_quiet_hours(&day, 12) && !in_quiet_hours(&day, 13));
        let none = Settings { quiet_from: 0, quiet_until: 0, ..Settings::default() };
        assert!(!in_quiet_hours(&none, 3));
    }

    #[test]
    fn approvals_are_notified_once_and_respect_settings() {
        let (_d, p, conn) = setup();
        spend(&conn, &p, 3_000);
        assert_eq!(collect(&conn, &Settings::default()).unwrap(), 1);
        assert_eq!(collect(&conn, &Settings::default()).unwrap(), 0, "niet twee keer");
        let n = list(&conn, 10).unwrap().remove(0);
        assert_eq!(n.text, "Goedkeuring nodig — Marketing: Meta Ads verhogen (€30,00) [demo]");

        let (_d2, p2, conn2) = setup();
        spend(&conn2, &p2, 3_000);
        let off = Settings { notify_approvals: false, ..Settings::default() };
        assert_eq!(collect(&conn2, &off).unwrap(), 0);
    }

    #[test]
    fn budget_warning_and_blocked_spending() {
        let (_d, p, conn) = setup();
        agents::set_limits(&conn, &p, "marketing", 10_000, Some(10_000)).unwrap();
        spend_in(&conn, &p, 8_500, false); // automatisch goedgekeurd: 85% van €100
        spend_in(&conn, &p, 5_000, false); // boven de harde limiet → geblokkeerd
        collect(&conn, &Settings { notify_approvals: false, ..Settings::default() }).unwrap();
        let texts: Vec<String> = list(&conn, 10).unwrap().into_iter().map(|n| n.text).collect();
        assert!(texts.iter().any(|t| t == "Budget Marketing: €85,00 van €100,00 vandaag gebruikt (85%)"), "{texts:?}");
        assert!(texts.iter().any(|t| t.starts_with("Uitgave geblokkeerd — Marketing: Meta Ads verhogen")), "{texts:?}");
    }

    #[test]
    fn sales_drop_compares_yesterday_with_previous_days() {
        assert_eq!(
            sales_drop_text(&[10_000, 10_000, 10_000, 10_000, 10_000, 5_000, 0]).as_deref(),
            Some("Omzet gisteren €50,00 — 50% lager dan gemiddeld (€100,00 per dag)")
        );
        assert!(sales_drop_text(&[10_000, 10_000, 10_000, 10_000, 10_000, 8_000, 0]).is_none(), "20% lager: geen melding");
        assert!(sales_drop_text(&[500, 500, 500, 500, 500, 0, 0]).is_none(), "te weinig omzet om iets te zeggen");
    }

    #[test]
    fn briefing_of_today_is_sent_once() {
        let (_d, p, conn) = setup();
        let s = Settings { ollama_url: "http://127.0.0.1:9".into(), ..Settings::default() };
        ceo::daily_briefing(&conn, &p, &s, &crate::ai::Endpoints::default()).unwrap();
        assert_eq!(collect(&conn, &s).unwrap(), 1);
        assert!(list(&conn, 1).unwrap()[0].text.starts_with("Briefing van de CEO-agent:\n"));
        assert_eq!(collect(&conn, &s).unwrap(), 0);
    }

    #[test]
    fn delivery_bundles_waits_and_logs() {
        let (_d, p, conn) = setup();
        let s = Settings::default();
        for i in 0..3 {
            enqueue(&conn, "test", &format!("k{i}"), &format!("Melding {i}")).unwrap();
        }
        // Stille uren: alles blijft wachten.
        assert_eq!(deliver_at(&conn, &p, &s, &desktop(true), 23).unwrap().waiting, Some("stille uren"));
        // Overdag: één bundel met alle drie.
        assert_eq!(deliver_at(&conn, &p, &s, &desktop(true), 10).unwrap().sent, 3);
        assert!(list(&conn, 10).unwrap().iter().all(|n| n.status == "verstuurd" && n.channels.as_deref() == Some("bureaublad")));
        assert!(read_log(&p, 10).unwrap().iter().any(|e| e.actor == ASSISTANT && e.detail == "3 melding(en) via bureaublad"));
        // Direct daarna: wachten (minimaal 10 minuten tussen berichten).
        enqueue(&conn, "test", "k9", "Nog een").unwrap();
        assert_eq!(deliver_at(&conn, &p, &s, &desktop(true), 10).unwrap().waiting, Some("te kort na het vorige bericht"));
    }

    #[test]
    fn approval_decided_before_sending_is_not_notified() {
        let (_d, p, conn) = setup();
        let a = spend(&conn, &p, 3_000);
        collect(&conn, &Settings::default()).unwrap();
        approvals::decide(&conn, &p, a.id, false, "gebruiker").unwrap();
        assert_eq!(deliver_at(&conn, &p, &Settings::default(), &desktop(true), 10).unwrap().sent, 0);
        assert_eq!(list(&conn, 1).unwrap()[0].status, "vervallen");
    }

    #[test]
    fn failed_delivery_is_retried_then_given_up() {
        let (_d, p, conn) = setup();
        let s = Settings::default();
        enqueue(&conn, "test", "k", "Melding").unwrap();
        for _ in 0..MAX_ATTEMPTS {
            assert_eq!(deliver_at(&conn, &p, &s, &desktop(false), 10).unwrap().sent, 0);
        }
        let n = list(&conn, 1).unwrap().remove(0);
        assert_eq!((n.status.as_str(), n.attempts), ("mislukt", MAX_ATTEMPTS));
        assert!(read_log(&p, 10).unwrap().iter().any(|e| e.action == "Melding versturen mislukt"));
    }

    #[test]
    fn whatsapp_via_callmebot_without_leaking_the_key() {
        let (_d, p, conn) = setup();
        let (url, h) = crate::ai::tests::serve(vec![("200 OK", "Message queued. You will receive it in a few seconds.".into())]);
        let ch = Channels { whatsapp: Some(WhatsApp { base: url, phone: "+31612345678".into(), api_key: "geheim123".into() }), meta_whatsapp: None, desktop: None };
        enqueue(&conn, "test", "k", "Goedkeuring nodig — Marketing: Meta Ads (€30,00)").unwrap();
        assert_eq!(deliver_at(&conn, &p, &Settings::default(), &ch, 10).unwrap().sent, 1);
        let req = h.join().unwrap().remove(0);
        assert!(req.starts_with("GET /whatsapp.php?phone=%2B31612345678&text=*ARNET+OS*%0AGoedkeuring+nodig"), "{req}");
        assert!(req.contains("apikey=geheim123"));
        let log = std::fs::read_to_string(p.log_file()).unwrap();
        assert!(!log.contains("geheim123") && !log.contains("+31612345678"), "sleutel en volledig nummer nooit in het logboek");
    }

    #[test]
    fn whatsapp_invalid_key_is_explained() {
        let body = "Message to: +31612345678 Text to send: hoi APIKey is invalid. Please create a new one or contact support if you lost it.";
        let (url, h) = crate::ai::tests::serve(vec![("203 Non-Authoritative Information", body.into())]);
        let w = WhatsApp { base: url, phone: "+31612345678".into(), api_key: "x".into() };
        let e = send_whatsapp(&w, "hoi").unwrap_err();
        h.join().unwrap();
        assert!(e.contains("weigert de sleutel") && e.contains("+316•••••678"), "{e}");
    }

    #[test]
    fn test_message_reports_per_channel() {
        let (_d, p, _conn) = setup();
        assert!(send_test(&p, &Channels::default()).is_err());
        let r = send_test(&p, &desktop(true)).unwrap();
        assert_eq!(r, vec![ChannelResult { channel: "bureaublad", ok: true, message: "Getoond".into() }]);
        assert!(send_desktop("__nonexistent_arnet_notify_bin__", "ARNET OS", "Test").unwrap_err().contains("Bureaubladmelding niet mogelijk"));
    }

    #[test]
    fn b398_collect_includes_underperforming_agent_and_blocked_work() {
        let (_d, p, conn) = setup();
        for status in [tasks::MISLUKT, tasks::MISLUKT, tasks::KLAAR, tasks::KLAAR] {
            let t = tasks::create(&conn, "dropshipping", "x", "", false).unwrap();
            tasks::set_status(&conn, t.id, status, None).unwrap();
        }
        ceo::evaluate(&conn, &p).unwrap();

        let w = crate::werk::create(
            &conn,
            &p,
            &crate::werk::NewWork {
                agent_id: "marketing".into(),
                title: "Campagne herstarten".into(),
                description: "Koppel eerst je account".into(),
                required_outputs: String::new(),
                acceptance_criteria: String::new(),
                priority: 2,
            },
        )
        .unwrap();
        conn.execute(
            "UPDATE work_items SET state = 'BLOCKED', next_action = 'Vul de doelgroep in' WHERE id = ?1",
            [w.id],
        )
        .unwrap();

        assert_eq!(collect(&conn, &Settings::default()).unwrap(), 2);
        assert_eq!(collect(&conn, &Settings::default()).unwrap(), 0, "niet twee keer");
        let items = list(&conn, 10).unwrap();
        assert!(items.iter().any(|n| n.kind == "prestatie" && n.text.contains("Dropshipping onderpresteert")), "{items:?}");
        assert!(items.iter().any(|n| n.kind == "werk" && n.text.contains("Campagne herstarten") && n.text.contains("Vul de doelgroep in")), "{items:?}");

        // Zodra de opdracht is hervat, vervalt de wachtende melding vóór verzending.
        conn.execute("UPDATE work_items SET state = 'RUNNING' WHERE id = ?1", [w.id]).unwrap();
        let d = deliver_at(&conn, &p, &Settings::default(), &desktop(true), 10).unwrap();
        assert_eq!(d.sent, 1, "alleen de prestatiemelding gaat nog uit");
        let after = list(&conn, 10).unwrap();
        assert!(after.iter().any(|n| n.kind == "werk" && n.status == "vervallen"), "{after:?}");
    }

    #[test]
    fn b398_record_budget_change_respects_setting_and_dedups() {
        let (_d, _p, conn) = setup();
        let on = Settings { notify_budget: true, ..Settings::default() };
        let off = Settings { notify_budget: false, ..Settings::default() };
        assert!(!record_budget_change(&conn, &off, "Marketing", "hard €100,00 → €200,00 per dag").unwrap());
        assert!(record_budget_change(&conn, &on, "Marketing", "hard €100,00 → €200,00 per dag").unwrap());
        assert!(!record_budget_change(&conn, &on, "Marketing", "hard €100,00 → €200,00 per dag").unwrap(), "dezelfde wijziging niet dubbel");
        let items = list(&conn, 10).unwrap();
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].kind, "budget");
        assert!(items[0].text.contains("Budget gewijzigd — Marketing: hard €100,00 → €200,00 per dag"));
    }

    #[test]
    fn b398_check_and_deliver_respects_quiet_hours_and_emergency_stop() {
        let (_d, p, conn) = setup();
        spend(&conn, &p, 3_000);
        let s = Settings::default(); // stille uren 22..8

        // Tijdens stille uren: wel verzamelen, niet versturen.
        let r_quiet = check_and_deliver_at(&conn, &p, &s, &desktop(true), 23).unwrap();
        assert_eq!(r_quiet.collected, 1);
        assert_eq!(r_quiet.sent, 0);
        assert_eq!(r_quiet.pending, 1);
        assert_eq!(r_quiet.waiting.as_deref(), Some("stille uren"));
        assert!(!r_quiet.highlights.is_empty());

        // Noodstop actief: nooit versturen.
        crate::store::set_emergency_stop(&p, true, "test").unwrap();
        let r_stop = check_and_deliver_at(&conn, &p, &s, &desktop(true), 10).unwrap();
        assert!(r_stop.emergency_stop);
        assert_eq!(r_stop.sent, 0);
        assert_eq!(r_stop.waiting.as_deref(), Some("noodstop is actief"));

        // Noodstop uit + overdag: verstuurt netjes.
        crate::store::set_emergency_stop(&p, false, "test").unwrap();
        let r_day = check_and_deliver_at(&conn, &p, &s, &desktop(true), 10).unwrap();
        assert_eq!(r_day.sent, 1);
        assert_eq!(r_day.pending, 0);
        assert!(r_day.waiting.is_none());
    }

    #[test]
    fn b398_send_briefing_now_uses_whatsapp_without_leaking_key_and_respects_stop() {
        let (_d, p, conn) = setup();
        let s = Settings { ollama_url: "http://127.0.0.1:9".into(), ..Settings::default() };

        // Zonder kanaal: eerlijke foutmelding.
        assert!(send_briefing_now(&conn, &p, &s, &crate::ai::Endpoints::default(), &Channels::default()).is_err());

        // Tijdens noodstop: geblokkeerd.
        crate::store::set_emergency_stop(&p, true, "test").unwrap();
        assert!(send_briefing_now(&conn, &p, &s, &crate::ai::Endpoints::default(), &desktop(true)).unwrap_err().contains("Noodstop"));
        crate::store::set_emergency_stop(&p, false, "test").unwrap();

        // Met nagebootste WhatsApp/CallMeBot-server: verstuurt direct en logt geen sleutel/nummer.
        let (url, h) = crate::ai::tests::serve(vec![("200 OK", "Message queued.".into())]);
        let ch = Channels {
            whatsapp: Some(WhatsApp { base: url, phone: "+31612345678".into(), api_key: "geheim_briefing_99".into() }),
            meta_whatsapp: None,
            desktop: None,
        };
        let rep = send_briefing_now(&conn, &p, &s, &crate::ai::Endpoints::default(), &ch).unwrap();
        let req = h.join().unwrap().remove(0);
        assert!(req.contains("Dagelijkse+briefing"), "{req}");
        assert!(req.contains("apikey=geheim_briefing_99"));
        assert_eq!(rep.channels, vec![ChannelResult { channel: "WhatsApp", ok: true, message: "Verstuurd".into() }]);
        let saved = list(&conn, 5).unwrap();
        assert_eq!(saved[0].kind, "briefing");
        assert_eq!(saved[0].status, "verstuurd");
        assert_eq!(saved[0].channels.as_deref(), Some("WhatsApp"));
        let log = std::fs::read_to_string(p.log_file()).unwrap();
        assert!(!log.contains("geheim_briefing_99") && !log.contains("+31612345678"));
    }

    #[test]
    fn b431_collect_warns_once_per_stale_approved_rule_and_respects_refresh() {
        let (_d, p, conn) = setup();
        let dagen_terug = |n: i64| (chrono::Local::now().date_naive() - chrono::Duration::days(n)).format("%Y-%m-%d").to_string();
        let old_day = dagen_terug(crate::geheugen::RULE_STALE_DAYS + 12);
        let mk = |title: &str, day: String| crate::geheugen::NewMemory {
            agent_id: None,
            kind: "feit".into(),
            project: String::new(),
            title: title.into(),
            content: format!("Tekst voor {title}"),
            source: format!("https://voorbeeld.nl/{}", title.to_lowercase().replace(' ', "-")),
            checked_at: Some(day),
            geldig_tot: None,
        };
        // Niet-goedgekeurd voorstel + verse regel mogen geen melding opleveren.
        crate::geheugen::propose(&conn, &p, &mk("Voorstel oud", old_day.clone()), "startset").unwrap();
        crate::geheugen::add(&conn, &p, &mk("Verse regel", dagen_terug(5))).unwrap();
        let stale = crate::geheugen::add(&conn, &p, &mk("Btw-tarieven NL", old_day.clone())).unwrap();

        // Als beide meldingsschakelaars uit staan: niets melden.
        let off = Settings { notify_briefing: false, notify_tax: false, ..Settings::default() };
        assert_eq!(collect(&conn, &off).unwrap(), 0);

        // Met briefing of btw aan: exact één melding voor de verlopen goedgekeurde regel.
        let on = Settings { notify_briefing: true, notify_tax: false, ..Settings::default() };
        assert_eq!(collect(&conn, &on).unwrap(), 1);
        assert_eq!(collect(&conn, &on).unwrap(), 0, "dezelfde verlopen regel niet dubbel melden");
        let items = list(&conn, 10).unwrap();
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].kind, "regel");
        assert!(items[0].text.contains("Regel verlopen — Btw-tarieven NL"));
        assert!(items[0].text.contains(&old_day));

        // Na nakijken verdwijnt de regel uit stale_rules; als hij later op een nieuwe oude datum weer verloopt, komt er weer een nieuwe melding.
        crate::geheugen::mark_checked(&conn, &p, stale.id).unwrap();
        assert_eq!(collect(&conn, &on).unwrap(), 0);
        let newer_old_day = dagen_terug(crate::geheugen::RULE_STALE_DAYS + 2);
        conn.execute("UPDATE agent_memories SET checked_at = ?1 WHERE id = ?2", params![newer_old_day, stale.id]).unwrap();
        assert_eq!(collect(&conn, &on).unwrap(), 1);
    }

    #[test]
    fn b458_collect_warns_once_for_uncertain_support_and_expired_or_accepted_quotes() {
        let (_d, p, conn) = setup();
        // Onzekere klantvraag (time-out tijdens verzenden).
        conn.execute(
            "INSERT INTO support_messages (message_key, message_id, from_addr, from_name, subject, received_at, body, category, order_ref, status, draft, created_at) VALUES (?1, ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?5)",
            params!["u1", "sara@klant.nl", "Sara", "Pakket kwijt", "2026-12-08T01:00:00Z", "Help", "Klacht", Option::<String>::None, crate::klantenservice::ONZEKER, "Antwoord"],
        )
        .unwrap();
        // Relatie + één verlopen verstuurde offerte + één geaccepteerde nog niet gefactureerde offerte + één concept (geen melding).
        let rel = crate::relaties::create(
            &conn,
            &p,
            &crate::relaties::RelationInput {
                kind: crate::relaties::KLANT.into(),
                name: "Bakkerij Noord".into(),
                contact: "Piet".into(),
                email: "piet@bakkerijnoord.nl".into(),
                address: "Dorpstraat 2".into(),
                payment_days: 14,
                ..Default::default()
            },
        )
        .unwrap();
        let make_q = |title: &str| crate::offertes::NewQuote {
            relation_id: rel.id,
            title: title.into(),
            intro: String::new(),
            valid_days: 14,
            lines: vec![crate::facturatie::Line {
                description: "Advies".into(),
                quantity: 1,
                unit_cents: 50_000,
                vat_code: crate::boekhouding::HOOG.into(),
            }],
        };
        let exp = crate::offertes::create_on(&conn, &p, &make_q("Oude website"), chrono::NaiveDate::from_ymd_opt(2020, 1, 1).unwrap()).unwrap();
        crate::offertes::set_status(&conn, &p, exp.id, crate::offertes::VERSTUURD).unwrap();
        let acc = crate::offertes::create(&conn, &p, &make_q("Nieuwe webshop")).unwrap();
        crate::offertes::set_status(&conn, &p, acc.id, crate::offertes::GEACCEPTEERD).unwrap();
        let _draft = crate::offertes::create(&conn, &p, &make_q("Concept")).unwrap();

        let off = Settings { notify_support: false, notify_briefing: false, notify_tax: false, ..Settings::default() };
        assert_eq!(collect(&conn, &off).unwrap(), 0);

        let on = Settings { notify_support: true, notify_briefing: true, notify_tax: false, ..Settings::default() };
        assert_eq!(collect(&conn, &on).unwrap(), 3);
        assert_eq!(collect(&conn, &on).unwrap(), 0, "geen dubbele meldingen bij herhaald verzamelen");

        let items = list(&conn, 10).unwrap();
        assert!(items.iter().any(|n| n.kind == "klantvraag" && n.text.contains("Verzending onzeker") && n.text.contains("Sara")));
        assert!(items.iter().any(|n| n.kind == "offerte" && n.text.contains("Offerte verlopen") && n.text.contains(&exp.number)));
        assert!(items.iter().any(|n| n.kind == "offerte" && n.text.contains("Offerte geaccepteerd") && n.text.contains(&acc.number)));
    }

    #[test]
    fn b461_collect_warns_once_for_overdue_purchases() {
        let (_d, p, conn) = setup();
        let rel = crate::relaties::create(
            &conn,
            &p,
            &crate::relaties::RelationInput {
                kind: crate::relaties::LEVERANCIER.into(),
                name: "Groothandel Maas".into(),
                payment_days: 14,
                ..Default::default()
            },
        )
        .unwrap();
        let today_d = chrono::Local::now().date_naive();
        let old_inv = (today_d - chrono::Duration::days(30)).format("%Y-%m-%d").to_string();
        let old_due = (today_d - chrono::Duration::days(5)).format("%Y-%m-%d").to_string();
        let future_due = (today_d + chrono::Duration::days(10)).format("%Y-%m-%d").to_string();
        let line = || crate::inkoop::LineInput {
            description: "Voorraad".into(),
            category: "Inkoop".into(),
            net_cents: 10_000,
            vat_code: crate::boekhouding::HOOG.into(),
            vat_cents: None,
        };
        crate::inkoop::create(
            &conn,
            &p,
            &crate::inkoop::NewPurchase {
                relation_id: rel.id,
                number: "GM-101".into(),
                invoice_date: old_inv.clone(),
                due_date: Some(old_due.clone()),
                description: String::new(),
                lines: vec![line()],
                attachment: None,
            },
        )
        .unwrap();
        // Niet te laat → mag geen melding geven.
        crate::inkoop::create(
            &conn,
            &p,
            &crate::inkoop::NewPurchase {
                relation_id: rel.id,
                number: "GM-102".into(),
                invoice_date: today(),
                due_date: Some(future_due),
                description: String::new(),
                lines: vec![line()],
                attachment: None,
            },
        )
        .unwrap();

        let off = Settings { notify_briefing: false, notify_tax: false, ..Settings::default() };
        assert_eq!(collect(&conn, &off).unwrap(), 0);

        let on = Settings { notify_briefing: false, notify_tax: true, ..Settings::default() };
        assert_eq!(collect(&conn, &on).unwrap(), 1);
        assert_eq!(collect(&conn, &on).unwrap(), 0, "dezelfde te late inkoopfactuur niet dubbel melden");

        let items = list(&conn, 10).unwrap();
        assert_eq!(items.len(), 1);
        assert_eq!(items[0].kind, "inkoop");
        assert!(items[0].text.contains("Groothandel Maas") && items[0].text.contains("GM-101") && items[0].text.contains("€121,00"), "{}", items[0].text);
    }

    #[test]
    fn b498_blocked_and_failed_automation_notifications_and_expiry() {
        let (_d, p, conn) = setup();
        let now = chrono::Utc::now();
        let make = |title: &str| {
            crate::planner::create(
                &conn,
                &p,
                &crate::planner::NewAutomation {
                    title: title.into(),
                    instruction: "Controleer de stand".into(),
                    agent_id: "ceo".into(),
                    schedule: crate::planner::Schedule::default(),
                    timezone: "Europe/Amsterdam".into(),
                    catch_up: "een_keer".into(),
                    max_cost_cents: None,
                    concept: crate::planner::ConceptKeuze::default(),
                },
                None,
                now,
            )
            .unwrap()
        };
        let blocked = make("Dagelijkse voorraadcheck");
        let failed = make("Weekoverzicht maken");
        conn.execute(
            "UPDATE automations SET status = 'geblokkeerd', blocked_reason = 'Kostenlimiet bereikt' WHERE id = ?1",
            [blocked.id],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO automation_runs (automation_id, scheduled_for, state, result, error, started_at, finished_at) VALUES (?1, '2026-12-13T08:00:00Z', 'mislukt', '', 'AI niet bereikbaar', '2026-12-13T08:00:00Z', '2026-12-13T08:00:05Z')",
            [failed.id],
        )
        .unwrap();

        let on = Settings { notify_approvals: true, notify_budget: false, notify_briefing: false, ..Settings::default() };
        assert_eq!(collect(&conn, &on).unwrap(), 2);
        assert_eq!(collect(&conn, &on).unwrap(), 0, "niet dubbel melden");

        let items = list(&conn, 10).unwrap();
        assert!(items.iter().any(|n| n.kind == "werk" && n.text.contains("Automatisering geblokkeerd") && n.text.contains("Kostenlimiet bereikt")), "{items:?}");
        assert!(items.iter().any(|n| n.kind == "werk" && n.text.contains("Automatisering mislukt") && n.text.contains("AI niet bereikbaar")), "{items:?}");

        // Zodra de geblokkeerde automatisering weer actief is, vervalt de wachtende melding netjes.
        crate::planner::set_status(&conn, &p, blocked.id, "actief", now).unwrap();
        expire_decided(&conn).unwrap();
        let after = list(&conn, 10).unwrap();
        assert!(after.iter().any(|n| n.text.contains("Automatisering geblokkeerd") && n.status == "vervallen"), "{after:?}");
    }
}
