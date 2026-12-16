//! Vaste controle van eigen werk voordat het bij de gebruiker komt (B520, ARIA-feedback ronde 3, ARIA's nummer 2).
//!
//! Een mailconcept dat op goedkeuring wacht, wordt door ARNET zelf nagekeken met vaste regels: geen AI, geen kosten,
//! altijd dezelfde uitkomst. De uitkomst staat op de goedkeuringskaart ("Vaste controle door ARNET"). Nakijken blokkeert
//! nooit iets en verandert niets aan het concept: goedkeuren, aanpassen of afwijzen blijft bij de gebruiker.
//!
//! Wordt bij het lezen van de kaart berekend uit de wachtende actie (geen opgeslagen kopie, geen migratie), zodat het
//! ook klopt als een factuur intussen betaald is of dezelfde mail intussen al verstuurd is.

use crate::brain_core::bronnen;
use crate::db::{err, euro};
use rusqlite::{params, Connection, OptionalExtension};
use serde::Serialize;
use serde_json::Value;

/// Eén nakijkpunt: in orde (`ok`) of iets om op te letten.
#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Punt {
    pub ok: bool,
    pub tekst: String,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Controle {
    pub punten: Vec<Punt>,
    /// Aantal punten om op te letten (0 = alles in orde).
    pub let_op: usize,
}

/// Alleen voor deze soort acties (concepten die naar buiten gaan).
pub const MAIL: &str = "mail_versturen";

/// Nakijken van de actie achter een wachtende goedkeuring; `None` als daar niets na te kijken is.
pub fn voor_goedkeuring(conn: &Connection, approval_id: i64) -> Option<Controle> {
    let (id, kind, payload): (i64, String, String) = conn
        .query_row("SELECT id, kind, payload FROM app_actions WHERE approval_id = ?1 ORDER BY id DESC LIMIT 1", [approval_id], |r| {
            Ok((r.get(0)?, r.get(1)?, r.get(2)?))
        })
        .optional()
        .ok()
        .flatten()?;
    if kind != MAIL {
        return None;
    }
    let payload: Value = serde_json::from_str(&payload).ok()?;
    Some(mail(conn, id, &payload))
}

fn punt(ok: bool, tekst: impl Into<String>) -> Punt {
    Punt { ok, tekst: tekst.into() }
}

const AANHEF: [&str; 12] = ["beste", "hallo", "hoi", "hi", "hey", "dag", "geachte", "goedemorgen", "goedemiddag", "goedenavond", "dear", "hello"];
const GROET: [&str; 10] = ["groet", "regards", "bedankt", "dank je", "dank u", "tot snel", "tot ziens", "cheers", "best wishes", "sincerely"];
const BIJLAGE: [&str; 7] = ["bijlage", "bijgevoegd", "meegestuurd", "bijgesloten", "attached", "attachment", "enclosed"];

/// Nakijken van één mailconcept (`to`, `subject`, `body`). `action_id`: de actie zelf (telt niet als dubbel).
pub fn mail(conn: &Connection, action_id: i64, payload: &Value) -> Controle {
    let s = |k: &str| payload.get(k).and_then(Value::as_str).unwrap_or("").trim().to_string();
    let (to, subject, body) = (s("to"), s("subject"), s("body"));
    let klein = body.to_lowercase();
    let regels: Vec<&str> = body.lines().map(str::trim).filter(|r| !r.is_empty()).collect();
    let mut punten = Vec::new();

    // Aanhef en afsluiting: een mail aan een klant zonder een van beide komt kortaf over.
    let eerste = regels.first().map(|r| r.to_lowercase()).unwrap_or_default();
    let eerste_woord = eerste.split(|c: char| !c.is_alphabetic()).next().unwrap_or("");
    punten.push(if AANHEF.contains(&eerste_woord) {
        punt(true, "Begint met een aanhef")
    } else {
        punt(false, "Geen aanhef: begin bijvoorbeeld met \"Beste …\"")
    });
    let slot = regels.iter().rev().take(4).map(|r| r.to_lowercase()).collect::<Vec<_>>().join(" ");
    punten.push(if GROET.iter().any(|g| slot.contains(g)) { punt(true, "Sluit af met een groet") } else { punt(false, "Geen afsluiting: eindig bijvoorbeeld met \"Met vriendelijke groet\"") });

    // Een bijlage noemen terwijl ARNET de mail zonder bijlage verstuurt.
    if let Some(w) = BIJLAGE.iter().find(|w| klein.contains(*w)) {
        punten.push(punt(false, format!("Noemt een bijlage (\"{w}\"), maar deze mail gaat zonder bijlage weg")));
    }

    // Facturen die in de tekst genoemd worden: ontvanger, bedrag en of ze al betaald zijn.
    for f in genoemde_facturen(conn, &body) {
        let nr = f.number.clone().unwrap_or_default();
        if f.status == crate::facturatie::BETAALD {
            punten.push(punt(false, format!("Factuur {nr} is al betaald{}", f.paid_at.as_deref().map(|d| format!(" ({})", datum(d))).unwrap_or_default())));
        }
        if !f.customer_email.trim().is_empty() && !f.customer_email.trim().eq_ignore_ascii_case(&to) {
            punten.push(punt(false, format!("Factuur {nr} hoort bij {}, deze mail gaat naar {to}", f.customer_email.trim())));
        }
        let totaal = euro(f.totals.total_cents);
        let in_mail = bronnen::getallen(&body);
        let bedrag_ok = bronnen::getallen(&totaal).iter().all(|g| in_mail.contains(g));
        if bedrag_ok {
            punten.push(punt(true, format!("Bedrag van factuur {nr} klopt ({totaal})")));
        } else if body.contains('€') || klein.contains("eur") {
            punten.push(punt(false, format!("Factuur {nr} is {totaal}, maar dat bedrag staat niet in de mail")));
        }
    }

    // Dezelfde mail (ontvanger + onderwerp) staat al klaar of ging de afgelopen 14 dagen al weg.
    match dubbel(conn, action_id, &to, &subject) {
        Some((id, status, wanneer)) if status == "gedaan" => {
            punten.push(punt(false, format!("Dezelfde mail aan {to} is op {} al verstuurd (actie #{id})", datum(&wanneer))))
        }
        Some((id, _, _)) => punten.push(punt(false, format!("Dezelfde mail aan {to} staat al klaar (actie #{id})"))),
        None => punten.push(punt(true, "Niet dubbel: deze mail is de afgelopen 14 dagen niet al klaargezet of verstuurd")),
    }

    let let_op = punten.iter().filter(|p| !p.ok).count();
    Controle { punten, let_op }
}

/// Facturen waarvan het nummer letterlijk in de tekst staat (los woord, dus "2026-01" telt niet in "2026-015").
fn genoemde_facturen(conn: &Connection, body: &str) -> Vec<crate::facturatie::Invoice> {
    let Ok(mut stmt) = conn.prepare("SELECT id, number FROM invoices WHERE number IS NOT NULL AND length(number) >= 3") else { return Vec::new() };
    let Ok(rows) = stmt.query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?))) else { return Vec::new() };
    let mut uit = Vec::new();
    for (id, nr) in rows.flatten() {
        if los_woord(body, &nr) {
            if let Ok(f) = crate::facturatie::get(conn, id) {
                uit.push(f);
            }
        }
        if uit.len() >= 5 {
            break;
        }
    }
    uit
}

fn los_woord(tekst: &str, woord: &str) -> bool {
    let mut begin = 0;
    while let Some(i) = tekst[begin..].find(woord) {
        let s = begin + i;
        let e = s + woord.len();
        let voor = tekst[..s].chars().next_back();
        let na = tekst[e..].chars().next();
        if !voor.is_some_and(char::is_alphanumeric) && !na.is_some_and(|c| c.is_alphanumeric() || (c == '-' && tekst[e + 1..].starts_with(|d: char| d.is_ascii_digit()))) {
            return true;
        }
        begin = e;
    }
    false
}

fn dubbel(conn: &Connection, action_id: i64, to: &str, subject: &str) -> Option<(i64, String, String)> {
    if to.is_empty() {
        return None;
    }
    let sinds = (chrono::Utc::now() - chrono::Duration::days(14)).format("%Y-%m-%dT%H:%M:%S").to_string();
    let mut stmt = conn
        .prepare(
            "SELECT id, status, updated_at, payload FROM app_actions WHERE kind = ?1 AND id != ?2 \
             AND status IN ('wacht_op_goedkeuring', 'bezig', 'gedaan') AND updated_at >= ?3 ORDER BY id DESC LIMIT 200",
        )
        .map_err(err)
        .ok()?;
    let rows = stmt
        .query_map(params![MAIL, action_id, sinds], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?, r.get::<_, String>(3)?)))
        .ok()?;
    for (id, status, wanneer, payload) in rows.flatten() {
        let p: Value = serde_json::from_str(&payload).unwrap_or(Value::Null);
        let veld = |k: &str| p.get(k).and_then(Value::as_str).unwrap_or("").trim().to_string();
        if veld("to").eq_ignore_ascii_case(to) && veld("subject").eq_ignore_ascii_case(subject) {
            return Some((id, status, wanneer));
        }
    }
    None
}

/// "2026-12-04T09:15:00Z" → "4-12-2026".
fn datum(iso: &str) -> String {
    let d = iso.get(..10).unwrap_or(iso);
    match d.split('-').collect::<Vec<_>>().as_slice() {
        [j, m, dag] => format!("{}-{}-{j}", dag.trim_start_matches('0'), m.trim_start_matches('0')),
        _ => d.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::open_in_memory;
    use serde_json::json;

    /// Een echt voorstel (taak + goedkeuring + actie), zoals `apps_gebruik::propose_mail` het maakt; geeft (actie, goedkeuring).
    fn actie(conn: &Connection, paths: &crate::store::Paths, payload: &Value, status: &str) -> (i64, i64) {
        let a = crate::apps::propose(conn, paths, "marketing", "google", MAIL, "Mail versturen", "", payload, None).unwrap();
        conn.execute("UPDATE app_actions SET status = ?1 WHERE id = ?2", params![status, a.id]).unwrap();
        (a.id, a.approval_id)
    }

    fn mailtje(to: &str, subject: &str, body: &str) -> Value {
        json!({"to": to, "subject": subject, "body": body})
    }

    fn let_op(n: &Controle) -> Vec<String> {
        n.punten.iter().filter(|p| !p.ok).map(|p| p.tekst.clone()).collect()
    }

    #[test]
    fn b520_nette_mail_is_in_orde() {
        let (_d, paths, conn) = crate::apps::tests::setup();
        let p = mailtje("klant@voorbeeld.nl", "Je bestelling", "Beste Sanne,\n\nJe bestelling is onderweg.\n\nMet vriendelijke groet,\nNoor");
        let (id, goedkeuring) = actie(&conn, &paths, &p, "wacht_op_goedkeuring");
        let n = voor_goedkeuring(&conn, goedkeuring).unwrap();
        // De wachtende kaart bij Goedkeuringen draagt dezelfde uitkomst; na beslissen niet meer.
        assert_eq!(crate::approvals::get(&conn, goedkeuring).unwrap().controle.as_ref(), Some(&n));
        let lijst = crate::approvals::list(&conn, Some(crate::approvals::WACHT), 50).unwrap();
        assert_eq!(lijst.iter().find(|a| a.id == goedkeuring).unwrap().controle.as_ref(), Some(&n));
        assert_eq!(n.let_op, 0, "{n:?}");
        assert!(n.punten.iter().any(|p| p.tekst == "Begint met een aanhef"));
        assert_eq!(mail(&conn, id, &p), n);
        // Geen mail: niets na te kijken.
        assert!(voor_goedkeuring(&conn, 99_999).is_none());
    }

    #[test]
    fn b520_kortaf_bijlage_en_dubbel_worden_gemeld() {
        let (_d, paths, conn) = crate::apps::tests::setup();
        let p = mailtje("klant@voorbeeld.nl", "Offerte", "In de bijlage vind je de offerte.");
        let (eerder, _) = actie(&conn, &paths, &p, "gedaan");
        let (_, goedkeuring) = actie(&conn, &paths, &p, "wacht_op_goedkeuring");
        let n = voor_goedkeuring(&conn, goedkeuring).unwrap();
        let w = let_op(&n);
        assert_eq!(n.let_op, 4, "{w:?}");
        assert!(w.iter().any(|t| t.starts_with("Geen aanhef")));
        assert!(w.iter().any(|t| t.starts_with("Geen afsluiting")));
        assert!(w.iter().any(|t| t.contains("bijlage") && t.contains("zonder bijlage")));
        assert!(w.iter().any(|t| t.contains("al verstuurd") && t.contains(&format!("#{eerder}"))), "{w:?}");
        // "Hi" als los woord is een aanhef, "Hierbij" niet.
        let hi = mail(&conn, 0, &mailtje("a@b.nl", "x", "Hi Sanne,\nfijn!\nGroet"));
        assert!(hi.punten[0].ok);
        let hierbij = mail(&conn, 0, &mailtje("a@b.nl", "x", "Hierbij de info.\nGroet"));
        assert!(!hierbij.punten[0].ok);
    }

    #[test]
    fn b520_factuur_in_de_mail_wordt_vergeleken_met_de_echte_factuur() {
        let conn = open_in_memory().unwrap();
        let t = crate::store::now();
        conn.execute(
            "INSERT INTO invoices (number, customer_name, customer_email, status, created_at, paid_at) VALUES ('2026-014', 'Sanne', 'sanne@voorbeeld.nl', 'betaald', ?1, '2026-12-01T10:00:00Z')",
            [&t],
        )
        .unwrap();
        let inv = conn.last_insert_rowid();
        conn.execute(
            "INSERT INTO invoice_lines (invoice_id, description, quantity, unit_cents, vat_code) VALUES (?1, 'Werk', 1, 10000, 'hoog')",
            [inv],
        )
        .unwrap();
        let totaal = euro(crate::facturatie::get(&conn, inv).unwrap().totals.total_cents);
        // Verkeerd bedrag, andere ontvanger, al betaald.
        let fout = mail(&conn, 0, &mailtje("ander@voorbeeld.nl", "Herinnering", "Beste Sanne,\nFactuur 2026-014 van € 99,00 staat nog open.\nGroet"));
        let w = let_op(&fout);
        assert!(w.iter().any(|t| t.contains("2026-014 is al betaald (1-12-2026)")), "{w:?}");
        assert!(w.iter().any(|t| t.contains("hoort bij sanne@voorbeeld.nl")), "{w:?}");
        assert!(w.iter().any(|t| t.contains(&format!("is {totaal}, maar dat bedrag staat niet in de mail"))), "{w:?}");
        // Juist bedrag in een andere schrijfwijze, juiste ontvanger.
        let goed_bedrag = totaal.replace("€", "EUR ").replace(",00", "");
        let goed = mail(&conn, 0, &mailtje("Sanne@voorbeeld.nl", "Herinnering", &format!("Beste Sanne,\nFactuur 2026-014 van {goed_bedrag}.\nGroet")));
        assert!(goed.punten.iter().any(|p| p.ok && p.tekst.contains("klopt")), "{goed:?}");
        assert!(!let_op(&goed).iter().any(|t| t.contains("hoort bij") || t.contains("niet in de mail")));
        // Een ander nummer dat ermee begint telt niet.
        let ander = mail(&conn, 0, &mailtje("a@b.nl", "x", "Beste,\nFactuur 2026-0145.\nGroet"));
        assert!(!ander.punten.iter().any(|p| p.tekst.contains("2026-014")), "{ander:?}");
    }
}
