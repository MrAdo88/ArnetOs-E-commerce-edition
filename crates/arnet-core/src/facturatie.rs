//! Facturatie-agent: facturen maken (PDF), versturen per e-mail en betalingsherinneringen.
//!
//! Versturen is een actie met geld: elke factuur en elke herinnering wacht op goedkeuring
//! van de gebruiker (soort "actie" wordt nooit automatisch goedgekeurd). Pas na goedkeuring
//! voert de agent-runtime het uit, en ook dan alleen als de noodstop uit staat.
//! Een factuur krijgt pas een nummer als hij echt verstuurd is, zodat de nummering zonder
//! gaten doorloopt (verplicht in Nederland).

use crate::approvals::{self, Approval, Request, ACTIE, AFGEWEZEN, GEBLOKKEERD, WACHT};
use crate::boekhouding;
use crate::db::{err, euro, today, Cents};
use crate::store::{append_log, normalize_iban, now, valid_email, Paths, Settings};
use crate::tasks;
use chrono::{Duration, NaiveDate};
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use std::time::Duration as StdDuration;

pub const AGENT_ID: &str = "facturatie";
pub const CONCEPT: &str = "concept";
pub const WACHT_OP_GOEDKEURING: &str = "wacht";
pub const VERSTUURD: &str = "verstuurd";
pub const BETAALD: &str = "betaald";
/// Staat in de fout als een mail door een time-out tóch verstuurd kan zijn (B93).
pub const MAYBE_SENT: &str = "mogelijk toch verstuurd";

/// Kan deze verzendfout betekenen dat de mail wél is aangekomen? (time-out na het versturen)
pub fn maybe_sent(error: &str) -> bool {
    error.contains(MAYBE_SENT)
}

/// Eerste herinnering de dag na de vervaldatum, daarna elke week, maximaal twee keer.
pub const REMINDER_INTERVAL_DAYS: i64 = 7;
pub const MAX_REMINDERS: i64 = 2;

/// Lettertype voor PDF's, meegeleverd in de app (DejaVu, vrije licentie: `fonts/LICENSE-DejaVu.txt`),
/// zodat facturen ook op Windows en macOS werken (B52).
const FONT: &[u8] = include_bytes!("../fonts/DejaVuSans.ttf");
pub(crate) const FONT_BOLD: &[u8] = include_bytes!("../fonts/DejaVuSans-Bold.ttf");

/// Btw-tarieven op een factuurregel. `verlegd` = levering of dienst aan een ondernemer in een ander
/// EU-land: geen btw op de factuur, de klant geeft de btw zelf aan (rubriek 3b en de ICP-opgaaf).
pub const LINE_VAT: [&str; 5] = [boekhouding::HOOG, boekhouding::LAAG, boekhouding::NUL, boekhouding::VERLEGD, boekhouding::GEEN];

/// Tekst op de factuur bij verlegde btw (verplicht).
pub const REVERSE_CHARGE_TEXT: &str = "Btw verlegd naar de afnemer (reverse charge, art. 196 Btw-richtlijn)";

/// Foutmelding bij een onbekende btw-code op een regel.
pub const VAT_CHOICE: &str = "Kies 21%, 9%, 0%, btw verlegd of vrijgesteld van btw";

/// Tekst op de factuur bij vrijgestelde prestaties (bijv. onderwijs door een CRKBO-instelling); verplicht.
/// Een regel met code `geen` is vrijgesteld: geen btw, en niet in de btw-aangifte.
pub const EXEMPT_TEXT: &str = "Vrijgesteld van btw op grond van artikel 11 van de Wet op de omzetbelasting 1968";

fn rate(code: &str) -> Cents {
    match code {
        boekhouding::HOOG => 21,
        boekhouding::LAAG => 9,
        _ => 0,
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Line {
    pub description: String,
    pub quantity: i64,
    /// Prijs per stuk exclusief btw.
    pub unit_cents: Cents,
    pub vat_code: String,
}

impl Line {
    pub fn net(&self) -> Cents {
        self.quantity * self.unit_cents
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct NewInvoice {
    pub customer_name: String,
    pub customer_email: String,
    pub customer_address: String,
    pub notes: String,
    pub lines: Vec<Line>,
    /// Btw-nummer van de klant; verplicht bij verlegde btw
    #[serde(default)]
    pub customer_vat_id: String,
}

#[derive(Clone, Debug, Default, Serialize, PartialEq)]
pub struct Totals {
    pub net_cents: Cents,
    /// Per tarief: (code, grondslag, btw)
    pub vat: Vec<(String, Cents, Cents)>,
    pub total_cents: Cents,
}

/// Btw per tarief over de som van de regels (zo staat het ook op de factuur).
pub fn totals(lines: &[Line]) -> Totals {
    let mut t = Totals::default();
    for code in LINE_VAT {
        let base: Cents = lines.iter().filter(|l| l.vat_code == code).map(Line::net).sum();
        if lines.iter().any(|l| l.vat_code == code) {
            let vat = (base * rate(code) * 2 + 100) / 200;
            t.vat.push((code.to_string(), base, vat));
        }
    }
    t.net_cents = lines.iter().map(Line::net).sum();
    t.total_cents = t.net_cents + t.vat.iter().map(|v| v.2).sum::<Cents>();
    t
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Invoice {
    pub id: i64,
    pub number: Option<String>,
    pub customer_name: String,
    pub customer_email: String,
    pub customer_address: String,
    pub notes: String,
    pub issue_date: Option<String>,
    pub due_date: Option<String>,
    /// concept | wacht | verstuurd | betaald
    pub status: String,
    pub sent_at: Option<String>,
    pub paid_at: Option<String>,
    pub reminders: i64,
    pub error: Option<String>,
    pub created_at: String,
    pub lines: Vec<Line>,
    pub totals: Totals,
    pub customer_vat_id: String,
}

impl Invoice {
    /// Btw verlegd naar de klant (EU-ondernemer)?
    pub fn reverse_charge(&self) -> bool {
        self.lines.iter().any(|l| l.vat_code == boekhouding::VERLEGD)
    }

    /// Een of meer regels vrijgesteld van btw?
    pub fn vat_exempt(&self) -> bool {
        has_exempt(&self.lines)
    }
}

pub(crate) fn has_exempt(lines: &[Line]) -> bool {
    lines.iter().any(|l| l.vat_code == boekhouding::GEEN)
}

const COLUMNS: &str =
    "id, number, customer_name, customer_email, customer_address, notes, issue_date, due_date, status, sent_at, paid_at, reminders, error, created_at, customer_vat_id";

fn lines_of(conn: &Connection, id: i64) -> Result<Vec<Line>, String> {
    let mut stmt = conn
        .prepare("SELECT description, quantity, unit_cents, vat_code FROM invoice_lines WHERE invoice_id = ?1 ORDER BY id")
        .map_err(err)?;
    let rows = stmt
        .query_map([id], |r| Ok(Line { description: r.get(0)?, quantity: r.get(1)?, unit_cents: r.get(2)?, vat_code: r.get(3)? }))
        .map_err(err)?;
    rows.collect::<Result<_, _>>().map_err(err)
}

fn from_row(conn: &Connection, r: &rusqlite::Row) -> rusqlite::Result<Invoice> {
    let id: i64 = r.get(0)?;
    let lines = lines_of(conn, id).unwrap_or_default();
    Ok(Invoice {
        id,
        number: r.get(1)?,
        customer_name: r.get(2)?,
        customer_email: r.get(3)?,
        customer_address: r.get(4)?,
        notes: r.get(5)?,
        issue_date: r.get(6)?,
        due_date: r.get(7)?,
        status: r.get(8)?,
        sent_at: r.get(9)?,
        paid_at: r.get(10)?,
        reminders: r.get(11)?,
        error: r.get(12)?,
        created_at: r.get(13)?,
        customer_vat_id: r.get(14)?,
        totals: totals(&lines),
        lines,
    })
}

pub fn get(conn: &Connection, id: i64) -> Result<Invoice, String> {
    conn.query_row(&format!("SELECT {COLUMNS} FROM invoices WHERE id = ?1"), [id], |r| from_row(conn, r))
        .optional()
        .map_err(err)?
        .ok_or_else(|| "Factuur niet gevonden".into())
}

pub fn list(conn: &Connection, limit: usize) -> Result<Vec<Invoice>, String> {
    let mut stmt = conn.prepare(&format!("SELECT {COLUMNS} FROM invoices ORDER BY id DESC LIMIT ?1")).map_err(err)?;
    let rows = stmt.query_map([limit as i64], |r| from_row(conn, r)).map_err(err)?;
    rows.collect::<Result<_, _>>().map_err(err)
}

/// B434: alleen-lezen samenvatting van te late en nog openstaande facturen.
#[derive(Clone, Debug, Default, Serialize, PartialEq)]
pub struct OpenInvoicesSummary {
    pub overdue: Vec<Invoice>,
    pub open_current: Vec<Invoice>,
    pub overdue_cents: Cents,
    pub open_total_cents: Cents,
    pub waiting_approval: usize,
    pub concepts: usize,
}

/// B434: berekent zonder wijzigingen welke verstuurde facturen te laat of nog openstaand zijn.
pub fn open_invoices_summary(conn: &Connection) -> Result<OpenInvoicesSummary, String> {
    let all = list(conn, 200)?;
    let today_str = today();
    let mut out = OpenInvoicesSummary::default();
    for inv in all {
        match inv.status.as_str() {
            VERSTUURD => {
                out.open_total_cents += inv.totals.total_cents;
                let is_overdue = inv.due_date.as_deref().is_some_and(|d| !d.is_empty() && d < today_str.as_str());
                if is_overdue {
                    out.overdue_cents += inv.totals.total_cents;
                    out.overdue.push(inv);
                } else {
                    out.open_current.push(inv);
                }
            }
            WACHT_OP_GOEDKEURING => out.waiting_approval += 1,
            CONCEPT => out.concepts += 1,
            _ => {}
        }
    }
    out.overdue.sort_by(|a, b| a.due_date.cmp(&b.due_date).then_with(|| a.id.cmp(&b.id)));
    out.open_current.sort_by(|a, b| a.due_date.cmp(&b.due_date).then_with(|| a.id.cmp(&b.id)));
    Ok(out)
}

/// B434: herkent directe chatvragen naar openstaande of te late facturen (0 tokens, alleen lezen).
pub fn vraagt_openstaande_facturen(text: &str) -> bool {
    let t = crate::intentie::normalize(text);
    if [
        "maak een", "schrijf een", "hoe maak", "hoe werkt", "wat moet er op", "wat is een", "uitleg", "stuur een", "verstuur een",
        "create an", "make an", "how do i", "how does", "send a", "what should be on",
        "inkoopfactu", "crediteur", "supplier invoice", "purchase invoice",
    ]
    .iter()
    .any(|p| t.contains(p))
    {
        return false;
    }
    const DIRECT: &[&str] = &[
        "openstaande facturen",
        "te late facturen",
        "facturen zijn te laat",
        "facturen te laat",
        "vervallen facturen",
        "onbetaalde facturen",
        "facturen nog niet betaald",
        "facturen zijn nog niet betaald",
        "facturen staan nog open",
        "facturen staan open",
        "overzicht van mijn facturen",
        "hoe staan mijn facturen",
        "overdue invoices",
        "unpaid invoices",
        "open invoices",
        "which invoices are overdue",
        "are there overdue invoices",
        "invoices are unpaid",
    ];
    DIRECT.iter().any(|p| t.contains(p))
}

/// B434: leesbaar 0-token overzicht van openstaande en te late facturen voor de ARIA-chat.
pub fn open_invoices_text(summary: &OpenInvoicesSummary, english: bool) -> String {
    let total_open = summary.overdue.len() + summary.open_current.len();
    if total_open == 0 {
        let mut msg = if english {
            "There are currently no unpaid sent invoices.".to_string()
        } else {
            "Er staan op dit moment geen verstuurde facturen meer open.".to_string()
        };
        if summary.waiting_approval > 0 || summary.concepts > 0 {
            if english {
                msg.push_str(&format!(
                    " ({} waiting for approval, {} draft(s) under Money → Invoices.)",
                    summary.waiting_approval, summary.concepts
                ));
            } else {
                msg.push_str(&format!(
                    " ({} wacht op goedkeuring, {} concept(en) bij Geld → Facturen.)",
                    summary.waiting_approval, summary.concepts
                ));
            }
        }
        return msg;
    }
    let today_date = chrono::Local::now().date_naive();
    let mut lines = Vec::new();
    lines.push(if english {
        format!(
            "Open invoices ({} total: {}, of which {} overdue: {}, read-only):",
            total_open,
            euro(summary.open_total_cents),
            summary.overdue.len(),
            euro(summary.overdue_cents)
        )
    } else {
        format!(
            "Openstaande facturen ({} totaal: {}, waarvan {} te laat: {}, alleen gelezen):",
            total_open,
            euro(summary.open_total_cents),
            summary.overdue.len(),
            euro(summary.overdue_cents)
        )
    });
    if !summary.overdue.is_empty() {
        lines.push(String::new());
        lines.push(if english { "**Overdue:**".into() } else { "**Te laat:**".into() });
        for inv in summary.overdue.iter().take(10) {
            let nr = inv.number.as_deref().unwrap_or("zonder nummer");
            let due = inv.due_date.as_deref().unwrap_or("-");
            let days = NaiveDate::parse_from_str(due, "%Y-%m-%d")
                .ok()
                .map(|d| (today_date - d).num_days())
                .unwrap_or(0);
            if english {
                lines.push(format!("- **{}** — {} · {} · due {} ({} day(s) overdue)", nr, inv.customer_name, euro(inv.totals.total_cents), due, days));
            } else {
                lines.push(format!("- **{}** — {} · {} · vervaldatum {} ({} dag(en) te laat)", nr, inv.customer_name, euro(inv.totals.total_cents), due, days));
            }
        }
        if summary.overdue.len() > 10 {
            lines.push(if english {
                format!("- … and {} more overdue invoice(s)", summary.overdue.len() - 10)
            } else {
                format!("- … en {} andere te late factuur/facturen", summary.overdue.len() - 10)
            });
        }
    }
    if !summary.open_current.is_empty() {
        lines.push(String::new());
        lines.push(if english { "**Open (not yet overdue):**".into() } else { "**Openstaand (nog binnen termijn):**".into() });
        for inv in summary.open_current.iter().take(10) {
            let nr = inv.number.as_deref().unwrap_or("zonder nummer");
            let due = inv.due_date.as_deref().unwrap_or("-");
            if english {
                lines.push(format!("- **{}** — {} · {} · due {}", nr, inv.customer_name, euro(inv.totals.total_cents), due));
            } else {
                lines.push(format!("- **{}** — {} · {} · vervaldatum {}", nr, inv.customer_name, euro(inv.totals.total_cents), due));
            }
        }
    }
    if summary.waiting_approval > 0 || summary.concepts > 0 {
        lines.push(String::new());
        lines.push(if english {
            format!("Also in Invoices: {} waiting for approval, {} draft(s).", summary.waiting_approval, summary.concepts)
        } else {
            format!("Daarnaast bij Facturen: {} wacht op goedkeuring, {} concept(en).", summary.waiting_approval, summary.concepts)
        });
    }
    lines.push(String::new());
    lines.push(if english {
        "ARNET never sends reminders without your approval. Check Money → Invoices or Approvals to take action.".into()
    } else {
        "ARNET verstuurt nooit herinneringen zonder jouw goedkeuring. Open Geld → Facturen of Goedkeuringen om actie te ondernemen.".into()
    });
    lines.join("\n")
}

/// Controleert de regels en het btw-nummer van de klant; geeft het genormaliseerde btw-nummer terug.
fn validate(inv: &NewInvoice) -> Result<String, String> {
    if inv.customer_name.trim().is_empty() || inv.customer_name.len() > 120 {
        return Err("Vul de naam van de klant in".into());
    }
    if !valid_email(inv.customer_email.trim()) {
        return Err("Ongeldig e-mailadres van de klant".into());
    }
    if inv.lines.is_empty() || inv.lines.len() > 50 {
        return Err("Een factuur heeft 1 tot 50 regels".into());
    }
    for l in &inv.lines {
        if l.description.trim().is_empty() || l.description.len() > 120 {
            return Err("Elke regel heeft een omschrijving nodig (max. 120 tekens)".into());
        }
        if !(1..=100_000).contains(&l.quantity) {
            return Err("Het aantal moet tussen 1 en 100.000 liggen".into());
        }
        if l.unit_cents <= 0 {
            return Err("De prijs moet groter zijn dan 0".into());
        }
        if !LINE_VAT.contains(&l.vat_code.as_str()) {
            return Err(VAT_CHOICE.into());
        }
    }
    check_reverse_charge(&inv.lines, &inv.customer_vat_id)
}

/// Verlegde btw: alle regels verlegd en een btw-nummer uit een ander EU-land. Geeft het
/// genormaliseerde btw-nummer van de klant terug (leeg als er geen is).
pub(crate) fn check_reverse_charge(lines: &[Line], vat_id: &str) -> Result<String, String> {
    let vat_id = if vat_id.trim().is_empty() {
        String::new()
    } else {
        crate::relaties::normalize_vat_id(vat_id).ok_or("Ongeldig btw-nummer van de klant (bijv. DE123456789)")?
    };
    let reverse = lines.iter().filter(|l| l.vat_code == boekhouding::VERLEGD).count();
    if reverse > 0 {
        if reverse != lines.len() {
            return Err("Bij verlegde btw moeten alle regels 'btw verlegd' zijn; maak voor de rest een aparte factuur".into());
        }
        if vat_id.is_empty() {
            return Err("Bij verlegde btw is het btw-nummer van de klant verplicht".into());
        }
        if !crate::relaties::is_other_eu_vat_id(&vat_id) {
            return Err("Btw verleggen kan alleen naar een ondernemer in een ander EU-land (btw-nummer zoals DE…, BE…, FR…)".into());
        }
    }
    Ok(vat_id)
}

/// Nieuwe conceptfactuur (nog zonder nummer).
pub fn create_concept(conn: &Connection, paths: &Paths, inv: &NewInvoice) -> Result<Invoice, String> {
    let vat_id = validate(inv)?;
    let tx = conn.unchecked_transaction().map_err(err)?;
    tx.execute(
        "INSERT INTO invoices (customer_name, customer_email, customer_address, notes, status, created_at, customer_vat_id) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        params![inv.customer_name.trim(), inv.customer_email.trim(), inv.customer_address.trim(), inv.notes.trim(), CONCEPT, now(), vat_id],
    )
    .map_err(err)?;
    let id = tx.last_insert_rowid();
    for l in &inv.lines {
        tx.execute(
            "INSERT INTO invoice_lines (invoice_id, description, quantity, unit_cents, vat_code) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![id, l.description.trim(), l.quantity, l.unit_cents, l.vat_code],
        )
        .map_err(err)?;
    }
    tx.commit().map_err(err)?;
    let invoice = get(conn, id)?;
    append_log(paths, "gebruiker", "Conceptfactuur gemaakt", &format!("{} — {}", invoice.customer_name, euro(invoice.totals.total_cents)))?;
    Ok(invoice)
}

pub fn delete_concept(conn: &Connection, paths: &Paths, id: i64) -> Result<(), String> {
    let inv = get(conn, id)?;
    if inv.status != CONCEPT {
        return Err("Alleen concepten kunnen verwijderd worden; een verstuurde factuur blijft bewaard".into());
    }
    conn.execute("DELETE FROM invoice_lines WHERE invoice_id = ?1", [id]).map_err(err)?;
    conn.execute("DELETE FROM invoices WHERE id = ?1", [id]).map_err(err)?;
    append_log(paths, "gebruiker", "Conceptfactuur verwijderd", &inv.customer_name)
}

pub fn mark_paid(conn: &Connection, paths: &Paths, id: i64) -> Result<(), String> {
    mark_paid_at(conn, paths, id, &now())
}

/// Betaald op een bepaald moment (RFC 3339), bijv. de boekdatum van de betaling op het bankafschrift.
pub fn mark_paid_at(conn: &Connection, paths: &Paths, id: i64, paid_at: &str) -> Result<(), String> {
    let inv = get(conn, id)?;
    if inv.status != VERSTUURD {
        return Err("Alleen een verstuurde factuur kan als betaald gemarkeerd worden".into());
    }
    conn.execute("UPDATE invoices SET status = ?2, paid_at = ?3 WHERE id = ?1", params![id, BETAALD, paid_at]).map_err(err)?;
    append_log(paths, "gebruiker", "Factuur betaald", &format!("{} — {}", inv.number.unwrap_or_default(), euro(inv.totals.total_cents)))
}

/// Een als betaald gemarkeerde factuur weer op "verstuurd" zetten (bijv. een verkeerd gekoppelde betaling).
pub fn reopen_paid(conn: &Connection, paths: &Paths, id: i64) -> Result<(), String> {
    let inv = get(conn, id)?;
    if inv.status != BETAALD {
        return Err("Deze factuur staat niet op betaald".into());
    }
    conn.execute("UPDATE invoices SET status = ?2, paid_at = NULL WHERE id = ?1", params![id, VERSTUURD]).map_err(err)?;
    append_log(paths, "gebruiker", "Factuur weer open", &format!("{} — {}", inv.number.unwrap_or_default(), euro(inv.totals.total_cents)))
}

/// Wat ontbreekt er nog om facturen te kunnen versturen? Leeg = alles in orde.
pub fn missing_settings(s: &Settings, smtp_password_stored: bool) -> Vec<&'static str> {
    let mut missing = Vec::new();
    if s.company_name.trim().is_empty() {
        missing.push("bedrijfsnaam");
    }
    if s.company_address.trim().is_empty() {
        missing.push("adres");
    }
    if s.company_kvk.trim().is_empty() {
        missing.push("KvK-nummer");
    }
    if s.company_vat_id.trim().is_empty() {
        missing.push("btw-nummer");
    }
    if normalize_iban(&s.company_iban).is_none() {
        missing.push("IBAN");
    }
    if !valid_email(&s.company_email) {
        missing.push("e-mailadres");
    }
    if s.smtp_host.is_empty() || s.smtp_username.is_empty() || (!smtp_password_stored && !is_local(&s.smtp_host)) {
        missing.push("e-mailserver (SMTP)");
    }
    missing
}

fn is_local(host: &str) -> bool {
    host == "127.0.0.1" || host == "localhost"
}

/// Vraagt goedkeuring om een concept te versturen. Er wordt nog niets verstuurd.
pub fn request_send(conn: &Connection, paths: &Paths, settings: &Settings, smtp_password_stored: bool, id: i64) -> Result<Approval, String> {
    let missing = missing_settings(settings, smtp_password_stored);
    if !missing.is_empty() {
        return Err(format!("Vul eerst bij Instellingen in: {}", missing.join(", ")));
    }
    let inv = get(conn, id)?;
    if inv.status != CONCEPT {
        return Err("Deze factuur is al verstuurd of wacht op goedkeuring".into());
    }
    let task = tasks::create(conn, AGENT_ID, &format!("Factuur versturen aan {}", inv.customer_name), &inv.customer_email, false)?;
    let lines: Vec<String> = inv.lines.iter().map(|l| format!("{}× {} à {}", l.quantity, l.description, euro(l.unit_cents))).collect();
    let req = Request {
        task_id: task.id,
        agent_id: AGENT_ID,
        kind: ACTIE,
        title: &format!("Factuur versturen aan {} ({})", inv.customer_name, inv.customer_email),
        detail: &format!("{} — totaal {} incl. btw, betaaltermijn {} dagen", lines.join("; "), euro(inv.totals.total_cents), settings.invoice_payment_days),
        amount_cents: Some(inv.totals.total_cents),
        platform: None,
    };
    let approval = approvals::request(conn, paths, req)?;
    conn.execute(
        "UPDATE invoices SET status = ?2, approval_id = ?3, task_id = ?4, error = NULL WHERE id = ?1",
        params![id, WACHT_OP_GOEDKEURING, approval.id, task.id],
    )
    .map_err(err)?;
    Ok(approval)
}

/// Eén e-mail met een PDF als bijlage.
#[derive(Clone, Debug, PartialEq)]
pub struct Mail {
    pub to: String,
    pub subject: String,
    pub body: String,
    /// Message-ID van het bericht waarop dit een antwoord is (houdt het gesprek bij elkaar).
    pub in_reply_to: Option<String>,
    pub attachment_name: String,
    pub attachment: Vec<u8>,
}

/// Volgend factuurnummer van dit jaar: 2026-0001, 2026-0002, …
pub fn next_number(conn: &Connection, year: i32) -> Result<String, String> {
    let last: Option<String> = conn
        .query_row("SELECT MAX(number) FROM invoices WHERE number LIKE ?1", [format!("{year}-%")], |r| r.get(0))
        .map_err(err)?;
    let seq = last.and_then(|n| n.split_once('-').and_then(|(_, s)| s.parse::<u32>().ok())).unwrap_or(0) + 1;
    Ok(format!("{year}-{seq:04}"))
}

fn date_nl(iso: &str) -> String {
    NaiveDate::parse_from_str(iso, "%Y-%m-%d").map(|d| d.format("%d-%m-%Y").to_string()).unwrap_or_else(|_| iso.into())
}

/// IBAN leesbaar in groepjes van vier: NL91 ABNA 0417 1643 00
pub fn iban_groups(iban: &str) -> String {
    let clean = normalize_iban(iban).unwrap_or_default();
    clean.as_bytes().chunks(4).map(|c| String::from_utf8_lossy(c).to_string()).collect::<Vec<_>>().join(" ")
}

fn vat_label(code: &str) -> &'static str {
    match code {
        boekhouding::HOOG => "21%",
        boekhouding::LAAG => "9%",
        boekhouding::VERLEGD => "verlegd",
        boekhouding::GEEN => "vrij", // kort: de kolom is smal; de volledige vermelding staat onder de totalen
        _ => "0%",
    }
}

/// Bewaart de factuur (een concept als "CONCEPT") als PDF in `dir` en geeft het pad terug.
/// De app opent hem daarna met het standaard PDF-programma (B52: Windows, macOS en Linux).
pub fn save_pdf(conn: &Connection, settings: &Settings, id: i64, dir: &std::path::Path) -> Result<std::path::PathBuf, String> {
    let inv = get(conn, id)?;
    let number = inv.number.clone().unwrap_or_else(|| "CONCEPT".into());
    let issue = inv.issue_date.clone().unwrap_or_else(crate::db::today);
    let due = inv.due_date.clone().unwrap_or_else(|| issue.clone());
    let bytes = pdf(settings, &inv, &number, &issue, &due)?;
    std::fs::create_dir_all(dir).map_err(|e| format!("Map {} maken mislukt: {e}", dir.display()))?;
    let path = dir.join(format!("factuur-{number}-{}.pdf", inv.id));
    std::fs::write(&path, bytes).map_err(|e| format!("PDF bewaren mislukt: {e}"))?;
    Ok(path)
}

/// De factuur als PDF (A4) met alle gegevens die een Nederlandse factuur nodig heeft.
pub fn pdf(settings: &Settings, inv: &Invoice, number: &str, issue: &str, due: &str) -> Result<Vec<u8>, String> {
    let iban = iban_groups(&settings.company_iban);
    let doc = PdfDoc {
        title: "FACTUUR",
        file_title: format!("Factuur {number}"),
        meta: vec![format!("Factuurnummer: {number}"), format!("Factuurdatum: {}", date_nl(issue)), format!("Vervaldatum: {}", date_nl(due))],
        to_label: "Factuur aan",
        customer_name: &inv.customer_name,
        customer_address: &inv.customer_address,
        customer_vat_id: &inv.customer_vat_id,
        reverse_charge: inv.reverse_charge(),
        vat_exempt: inv.vat_exempt(),
        intro: "",
        lines: &inv.lines,
        totals: &inv.totals,
        closing: vec![
            format!("Graag het totaalbedrag van {} uiterlijk {} overmaken", euro(inv.totals.total_cents), date_nl(due)),
            format!("op {iban} t.n.v. {},", settings.company_name),
            format!("onder vermelding van factuurnummer {number}."),
        ],
        notes: &inv.notes,
    };
    render_pdf(settings, &doc)
}

/// Inhoud van een zakelijk document (factuur of offerte) met de huisstijl van de factuur.
pub(crate) struct PdfDoc<'a> {
    /// Grote kop rechtsboven, bijv. "FACTUUR"
    pub title: &'a str,
    pub file_title: String,
    /// Regels onder de kop (nummer, datums)
    pub meta: Vec<String>,
    pub to_label: &'a str,
    pub customer_name: &'a str,
    pub customer_address: &'a str,
    /// Btw-nummer van de klant (leeg = niet afdrukken)
    pub customer_vat_id: &'a str,
    /// Btw verlegd: de verplichte vermelding komt onder de totalen
    pub reverse_charge: bool,
    /// Vrijgesteld van btw: de verplichte vermelding komt onder de totalen
    pub vat_exempt: bool,
    /// Tekst boven de regels (bij een offerte: de omschrijving)
    pub intro: &'a str,
    pub lines: &'a [Line],
    pub totals: &'a Totals,
    /// Tekst onder de totalen
    pub closing: Vec<String>,
    pub notes: &'a str,
}

pub(crate) fn render_pdf(settings: &Settings, d: &PdfDoc) -> Result<Vec<u8>, String> {
    use printpdf::{Line as PdfLine, Mm, PdfDocument, Point};
    let (doc, page, layer) = PdfDocument::new(d.file_title.clone(), Mm(210.0), Mm(297.0), d.title);
    let regular = doc.add_external_font(std::io::Cursor::new(FONT)).map_err(|e| e.to_string())?;
    let bold = doc.add_external_font(std::io::Cursor::new(FONT_BOLD)).map_err(|e| e.to_string())?;
    let l = doc.get_page(page).get_layer(layer);
    let text = |t: &str, size: f32, x: f32, y: f32, b: bool| l.use_text(t, size, Mm(x), Mm(y), if b { &bold } else { &regular });
    let rule = |y: f32| {
        l.add_line(PdfLine { points: vec![(Point::new(Mm(20.0), Mm(y)), false), (Point::new(Mm(190.0), Mm(y)), false)], is_closed: false });
    };

    // Afzender
    let mut y = 275.0;
    text(&settings.company_name, 15.0, 20.0, y, true);
    for line in settings.company_address.lines().filter(|l| !l.trim().is_empty()).take(4) {
        y -= 5.0;
        text(line.trim(), 9.5, 20.0, y, false);
    }
    // Lege bedrijfsgegevens (nog niet ingevuld bij Instellingen) niet als los label afdrukken
    for (label, value) in [
        ("KvK ", settings.company_kvk.trim().to_string()),
        ("Btw-nr. ", settings.company_vat_id.trim().to_string()),
        ("IBAN ", iban_groups(&settings.company_iban)),
        ("", settings.company_email.trim().to_string()),
    ] {
        if value.trim().is_empty() {
            continue;
        }
        y -= 5.0;
        text(&format!("{label}{value}"), 9.5, 20.0, y, false);
    }

    // Documentgegevens
    text(d.title, 20.0, 135.0, 275.0, true);
    for (i, m) in d.meta.iter().enumerate() {
        text(m, 10.0, 135.0, 266.0 - 5.0 * i as f32, false);
    }

    // Klant
    y = y.min(230.0) - 8.0;
    text(d.to_label, 9.0, 20.0, y, true);
    y -= 5.5;
    text(d.customer_name, 11.0, 20.0, y, false);
    for line in d.customer_address.lines().filter(|l| !l.trim().is_empty()).take(4) {
        y -= 5.0;
        text(line.trim(), 9.5, 20.0, y, false);
    }
    if !d.customer_vat_id.trim().is_empty() {
        y -= 5.0;
        text(&format!("Btw-nr. {}", d.customer_vat_id.trim()), 9.5, 20.0, y, false);
    }

    // Omschrijving (offerte)
    if !d.intro.trim().is_empty() {
        y -= 6.0;
        for chunk in wrap(d.intro.trim(), 95).into_iter().take(6) {
            y -= 5.0;
            text(&chunk, 9.5, 20.0, y, false);
        }
    }

    // Regels
    y -= 14.0;
    for (label, x) in [("Omschrijving", 20.0), ("Aantal", 110.0), ("Prijs", 128.0), ("Btw", 152.0), ("Bedrag", 168.0)] {
        text(label, 9.0, x, y, true);
    }
    y -= 2.5;
    rule(y);
    for line in d.lines {
        y -= 6.0;
        let desc: String = line.description.chars().take(55).collect();
        text(&desc, 9.5, 20.0, y, false);
        text(&line.quantity.to_string(), 9.5, 110.0, y, false);
        text(&euro(line.unit_cents), 9.5, 128.0, y, false);
        text(vat_label(&line.vat_code), 9.5, 152.0, y, false);
        text(&euro(line.net()), 9.5, 168.0, y, false);
    }
    y -= 3.5;
    rule(y);

    // Totalen
    let t = d.totals;
    y -= 6.0;
    text("Subtotaal (excl. btw)", 9.5, 110.0, y, false);
    text(&euro(t.net_cents), 9.5, 168.0, y, false);
    for (code, base, vat) in &t.vat {
        y -= 5.5;
        let label = if code == boekhouding::GEEN { format!("Vrijgesteld over {}", euro(*base)) } else { format!("Btw {} over {}", vat_label(code), euro(*base)) };
        text(&label, 9.5, 110.0, y, false);
        text(&euro(*vat), 9.5, 168.0, y, false);
    }
    y -= 7.0;
    text("Totaal", 11.0, 110.0, y, true);
    text(&euro(t.total_cents), 11.0, 168.0, y, true);
    if d.reverse_charge {
        y -= 7.0;
        text(REVERSE_CHARGE_TEXT, 9.5, 20.0, y, true);
    }
    if d.vat_exempt {
        y -= 7.0;
        text(EXEMPT_TEXT, 9.5, 20.0, y, true);
    }

    // Slot
    y -= 16.0;
    for line in &d.closing {
        text(line, 9.5, 20.0, y, false);
        y -= 5.0;
    }
    y += 5.0;
    if !d.notes.trim().is_empty() {
        let notes: String = d.notes.trim().chars().take(95).collect();
        text(&notes, 9.0, 20.0, y - 13.0, false);
    }

    doc.save_to_bytes().map_err(|e| format!("PDF maken mislukt: {e}"))
}

/// Tekst in regels van hoogstens `width` tekens, op woordgrenzen.
fn wrap(text: &str, width: usize) -> Vec<String> {
    let mut lines = Vec::new();
    for para in text.lines() {
        let mut cur = String::new();
        for word in para.split_whitespace() {
            if !cur.is_empty() && cur.chars().count() + 1 + word.chars().count() > width {
                lines.push(std::mem::take(&mut cur));
            }
            if !cur.is_empty() {
                cur.push(' ');
            }
            cur.push_str(word);
        }
        lines.push(cur);
    }
    lines
}

fn invoice_mail(settings: &Settings, inv: &Invoice, number: &str, due: &str, pdf: Vec<u8>, reminder: i64) -> Mail {
    let total = euro(inv.totals.total_cents);
    let iban = iban_groups(&settings.company_iban);
    let (subject, intro) = if reminder == 0 {
        (format!("Factuur {number} van {}", settings.company_name), "In de bijlage vind je de factuur.".to_string())
    } else {
        (
            format!("Herinnering: factuur {number} van {}", settings.company_name),
            format!("Volgens onze administratie is factuur {number} nog niet betaald. De vervaldatum was {}.", date_nl(due)),
        )
    };
    Mail {
        to: inv.customer_email.clone(),
        subject,
        body: format!(
            "Beste {},\n\n{intro}\n\nTotaal: {total}\nUiterlijk betalen op: {}\nIBAN: {iban} t.n.v. {}\nOmschrijving: {number}\n\nMet vriendelijke groet,\n{}\n",
            inv.customer_name,
            date_nl(due),
            settings.company_name,
            settings.company_name
        ),
        in_reply_to: None,
        attachment_name: format!("factuur-{number}.pdf"),
        attachment: pdf,
    }
}

/// Voert een goedgekeurde actie van de Facturatie-agent uit (factuur of herinnering versturen).
/// `send` verstuurt de e-mail; zo kan de runtime de echte e-mailserver gebruiken en een test
/// een nagebootste. Geeft false als de goedkeuring niet bij een factuur hoort.
pub fn execute(conn: &Connection, paths: &Paths, settings: &Settings, a: &Approval, send: &dyn Fn(&Mail) -> Result<(), String>) -> Result<bool, String> {
    let found: Option<(i64, bool)> = conn
        .query_row(
            "SELECT id, COALESCE(approval_id = ?1, 0) FROM invoices WHERE approval_id = ?1 OR reminder_approval_id = ?1",
            [a.id],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .optional()
        .map_err(err)?;
    let Some((id, is_send)) = found else { return Ok(false) };
    approvals::mark_executed(conn, a.id)?;
    let inv = get(conn, id)?;
    let result = if is_send { send_invoice(conn, settings, &inv, send) } else { send_reminder(conn, settings, &inv, send) };
    match result {
        Ok(text) => {
            tasks::set_status(conn, a.task_id, tasks::KLAAR, Some(&text))?;
            append_log(paths, "Facturatie", if is_send { "Factuur verstuurd" } else { "Betalingsherinnering verstuurd" }, &text)?;
        }
        Err(e) => {
            // Onzeker (time-out): terug naar concept, maar met een duidelijke waarschuwing om eerst
            // in de verzonden mail te kijken. Het factuurnummer is nog niet vergeven, dus een
            // tweede verzending krijgt hetzelfde nummer (geen gat, geen tweede factuur).
            let e = if maybe_sent(&e) { format!("Onzeker: {e}. Kijk in je verzonden mail voordat je opnieuw verstuurt.") } else { e };
            if is_send {
                conn.execute("UPDATE invoices SET status = ?2, error = ?3, approval_id = NULL WHERE id = ?1", params![id, CONCEPT, e]).map_err(err)?;
            } else {
                conn.execute("UPDATE invoices SET error = ?2, reminder_approval_id = NULL WHERE id = ?1", params![id, e]).map_err(err)?;
            }
            tasks::set_status(conn, a.task_id, tasks::MISLUKT, Some(&e))?;
            append_log(paths, "Facturatie", "Versturen mislukt", &e)?;
        }
    }
    Ok(true)
}

fn send_invoice(conn: &Connection, settings: &Settings, inv: &Invoice, send: &dyn Fn(&Mail) -> Result<(), String>) -> Result<String, String> {
    let issue = today();
    let issue_date = NaiveDate::parse_from_str(&issue, "%Y-%m-%d").map_err(|e| e.to_string())?;
    let due = (issue_date + Duration::days(settings.invoice_payment_days as i64)).format("%Y-%m-%d").to_string();
    let number = next_number(conn, issue_date.format("%Y").to_string().parse().unwrap_or(2026))?;
    let file = pdf(settings, inv, &number, &issue, &due)?;
    send(&invoice_mail(settings, inv, &number, &due, file, 0))?;
    // Pas na geslaagd versturen krijgt de factuur zijn nummer: geen gaten in de nummering.
    conn.execute(
        "UPDATE invoices SET number = ?2, issue_date = ?3, due_date = ?4, status = ?5, sent_at = ?6, error = NULL WHERE id = ?1",
        params![inv.id, number, issue, due, VERSTUURD, now()],
    )
    .map_err(err)?;
    let parts: Vec<(&str, Cents, Cents)> = inv.totals.vat.iter().map(|(c, base, vat)| (c.as_str(), base + vat, *vat)).collect();
    boekhouding::book_invoice(conn, inv.id, &issue, &number, &inv.customer_name, &parts)?;
    Ok(format!("Factuur {number} ({}) verstuurd aan {} — te betalen vóór {}", euro(inv.totals.total_cents), inv.customer_email, date_nl(&due)))
}

fn send_reminder(conn: &Connection, settings: &Settings, inv: &Invoice, send: &dyn Fn(&Mail) -> Result<(), String>) -> Result<String, String> {
    if inv.status != VERSTUURD {
        return Err("De factuur is al betaald; geen herinnering verstuurd".into());
    }
    let (number, issue, due) = (inv.number.clone().unwrap_or_default(), inv.issue_date.clone().unwrap_or_default(), inv.due_date.clone().unwrap_or_default());
    let file = pdf(settings, inv, &number, &issue, &due)?;
    send(&invoice_mail(settings, inv, &number, &due, file, inv.reminders + 1))?;
    conn.execute(
        "UPDATE invoices SET reminders = reminders + 1, last_reminder_at = ?2, reminder_approval_id = NULL, error = NULL WHERE id = ?1",
        params![inv.id, today()],
    )
    .map_err(err)?;
    Ok(format!("Herinnering {} voor factuur {number} verstuurd aan {}", inv.reminders + 1, inv.customer_email))
}

/// Ronde van de Facturatie-agent:
/// - een afgewezen of geblokkeerde verzending gaat terug naar concept;
/// - voor een te late factuur wordt (hooguit twee keer, een week ertussen) goedkeuring gevraagd
///   om een betalingsherinnering te sturen.
pub fn step(conn: &Connection, paths: &Paths) -> Result<usize, String> {
    conn.execute(
        "UPDATE invoices SET status = ?1, approval_id = NULL, error = 'Versturen afgewezen'
         WHERE status = ?2 AND approval_id IN (SELECT id FROM approvals WHERE status IN (?3, ?4))",
        params![CONCEPT, WACHT_OP_GOEDKEURING, AFGEWEZEN, GEBLOKKEERD],
    )
    .map_err(err)?;
    // Afgebroken verzending (herstart of crash na de goedkeuring): nooit vanzelf opnieuw versturen.
    conn.execute(
        "UPDATE invoices SET status = ?1, approval_id = NULL,
         error = 'Onzeker: het versturen is afgebroken (bijv. door een herstart). Kijk in je verzonden mail voordat je opnieuw verstuurt.'
         WHERE status = ?2 AND approval_id IN (SELECT id FROM approvals WHERE executed_at IS NOT NULL AND executed_at < ?3)",
        params![CONCEPT, WACHT_OP_GOEDKEURING, crate::store::minutes_ago(crate::store::STALE_SEND_MINUTES)],
    )
    .map_err(err)?;
    conn.execute(
        "UPDATE invoices SET reminder_approval_id = NULL
         WHERE reminder_approval_id IN (SELECT id FROM approvals WHERE status IN (?1, ?2))",
        params![AFGEWEZEN, GEBLOKKEERD],
    )
    .map_err(err)?;

    let day = today();
    let week_ago = (NaiveDate::parse_from_str(&day, "%Y-%m-%d").map_err(|e| e.to_string())? - Duration::days(REMINDER_INTERVAL_DAYS))
        .format("%Y-%m-%d")
        .to_string();
    let mut stmt = conn
        .prepare(
            "SELECT id FROM invoices WHERE status = ?1 AND due_date < ?2 AND reminders < ?3 AND reminder_approval_id IS NULL
             AND (last_reminder_at IS NULL OR last_reminder_at <= ?4)",
        )
        .map_err(err)?;
    let due: Vec<i64> = stmt
        .query_map(params![VERSTUURD, day, MAX_REMINDERS, week_ago], |r| r.get(0))
        .map_err(err)?
        .collect::<Result<_, _>>()
        .map_err(err)?;
    for id in &due {
        let inv = get(conn, *id)?;
        let number = inv.number.clone().unwrap_or_default();
        let task = tasks::create(conn, AGENT_ID, &format!("Betalingsherinnering factuur {number}"), &inv.customer_email, false)?;
        let req = Request {
            task_id: task.id,
            agent_id: AGENT_ID,
            kind: ACTIE,
            title: &format!("Betalingsherinnering {} sturen voor factuur {number} aan {}", inv.reminders + 1, inv.customer_name),
            detail: &format!("Vervaldatum {} verstreken, nog open: {}", date_nl(&inv.due_date.unwrap_or_default()), euro(inv.totals.total_cents)),
            amount_cents: Some(inv.totals.total_cents),
            platform: None,
        };
        let a = approvals::request(conn, paths, req)?;
        conn.execute("UPDATE invoices SET reminder_approval_id = ?2 WHERE id = ?1", params![id, a.id]).map_err(err)?;
    }
    Ok(due.len())
}

/// Openstaande goedkeuringen die bij facturen horen (voor de interface).
pub fn pending_approvals(conn: &Connection) -> Result<Vec<Approval>, String> {
    Ok(approvals::list(conn, Some(WACHT), 200)?.into_iter().filter(|a| a.agent_id == AGENT_ID).collect())
}

/// Verbindingsgegevens voor de eigen e-mailserver.
pub struct Smtp<'a> {
    pub host: &'a str,
    pub port: u16,
    pub username: &'a str,
    pub password: Option<&'a str>,
    pub from: &'a str,
    pub from_name: &'a str,
}

impl<'a> Smtp<'a> {
    pub fn from_settings(s: &'a Settings, password: Option<&'a str>) -> Self {
        Smtp { host: &s.smtp_host, port: s.smtp_port, username: &s.smtp_username, password, from: &s.company_email, from_name: &s.company_name }
    }
}

/// Verstuurt via SMTP. Poort 465: versleuteld vanaf de start; anders STARTTLS (verplicht).
/// Alleen naar de eigen computer (localhost) mag het zonder versleuteling.
pub fn smtp_send(cfg: &Smtp, mail: &Mail) -> Result<(), String> {
    use lettre::message::{header::ContentType, Attachment, Mailbox, MultiPart, SinglePart};
    use lettre::transport::smtp::authentication::Credentials;
    use lettre::{Message, SmtpTransport, Transport};

    let from: Mailbox = format!("{} <{}>", cfg.from_name.replace(['<', '>', '"'], ""), cfg.from)
        .parse()
        .map_err(|_| "Ongeldig afzenderadres (Instellingen → bedrijfsgegevens)".to_string())?;
    let to: Mailbox = mail.to.parse().map_err(|_| format!("Ongeldig e-mailadres: {}", mail.to))?;
    let mut parts = MultiPart::mixed().singlepart(SinglePart::plain(mail.body.clone()));
    if !mail.attachment.is_empty() {
        let pdf = ContentType::parse("application/pdf").map_err(|e| e.to_string())?;
        parts = parts.singlepart(Attachment::new(mail.attachment_name.clone()).body(mail.attachment.clone(), pdf));
    }
    let mut builder = Message::builder().from(from.clone()).reply_to(from).to(to).subject(&mail.subject);
    if let Some(id) = &mail.in_reply_to {
        builder = builder.in_reply_to(id.clone()).references(id.clone());
    }
    let message = builder
        .multipart(parts)
        .map_err(|e| format!("E-mail opbouwen mislukt: {e}"))?;

    let builder = if is_local(cfg.host) {
        SmtpTransport::builder_dangerous(cfg.host).port(cfg.port)
    } else if cfg.port == 465 {
        SmtpTransport::relay(cfg.host).map_err(|e| e.to_string())?.port(465)
    } else {
        SmtpTransport::starttls_relay(cfg.host).map_err(|e| e.to_string())?.port(cfg.port)
    };
    let mut builder = builder.timeout(Some(StdDuration::from_secs(30)));
    if let Some(pw) = cfg.password {
        builder = builder.credentials(Credentials::new(cfg.username.to_string(), pw.to_string()));
    }
    builder.build().send(&message).map(|_| ()).map_err(|e| {
        let text = e.to_string();
        if text.contains("535") || text.to_lowercase().contains("authentication") {
            "De e-mailserver weigert de gebruikersnaam of het wachtwoord".to_string()
        } else if e.is_timeout() {
            // Na een time-out weet niemand of de server de mail al had aangenomen.
            format!("De e-mailserver antwoordde niet op tijd (time-out); de mail is {MAYBE_SENT}")
        } else if e.is_transient() {
            format!("De e-mailserver is tijdelijk niet bereikbaar: {text}")
        } else {
            format!("E-mail versturen mislukt: {text}")
        }
    })
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use crate::approvals::{GOEDGEKEURD, WACHT};
    use crate::db::open_in_memory;
    use crate::store::read_log;
    use std::cell::RefCell;
    use std::io::{BufRead, BufReader, Write};
    use std::net::TcpListener;
    use std::thread;

    pub fn company() -> Settings {
        Settings {
            company_name: "Arnet Test BV".into(),
            company_address: "Keizersgracht 1\n1015 AA Amsterdam".into(),
            company_kvk: "12345678".into(),
            company_vat_id: "NL123456789B01".into(),
            company_iban: "NL91 ABNA 0417 1643 00".into(),
            company_email: "facturen@arnet-test.nl".into(),
            smtp_host: "127.0.0.1".into(),
            smtp_username: "facturen@arnet-test.nl".into(),
            ..Settings::default()
        }
    }

    fn setup() -> (tempfile::TempDir, Paths, Connection) {
        let d = tempfile::tempdir().unwrap();
        let p = Paths { config_dir: d.path().join("c"), data_dir: d.path().join("d") };
        (d, p, open_in_memory().unwrap())
    }

    fn concept(conn: &Connection, p: &Paths) -> Invoice {
        let inv = NewInvoice { customer_vat_id: String::new(),
            customer_name: "Bakkerij De Vries".into(),
            customer_email: "info@devries.nl".into(),
            customer_address: "Dorpsstraat 5\n1234 AB Ergens".into(),
            notes: String::new(),
            lines: vec![
                Line { description: "Webshop-advies".into(), quantity: 2, unit_cents: 7_500, vat_code: "hoog".into() },
                Line { description: "Kookboek".into(), quantity: 1, unit_cents: 2_000, vat_code: "laag".into() },
            ],
        };
        create_concept(conn, p, &inv).unwrap()
    }

    /// Nagebootste SMTP-server: neemt `n` e-mails aan en geeft de ruwe berichten terug.
    pub fn smtp_server(n: usize) -> (u16, thread::JoinHandle<Vec<String>>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let h = thread::spawn(move || {
            let mut mails = Vec::new();
            for _ in 0..n {
                let (stream, _) = listener.accept().unwrap();
                let mut w = stream.try_clone().unwrap();
                let mut r = BufReader::new(stream);
                w.write_all(b"220 test ESMTP\r\n").unwrap();
                let mut data = String::new();
                let mut in_data = false;
                loop {
                    let mut line = String::new();
                    if r.read_line(&mut line).unwrap() == 0 {
                        break;
                    }
                    if in_data {
                        if line == ".\r\n" {
                            in_data = false;
                            w.write_all(b"250 OK\r\n").unwrap();
                        } else {
                            data.push_str(&line);
                        }
                        continue;
                    }
                    let cmd = line.to_uppercase();
                    let reply: &[u8] = if cmd.starts_with("EHLO") {
                        b"250-test\r\n250 8BITMIME\r\n"
                    } else if cmd.starts_with("DATA") {
                        in_data = true;
                        b"354 go\r\n"
                    } else if cmd.starts_with("QUIT") {
                        w.write_all(b"221 bye\r\n").unwrap();
                        break;
                    } else {
                        b"250 OK\r\n"
                    };
                    w.write_all(reply).unwrap();
                }
                mails.push(data);
            }
            mails
        });
        (port, h)
    }

    #[test]
    fn iban_is_shown_in_groups() {
        assert_eq!(iban_groups("nl91abna0417164300"), "NL91 ABNA 0417 1643 00");
    }

    #[test]
    fn totals_per_vat_rate() {
        let lines = vec![
            Line { description: "a".into(), quantity: 2, unit_cents: 7_500, vat_code: "hoog".into() },
            Line { description: "b".into(), quantity: 1, unit_cents: 2_000, vat_code: "laag".into() },
            Line { description: "c".into(), quantity: 3, unit_cents: 333, vat_code: "hoog".into() },
        ];
        let t = totals(&lines);
        // hoog: 150 + 9,99 = 159,99 → btw 33,60; laag: 20 → 1,80
        assert_eq!(t.vat, vec![("hoog".into(), 15_999, 3_360), ("laag".into(), 2_000, 180)]);
        assert_eq!((t.net_cents, t.total_cents), (17_999, 21_539));
    }

    #[test]
    fn concepts_are_validated() {
        let (_d, p, conn) = setup();
        let mut inv = NewInvoice { customer_vat_id: String::new(), customer_name: "X".into(), customer_email: "geen-mail".into(), customer_address: String::new(), notes: String::new(), lines: vec![] };
        assert!(create_concept(&conn, &p, &inv).unwrap_err().contains("e-mailadres"));
        inv.customer_email = "x@y.nl".into();
        assert!(create_concept(&conn, &p, &inv).unwrap_err().contains("regels"));
        inv.lines = vec![Line { description: "a".into(), quantity: 1, unit_cents: 0, vat_code: "hoog".into() }];
        assert!(create_concept(&conn, &p, &inv).unwrap_err().contains("prijs"));
        inv.lines[0].unit_cents = 100;
        inv.lines[0].vat_code = "verlegd".into();
        assert!(create_concept(&conn, &p, &inv).is_err());
    }

    #[test]
    fn sending_needs_company_details_and_approval() {
        let (_d, p, conn) = setup();
        let inv = concept(&conn, &p);
        let e = request_send(&conn, &p, &Settings::default(), false, inv.id).unwrap_err();
        assert!(e.contains("bedrijfsnaam") && e.contains("IBAN") && e.contains("SMTP"), "{e}");
        let a = request_send(&conn, &p, &company(), false, inv.id).unwrap();
        assert_eq!((a.status.as_str(), a.kind.as_str(), a.amount_cents), (WACHT, ACTIE, Some(20_330)));
        assert_eq!(get(&conn, inv.id).unwrap().status, WACHT_OP_GOEDKEURING);
        assert!(request_send(&conn, &p, &company(), false, inv.id).is_err(), "niet twee keer");
    }

    #[test]
    fn approved_invoice_is_numbered_sent_as_pdf_and_booked() {
        let (_d, p, conn) = setup();
        let s = company();
        let inv = concept(&conn, &p);
        let a = request_send(&conn, &p, &s, false, inv.id).unwrap();
        approvals::decide(&conn, &p, a.id, true, "gebruiker").unwrap();
        let a = approvals::get(&conn, a.id).unwrap();
        assert_eq!(a.status, GOEDGEKEURD);

        let (port, h) = smtp_server(1);
        let s = Settings { smtp_port: port, ..s };
        let send = |m: &Mail| smtp_send(&Smtp::from_settings(&s, None), m);
        assert!(execute(&conn, &p, &s, &a, &send).unwrap());
        let mail = h.join().unwrap().remove(0);
        let year = &today()[..4];
        assert!(mail.contains(&format!("Subject: Factuur {year}-0001 van Arnet Test BV")), "{mail}");
        assert!(mail.contains("To: info@devries.nl"));
        assert!(mail.contains(&format!("factuur-{year}-0001.pdf")));
        assert!(mail.contains("Content-Type: application/pdf"));

        let sent = get(&conn, inv.id).unwrap();
        assert_eq!((sent.status.as_str(), sent.number.as_deref()), (VERSTUURD, Some(format!("{year}-0001").as_str())));
        assert!(approvals::to_execute(&conn).unwrap().is_empty(), "niet nog een keer");
        // Geboekt als omzet: 150 + 31,50 (21%) en 20 + 1,80 (9%).
        let tx = boekhouding::transactions(&conn, &boekhouding::current_quarter()).unwrap();
        let mut booked: Vec<(String, Cents, Cents)> = tx.iter().map(|t| (t.vat_code.clone(), t.gross_cents, t.vat_cents)).collect();
        booked.sort();
        assert_eq!(booked, vec![("hoog".into(), 18_150, 3_150), ("laag".into(), 2_180, 180)]);
        assert!(read_log(&p, 10).unwrap().iter().any(|e| e.action == "Factuur verstuurd"));
        assert_eq!(next_number(&conn, year.parse().unwrap()).unwrap(), format!("{year}-0002"));
    }

    #[test]
    fn failed_mail_keeps_concept_without_number() {
        let (_d, p, conn) = setup();
        let s = company();
        let inv = concept(&conn, &p);
        let a = request_send(&conn, &p, &s, false, inv.id).unwrap();
        let a = approvals::decide(&conn, &p, a.id, true, "gebruiker").unwrap();
        let fail = |_: &Mail| -> Result<(), String> { Err("De e-mailserver weigert de gebruikersnaam of het wachtwoord".into()) };
        execute(&conn, &p, &s, &a, &fail).unwrap();
        let back = get(&conn, inv.id).unwrap();
        assert_eq!((back.status.as_str(), back.number), (CONCEPT, None));
        assert!(back.error.unwrap().contains("weigert"));
        assert!(boekhouding::transactions(&conn, &boekhouding::current_quarter()).unwrap().is_empty());
    }

    #[test]
    fn rejected_send_returns_to_concept() {
        let (_d, p, conn) = setup();
        let inv = concept(&conn, &p);
        let a = request_send(&conn, &p, &company(), false, inv.id).unwrap();
        approvals::decide(&conn, &p, a.id, false, "gebruiker").unwrap();
        step(&conn, &p).unwrap();
        assert_eq!(get(&conn, inv.id).unwrap().status, CONCEPT);
    }

    /// Acceptatie K en E (B93): time-out na versturen → concept met waarschuwing "Onzeker", zonder
    /// factuurnummer te verbruiken; een na een herstart blijven hangende verzending gaat nooit
    /// vanzelf opnieuw.
    #[test]
    fn timeout_or_restart_while_sending_an_invoice_is_never_retried_blindly() {
        let (_d, p, conn) = setup();
        let s = company();
        let inv = concept(&conn, &p);
        let a = request_send(&conn, &p, &s, false, inv.id).unwrap();
        let a = approvals::decide(&conn, &p, a.id, true, "gebruiker").unwrap();
        let timeout = |_: &Mail| -> Result<(), String> { Err(format!("De e-mailserver antwoordde niet op tijd (time-out); de mail is {MAYBE_SENT}")) };
        assert!(execute(&conn, &p, &s, &a, &timeout).unwrap());
        let got = get(&conn, inv.id).unwrap();
        assert_eq!((got.status.as_str(), got.number.as_deref()), (CONCEPT, None));
        assert!(got.error.unwrap().starts_with("Onzeker:"));
        assert!(approvals::to_execute(&conn).unwrap().is_empty(), "niet vanzelf opnieuw");

        let b = request_send(&conn, &p, &s, false, inv.id).unwrap();
        approvals::decide(&conn, &p, b.id, true, "gebruiker").unwrap();
        approvals::mark_executed(&conn, b.id).unwrap();
        step(&conn, &p).unwrap();
        assert_eq!(get(&conn, inv.id).unwrap().status, WACHT_OP_GOEDKEURING, "net gestart");
        conn.execute("UPDATE approvals SET executed_at = '2020-01-01T00:00:00Z' WHERE id = ?1", [b.id]).unwrap();
        step(&conn, &p).unwrap();
        let got = get(&conn, inv.id).unwrap();
        assert_eq!(got.status, CONCEPT);
        assert!(got.error.unwrap().contains("afgebroken"));
    }

    #[test]
    fn overdue_invoice_gets_at_most_two_reminders_with_approval() {
        let (_d, p, conn) = setup();
        let s = company();
        let inv = concept(&conn, &p);
        conn.execute(
            "UPDATE invoices SET status = 'verstuurd', number = '2026-0007', issue_date = '2026-01-01', due_date = '2026-01-15' WHERE id = ?1",
            [inv.id],
        )
        .unwrap();
        assert_eq!(step(&conn, &p).unwrap(), 1);
        assert_eq!(step(&conn, &p).unwrap(), 0, "niet opnieuw zolang de vorige wacht");
        let a = pending_approvals(&conn).unwrap().remove(0);
        assert!(a.title.starts_with("Betalingsherinnering 1 sturen voor factuur 2026-0007"));
        let a = approvals::decide(&conn, &p, a.id, true, "gebruiker").unwrap();
        let sent = RefCell::new(Vec::new());
        let send = |m: &Mail| -> Result<(), String> {
            sent.borrow_mut().push(m.subject.clone());
            Ok(())
        };
        execute(&conn, &p, &s, &a, &send).unwrap();
        assert_eq!(sent.borrow()[0], "Herinnering: factuur 2026-0007 van Arnet Test BV");
        assert_eq!(get(&conn, inv.id).unwrap().reminders, 1);
        assert_eq!(step(&conn, &p).unwrap(), 0, "pas na een week de volgende");
        conn.execute("UPDATE invoices SET last_reminder_at = '2026-01-20' WHERE id = ?1", [inv.id]).unwrap();
        assert_eq!(step(&conn, &p).unwrap(), 1);
        conn.execute("UPDATE invoices SET reminders = 2, reminder_approval_id = NULL WHERE id = ?1", [inv.id]).unwrap();
        assert_eq!(step(&conn, &p).unwrap(), 0, "maximaal twee");
        mark_paid(&conn, &p, inv.id).unwrap();
        assert_eq!(get(&conn, inv.id).unwrap().status, BETAALD);
    }

    #[test]
    fn sent_invoices_cannot_be_deleted() {
        let (_d, p, conn) = setup();
        let inv = concept(&conn, &p);
        conn.execute("UPDATE invoices SET status = 'verstuurd' WHERE id = ?1", [inv.id]).unwrap();
        assert!(delete_concept(&conn, &p, inv.id).is_err());
    }

    /// Werkstroom van begin tot eind, op elk besturingssysteem (Desktop-CI): factuur maken, als PDF
    /// bewaren in een map met spatie en accent (valkuil op Windows), en de inhoud controleren.
    /// Echte test (workflow "Echt testen"): een factuur-PDF in `ARNET_TEST_PDF_DIR` zetten; de
    /// workflow opent die daarna met het standaardprogramma van Windows, macOS of Linux.
    #[test]
    #[ignore]
    fn echte_pdf_voor_openen() {
        let (_d, p, conn) = setup();
        let inv = concept(&conn, &p);
        let dir = std::path::PathBuf::from(std::env::var("ARNET_TEST_PDF_DIR").expect("ARNET_TEST_PDF_DIR ontbreekt")).join("ARNET é");
        let path = save_pdf(&conn, &company(), inv.id, &dir).unwrap();
        assert!(std::fs::read(&path).unwrap().starts_with(b"%PDF"));
        println!("PDF: {}", path.display());
    }

    #[test]
    fn factuur_maken_en_als_pdf_bewaren() {
        let (d, p, conn) = setup();
        let inv = concept(&conn, &p);
        let dir = d.path().join("Mijn Documenten").join("ARNET é").join("facturen");
        let path = save_pdf(&conn, &company(), inv.id, &dir).unwrap();
        assert_eq!(path, dir.join(format!("factuur-CONCEPT-{}.pdf", inv.id)));
        let bytes = std::fs::read(&path).unwrap();
        assert!(bytes.starts_with(b"%PDF") && bytes.len() > 1_000);
        // Nog een keer: zelfde bestand, overschreven (geen dubbele bestanden).
        assert_eq!(save_pdf(&conn, &company(), inv.id, &dir).unwrap(), path);
        assert_eq!(std::fs::read_dir(&dir).unwrap().count(), 1);
        // Inhoud lezen waar pdftotext bestaat (Linux-CI); elders volstaat de PDF-controle hierboven.
        if let Ok(text) = crate::inkoop::pdf_text(&bytes) {
            for want in ["FACTUUR", "Bakkerij De Vries", "Webshop-advies", "CONCEPT"] {
                assert!(text.contains(want), "{want} ontbreekt in:\n{text}");
            }
        }
        assert!(save_pdf(&conn, &company(), 999, &dir).is_err(), "onbekende factuur");
    }

    #[test]
    fn pdf_contains_the_required_details() {
        let (_d, p, conn) = setup();
        let inv = concept(&conn, &p);
        let bytes = pdf(&company(), &inv, "2026-0001", "2026-10-21", "2026-11-04").unwrap();
        assert!(bytes.starts_with(b"%PDF"));
        assert!(bytes.len() > 1_000);
    }

    #[test]
    fn reverse_charge_invoice_for_eu_business() {
        let (_d, p, conn) = setup();
        let line = |code: &str| Line { description: "Website".into(), quantity: 2, unit_cents: 40_000, vat_code: code.into() };
        let mut inv = NewInvoice {
            customer_name: "Müller GmbH".into(),
            customer_email: "info@mueller.de".into(),
            customer_address: "Hauptstraße 5\n10115 Berlin".into(),
            notes: String::new(),
            lines: vec![line(boekhouding::VERLEGD), line(boekhouding::HOOG)],
            customer_vat_id: "DE123456789".into(),
        };
        assert!(create_concept(&conn, &p, &inv).unwrap_err().contains("alle regels"));
        inv.lines = vec![line(boekhouding::VERLEGD)];
        inv.customer_vat_id = String::new();
        assert!(create_concept(&conn, &p, &inv).unwrap_err().contains("verplicht"));
        inv.customer_vat_id = "NL123456789B01".into();
        assert!(create_concept(&conn, &p, &inv).unwrap_err().contains("ander EU-land"));
        inv.customer_vat_id = "123".into();
        assert!(create_concept(&conn, &p, &inv).unwrap_err().contains("Ongeldig btw-nummer"));
        inv.customer_vat_id = "de 123.456.789".into();
        let c = create_concept(&conn, &p, &inv).unwrap();
        assert_eq!(c.customer_vat_id, "DE123456789");
        assert!(c.reverse_charge());
        assert_eq!((c.totals.net_cents, c.totals.total_cents), (80_000, 80_000), "geen btw");
        assert_eq!(c.totals.vat, vec![("verlegd".to_string(), 80_000, 0)]);

        // PDF: btw-nummer van de klant en de verplichte vermelding
        if crate::proces::stil("pdftotext").arg("-v").output().is_ok() {
            let bytes = pdf(&company(), &c, "2026-0001", "2026-10-21", "2026-11-04").unwrap();
            let text = crate::inkoop::pdf_text(&bytes).unwrap();
            assert!(text.contains("Btw-nr. DE123456789"), "{text}");
            assert!(text.contains("Btw verlegd naar de afnemer"), "{text}");
            assert!(text.contains("verlegd"));
        }

        // Versturen (nagebootst) → kasboek als 3b, en een ICP-regel met het btw-nummer
        let a = request_send(&conn, &p, &company(), false, c.id).unwrap();
        let a = approvals::decide(&conn, &p, a.id, true, "gebruiker").unwrap();
        assert!(execute(&conn, &p, &company(), &a, &|_m: &Mail| Ok(())).unwrap());
        let q = boekhouding::current_quarter();
        let o = boekhouding::vat_overview(&conn, &q).unwrap();
        assert_eq!((o.r3b.base_cents, o.r3b.vat_cents, o.r1a.base_cents), (80_000, 0, 0));
        let (first, last) = boekhouding::quarter_range(&q).unwrap();
        let icp = crate::btwaangifte::icp_lines(&conn, &first.to_string(), &last.to_string()).unwrap();
        assert_eq!(icp.len(), 1);
        assert_eq!((icp[0].vat_id.as_str(), icp[0].name.as_str(), icp[0].amount), ("DE123456789", "Müller GmbH", 800));
    }
    #[test]
    fn vat_exempt_training_invoice() {
        let (_d, p, conn) = setup();
        let inv = NewInvoice {
            customer_name: "Gemeente Oosterhout".into(),
            customer_email: "inkoop@oosterhout.nl".into(),
            customer_address: "Slotjesveld 1\n4902 HA Oosterhout".into(),
            notes: String::new(),
            lines: vec![
                Line { description: "Training Timemanagement (2 dagen)".into(), quantity: 2, unit_cents: 125_000, vat_code: boekhouding::GEEN.into() },
                Line { description: "Werkboek".into(), quantity: 12, unit_cents: 1_500, vat_code: boekhouding::LAAG.into() },
            ],
            customer_vat_id: String::new(),
        };
        let c = create_concept(&conn, &p, &inv).unwrap();
        assert!(c.vat_exempt() && !c.reverse_charge());
        // Training zonder btw, werkboek met 9%
        assert_eq!((c.totals.net_cents, c.totals.total_cents), (268_000, 269_620));
        assert!(c.totals.vat.contains(&("geen".to_string(), 250_000, 0)));

        if crate::proces::stil("pdftotext").arg("-v").output().is_ok() {
            let bytes = pdf(&company(), &c, "2026-0002", "2026-10-21", "2026-11-04").unwrap();
            let text = crate::inkoop::pdf_text(&bytes).unwrap();
            assert!(text.contains(EXEMPT_TEXT), "{text}");
            assert!(text.contains("Vrijgesteld over"), "{text}");
        }

        // Versturen (nagebootst) → kasboek: vrijgestelde omzet buiten de btw-aangifte, werkboek in 1b
        let a = request_send(&conn, &p, &company(), false, c.id).unwrap();
        let a = approvals::decide(&conn, &p, a.id, true, "gebruiker").unwrap();
        assert!(execute(&conn, &p, &company(), &a, &|_m: &Mail| Ok(())).unwrap());
        let q = boekhouding::current_quarter();
        let o = boekhouding::vat_overview(&conn, &q).unwrap();
        assert_eq!((o.r1a.base_cents, o.r1b.base_cents, o.r1b.vat_cents, o.r1e.base_cents), (0, 18_000, 1_620, 0));
        let tx = boekhouding::transactions(&conn, &q).unwrap();
        assert!(tx.iter().any(|t| t.vat_code == "geen" && t.gross_cents == 250_000 && t.vat_cents == 0));
    }

    #[test]
    fn b434_vraagt_openstaande_facturen_and_summary() {
        assert!(vraagt_openstaande_facturen("Welke facturen zijn te laat?"));
        assert!(vraagt_openstaande_facturen("Toon mijn openstaande facturen"));
        assert!(vraagt_openstaande_facturen("Which invoices are overdue?"));
        assert!(vraagt_openstaande_facturen("Show my unpaid invoices"));
        assert!(!vraagt_openstaande_facturen("Maak een factuur voor Jansen"));
        assert!(!vraagt_openstaande_facturen("Wat moet er op een factuur staan?"));
        assert!(!vraagt_openstaande_facturen("Stuur een herinnering naar Jansen"));

        let (_d, p, conn) = setup();
        let empty = open_invoices_summary(&conn).unwrap();
        assert_eq!((empty.overdue.len(), empty.open_current.len()), (0, 0));
        assert!(open_invoices_text(&empty, false).contains("geen verstuurde facturen meer open"));

        let mk = |name: &str, cents: Cents| NewInvoice {
            customer_name: name.into(),
            customer_email: format!("{}@voorbeeld.nl", name.to_lowercase().replace(' ', "")),
            customer_address: "Straat 1".into(),
            notes: String::new(),
            lines: vec![Line { description: "Advies".into(), quantity: 1, unit_cents: cents, vat_code: boekhouding::HOOG.into() }],
            customer_vat_id: String::new(),
        };
        let late = create_concept(&conn, &p, &mk("Bakkerij De Zon", 10_000)).unwrap();
        let current = create_concept(&conn, &p, &mk("Studio Noord", 20_000)).unwrap();
        let _draft = create_concept(&conn, &p, &mk("Concept Klant", 5_000)).unwrap();
        let yesterday = (chrono::Local::now().date_naive() - Duration::days(5)).format("%Y-%m-%d").to_string();
        let next_week = (chrono::Local::now().date_naive() + Duration::days(7)).format("%Y-%m-%d").to_string();
        conn.execute("UPDATE invoices SET status = 'verstuurd', number = '2026-0001', due_date = ?1 WHERE id = ?2", params![yesterday, late.id]).unwrap();
        conn.execute("UPDATE invoices SET status = 'verstuurd', number = '2026-0002', due_date = ?1 WHERE id = ?2", params![next_week, current.id]).unwrap();

        let s = open_invoices_summary(&conn).unwrap();
        assert_eq!((s.overdue.len(), s.open_current.len(), s.concepts), (1, 1, 1));
        assert_eq!(s.overdue_cents, 12_100);
        assert_eq!(s.open_total_cents, 36_300);
        let nl = open_invoices_text(&s, false);
        assert!(nl.contains("Bakkerij De Zon") && nl.contains("2026-0001") && nl.contains("Studio Noord") && nl.contains("1 concept"), "{nl}");
        let en = open_invoices_text(&s, true);
        assert!(en.contains("Overdue:") && en.contains("Bakkerij De Zon"), "{en}");
    }
}
