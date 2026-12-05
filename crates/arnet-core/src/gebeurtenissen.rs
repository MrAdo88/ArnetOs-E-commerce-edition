//! Gebeurtenissen die zelf werk starten (B331, eindtest G "zelfstandig na een gebeurtenis").
//!
//! De gebruiker zet vooraf aan: "als een product bijna op raakt, zet dan het team erop". Na nieuwe winkelgegevens
//! kijkt de agent-runtime naar het aanvulvoorstel (`aanvullen`) en start per product de ingebouwde werkstroom
//! "Winkeltaak met het team" (B328) via de gewone Task Commander. Daarna gelden de gewone regels: elke agent houdt
//! zijn eigen rechten, een winkelwijziging wacht op goedkeuring of gaat als routine binnen de grenzen van de
//! gebruiker (B204), en de noodstop stopt alles.
//!
//! Veiligheid:
//! - standaard **uit**; alleen de gebruiker zet het aan;
//! - **nooit dubbel**: per product hooguit één keer per `REPEAT_DAYS` dagen;
//! - hooguit `max_per_day` starts per (lokale) dag, ingesteld door de gebruiker (1–10);
//! - niets starten bij noodstop of als winkelacties op pauze staan;
//! - alles in het actielogboek ("Gebeurtenis");
//! - het team krijgt de opdracht géén hoger voorraadaantal te zetten zonder echte nieuwe voorraad (anders verkoopt
//!   de winkel wat er niet is); bijbestellen doet de gebruiker zelf;
//! - eerst claimen, dan starten: een product dat niet kon starten, telt ook als "geprobeerd" (`root_id` 0, met de
//!   fout), zodat het logboek niet elke ronde volloopt en de andere producten wel aan de beurt komen.

use crate::store::{append_log, emergency_active, now, Paths};
use rusqlite::{params, Connection, OptionalExtension};
use serde::Serialize;

fn err(e: rusqlite::Error) -> String {
    e.to_string()
}

pub const LAGE_VOORRAAD: &str = "lage_voorraad";
/// De werkstroom die een gebeurtenis start (ingebouwd, `data/werkstromen.json`).
pub const WORKFLOW: &str = "ingebouwd:winkeltaak-team";
/// Hetzelfde product start hooguit één keer per zoveel dagen een werkstroom.
pub const REPEAT_DAYS: i64 = 7;
pub const DEFAULT_MAX_PER_DAY: i64 = 3;
const ACTOR: &str = "Gebeurtenis";

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Config {
    pub enabled: bool,
    pub max_per_day: i64,
    pub updated_at: Option<String>,
}

/// Eén keer dat een gebeurtenis werk startte.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct EventRun {
    pub id: i64,
    pub kind: String,
    /// Waar het over gaat (bij lage voorraad: de Shopify-variant).
    pub subject: String,
    pub name: String,
    /// De hoofdopdracht van de gestarte werkstroom; 0 = niet gestart (zie `error`).
    pub root_id: i64,
    pub started_at: String,
    pub error: Option<String>,
}

pub fn config(conn: &Connection) -> Result<Config, String> {
    Ok(conn
        .query_row("SELECT enabled, max_per_day, updated_at FROM event_triggers WHERE kind = ?1", [LAGE_VOORRAAD], |r| {
            Ok(Config { enabled: r.get(0)?, max_per_day: r.get(1)?, updated_at: r.get(2)? })
        })
        .optional()
        .map_err(err)?
        .unwrap_or(Config { enabled: false, max_per_day: DEFAULT_MAX_PER_DAY, updated_at: None }))
}

pub fn set_config(conn: &Connection, paths: &Paths, enabled: bool, max_per_day: i64) -> Result<Config, String> {
    // Uitzetten lukt altijd; een ongeldig aantal houdt dan het bewaarde aantal.
    let max_per_day = if (1..=10).contains(&max_per_day) {
        max_per_day
    } else if enabled {
        return Err("Hooguit 1 tot 10 keer per dag".into());
    } else {
        config(conn)?.max_per_day
    };
    conn.execute(
        "INSERT INTO event_triggers (kind, enabled, max_per_day, updated_at) VALUES (?1, ?2, ?3, ?4)
         ON CONFLICT(kind) DO UPDATE SET enabled = ?2, max_per_day = ?3, updated_at = ?4",
        params![LAGE_VOORRAAD, enabled, max_per_day, now()],
    )
    .map_err(err)?;
    append_log(
        paths,
        crate::agentconfig::USER,
        if enabled { "Gebeurtenis aangezet" } else { "Gebeurtenis uitgezet" },
        &format!("Bij lage voorraad het team inzetten (hooguit {max_per_day} per dag)"),
    )?;
    config(conn)
}

pub fn recent(conn: &Connection, limit: usize) -> Result<Vec<EventRun>, String> {
    // De vastlegging "mail klaargezet" (B355) is geen gebeurtenis en hoort niet in deze lijst.
    let mut stmt = conn
        .prepare("SELECT id, kind, subject, name, root_id, started_at, error FROM event_runs WHERE root_id >= 0 AND kind != ?2 ORDER BY id DESC LIMIT ?1")
        .map_err(err)?;
    let rows = stmt
        .query_map(params![limit as i64, MAIL_KLAARGEZET], |r| Ok(EventRun { id: r.get(0)?, kind: r.get(1)?, subject: r.get(2)?, name: r.get(3)?, root_id: r.get(4)?, started_at: r.get(5)?, error: r.get(6)? }))
        .map_err(err)?;
    rows.collect::<Result<_, _>>().map_err(err)
}

/// De winkeltaak voor één product dat bijna op is (alleen echte cijfers uit het aanvulvoorstel).
fn task_text(s: &crate::aanvullen::Suggestion) -> String {
    let sku = s.sku.as_deref().filter(|k| !k.trim().is_empty()).map(|k| format!(" (SKU {k})")).unwrap_or_default();
    let state = if s.stock <= 0 {
        format!("is op in Shopify ({} op voorraad)", s.stock)
    } else {
        format!("raakt bijna op in Shopify: nog {} op voorraad{}", s.stock, s.days_left.map(|d| format!(", op in ongeveer {d} dag(en)")).unwrap_or_default())
    };
    format!(
        "{}{sku} {state}. Aanvulvoorstel: ongeveer {} stuks bijbestellen; dat doet de gebruiker zelf, ARNET bestelt en betaalt niets. Zet geen hoger voorraadaantal zonder echte nieuwe voorraad.",
        s.name, s.order_qty
    )
}

fn get_run(conn: &Connection, id: i64) -> Result<EventRun, String> {
    conn.query_row("SELECT id, kind, subject, name, root_id, started_at, error FROM event_runs WHERE id = ?1", [id], |r| {
        Ok(EventRun { id: r.get(0)?, kind: r.get(1)?, subject: r.get(2)?, name: r.get(3)?, root_id: r.get(4)?, started_at: r.get(5)?, error: r.get(6)? })
    })
    .map_err(err)
}

/// Claimt een product in één schrijftransactie (controleren + vastleggen), zodat de app en de achtergronddienst
/// hetzelfde product nooit allebei starten. None = binnen `REPEAT_DAYS` al geprobeerd.
fn claim(conn: &Connection, s: &crate::aanvullen::Suggestion, since: &str) -> Result<Option<i64>, String> {
    conn.execute_batch("BEGIN IMMEDIATE").map_err(err)?;
    let res = (|| -> Result<Option<i64>, String> {
        let seen: i64 = conn
            .query_row("SELECT COUNT(*) FROM event_runs WHERE kind = ?1 AND subject = ?2 AND started_at >= ?3", params![LAGE_VOORRAAD, s.variant_id, since], |r| r.get(0))
            .map_err(err)?;
        if seen > 0 {
            return Ok(None);
        }
        conn.execute("INSERT INTO event_runs (kind, subject, name, root_id, started_at) VALUES (?1, ?2, ?3, 0, ?4)", params![LAGE_VOORRAAD, s.variant_id, s.name, now()])
            .map_err(err)?;
        Ok(Some(conn.last_insert_rowid()))
    })();
    conn.execute_batch(if res.is_ok() { "COMMIT" } else { "ROLLBACK" }).map_err(err)?;
    res
}

/// Na nieuwe winkelgegevens (agent-runtime): start de werkstroom voor producten die bijna op zijn, als de
/// gebruiker dat aanzette. Geeft de gestarte uitvoeringen terug.
pub fn check_low_stock(conn: &Connection, paths: &Paths) -> Result<Vec<EventRun>, String> {
    let cfg = config(conn)?;
    if !cfg.enabled || emergency_active(paths) || crate::bedrijfsacties::paused(conn)? {
        return Ok(vec![]);
    }
    let today: i64 = conn
        .query_row("SELECT COUNT(*) FROM event_runs WHERE kind = ?1 AND started_at >= ?2", params![LAGE_VOORRAAD, crate::db::local_day_start()], |r| r.get(0))
        .map_err(err)?;
    let mut room = (cfg.max_per_day - today).max(0) as usize;
    let since = (chrono::Utc::now() - chrono::Duration::days(REPEAT_DAYS)).to_rfc3339_opts(chrono::SecondsFormat::Secs, true);
    // Een werkstroom die nu niet kan (bijv. een agent niet in het team) start niets en vult het logboek niet elke ronde.
    if !crate::commander::workflows(conn)?.iter().any(|w| w.id == WORKFLOW && w.available) {
        return Ok(vec![]);
    }
    let mut out = Vec::new();
    // Alleen producten waarvoor echt iets te doen is (zonder verkoop: "niet aanvullen tot er weer verkocht wordt").
    for s in crate::aanvullen::suggestions(conn)?.into_iter().filter(|s| s.order_qty > 0) {
        if room == 0 {
            break;
        }
        let Some(id) = claim(conn, &s, &since)? else { continue };
        room -= 1;
        let values = std::collections::BTreeMap::from([("taak".to_string(), task_text(&s))]);
        match crate::commander::start_workflow(conn, paths, WORKFLOW, &values) {
            Ok(st) => {
                conn.execute("UPDATE event_runs SET root_id = ?1 WHERE id = ?2", params![st.root.id, id]).map_err(err)?;
                append_log(paths, ACTOR, "Lage voorraad: team ingezet", &format!("{} (nog {}): werkstroom #{} gestart", s.name, s.stock, st.root.id))?;
            }
            Err(e) => {
                // Geclaimd maar niet gestart: één keer in het logboek, en pas na REPEAT_DAYS opnieuw geprobeerd.
                conn.execute("UPDATE event_runs SET error = ?1 WHERE id = ?2", params![e, id]).map_err(err)?;
                append_log(paths, ACTOR, "Lage voorraad: team niet ingezet", &format!("{}: {e}", s.name))?;
            }
        }
        out.push(get_run(conn, id)?);
    }
    Ok(out)
}

// ---------------------------------------------------------------------------------------------------------------
// B348: meer gebeurtenissen als startpunt (wens van ARIA uit het feedbackgesprek, B345). Zelfde tabellen en regels als
// lage voorraad: standaard uit, alleen de gebruiker zet het aan, per onderwerp nooit dubbel, daglimiet, noodstop geldt
// (de winkelpauze niet: dit zijn geen winkelacties), alles in het logboek. Er wordt alleen een **opdracht** voor één
// specialist klaargezet: een concepttekst die de gebruiker bij Taken leest. Niets gaat vanzelf naar buiten; met één knop
// zet de gebruiker de tekst als mail klaar bij Goedkeuringen (B355, zie `mail_concept` en `mail_klaarzetten`).
// Wat er bij het aanzetten al was (betaalde facturen, geaccepteerde offertes, klanten), wordt dan als "bestond al"
// vastgelegd (`root_id` = -1), zodat een later ingelezen bankafschrift met een oudere boekdatum wél telt.

pub const FACTUUR_BETAALD: &str = "factuur_betaald";
pub const OFFERTE_GEACCEPTEERD: &str = "offerte_geaccepteerd";
pub const NIEUWE_KLANT: &str = "nieuwe_klant";
/// B401 (ARIA-feedback): drie extra zakelijke/winkel-gebeurtenissen (standaard uit, altijd als concept/voorstel).
pub const FACTUUR_TE_LAAT: &str = "factuur_te_laat";
pub const PRODUCT_UITVERKOCHT: &str = "product_uitverkocht";
pub const BESTELLING_GEANNULEERD: &str = "bestelling_geannuleerd";
/// De zakelijke gebeurtenissen (naast lage voorraad), met de naam voor mensen.
pub const ZAKELIJK: [(&str, &str); 6] = [
    (FACTUUR_BETAALD, "Factuur betaald"),
    (FACTUUR_TE_LAAT, "Factuur te laat"),
    (OFFERTE_GEACCEPTEERD, "Offerte geaccepteerd"),
    (NIEUWE_KLANT, "Nieuwe klant in Relaties"),
    (PRODUCT_UITVERKOCHT, "Product uitverkocht"),
    (BESTELLING_GEANNULEERD, "Bestelling geannuleerd"),
];

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct KindConfig {
    pub kind: String,
    pub name: String,
    pub enabled: bool,
    pub max_per_day: i64,
    /// Sinds wanneer hij (opnieuw) aan staat: alleen gebeurtenissen daarna tellen, geen oude geschiedenis.
    pub updated_at: Option<String>,
    /// Wie het werk krijgt (de eerste zichtbare uit de voorkeur), leeg = niemand in deze editie.
    pub agent: String,
}

fn naam(kind: &str) -> Result<&'static str, String> {
    ZAKELIJK.iter().find(|(k, _)| *k == kind).map(|(_, n)| *n).ok_or_else(|| format!("Onbekende gebeurtenis: {kind}"))
}

/// Wie het werk krijgt: de eerste agent uit de voorkeur die in deze editie zichtbaar is.
fn agent_voor(conn: &Connection, kind: &str) -> String {
    let voorkeur: &[&str] = match kind {
        FACTUUR_BETAALD | FACTUUR_TE_LAAT => &["facturatie", "klantenservice", "assistent"],
        OFFERTE_GEACCEPTEERD => &["facturatie", "assistent"],
        PRODUCT_UITVERKOCHT => &["shopify", "marketing", "assistent"],
        BESTELLING_GEANNULEERD => &["klantenservice", "shopify", "assistent"],
        _ => &["klantenservice", "marketing", "assistent"],
    };
    // Zelfde regel als de takenmotor (B208): zichtbaar in deze editie en niet gearchiveerd, anders blijft werk liggen.
    voorkeur.iter().find(|a| crate::werk::available(conn, a)).map(|a| a.to_string()).unwrap_or_default()
}

pub fn kind_config(conn: &Connection, kind: &str) -> Result<KindConfig, String> {
    let name = naam(kind)?;
    let row: Option<(bool, i64, Option<String>)> = conn
        .query_row("SELECT enabled, max_per_day, updated_at FROM event_triggers WHERE kind = ?1", [kind], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
        .optional()
        .map_err(err)?;
    let (enabled, max_per_day, updated_at) = row.unwrap_or((false, DEFAULT_MAX_PER_DAY, None));
    Ok(KindConfig { kind: kind.to_string(), name: name.to_string(), enabled, max_per_day, updated_at, agent: agent_voor(conn, kind) })
}

pub fn kind_configs(conn: &Connection) -> Result<Vec<KindConfig>, String> {
    ZAKELIJK.iter().map(|(k, _)| kind_config(conn, k)).collect()
}

pub fn set_kind_config(conn: &Connection, paths: &Paths, kind: &str, enabled: bool, max_per_day: i64) -> Result<KindConfig, String> {
    let name = naam(kind)?;
    let max_per_day = if (1..=10).contains(&max_per_day) {
        max_per_day
    } else if enabled {
        return Err("Hooguit 1 tot 10 keer per dag".into());
    } else {
        kind_config(conn, kind)?.max_per_day
    };
    if enabled && agent_voor(conn, kind).is_empty() {
        return Err("In deze editie is er geen specialist voor deze gebeurtenis".into());
    }
    conn.execute(
        "INSERT INTO event_triggers (kind, enabled, max_per_day, updated_at) VALUES (?1, ?2, ?3, ?4)
         ON CONFLICT(kind) DO UPDATE SET enabled = ?2, max_per_day = ?3,
           updated_at = CASE WHEN event_triggers.enabled = 1 AND ?2 = 1 THEN event_triggers.updated_at ELSE ?4 END",
        params![kind, enabled, max_per_day, now()],
    )
    .map_err(err)?;
    if enabled {
        // Wat er nu al is, telt niet als nieuwe gebeurtenis (eenmalig vastgelegd; een tweede keer aanzetten doet niets dubbel).
        for (subject, naam) in onderwerpen(conn, kind)? {
            conn.execute(
                "INSERT INTO event_runs (kind, subject, name, root_id, started_at) SELECT ?1, ?2, ?3, -1, ?4
                 WHERE NOT EXISTS (SELECT 1 FROM event_runs WHERE kind = ?1 AND subject = ?2)",
                params![kind, subject, naam, now()],
            )
            .map_err(err)?;
        }
    }
    append_log(
        paths,
        crate::agentconfig::USER,
        if enabled { "Gebeurtenis aangezet" } else { "Gebeurtenis uitgezet" },
        &format!("{name}: specialist inzetten (hooguit {max_per_day} per dag)"),
    )?;
    kind_config(conn, kind)
}

/// Alle onderwerpen van een soort die nu "gebeurd" zijn: (onderwerp, naam). Een offerte die al een factuur werd, telt ook.
fn onderwerpen(conn: &Connection, kind: &str) -> Result<Vec<(String, String)>, String> {
    if kind == FACTUUR_TE_LAAT {
        let today = crate::db::today();
        let mut stmt = conn
            .prepare("SELECT 'factuur_te_laat:' || id, customer_name FROM invoices WHERE status = 'verstuurd' AND due_date IS NOT NULL AND due_date != '' AND due_date < ?1 ORDER BY id")
            .map_err(err)?;
        let rows = stmt.query_map([today], |r| Ok((r.get(0)?, r.get(1)?))).map_err(err)?;
        return rows.collect::<Result<_, _>>().map_err(err);
    }
    let sql = match kind {
        FACTUUR_BETAALD => "SELECT 'factuur:' || id, customer_name FROM invoices WHERE status = 'betaald' ORDER BY id",
        OFFERTE_GEACCEPTEERD => "SELECT 'offerte:' || id, number FROM quotes WHERE status IN ('geaccepteerd', 'gefactureerd') ORDER BY id",
        NIEUWE_KLANT => "SELECT 'relatie:' || id, name FROM relations WHERE kind IN ('klant', 'beide') AND archived = 0 ORDER BY id",
        PRODUCT_UITVERKOCHT => "SELECT 'uitverkocht:' || id, title FROM shopify_products WHERE tracks_inventory = 1 AND inventory IS NOT NULL AND inventory <= 0 AND upper(status) = 'ACTIVE' ORDER BY id",
        BESTELLING_GEANNULEERD => "SELECT 'geannuleerd:' || id, name FROM shopify_orders WHERE cancelled = 1 ORDER BY id",
        other => return Err(format!("Onbekende gebeurtenis: {other}")),
    };
    let mut stmt = conn.prepare(sql).map_err(err)?;
    let rows = stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?))).map_err(err)?;
    rows.collect::<Result<_, _>>().map_err(err)
}

/// B355: wat de specialist in zijn resultaat zet, zodat de gebruiker het met één knop als mail kan klaarzetten.
const MAIL_REGELS: &str = "Zet in je resultaat alleen de tekst van de mail, van aanhef tot en met groet: geen onderwerpregel en geen \
uitleg ervoor of erna. Gebruik geen woorden tussen [haken], behalve voor iets dat je echt niet weet (dan vult de gebruiker het in). \
Verzin geen afspraken, data, prijzen of beloften. De gebruiker leest de tekst bij Taken en zet hem eventueel als mail klaar; \
die mail gaat pas weg na zijn goedkeuring.";

/// Eén gebeurtenis die werk kan starten: (onderwerp, naam voor mensen, opdrachttekst).
type Kandidaat = (String, String, String);

/// De onderwerpen die nog niet in `event_runs` staan (nieuw sinds het aanzetten), met hun opdracht.
fn kandidaten(conn: &Connection, kind: &str) -> Result<Vec<Kandidaat>, String> {
    let gezien = |subject: &str| -> Result<bool, String> {
        conn.query_row("SELECT EXISTS (SELECT 1 FROM event_runs WHERE kind = ?1 AND subject = ?2)", params![kind, subject], |r| r.get(0)).map_err(err)
    };
    let mut out = Vec::new();
    for (subject, label) in onderwerpen(conn, kind)? {
        if gezien(&subject)? {
            continue;
        }
        let item = match kind {
            FACTUUR_BETAALD => {
                let id: i64 = subject.split(':').nth(1).and_then(|x| x.parse().ok()).ok_or("onderwerp zonder nummer")?;
                let f = crate::facturatie::get(conn, id)?;
                let nummer = f.number.clone().unwrap_or_else(|| format!("#{id}"));
                (
                    subject,
                    format!("Factuur {nummer} van {} betaald", f.customer_name),
                    format!(
                        "Factuur {nummer} van {} ({}) is betaald. Schrijf een korte, persoonlijke bedankmail aan de klant. {MAIL_REGELS} \
Verstuur, boek of maak zelf niets.",
                        f.customer_name,
                        crate::db::euro(f.totals.total_cents)
                    ),
                )
            }
            FACTUUR_TE_LAAT => {
                let id: i64 = subject.split(':').nth(1).and_then(|x| x.parse().ok()).ok_or("onderwerp zonder nummer")?;
                let f = crate::facturatie::get(conn, id)?;
                let nummer = f.number.clone().unwrap_or_else(|| format!("#{id}"));
                let verval = f.due_date.clone().unwrap_or_else(|| "onbekend".into());
                (
                    subject,
                    format!("Factuur {nummer} van {} te laat (vervallen {verval})", f.customer_name),
                    format!(
                        "Factuur {nummer} van {} ({}, vervaldatum {verval}) is nog niet betaald. Schrijf een vriendelijke, zakelijke \
betalingsherinnering aan de klant. {MAIL_REGELS} Verstuur of boek zelf niets.",
                        f.customer_name,
                        crate::db::euro(f.totals.total_cents)
                    ),
                )
            }
            OFFERTE_GEACCEPTEERD => {
                let id: i64 = subject.split(':').nth(1).and_then(|x| x.parse().ok()).ok_or("onderwerp zonder nummer")?;
                let q = crate::offertes::get(conn, id)?;
                (
                    subject,
                    format!("Offerte {} van {} geaccepteerd", q.number, q.relation_name),
                    format!(
                        "Offerte {} ({}) voor {} is geaccepteerd. Schrijf een bevestigingsmail aan de klant: bedank voor de opdracht en \
zeg wat er nu gebeurt en wat de klant nog moet aanleveren, alleen voor zover dat uit de offerte blijkt. {MAIL_REGELS} Maak géén \
factuur of conceptfactuur: dat doet de gebruiker zelf bij Offertes → Factuur maken. Verstuur niets.",
                        q.number, q.title, q.relation_name
                    ),
                )
            }
            PRODUCT_UITVERKOCHT => (
                subject,
                format!("Product uitverkocht: {label}"),
                format!(
                    "Product \"{label}\" staat nog actief in de webshop maar heeft voorraad 0. Maak een kort voorstel: of het product \
tijdelijk op concept moet en welke aanvulling of klantmelding past. Pas prijs, voorraad of status nooit zelf aan en bestel niets; \
alle wijzigingen gaan via Goedkeuringen."
                ),
            ),
            BESTELLING_GEANNULEERD => {
                let order_id = subject.split_once(':').map(|(_, r)| r).unwrap_or("");
                let (day, total_cents): (String, i64) = conn
                    .query_row("SELECT day, total_cents FROM shopify_orders WHERE id = ?1", [order_id], |r| Ok((r.get(0)?, r.get(1)?)))
                    .optional()
                    .map_err(err)?
                    .unwrap_or_else(|| (crate::db::today(), 0));
                (
                    subject,
                    format!("Bestelling {label} geannuleerd ({})", crate::db::euro(total_cents)),
                    format!(
                        "Bestelling {label} van {day} ({}) is geannuleerd. Stel een kort opvolgoverzicht op (voorraadcontrole + \
eventuele vriendelijke bevestigingsmail voor de klant). Verstuur niets en betaal niets zelf terug.",
                        crate::db::euro(total_cents)
                    ),
                )
            }
            _ => {
                let id: i64 = subject.split(':').nth(1).and_then(|x| x.parse().ok()).ok_or("onderwerp zonder nummer")?;
                let name: String = conn.query_row("SELECT name FROM relations WHERE id = ?1", [id], |r| r.get(0)).map_err(err)?;
                (
                    subject,
                    format!("Nieuwe klant {name}"),
                    format!("{name} is nieuw als klant in Relaties. Schrijf een korte welkomstmail aan de klant. {MAIL_REGELS} Verstuur niets."),
                )
            }
        };
        out.push(item);
    }
    Ok(out)
}

fn claim_subject(conn: &Connection, kind: &str, subject: &str, name: &str) -> Result<Option<i64>, String> {
    conn.execute_batch("BEGIN IMMEDIATE").map_err(err)?;
    let res = (|| -> Result<Option<i64>, String> {
        let seen: i64 = conn.query_row("SELECT COUNT(*) FROM event_runs WHERE kind = ?1 AND subject = ?2", params![kind, subject], |r| r.get(0)).map_err(err)?;
        if seen > 0 {
            return Ok(None);
        }
        conn.execute("INSERT INTO event_runs (kind, subject, name, root_id, started_at) VALUES (?1, ?2, ?3, 0, ?4)", params![kind, subject, name, now()])
            .map_err(err)?;
        Ok(Some(conn.last_insert_rowid()))
    })();
    conn.execute_batch(if res.is_ok() { "COMMIT" } else { "ROLLBACK" }).map_err(err)?;
    res
}

/// Elke ronde van de agent-runtime: voor elke aangezette gebeurtenis een opdracht klaarzetten (nooit dubbel, daglimiet).
pub fn check_business(conn: &Connection, paths: &Paths) -> Result<Vec<EventRun>, String> {
    if emergency_active(paths) {
        return Ok(vec![]);
    }
    let mut out = Vec::new();
    for cfg in kind_configs(conn)?.into_iter().filter(|c| c.enabled && !c.agent.is_empty()) {
        let today: i64 = conn
            .query_row("SELECT COUNT(*) FROM event_runs WHERE kind = ?1 AND root_id >= 0 AND started_at >= ?2", params![cfg.kind, crate::db::local_day_start()], |r| r.get(0))
            .map_err(err)?;
        let mut room = (cfg.max_per_day - today).max(0) as usize;
        for (subject, name, task) in kandidaten(conn, &cfg.kind)? {
            if room == 0 {
                break;
            }
            let Some(id) = claim_subject(conn, &cfg.kind, &subject, &name)? else { continue };
            room -= 1;
            let work = crate::werk::NewWork {
                agent_id: cfg.agent.clone(),
                title: name.chars().take(80).collect(),
                description: task,
                // Leeg (B355-review): met een vereist resultaat keurt `werk::finish` een klaarmelding zonder gereedschap af,
                // terwijl een schrijfopdracht geen gereedschap nodig heeft. De eisen staan in de omschrijving (`MAIL_REGELS`);
                // afgerond werk krijgt dan eerlijk de stap "Afgerond zonder controle".
                required_outputs: String::new(),
                acceptance_criteria: String::new(),
                priority: 2,
            };
            // Brain Core: via de regisseur, zodat hetzelfde werk niet dubbel start.
            match crate::brain_core::opdracht_of_melding(conn, paths, &work, ACTOR) {
                Ok(item) => {
                    conn.execute("UPDATE event_runs SET root_id = ?1 WHERE id = ?2", params![item.id, id]).map_err(err)?;
                    append_log(paths, ACTOR, &format!("{}: specialist ingezet", cfg.name), &format!("{name}: opdracht #{}", item.id))?;
                }
                Err(e) => {
                    conn.execute("UPDATE event_runs SET error = ?1 WHERE id = ?2", params![e, id]).map_err(err)?;
                    append_log(paths, ACTOR, &format!("{}: niet ingezet", cfg.name), &format!("{name}: {e}"))?;
                }
            }
            out.push(get_run(conn, id)?);
        }
    }
    Ok(out)
}

// ---------------------------------------------------------------------------------------------------------------
// B355: de concepttekst van een afgerond gebeurteniswerk met één knop als mail klaarzetten, via de bestaande route
// `apps_gebruik::propose_mail` (Gmail of Outlook, kaart bij Goedkeuringen, uitvoering pas na goedkeuring). Geen tweede
// manier van versturen. Per werk hooguit één **lopende** kaart: vastgelegd in `event_runs` als soort `MAIL_KLAARGEZET`,
// onderwerp "werk:<id>", `name` = de ontvanger, `root_id` = de klaargezette actie (0 = wordt nu klaargezet). Is de
// laatste kaart afgewezen of mislukt, dan mag er een nieuwe; wacht hij, wordt hij verstuurd, is hij verstuurd of
// onzeker, dan niet. Geen databasewijziging nodig.

/// Vastlegging in `event_runs`: voor dit werk is een mailkaart klaargezet (geen gebeurtenis; niet in `recent`).
pub const MAIL_KLAARGEZET: &str = "mail_klaargezet";
/// Een claim die zo lang op 0 blijft staan, is onderbroken (bijv. de app viel weg) en mag opnieuw.
const MAIL_CLAIM_MINUTEN: i64 = 10;
/// Stand van een claim zonder kaart (nog bezig met klaarzetten).
const WORDT_KLAARGEZET: &str = "wordt_klaargezet";

/// Afgerond (of nog lopend) werk uit een zakelijke gebeurtenis, voor de knop "Als mail klaarzetten".
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct MailWerk {
    pub run_id: i64,
    pub kind: String,
    pub name: String,
    pub work_id: i64,
    /// De stand van het werk (`werk::COMPLETED` = klaar om als mail klaar te zetten).
    pub state: String,
    /// De laatste mailkaart voor dit werk, als die er is (0 = wordt nu klaargezet).
    pub mail_action_id: Option<i64>,
    /// De echte stand van die kaart: wordt_klaargezet, wacht_op_goedkeuring, goedgekeurd, bezig, gedaan (verstuurd),
    /// onzeker, mislukt, afgewezen of onbekend. Bij afgewezen en mislukt mag er een nieuwe kaart.
    pub mail_status: Option<String>,
}

/// Wat het formulier vooraf invult; de gebruiker past het aan en bevestigt.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct MailConcept {
    pub work_id: i64,
    pub kind: String,
    pub to: String,
    pub subject: String,
    pub body: String,
    /// Gekoppelde mail-apps ("google", "microsoft"); de eerste is de standaard.
    pub apps: Vec<String>,
}

fn werk_subject(work_id: i64) -> String {
    format!("werk:{work_id}")
}

fn claim_verlopen() -> String {
    (chrono::Utc::now() - chrono::Duration::minutes(MAIL_CLAIM_MINUTEN)).to_rfc3339_opts(chrono::SecondsFormat::Secs, true)
}

/// De echte stand van een mailactie. De goedkeuring wordt eerder bijgewerkt dan de actie (`apps::step`), dus een
/// afgewezen of geblokkeerde goedkeuring telt meteen als afgewezen.
fn kaart_stand(conn: &Connection, action_id: i64) -> Result<String, String> {
    Ok(conn
        .query_row(
            "SELECT CASE WHEN ap.status IN ('afgewezen', 'geblokkeerd') AND a.status = 'wacht_op_goedkeuring' THEN 'afgewezen'
                         WHEN ap.status IN ('goedgekeurd', 'automatisch') AND a.status = 'wacht_op_goedkeuring' THEN 'goedgekeurd'
                         ELSE a.status END
             FROM app_actions a LEFT JOIN approvals ap ON ap.id = a.approval_id WHERE a.id = ?1",
            [action_id],
            |r| r.get(0),
        )
        .optional()
        .map_err(err)?
        .unwrap_or_else(|| "onbekend".into()))
}

/// Mag er naast deze kaart een nieuwe komen? Alleen als hij afgewezen of mislukt is (er ging dan zeker niets weg).
fn kaart_vrij(stand: &str) -> bool {
    stand == "afgewezen" || stand == "mislukt"
}

/// De laatste mailkaart voor dit werk: (claimregel, actie-ID of 0, stand). Een verlopen claim zonder kaart telt niet,
/// tenzij er na de claim toch een mailactie aan dezelfde ontvanger ontstond (de app viel weg na het klaarzetten).
fn laatste_kaart(conn: &Connection, work_id: i64) -> Result<Option<(i64, i64, String)>, String> {
    let row: Option<(i64, i64, String, String)> = conn
        .query_row(
            "SELECT id, root_id, name, started_at FROM event_runs WHERE kind = ?1 AND subject = ?2 AND root_id >= 0 ORDER BY id DESC LIMIT 1",
            params![MAIL_KLAARGEZET, werk_subject(work_id)],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
        )
        .optional()
        .map_err(err)?;
    let Some((claim, action_id, to, started_at)) = row else { return Ok(None) };
    if action_id > 0 {
        return Ok(Some((claim, action_id, kaart_stand(conn, action_id)?)));
    }
    let gevonden: Option<i64> = conn
        .query_row(
            "SELECT id FROM app_actions WHERE kind = 'mail_versturen' AND created_at >= ?1 AND lower(json_extract(payload, '$.to')) = lower(?2)
             ORDER BY id LIMIT 1",
            params![started_at, to],
            |r| r.get(0),
        )
        .optional()
        .map_err(err)?;
    if let Some(a) = gevonden {
        return Ok(Some((claim, a, kaart_stand(conn, a)?)));
    }
    Ok((started_at >= claim_verlopen()).then(|| (claim, 0, WORDT_KLAARGEZET.to_string())))
}

/// Een eerlijke uitleg waarom er geen nieuwe kaart komt; None = er mag een (nieuwe) kaart.
fn kaart_blokkeert(conn: &Connection, work_id: i64) -> Result<Option<String>, String> {
    let Some((_, a, stand)) = laatste_kaart(conn, work_id)? else { return Ok(None) };
    if kaart_vrij(&stand) {
        return Ok(None);
    }
    Ok(Some(match stand.as_str() {
        WORDT_KLAARGEZET => "Voor dit werk wordt al een mail klaargezet. Kijk bij Goedkeuringen.".to_string(),
        "wacht_op_goedkeuring" => format!("Voor dit werk wacht al een mail bij Goedkeuringen (actie #{a}). Keur die goed of wijs hem af."),
        "goedgekeurd" | "bezig" => format!("De mail voor dit werk is goedgekeurd en wordt verstuurd (actie #{a})."),
        "gedaan" => format!("De mail voor dit werk is al verstuurd (actie #{a})."),
        "onzeker" => format!(
            "De mail voor dit werk is misschien verstuurd (actie #{a}, onzeker). Kijk eerst in je verzonden mail; ARNET zet geen tweede klaar."
        ),
        other => format!("Voor dit werk is al een mail klaargezet (actie #{a}, stand {other})."),
    }))
}

/// Het zakelijke gebeurteniswerk van de laatste tijd (nieuwste eerst), met de echte stand van de mailkaart.
pub fn mail_werk(conn: &Connection, limit: usize) -> Result<Vec<MailWerk>, String> {
    let mut stmt = conn
        .prepare(
            "SELECT e.id, e.kind, e.name, e.root_id, w.state FROM event_runs e JOIN work_items w ON w.id = e.root_id
             WHERE e.kind IN (?1, ?2, ?3, ?4) AND e.root_id > 0 ORDER BY e.id DESC LIMIT ?5",
        )
        .map_err(err)?;
    let rows: Vec<MailWerk> = stmt
        .query_map(params![FACTUUR_BETAALD, FACTUUR_TE_LAAT, OFFERTE_GEACCEPTEERD, NIEUWE_KLANT, limit as i64], |r| {
            Ok(MailWerk { run_id: r.get(0)?, kind: r.get(1)?, name: r.get(2)?, work_id: r.get(3)?, state: r.get(4)?, mail_action_id: None, mail_status: None })
        })
        .map_err(err)?
        .collect::<Result<_, _>>()
        .map_err(err)?;
    rows.into_iter()
        .map(|mut m| {
            if let Some((_, a, stand)) = laatste_kaart(conn, m.work_id)? {
                m.mail_action_id = Some(a);
                m.mail_status = Some(stand);
            }
            Ok(m)
        })
        .collect()
}

/// Tot `max` tekens, voor het onderwerp (een titel kan lang zijn).
fn kort(s: &str, max: usize) -> String {
    let s = s.trim();
    if s.chars().count() <= max {
        s.to_string()
    } else {
        format!("{}…", s.chars().take(max - 1).collect::<String>().trim_end())
    }
}

/// Maakt van het resultaat een mailtekst: Markdown-vet (`**`) weg, en een onderwerpregel bovenaan
/// ("Onderwerp: …" of "Subject: …") weg uit de tekst; die wordt dan het voorgestelde onderwerp.
pub(crate) fn mailtekst(result: &str) -> (Option<String>, String) {
    let text = result.replace("**", "");
    let text = text.trim();
    let mut lines = text.lines();
    let first = lines.next().unwrap_or("").trim();
    let lower = first.to_lowercase();
    for label in ["onderwerp:", "subject:"] {
        if lower.starts_with(label) {
            let subject = first.get(label.len()..).unwrap_or("").trim().to_string();
            let rest = lines.collect::<Vec<_>>().join("\n").trim().to_string();
            return ((!subject.is_empty()).then_some(subject), rest);
        }
    }
    (None, text.to_string())
}

/// Stelt de mail voor bij afgerond gebeurteniswerk: ontvanger uit de factuur, offerte of relatie, een passend
/// onderwerp en de tekst uit het resultaat van het werk. Schrijft niets. Eerlijke fout als iets ontbreekt.
pub fn mail_concept(conn: &Connection, settings: &crate::store::Settings, work_id: i64) -> Result<MailConcept, String> {
    let run: Option<(String, String)> = conn
        .query_row(
            "SELECT kind, subject FROM event_runs WHERE root_id = ?1 AND kind IN (?2, ?3, ?4, ?5) ORDER BY id DESC LIMIT 1",
            params![work_id, FACTUUR_BETAALD, FACTUUR_TE_LAAT, OFFERTE_GEACCEPTEERD, NIEUWE_KLANT],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .optional()
        .map_err(err)?;
    let (kind, subject) = run.ok_or("Dit werk komt niet uit een gebeurtenis (factuur betaald, factuur te laat, offerte geaccepteerd of nieuwe klant)")?;
    if let Some(waarom) = kaart_blokkeert(conn, work_id)? {
        return Err(waarom);
    }
    let werk = crate::werk::get(conn, work_id)?;
    if werk.state != crate::werk::COMPLETED {
        return Err(format!("Het werk is nog niet klaar (stand: {}). Wacht tot de specialist klaar is.", werk.state));
    }
    let (eigen_onderwerp, body) = mailtekst(werk.result.as_deref().unwrap_or(""));
    if body.is_empty() {
        return Err("Het werk heeft geen tekst om als mail klaar te zetten".into());
    }
    let apps: Vec<String> =
        ["google", "microsoft"].into_iter().filter(|a| crate::apps::account(conn, a).ok().flatten().is_some()).map(String::from).collect();
    if apps.is_empty() {
        return Err("Koppel eerst Gmail of Outlook (pagina Apps). Er is niets verstuurd.".into());
    }
    let id: i64 = subject.split(':').nth(1).and_then(|x| x.parse().ok()).ok_or("onderwerp zonder nummer")?;
    let (to, onderwerp, waar) = match kind.as_str() {
        FACTUUR_BETAALD => {
            let f = crate::facturatie::get(conn, id)?;
            let nummer = f.number.clone().unwrap_or_else(|| format!("#{id}"));
            (f.customer_email.trim().to_string(), format!("Bedankt voor je betaling – factuur {nummer}"), format!("bij factuur {nummer} ({})", f.customer_name))
        }
        FACTUUR_TE_LAAT => {
            let f = crate::facturatie::get(conn, id)?;
            let nummer = f.number.clone().unwrap_or_else(|| format!("#{id}"));
            (f.customer_email.trim().to_string(), format!("Betalingsherinnering – factuur {nummer}"), format!("bij factuur {nummer} ({})", f.customer_name))
        }
        OFFERTE_GEACCEPTEERD => {
            let q = crate::offertes::get(conn, id)?;
            let r = crate::relaties::get(conn, q.relation_id)?;
            (r.email.trim().to_string(), format!("Bevestiging offerte {} – {}", q.number, kort(&q.title, 120)), format!("bij {} in Relaties", r.name))
        }
        _ => {
            let r = crate::relaties::get(conn, id)?;
            let bedrijf = settings.company_name.trim();
            let onderwerp = if bedrijf.is_empty() { "Welkom als klant".to_string() } else { format!("Welkom bij {}", kort(bedrijf, 150)) };
            (r.email.trim().to_string(), onderwerp, format!("bij {} in Relaties", r.name))
        }
    };
    if to.is_empty() {
        return Err(format!("Er is geen e-mailadres bekend {waar}. Vul het daar eerst in; er is niets verstuurd."));
    }
    let subject = eigen_onderwerp.map(|s| kort(&s, 200)).unwrap_or(onderwerp);
    Ok(MailConcept { work_id, kind, to, subject, body, apps })
}

/// Zet de (eventueel aangepaste) mail klaar als goedkeuringskaart via `apps_gebruik::propose_mail`. Er wordt niets
/// verstuurd: dat gebeurt pas na goedkeuring, door de gewone uitvoerder. Per werk hooguit één lopende kaart.
#[allow(clippy::too_many_arguments)]
pub fn mail_klaarzetten(
    conn: &Connection,
    paths: &Paths,
    settings: &crate::store::Settings,
    work_id: i64,
    app: &str,
    to: &str,
    subject: &str,
    body: &str,
) -> Result<crate::apps::Action, String> {
    // Dezelfde controles als het formulier (werk klaar, uit een gebeurtenis, geen lopende kaart, gekoppelde mail-app).
    let concept = mail_concept(conn, settings, work_id)?;
    if !concept.apps.iter().any(|a| a == app) {
        return Err("Kies Gmail of Outlook (gekoppeld bij Apps)".into());
    }
    if crate::growth_content::has_placeholder(subject) {
        return Err("Vul eerst de woorden tussen [haken] in het onderwerp in".into());
    }
    // Eerst claimen (één schrijftransactie), dan de kaart: twee klikken tegelijk maken nooit twee kaarten.
    // `propose_mail` opent zelf een transactie, dus die valt buiten de claim.
    let ws = werk_subject(work_id);
    conn.execute_batch("BEGIN IMMEDIATE").map_err(err)?;
    let claim = (|| -> Result<i64, String> {
        if let Some(waarom) = kaart_blokkeert(conn, work_id)? {
            return Err(waarom);
        }
        conn.execute("DELETE FROM event_runs WHERE kind = ?1 AND subject = ?2 AND root_id = 0 AND started_at < ?3", params![MAIL_KLAARGEZET, ws, claim_verlopen()])
            .map_err(err)?;
        conn.execute(
            "INSERT INTO event_runs (kind, subject, name, root_id, started_at) VALUES (?1, ?2, ?3, 0, ?4)",
            params![MAIL_KLAARGEZET, ws, to.trim(), now()],
        )
        .map_err(err)?;
        Ok(conn.last_insert_rowid())
    })();
    conn.execute_batch(if claim.is_ok() { "COMMIT" } else { "ROLLBACK" }).map_err(err)?;
    let claim = claim?;
    match crate::apps_gebruik::propose_mail(conn, paths, app, to, subject, body, None) {
        Ok(action) => {
            conn.execute("UPDATE event_runs SET root_id = ?1 WHERE id = ?2", params![action.id, claim]).map_err(err)?;
            // De kaart staat er; een logboek dat niet lukt, maakt dat niet ongedaan (propose_mail logde al zelf).
            let _ = append_log(paths, ACTOR, "Mail klaargezet voor goedkeuring", &format!("Werk #{work_id}: \"{}\" (actie #{}); nog niets verstuurd", subject.trim(), action.id));
            Ok(action)
        }
        Err(e) => {
            // Niet gelukt (bijv. [haken] of een ongeldig adres): de claim weg, zodat de gebruiker het verbeterd opnieuw kan doen.
            conn.execute("DELETE FROM event_runs WHERE id = ?1", [claim]).map_err(err)?;
            Err(e)
        }
    }
}

// ---------------------------------------------------------------------------------------------------------------
// B401 (ARIA-feedback: "Inzicht en een rem"): dagelijkse samenvatting "Dit deed ik zelf" met wat ARNET vandaag
// zelfstandig uitvoerde (routines, geplande automatiseringen, gebeurtenissen en automatisch goedgekeurde uitgaven
// binnen de daglimiet) én waarom. Leest alleen uit de bestaande tabellen (B208, geen tweede logboek).

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SelfDoneItem {
    /// routine | automatisering | gebeurtenis | auto_goedkeuring
    pub category: String,
    pub title: String,
    pub why: String,
    pub status: String,
    pub at: String,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SelfDoneSummary {
    pub day: String,
    pub paused: bool,
    pub emergency_stop: bool,
    pub items: Vec<SelfDoneItem>,
}

fn event_kind_label(kind: &str) -> &'static str {
    if kind == LAGE_VOORRAAD {
        return "Lage voorraad";
    }
    ZAKELIJK.iter().find(|(k, _)| *k == kind).map(|(_, n)| *n).unwrap_or("Gebeurtenis")
}

/// Alles wat ARNET vandaag (lokale tijd) zelfstandig uitvoerde, nieuwste eerst.
pub fn self_done_today(conn: &Connection, paths: &Paths) -> Result<SelfDoneSummary, String> {
    let day = crate::db::today();
    let day_start = crate::db::local_day_start();
    let paused = crate::bedrijfsacties::paused(conn)?;
    let emergency_stop = emergency_active(paths);
    let mut items: Vec<SelfDoneItem> = Vec::new();

    // 1. Automatische winkelroutines (binnen jouw ingestelde grenzen).
    {
        let mut stmt = conn
            .prepare(
                "SELECT a.title, b.action, a.status, b.created_at
                 FROM business_ops b
                 JOIN app_actions a ON a.id = b.action_id
                 WHERE b.routine = 1 AND b.created_at >= ?1
                 ORDER BY b.created_at DESC LIMIT 30",
            )
            .map_err(err)?;
        let rows = stmt
            .query_map([&day_start], |r| {
                let title: String = r.get(0)?;
                let action: String = r.get(1)?;
                let status: String = r.get(2)?;
                let at: String = r.get(3)?;
                Ok(SelfDoneItem {
                    category: "routine".into(),
                    title,
                    why: format!("Routine-regel ({action}, binnen jouw grenzen)"),
                    status,
                    at,
                })
            })
            .map_err(err)?;
        for row in rows {
            items.push(row.map_err(err)?);
        }
    }

    // 2. Geplande automatiseringen die vandaag draaiden.
    {
        let mut stmt = conn
            .prepare(
                "SELECT au.title, r.state, COALESCE(r.started_at, r.scheduled_for)
                 FROM automation_runs r
                 JOIN automations au ON au.id = r.automation_id
                 WHERE COALESCE(r.started_at, r.scheduled_for) >= ?1 AND r.state != 'gepland'
                 ORDER BY COALESCE(r.started_at, r.scheduled_for) DESC LIMIT 30",
            )
            .map_err(err)?;
        let rows = stmt
            .query_map([&day_start], |r| {
                Ok(SelfDoneItem {
                    category: "automatisering".into(),
                    title: r.get(0)?,
                    why: "Geplande automatisering".into(),
                    status: r.get(1)?,
                    at: r.get(2)?,
                })
            })
            .map_err(err)?;
        for row in rows {
            items.push(row.map_err(err)?);
        }
    }

    // 3. Aangezette gebeurtenissen die vandaag werk startten.
    {
        let mut stmt = conn
            .prepare(
                "SELECT e.kind, e.name, COALESCE(w.state, 'gestart'), e.started_at
                 FROM event_runs e
                 LEFT JOIN work_items w ON w.id = e.root_id
                 WHERE e.root_id > 0 AND e.kind != ?1 AND e.started_at >= ?2
                 ORDER BY e.started_at DESC LIMIT 30",
            )
            .map_err(err)?;
        let rows = stmt
            .query_map(params![MAIL_KLAARGEZET, &day_start], |r| {
                let kind: String = r.get(0)?;
                Ok(SelfDoneItem {
                    category: "gebeurtenis".into(),
                    title: r.get(1)?,
                    why: format!("Aangezette gebeurtenis ({})", event_kind_label(&kind)),
                    status: r.get(2)?,
                    at: r.get(3)?,
                })
            })
            .map_err(err)?;
        for row in rows {
            items.push(row.map_err(err)?);
        }
    }

    // 4. Uitgaven automatisch goedgekeurd binnen de ingestelde daglimiet van een agent.
    {
        let mut stmt = conn
            .prepare(
                "SELECT a.title, ag.name, a.amount_cents, a.created_at
                 FROM approvals a
                 JOIN agents ag ON ag.id = a.agent_id
                 WHERE a.status = 'automatisch' AND a.created_at >= ?1
                 ORDER BY a.created_at DESC LIMIT 20",
            )
            .map_err(err)?;
        let rows = stmt
            .query_map([&day_start], |r| {
                let title: String = r.get(0)?;
                let agent: String = r.get(1)?;
                let cents: Option<i64> = r.get(2)?;
                let at: String = r.get(3)?;
                let bedrag = cents.map(|c| format!(" ({})", crate::db::euro(c))).unwrap_or_default();
                Ok(SelfDoneItem {
                    category: "auto_goedkeuring".into(),
                    title: format!("{title}{bedrag}"),
                    why: format!("Binnen automatische daglimiet van {agent}"),
                    status: "goedgekeurd".into(),
                    at,
                })
            })
            .map_err(err)?;
        for row in rows {
            items.push(row.map_err(err)?);
        }
    }

    items.sort_by(|a, b| b.at.cmp(&a.at));
    Ok(SelfDoneSummary { day, paused, emergency_stop, items })
}

/// Herkent vragen als "wat deed je zelf vandaag?", "dit deed ik zelf" of "wat deden de routines vandaag?".
pub fn vraagt_dit_deed_ik_zelf(text: &str) -> bool {
    let t = text.trim().to_lowercase().trim_end_matches(['?', '!', '.', ' ']).to_string();
    const PATTERNS: &[&str] = &[
        "dit deed ik zelf",
        "wat deed je zelf vandaag",
        "wat deed je vandaag zelf",
        "wat heeft arnet zelf gedaan",
        "wat heeft arnet vandaag zelf gedaan",
        "wat deden de routines vandaag",
        "wat hebben de routines vandaag gedaan",
        "wat deden de automatiseringen vandaag",
        "wat hebben de automatiseringen vandaag gedaan",
        "samenvatting dit deed ik zelf",
        "overzicht routines vandaag",
        "what did you do automatically today",
        "what did you do yourself today",
        "what did routines do today",
    ];
    PATTERNS.iter().any(|p| t == *p || t.ends_with(p))
}

/// Eerlijke menselijke tekst voor "Dit deed ik vandaag zelf" (zonder AI-aanroep).
pub fn self_done_text(s: &SelfDoneSummary, english: bool) -> String {
    let mut lines = Vec::new();
    if s.items.is_empty() {
        lines.push(if english {
            format!("Today ({}) ARNET did not execute anything automatically — everything waits for your approval or routines are off.", s.day)
        } else {
            format!("Vandaag ({}) voerde ARNET niets zelfstandig uit — alles wacht op jouw goedkeuring of routines/gebeurtenissen staan uit.", s.day)
        });
    } else {
        lines.push(if english {
            format!("What ARNET did automatically today ({}, {} item(s)):", s.day, s.items.len())
        } else {
            format!("Dit deed ARNET vandaag zelf ({}, {} punt(en)):", s.day, s.items.len())
        });
        for item in s.items.iter().take(15) {
            lines.push(format!("- {} — {} (waarom: {})", item.title, item.status, item.why));
        }
    }
    if s.emergency_stop {
        lines.push(if english {
            "Note: the emergency stop is currently active; nothing runs automatically.".into()
        } else {
            "Let op: de noodstop staat aan; er loopt nu niets automatisch.".into()
        });
    } else if s.paused {
        lines.push(if english {
            "Note: automatic shop routines are currently paused.".into()
        } else {
            "Let op: automatische winkelroutines staan momenteel op pauze.".into()
        });
    }
    lines.join("\n")
}

// ---------------------------------------------------------------------------------------------------------------
// B407 (ARIA-feedback):
// 1) Proactieve gebeurtenis-voorstellen ("zelf voorstellen om iets aan te zetten"): alleen voor gebeurtenissen die
//    nu UIT staan, gebaseerd op echte metingen of herhaalde gebruikersvragen, hooguit één keer (via bestaande
//    `planner::dismiss_suggestion` met sleutel `event:<kind>`), leeg bij noodstop.
// 2) Concepten bundelen naar Goedkeuringen ("concepten als routine"): zet alle klare mailconcepten in één keer
//    klaar als losse goedkeuringskaarten via `mail_klaarzetten`; verstuurt nooit zelf iets.

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct EventSuggestion {
    pub key: String,
    pub kind: String,
    pub name: String,
    pub why: String,
    pub what_it_does: String,
    pub max_per_day: i64,
}

fn chat_topic_count(conn: &Connection, keywords: &[&str]) -> i64 {
    let since = (chrono::Utc::now() - chrono::Duration::days(30)).to_rfc3339_opts(chrono::SecondsFormat::Secs, true);
    let Ok(mut stmt) = conn.prepare(
        "SELECT lower(content) FROM conversation_messages WHERE role = 'gebruiker' AND soort != 'opdracht' AND created_at >= ?1 ORDER BY id DESC LIMIT 200",
    ) else {
        return 0;
    };
    let rows = match stmt.query_map([since], |r| r.get::<_, String>(0)) {
        Ok(r) => r,
        Err(_) => return 0,
    };
    rows.flatten().filter(|msg| keywords.iter().any(|k| msg.contains(k))).count() as i64
}

/// B407: echte voorstellen voor gebeurtenissen die nog uit staan. Nooit verzonnen, nooit bij noodstop,
/// en genegeerde sleutels (`event:<kind>`) komen niet terug.
pub fn suggest_events(conn: &Connection, paths: &Paths) -> Result<Vec<EventSuggestion>, String> {
    if emergency_active(paths) {
        return Ok(vec![]);
    }
    let dismissed = crate::planner::load_dismissed(paths);
    let is_dismissed = |kind: &str| dismissed.iter().any(|k| k == &format!("event:{kind}"));
    let mut out = Vec::new();

    // 1. Lage voorraad (Shopify-aanvulvoorstellen met echt tekort).
    let low_cfg = config(conn)?;
    if !low_cfg.enabled && !is_dismissed(LAGE_VOORRAAD) {
        let low_count = crate::aanvullen::suggestions(conn)?.into_iter().filter(|s| s.order_qty > 0).count();
        if low_count > 0 {
            out.push(EventSuggestion {
                key: format!("event:{LAGE_VOORRAAD}"),
                kind: LAGE_VOORRAAD.into(),
                name: "Lage voorraad".into(),
                why: format!("Er {word} nu {low_count} product(en) bijna op volgens je winkelgegevens.", word = if low_count == 1 { "is" } else { "zijn" }),
                what_it_does: "Zet het team aan het werk voor een aanvul- en actieadvies; bestelt en wijzigt niets zonder jouw goedkeuring.".into(),
                max_per_day: low_cfg.max_per_day,
            });
        }
    }

    // 2. Zakelijke & winkelgebeurtenissen (alleen als uit, specialist beschikbaar in deze editie, niet genegeerd).
    for cfg in kind_configs(conn)? {
        if cfg.enabled || cfg.agent.is_empty() || is_dismissed(&cfg.kind) {
            continue;
        }
        let why: Option<String> = match cfg.kind.as_str() {
            FACTUUR_TE_LAAT => {
                let n = onderwerpen(conn, FACTUUR_TE_LAAT)?.len();
                (n > 0).then(|| format!("Er staan nu {n} vervallen factuur/facturen open."))
            }
            PRODUCT_UITVERKOCHT => {
                let n = onderwerpen(conn, PRODUCT_UITVERKOCHT)?.len();
                (n > 0).then(|| format!("Er staan nu {n} actieve product(en) met voorraad 0 in je webshop."))
            }
            BESTELLING_GEANNULEERD => {
                let n = onderwerpen(conn, BESTELLING_GEANNULEERD)?.len();
                (n > 0).then(|| format!("Er zijn {n} geannuleerde bestelling(en) gevonden in je winkelgegevens."))
            }
            FACTUUR_BETAALD => {
                let n = chat_topic_count(conn, &["bedankmail", "factuur betaald", "betaling bedanken"]);
                (n >= 2).then(|| format!("Je vroeg de afgelopen 30 dagen {n}× handmatig om opvolging na een betaalde factuur."))
            }
            OFFERTE_GEACCEPTEERD => {
                let n = chat_topic_count(conn, &["offerte geaccepteerd", "offerte bevestigen", "bevestigingsmail offerte"]);
                (n >= 2).then(|| format!("Je vroeg de afgelopen 30 dagen {n}× handmatig om opvolging van een geaccepteerde offerte."))
            }
            NIEUWE_KLANT => {
                let n = chat_topic_count(conn, &["welkomstmail", "nieuwe klant", "klant verwelkomen"]);
                (n >= 2).then(|| format!("Je vroeg de afgelopen 30 dagen {n}× handmatig om een welkomstbericht voor een nieuwe klant."))
            }
            _ => None,
        };
        if let Some(why) = why {
            let what_it_does = match cfg.kind.as_str() {
                PRODUCT_UITVERKOCHT => "Stelt automatisch een kort opvolg- en aanvulvoorstel op; wijzigt nooit zelf prijs, voorraad of status.",
                BESTELLING_GEANNULEERD => "Maakt een kort opvolg- en voorraadcontrole-overzicht; betaalt nooit zelf terug en verstuurt niets zonder goedkeuring.",
                _ => "Schrijft automatisch een conceptmail klaar bij Taken; verstuurt nooit iets zonder jouw goedkeuring.",
            };
            out.push(EventSuggestion {
                key: format!("event:{}", cfg.kind),
                kind: cfg.kind,
                name: cfg.name,
                why,
                what_it_does: what_it_does.into(),
                max_per_day: cfg.max_per_day,
            });
        }
    }
    Ok(out)
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ConceptBundleResult {
    pub queued: usize,
    pub skipped: Vec<String>,
}

/// B407 (ARIA-feedback: "concepten als routine, gebundeld bij Goedkeuringen"):
/// zet alle afgeronde mailconcepten uit gebeurtenissen die nog geen open goedkeuringskaart hebben
/// in één keer klaar bij Goedkeuringen via `mail_klaarzetten`. Verstuurt NOOIT zelf iets.
pub fn propose_ready_mail_bundle(
    conn: &Connection,
    paths: &Paths,
    settings: &crate::store::Settings,
    preferred_app: Option<&str>,
) -> Result<ConceptBundleResult, String> {
    if emergency_active(paths) {
        return Err("Noodstop is actief: er worden geen concepten klaargezet zolang de noodstop aan staat.".into());
    }
    let mut queued = 0usize;
    let mut skipped = Vec::new();
    for item in mail_werk(conn, 25)? {
        if item.state != crate::werk::COMPLETED {
            continue;
        }
        if let Some(st) = item.mail_status.as_deref() {
            if !kaart_vrij(st) {
                continue;
            }
        }
        let concept = match mail_concept(conn, settings, item.work_id) {
            Ok(c) => c,
            Err(why) => {
                skipped.push(format!("{}: {why}", item.name));
                continue;
            }
        };
        let app = preferred_app
            .filter(|p| concept.apps.iter().any(|a| a == p))
            .map(String::from)
            .unwrap_or_else(|| concept.apps[0].clone());
        match mail_klaarzetten(conn, paths, settings, item.work_id, &app, &concept.to, &concept.subject, &concept.body) {
            Ok(_) => queued += 1,
            Err(why) => skipped.push(format!("{}: {why}", item.name)),
        }
    }
    if queued > 0 {
        let _ = append_log(
            paths,
            ACTOR,
            "Concepten gebundeld bij Goedkeuringen",
            &format!("{queued} mailconcept(en) klaargezet voor goedkeuring ({} overgeslagen)", skipped.len()),
        );
    }
    Ok(ConceptBundleResult { queued, skipped })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::apps::tests::setup;

    /// Twee Shopify-producten met voorraad 2 en 3 (beide bijna op), en verkoop zodat er een aanvulvoorstel is.
    fn shop(conn: &Connection) {
        shop_named(conn, ["Bamboe Hoes", "Yogamat"]);
    }

    fn shop_named(conn: &Connection, names: [&str; 2]) {
        let t = now();
        let today = chrono::Local::now().format("%Y-%m-%d").to_string();
        conn.execute("INSERT INTO shopify_sync (id, shop_name, currency, last_sync) VALUES (1, 'T', 'EUR', ?1)", [&t]).unwrap();
        for (n, title, stock) in [(1, names[0], 2), (2, names[1], 3)] {
            conn.execute(
                "INSERT INTO shopify_products (id, title, status, inventory, tracks_inventory, price_cents) VALUES (?1, ?2, 'ACTIVE', ?3, 1, 2000)",
                params![format!("gid://shopify/Product/{n}"), title, stock],
            )
            .unwrap();
            conn.execute(
                "INSERT INTO shopify_variants (id, product_id, title, sku, price_cents, inventory, inventory_item_id) VALUES (?1, ?2, 'Default Title', ?3, 2000, ?4, ?5)",
                params![format!("gid://shopify/ProductVariant/{n}"), format!("gid://shopify/Product/{n}"), format!("SKU-{n}"), stock, format!("gid://shopify/InventoryItem/{n}")],
            )
            .unwrap();
            conn.execute("INSERT INTO shopify_orders (id, name, created_at, day, financial_status, cancelled, total_cents) VALUES (?1, ?1, ?2, ?3, 'PAID', 0, 4000)", params![format!("o{n}"), t, today]).unwrap();
            conn.execute("INSERT INTO shopify_order_lines (order_id, product_id, title, quantity, total_cents) VALUES (?1, ?2, ?3, 20, 4000)", params![format!("o{n}"), format!("gid://shopify/Product/{n}"), title]).unwrap();
        }
    }

    fn klant(conn: &Connection, p: &Paths, name: &str) -> crate::relaties::Relation {
        use crate::relaties::{create, RelationInput, KLANT};
        create(conn, p, &RelationInput { kind: KLANT.into(), name: name.into(), email: "info@voorbeeld.nl".into(), payment_days: 14, ..Default::default() }).unwrap()
    }

    fn betaalde_factuur(conn: &Connection, p: &Paths, nummer: &str, paid_at: &str) -> i64 {
        let inv = crate::facturatie::create_concept(conn, p, &crate::facturatie::NewInvoice {
            customer_vat_id: String::new(), customer_name: "Bakkerij De Vries".into(), customer_email: "info@devries.nl".into(),
            customer_address: String::new(), notes: String::new(),
            lines: vec![crate::facturatie::Line { description: "Advies".into(), quantity: 1, unit_cents: 10_000, vat_code: "hoog".into() }],
        }).unwrap();
        conn.execute("UPDATE invoices SET status = 'verstuurd', number = ?2 WHERE id = ?1", params![inv.id, nummer]).unwrap();
        crate::facturatie::mark_paid_at(conn, p, inv.id, paid_at).unwrap();
        inv.id
    }

    #[test]
    fn b348_factuur_offerte_en_klant_zetten_een_opdracht_klaar() {
        let (_d, p, conn) = setup();
        let oud = klant(&conn, &p, "Oude Klant");
        betaalde_factuur(&conn, &p, "2025-0099", "2025-12-01T12:00:00Z");
        assert!(check_business(&conn, &p).unwrap().is_empty(), "standaard uit");
        for k in [FACTUUR_BETAALD, OFFERTE_GEACCEPTEERD, NIEUWE_KLANT] {
            assert!(set_kind_config(&conn, &p, k, true, 0).is_err());
            set_kind_config(&conn, &p, k, true, 2).unwrap();
        }
        assert!(set_kind_config(&conn, &p, "onzin", true, 2).is_err());
        assert!(check_business(&conn, &p).unwrap().is_empty(), "wat er al was bij het aanzetten telt niet");
        assert!(recent(&conn, 10).unwrap().is_empty(), "'bestond al' staat niet in de lijst");
        let nieuw = klant(&conn, &p, "Bakkerij De Vries");
        // Een bankafschrift dat later wordt ingelezen, met een boekdatum van vóór het aanzetten: telt wél.
        betaalde_factuur(&conn, &p, "2026-0001", "2020-01-01T12:00:00Z");
        // Offerte geaccepteerd en meteen gefactureerd, vóór de volgende ronde: telt ook.
        let q = crate::offertes::create(&conn, &p, &crate::offertes::NewQuote {
            relation_id: nieuw.id, title: "Nieuwe website".into(), intro: String::new(), valid_days: 30,
            lines: vec![crate::facturatie::Line { description: "Website".into(), quantity: 1, unit_cents: 50_000, vat_code: "hoog".into() }],
        }).unwrap();
        crate::offertes::set_status(&conn, &p, q.id, crate::offertes::GEACCEPTEERD).unwrap();
        crate::offertes::to_invoice(&conn, &p, q.id).unwrap();
        let runs = check_business(&conn, &p).unwrap();
        let kinds: Vec<&str> = runs.iter().map(|r| r.kind.as_str()).collect();
        assert_eq!(kinds, [FACTUUR_BETAALD, OFFERTE_GEACCEPTEERD, NIEUWE_KLANT], "{runs:?}");
        assert!(runs.iter().all(|r| r.root_id > 0 && r.error.is_none()));
        let w = crate::werk::get(&conn, runs[0].root_id).unwrap();
        assert_eq!(w.agent_id, "facturatie");
        assert!(w.description.contains("2026-0001") && w.description.contains("alleen de tekst van de mail") &&w.description.contains("Verstuur, boek of maak zelf niets"), "{}", w.description);
        assert!(crate::werk::get(&conn, runs[1].root_id).unwrap().description.contains("Maak géén factuur"));
        assert!(!runs.iter().any(|r| r.name.contains("Oude Klant") || r.name.contains(&oud.name)), "geen oude geschiedenis");
        assert!(check_business(&conn, &p).unwrap().is_empty(), "nooit dubbel");
        // Daglimiet: 2 per dag; er is er vandaag al 1 per soort, dus nog 1.
        for n in ["A", "B", "C"] {
            klant(&conn, &p, &format!("Klant {n}"));
        }
        assert_eq!(check_business(&conn, &p).unwrap().len(), 1, "daglimiet");
        // Daglimiet wijzigen houdt het startmoment; uitzetten stopt alles.
        let voor = kind_config(&conn, NIEUWE_KLANT).unwrap().updated_at;
        assert_eq!(set_kind_config(&conn, &p, NIEUWE_KLANT, true, 5).unwrap().updated_at, voor);
        // Noodstop: niets.
        crate::store::set_emergency_stop(&p, true, "test").unwrap();
        assert!(check_business(&conn, &p).unwrap().is_empty(), "noodstop");
        crate::store::set_emergency_stop(&p, false, "test").unwrap();
        set_kind_config(&conn, &p, NIEUWE_KLANT, false, 5).unwrap();
        assert!(check_business(&conn, &p).unwrap().is_empty(), "uit");
        assert!(crate::store::read_log(&p, 80).unwrap().iter().any(|l| l.action == "Factuur betaald: specialist ingezet"));
    }

    /// B355: afgerond gebeurteniswerk als mail klaarzetten, via `propose_mail`, één kaart per werk, niets verstuurd.
    #[test]
    fn b355_mail_klaarzetten_via_goedkeuring() {
        let (_d, p, conn) = setup();
        for k in [FACTUUR_BETAALD, OFFERTE_GEACCEPTEERD, NIEUWE_KLANT] {
            set_kind_config(&conn, &p, k, true, 5).unwrap();
        }
        let nieuw = klant(&conn, &p, "Bakkerij De Vries");
        betaalde_factuur(&conn, &p, "2026-0001", "2026-11-27T12:00:00Z");
        let q = crate::offertes::create(&conn, &p, &crate::offertes::NewQuote {
            relation_id: nieuw.id, title: "Nieuwe website".into(), intro: String::new(), valid_days: 30,
            lines: vec![crate::facturatie::Line { description: "Website".into(), quantity: 1, unit_cents: 50_000, vat_code: "hoog".into() }],
        }).unwrap();
        crate::offertes::set_status(&conn, &p, q.id, crate::offertes::GEACCEPTEERD).unwrap();
        let runs = check_business(&conn, &p).unwrap();
        let (factuur, offerte, relatie) = (runs[0].root_id, runs[1].root_id, runs[2].root_id);
        assert_eq!(runs[2].kind, NIEUWE_KLANT);
        // De opdracht vraagt alleen de mailtekst, zonder uitleg en zonder [haken] tenzij echt onbekend.
        let w = crate::werk::get(&conn, factuur).unwrap();
        assert!(w.description.contains("alleen de tekst van de mail") && w.description.contains("[haken]"), "{}", w.description);
        assert!(w.required_outputs.is_empty(), "een schrijfopdracht zonder gereedschap moet klaar kunnen komen");
        let lijst = mail_werk(&conn, 10).unwrap();
        assert_eq!(lijst.len(), 3);
        assert!(lijst.iter().all(|m| m.state == crate::werk::QUEUED && m.mail_action_id.is_none()));
        let s = crate::store::Settings::default();
        // Werk niet klaar: eerlijke fout.
        assert!(mail_concept(&conn, &s, factuur).unwrap_err().contains("nog niet klaar"));
        let tekst = "Beste klant,\n\nHartelijk dank!\n\nMet vriendelijke groet,\nArnet";
        conn.execute("UPDATE work_items SET state = 'COMPLETED', result = ?1 WHERE id IN (?2, ?3, ?4)", params![format!("  {tekst}\n"), factuur, offerte, relatie]).unwrap();
        // Geen gekoppelde Gmail of Outlook: eerlijke fout.
        assert!(mail_concept(&conn, &s, factuur).unwrap_err().contains("Koppel eerst Gmail of Outlook"));
        crate::apps::set_account(&conn, &p, "google", "ik@gmail.com", "").unwrap();
        // Werk dat niet uit een gebeurtenis komt.
        let los = crate::werk::create_by(&conn, &p, &crate::werk::NewWork {
            agent_id: "facturatie".into(), title: "Los".into(), description: "Iets anders".into(),
            required_outputs: String::new(), acceptance_criteria: String::new(), priority: 2,
        }, "test").unwrap();
        assert!(mail_concept(&conn, &s, los.id).unwrap_err().contains("niet uit een gebeurtenis"));
        // Ontvanger, onderwerp en tekst per soort.
        let c = mail_concept(&conn, &s, factuur).unwrap();
        assert_eq!((c.to.as_str(), c.subject.as_str(), c.body.as_str()), ("info@devries.nl", "Bedankt voor je betaling – factuur 2026-0001", tekst));
        assert_eq!(c.apps, ["google"]);
        let c = mail_concept(&conn, &s, offerte).unwrap();
        assert_eq!((c.to.as_str(), c.subject.as_str()), ("info@voorbeeld.nl", format!("Bevestiging offerte {} – Nieuwe website", q.number).as_str()));
        assert_eq!(mail_concept(&conn, &s, relatie).unwrap().subject, "Welkom als klant");
        let bedrijf = crate::store::Settings { company_name: "Arnet Test BV".into(), ..Default::default() };
        assert_eq!(mail_concept(&conn, &bedrijf, relatie).unwrap().subject, "Welkom bij Arnet Test BV");
        // Geen e-mailadres bij de klant: eerlijke fout.
        conn.execute("UPDATE relations SET email = '' WHERE id = ?1", [nieuw.id]).unwrap();
        assert!(mail_concept(&conn, &s, relatie).unwrap_err().contains("geen e-mailadres"));
        assert!(mail_concept(&conn, &s, offerte).unwrap_err().contains("geen e-mailadres"));
        conn.execute("UPDATE relations SET email = 'info@voorbeeld.nl' WHERE id = ?1", [nieuw.id]).unwrap();
        // [haken] weigert propose_mail (bestaand); dan geen claim, dus later gewoon opnieuw.
        assert!(mail_klaarzetten(&conn, &p, &s, factuur, "google", "info@devries.nl", "Bedankt", "Beste [naam],").unwrap_err().contains("haken"));
        assert!(mail_klaarzetten(&conn, &p, &s, factuur, "microsoft", "info@devries.nl", "Bedankt", "Hoi").unwrap_err().contains("Gmail of Outlook"));
        // Bevestigen met aangepaste tekst: een kaart die wacht op goedkeuring, met precies wat de gebruiker bevestigde.
        let a = mail_klaarzetten(&conn, &p, &s, factuur, "google", "jan@devries.nl", "Dank je wel", "Beste Jan,\n\nDank!").unwrap();
        assert_eq!((a.app.as_str(), a.kind.as_str(), a.status.as_str()), ("google", "mail_versturen", "wacht_op_goedkeuring"));
        assert_eq!((a.payload["to"].as_str(), a.payload["subject"].as_str(), a.payload["body"].as_str()), (Some("jan@devries.nl"), Some("Dank je wel"), Some("Beste Jan,\n\nDank!")));
        assert_eq!(crate::approvals::get(&conn, a.approval_id).unwrap().status, crate::approvals::WACHT);
        // Niet twee lopende kaarten voor hetzelfde werk.
        let e = mail_klaarzetten(&conn, &p, &s, factuur, "google", "jan@devries.nl", "Nog eens", "Hoi").unwrap_err();
        assert!(e.contains("wacht al een mail bij Goedkeuringen"), "{e}");
        assert!(mail_concept(&conn, &s, factuur).unwrap_err().contains("wacht al een mail"));
        let aantal = || -> i64 { conn.query_row("SELECT COUNT(*) FROM app_actions WHERE kind = 'mail_versturen'", [], |r| r.get(0)).unwrap() };
        assert_eq!(aantal(), 1);
        let stand = |work: i64| {
            let m = mail_werk(&conn, 50).unwrap().into_iter().find(|m| m.work_id == work).unwrap();
            (m.mail_action_id, m.mail_status)
        };
        assert_eq!(stand(factuur), (Some(a.id), Some("wacht_op_goedkeuring".to_string())));
        // [haken] in het onderwerp: ook geweigerd.
        assert!(mail_klaarzetten(&conn, &p, &s, offerte, "google", "info@voorbeeld.nl", "Offerte [nummer]", "Hoi").unwrap_err().contains("onderwerp"));
        // Afgewezen: de echte stand, en er mag een nieuwe kaart (er ging niets weg).
        crate::approvals::decide(&conn, &p, a.approval_id, false, "test").unwrap();
        assert_eq!(stand(factuur).1.as_deref(), Some("afgewezen"));
        let c = mail_concept(&conn, &s, factuur).unwrap();
        let b = mail_klaarzetten(&conn, &p, &s, factuur, "google", &c.to, &c.subject, &c.body).unwrap();
        assert_eq!((aantal(), stand(factuur)), (2, (Some(b.id), Some("wacht_op_goedkeuring".to_string()))));
        // Goedgekeurd (nog niet uitgevoerd), bezig, verstuurd of onzeker: geen nieuwe kaart, met een eerlijke uitleg.
        crate::approvals::decide(&conn, &p, b.approval_id, true, "test").unwrap();
        assert_eq!(stand(factuur).1.as_deref(), Some("goedgekeurd"));
        assert!(mail_concept(&conn, &s, factuur).unwrap_err().contains("wordt verstuurd"));
        for (status, melding) in [("bezig", "wordt verstuurd"), ("gedaan", "al verstuurd"), ("onzeker", "misschien verstuurd")] {
            conn.execute("UPDATE app_actions SET status = ?1 WHERE id = ?2", params![status, b.id]).unwrap();
            assert!(mail_concept(&conn, &s, factuur).unwrap_err().contains(melding), "{status}");
            assert_eq!(stand(factuur).1.as_deref(), Some(status));
        }
        // Mislukt: er ging zeker niets weg, dus een nieuwe kaart mag.
        conn.execute("UPDATE app_actions SET status = 'mislukt' WHERE id = ?1", [b.id]).unwrap();
        assert!(mail_concept(&conn, &s, factuur).is_ok());
        // De vastlegging is geen gebeurtenis.
        assert!(recent(&conn, 10).unwrap().iter().all(|r| r.kind != MAIL_KLAARGEZET));
        // Een onderbroken claim (app viel weg) blokkeert niet voor altijd; een verse wel.
        conn.execute("INSERT INTO event_runs (kind, subject, name, root_id, started_at) VALUES (?1, ?2, 'x@y.nl', 0, '2020-01-01T00:00:00Z')", params![MAIL_KLAARGEZET, format!("werk:{offerte}")]).unwrap();
        assert!(mail_concept(&conn, &s, offerte).is_ok());
        conn.execute("INSERT INTO event_runs (kind, subject, name, root_id, started_at) VALUES (?1, ?2, 'x@y.nl', 0, ?3)", params![MAIL_KLAARGEZET, format!("werk:{relatie}"), now()]).unwrap();
        let e = mail_concept(&conn, &s, relatie).unwrap_err();
        assert!(e.contains("wordt al een mail klaargezet"), "{e}");
        assert!(mail_klaarzetten(&conn, &p, &s, offerte, "google", "info@voorbeeld.nl", "Bevestiging", "Beste klant,").is_ok());
        assert!(crate::store::read_log(&p, 80).unwrap().iter().any(|l| l.action == "Mail klaargezet voor goedkeuring"));
        // Een verlopen claim waarna toch een mail aan dezelfde ontvanger klaarstond (de app viel weg ná het klaarzetten):
        // die kaart telt, dus geen tweede.
        conn.execute("DELETE FROM event_runs WHERE kind = ?1 AND subject = ?2", params![MAIL_KLAARGEZET, format!("werk:{relatie}")]).unwrap();
        conn.execute("INSERT INTO event_runs (kind, subject, name, root_id, started_at) VALUES (?1, ?2, 'Welkom@X.nl', 0, '2020-01-01T00:00:00Z')", params![MAIL_KLAARGEZET, format!("werk:{relatie}")]).unwrap();
        let wees = crate::apps_gebruik::propose_mail(&conn, &p, "google", "welkom@x.nl", "Welkom", "Hoi", None).unwrap();
        assert!(mail_concept(&conn, &s, relatie).unwrap_err().contains("wacht al een mail"));
        assert_eq!(stand(relatie).0, Some(wees.id));
    }

    /// B355-review: een "Onderwerp:"-regel bovenaan wordt het onderwerp, Markdown-vet verdwijnt.
    #[test]
    fn b355_mailtekst_zonder_onderwerpregel_en_sterretjes() {
        assert_eq!(
            mailtekst("**Onderwerp:** Fijn dat je betaald hebt\n\nBeste **klant**,\n\nDank!"),
            (Some("Fijn dat je betaald hebt".to_string()), "Beste klant,\n\nDank!".to_string())
        );
        assert_eq!(mailtekst("Subject: Hi\nBeste Jan,"), (Some("Hi".to_string()), "Beste Jan,".to_string()));
        assert_eq!(mailtekst("  Beste Jan,\n\nGroet  "), (None, "Beste Jan,\n\nGroet".to_string()));
        assert_eq!(mailtekst("Onderwerp:\nBeste Jan,"), (None, "Beste Jan,".to_string()));
    }

    /// B355-review: een B348-opdracht (alleen een tekst schrijven, geen gereedschap) komt via de echte takenmotor
    /// klaar met een nagebootst model, en het resultaat wordt de mailtekst.
    #[test]
    fn b355_schrijfopdracht_komt_via_de_takenmotor_klaar() {
        use crate::youtube::tests::server;
        let (_d, p, conn) = setup();
        set_kind_config(&conn, &p, NIEUWE_KLANT, true, 5).unwrap();
        klant(&conn, &p, "Bakkerij De Vries");
        let run = check_business(&conn, &p).unwrap().remove(0);
        let antwoord = serde_json::json!({"actie": "klaar", "resultaat": "Onderwerp: Welkom!\n\nBeste Bakkerij De Vries,\n\nWelkom als klant.\n\nGroet", "bewijs": []});
        let (url, _) = server(vec![(
            "200 OK",
            vec![("Content-Type", "application/json".to_string())],
            serde_json::json!({"response": antwoord.to_string(), "prompt_eval_count": 10, "eval_count": 5}).to_string(),
        )]);
        let s = crate::store::Settings { ai_provider: "ollama".into(), ai_model: "test".into(), ollama_url: url, ..Default::default() };
        crate::werk::step(&conn, &p, &s, &crate::ai::Endpoints::default()).unwrap();
        let w = crate::werk::get(&conn, run.root_id).unwrap();
        assert_eq!(w.state, crate::werk::COMPLETED, "{:?}", crate::werk::steps(&conn, w.id).unwrap());
        assert!(crate::werk::steps(&conn, w.id).unwrap().iter().any(|x| x.output == crate::werk::UNCHECKED), "eerlijk: niet nagekeken");
        crate::apps::set_account(&conn, &p, "google", "ik@gmail.com", "").unwrap();
        let c = mail_concept(&conn, &s, run.root_id).unwrap();
        assert_eq!((c.subject.as_str(), c.body.as_str()), ("Welkom!", "Beste Bakkerij De Vries,\n\nWelkom als klant.\n\nGroet"));
    }

    #[test]
    fn b348_gearchiveerde_specialist_krijgt_geen_werk() {
        let (_d, p, conn) = setup();
        conn.execute("UPDATE agents SET status = 'gearchiveerd' WHERE id IN ('klantenservice', 'marketing', 'assistent')", []).unwrap();
        assert_eq!(kind_config(&conn, NIEUWE_KLANT).unwrap().agent, "");
        assert!(set_kind_config(&conn, &p, NIEUWE_KLANT, true, 2).is_err());
    }

    #[test]
    fn standaard_uit_en_nooit_dubbel() {
        let (_d, p, conn) = setup();
        shop(&conn);
        assert_eq!(crate::aanvullen::suggestions(&conn).unwrap().len(), 2);
        // Standaard uit: niets gestart.
        assert!(!config(&conn).unwrap().enabled);
        assert!(check_low_stock(&conn, &p).unwrap().is_empty());
        assert!(set_config(&conn, &p, true, 0).is_err());
        set_config(&conn, &p, true, 1).unwrap();
        // Hooguit 1 per dag.
        let first = check_low_stock(&conn, &p).unwrap();
        assert_eq!(first.len(), 1);
        let root = crate::werk::get(&conn, first[0].root_id).unwrap();
        assert_eq!(root.agent_id, "ceo");
        assert!(root.description.contains("raakt bijna op") && root.description.contains("bijbestellen") && root.description.contains("geen hoger voorraadaantal"), "{}", root.description);
        assert!(check_low_stock(&conn, &p).unwrap().is_empty(), "daglimiet");
        // Ruimere limiet: alleen het andere product, het eerste niet opnieuw (nooit dubbel binnen 7 dagen).
        set_config(&conn, &p, true, 5).unwrap();
        let second = check_low_stock(&conn, &p).unwrap();
        assert_eq!(second.len(), 1);
        assert_ne!(second[0].subject, first[0].subject);
        assert!(check_low_stock(&conn, &p).unwrap().is_empty());
        assert_eq!(recent(&conn, 10).unwrap().len(), 2);
        // Na 7 dagen mag hetzelfde product weer.
        conn.execute("UPDATE event_runs SET started_at = '2020-01-01T00:00:00Z'", []).unwrap();
        assert_eq!(check_low_stock(&conn, &p).unwrap().len(), 2);
    }

    #[test]
    fn lange_naam_start_wel_en_een_fout_blokkeert_de_rest_niet() {
        let (_d, p, conn) = setup();
        // Een gewone lange naam: de stappentitels worden ingekort, de werkstroom start wel.
        let long = "Bamboe telefoonhoes voor iPhone 15 Pro Max - Donkergroen - met MagSafe";
        // Een onmogelijke naam (langer dan een omschrijving mag): kan niet starten.
        let huge = "x".repeat(2_100);
        shop_named(&conn, [huge.as_str(), long]);
        set_config(&conn, &p, true, 5).unwrap();
        let runs = check_low_stock(&conn, &p).unwrap();
        assert_eq!(runs.len(), 2, "{runs:?}");
        let failed = runs.iter().find(|r| r.root_id == 0).expect("één kon niet starten");
        assert!(failed.error.as_deref().is_some_and(|e| !e.is_empty()));
        let ok = runs.iter().find(|r| r.root_id > 0).expect("het andere product startte toch");
        assert_eq!(ok.name, long);
        // Geen herhaling elke ronde: het mislukte product telt als geprobeerd.
        assert!(check_low_stock(&conn, &p).unwrap().is_empty());
        // Uitzetten lukt altijd, ook met een ongeldig aantal.
        let c = set_config(&conn, &p, false, 0).unwrap();
        assert_eq!((c.enabled, c.max_per_day), (false, 5));
    }

    #[test]
    fn pauze_en_noodstop_starten_niets() {
        let (_d, p, conn) = setup();
        shop(&conn);
        set_config(&conn, &p, true, 5).unwrap();
        crate::bedrijfsacties::set_paused(&conn, &p, true).unwrap();
        assert!(check_low_stock(&conn, &p).unwrap().is_empty(), "pauze");
        crate::bedrijfsacties::set_paused(&conn, &p, false).unwrap();
        crate::store::set_emergency_stop(&p, true, "test").unwrap();
        assert!(check_low_stock(&conn, &p).unwrap().is_empty(), "noodstop");
        crate::store::set_emergency_stop(&p, false, "test").unwrap();
        assert_eq!(check_low_stock(&conn, &p).unwrap().len(), 2);
    }

    #[test]
    fn b401_extra_gebeurtenissen_standaard_uit_en_veilig() {
        let (_d, p, conn) = setup();
        // Bestaande geschiedenis vóór aanzetten mag niet afgaan.
        let oud = crate::facturatie::create_concept(&conn, &p, &crate::facturatie::NewInvoice {
            customer_vat_id: String::new(), customer_name: "Oude Debiteur".into(), customer_email: "oud@voorbeeld.nl".into(),
            customer_address: String::new(), notes: String::new(),
            lines: vec![crate::facturatie::Line { description: "Werk".into(), quantity: 1, unit_cents: 5_000, vat_code: "hoog".into() }],
        }).unwrap();
        conn.execute("UPDATE invoices SET status = 'verstuurd', number = '2025-001', due_date = '2025-01-01' WHERE id = ?1", [oud.id]).unwrap();

        assert_eq!(kind_configs(&conn).unwrap().len(), 6);
        assert!(check_business(&conn, &p).unwrap().is_empty(), "standaard staan alle 6 gebeurtenissen uit");

        for k in [FACTUUR_TE_LAAT, PRODUCT_UITVERKOCHT, BESTELLING_GEANNULEERD] {
            set_kind_config(&conn, &p, k, true, 3).unwrap();
        }
        assert!(check_business(&conn, &p).unwrap().is_empty(), "oude verlopen factuur van vóór aanzetten telt niet mee");

        // Nieuwe te late factuur + uitverkocht actief product + geannuleerde bestelling → 3 conceptopdrachten, nooit dubbel.
        let nieuw = crate::facturatie::create_concept(&conn, &p, &crate::facturatie::NewInvoice {
            customer_vat_id: String::new(), customer_name: "Klant Jansen".into(), customer_email: "jansen@voorbeeld.nl".into(),
            customer_address: String::new(), notes: String::new(),
            lines: vec![crate::facturatie::Line { description: "Abonnement".into(), quantity: 1, unit_cents: 12_000, vat_code: "hoog".into() }],
        }).unwrap();
        conn.execute("UPDATE invoices SET status = 'verstuurd', number = '2026-009', due_date = '2025-06-01' WHERE id = ?1", [nieuw.id]).unwrap();
        conn.execute(
            "INSERT INTO shopify_products (id, title, status, inventory, tracks_inventory, price_cents) VALUES ('gid://shopify/Product/99', 'Bamboe Bekerset', 'ACTIVE', 0, 1, 2495)",
            [],
        ).unwrap();
        conn.execute(
            "INSERT INTO shopify_orders (id, name, created_at, day, financial_status, cancelled, total_cents) VALUES ('ord-99', '#1099', ?1, ?2, 'REFUNDED', 1, 4990)",
            params![now(), crate::db::today()],
        ).unwrap();

        let runs = check_business(&conn, &p).unwrap();
        assert_eq!(runs.len(), 3, "{runs:?}");
        assert!(runs.iter().any(|r| r.kind == FACTUUR_TE_LAAT && r.name.contains("2026-009")));
        assert!(runs.iter().any(|r| r.kind == PRODUCT_UITVERKOCHT && r.name.contains("Bamboe Bekerset")));
        assert!(runs.iter().any(|r| r.kind == BESTELLING_GEANNULEERD && r.name.contains("#1099")));
        assert!(check_business(&conn, &p).unwrap().is_empty(), "niet twee keer voor hetzelfde onderwerp");

        // "Dit deed ik zelf" toont vandaag alle 3 gestarte gebeurtenissen met reden.
        let summary = self_done_today(&conn, &p).unwrap();
        assert_eq!(summary.items.len(), 3, "{summary:?}");
        let text = self_done_text(&summary, false);
        assert!(text.contains("Dit deed ARNET vandaag zelf") && text.contains("Factuur te laat") && text.contains("Product uitverkocht") && text.contains("Bestelling geannuleerd"), "{text}");
    }

    #[test]
    fn b401_herkent_dit_deed_ik_zelf_vragen() {
        assert!(vraagt_dit_deed_ik_zelf("Wat deed je zelf vandaag?"));
        assert!(vraagt_dit_deed_ik_zelf("dit deed ik zelf"));
        assert!(vraagt_dit_deed_ik_zelf("Wat deden de routines vandaag?"));
        assert!(vraagt_dit_deed_ik_zelf("What did you do automatically today?"));
        assert!(!vraagt_dit_deed_ik_zelf("Wat is mijn omzet vandaag?"));
    }

    #[test]
    fn b407_suggest_events_detects_real_signals_and_respects_dismiss_and_stop() {
        let (_d, p, conn) = setup();
        // Lege database → geen verzonnen voorstellen.
        assert!(suggest_events(&conn, &p).unwrap().is_empty());

        // Echte vervallen factuur + actief uitverkocht product → twee concrete voorstellen.
        let inv = crate::facturatie::create_concept(&conn, &p, &crate::facturatie::NewInvoice {
            customer_vat_id: String::new(), customer_name: "Klant Bakker".into(), customer_email: "bakker@voorbeeld.nl".into(),
            customer_address: String::new(), notes: String::new(),
            lines: vec![crate::facturatie::Line { description: "Dienst".into(), quantity: 1, unit_cents: 8_000, vat_code: "hoog".into() }],
        }).unwrap();
        conn.execute("UPDATE invoices SET status = 'verstuurd', number = '2026-044', due_date = '2025-02-01' WHERE id = ?1", [inv.id]).unwrap();
        conn.execute(
            "INSERT INTO shopify_products (id, title, status, inventory, tracks_inventory, price_cents) VALUES ('gid://shopify/Product/404', 'Koffiemok', 'ACTIVE', 0, 1, 1495)",
            [],
        ).unwrap();

        let sugs = suggest_events(&conn, &p).unwrap();
        assert_eq!(sugs.len(), 2, "{sugs:?}");
        assert!(sugs.iter().any(|s| s.kind == FACTUUR_TE_LAAT && s.what_it_does.contains("zonder jouw goedkeuring")));
        assert!(sugs.iter().any(|s| s.kind == PRODUCT_UITVERKOCHT));

        // Eén voorstel negeren → komt niet meer terug; de andere blijft wel.
        crate::planner::dismiss_suggestion(&p, "event:factuur_te_laat").unwrap();
        let after = suggest_events(&conn, &p).unwrap();
        assert_eq!(after.len(), 1);
        assert_eq!(after[0].kind, PRODUCT_UITVERKOCHT);

        // Noodstop aan → altijd leeg.
        crate::store::set_emergency_stop(&p, true, "test").unwrap();
        assert!(suggest_events(&conn, &p).unwrap().is_empty());
    }

    #[test]
    fn b407_propose_ready_mail_bundle_queues_approvals_and_never_sends() {
        let (_d, p, conn) = setup();
        set_kind_config(&conn, &p, FACTUUR_BETAALD, true, 5).unwrap();
        set_kind_config(&conn, &p, FACTUUR_TE_LAAT, true, 5).unwrap();
        crate::apps::set_account(&conn, &p, "google", "ik@gmail.com", "").unwrap();

        betaalde_factuur(&conn, &p, "2026-101", "2026-12-01T10:00:00Z");
        let laat = crate::facturatie::create_concept(&conn, &p, &crate::facturatie::NewInvoice {
            customer_vat_id: String::new(), customer_name: "Klant Vos".into(), customer_email: "vos@voorbeeld.nl".into(),
            customer_address: String::new(), notes: String::new(),
            lines: vec![crate::facturatie::Line { description: "Hosting".into(), quantity: 1, unit_cents: 9_900, vat_code: "hoog".into() }],
        }).unwrap();
        conn.execute("UPDATE invoices SET status = 'verstuurd', number = '2026-102', due_date = '2025-01-15' WHERE id = ?1", [laat.id]).unwrap();

        let runs = check_business(&conn, &p).unwrap();
        assert_eq!(runs.len(), 2);
        for r in &runs {
            conn.execute(
                "UPDATE work_items SET state = 'COMPLETED', result = 'Beste klant,\n\nHierbij een korte update.\n\nMet vriendelijke groet,\nArnet' WHERE id = ?1",
                [r.root_id],
            ).unwrap();
        }
        let s = crate::store::Settings::default();
        let bundle = propose_ready_mail_bundle(&conn, &p, &s, None).unwrap();
        assert_eq!(bundle.queued, 2, "{bundle:?}");
        assert!(bundle.skipped.is_empty());
        // Tweede keer bundelen maakt geen dubbele goedkeuringskaarten.
        let second = propose_ready_mail_bundle(&conn, &p, &s, None).unwrap();
        assert_eq!(second.queued, 0);
        // Alles wacht op goedkeuring, niets verstuurd.
        let waiting: i64 = conn.query_row("SELECT COUNT(*) FROM app_actions WHERE kind = 'mail_versturen' AND status = 'wacht_op_goedkeuring'", [], |r| r.get(0)).unwrap();
        assert_eq!(waiting, 2);
    }
}
