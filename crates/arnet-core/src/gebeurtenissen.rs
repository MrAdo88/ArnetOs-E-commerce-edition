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
    let mut stmt = conn.prepare("SELECT id, kind, subject, name, root_id, started_at, error FROM event_runs WHERE root_id >= 0 ORDER BY id DESC LIMIT ?1").map_err(err)?;
    let rows = stmt
        .query_map([limit as i64], |r| Ok(EventRun { id: r.get(0)?, kind: r.get(1)?, subject: r.get(2)?, name: r.get(3)?, root_id: r.get(4)?, started_at: r.get(5)?, error: r.get(6)? }))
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
// specialist klaargezet: een concepttekst die de gebruiker bij Taken leest en zelf verstuurt. Niets gaat naar buiten.
// Wat er bij het aanzetten al was (betaalde facturen, geaccepteerde offertes, klanten), wordt dan als "bestond al"
// vastgelegd (`root_id` = -1), zodat een later ingelezen bankafschrift met een oudere boekdatum wél telt.

pub const FACTUUR_BETAALD: &str = "factuur_betaald";
pub const OFFERTE_GEACCEPTEERD: &str = "offerte_geaccepteerd";
pub const NIEUWE_KLANT: &str = "nieuwe_klant";
/// De zakelijke gebeurtenissen (naast lage voorraad), met de naam voor mensen.
pub const ZAKELIJK: [(&str, &str); 3] =
    [(FACTUUR_BETAALD, "Factuur betaald"), (OFFERTE_GEACCEPTEERD, "Offerte geaccepteerd"), (NIEUWE_KLANT, "Nieuwe klant in Relaties")];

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
        FACTUUR_BETAALD => &["facturatie", "klantenservice", "assistent"],
        OFFERTE_GEACCEPTEERD => &["facturatie", "assistent"],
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
    let sql = match kind {
        FACTUUR_BETAALD => "SELECT 'factuur:' || id, customer_name FROM invoices WHERE status = 'betaald' ORDER BY id",
        OFFERTE_GEACCEPTEERD => "SELECT 'offerte:' || id, number FROM quotes WHERE status IN ('geaccepteerd', 'gefactureerd') ORDER BY id",
        NIEUWE_KLANT => "SELECT 'relatie:' || id, name FROM relations WHERE kind IN ('klant', 'beide') AND archived = 0 ORDER BY id",
        other => return Err(format!("Onbekende gebeurtenis: {other}")),
    };
    let mut stmt = conn.prepare(sql).map_err(err)?;
    let rows = stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?))).map_err(err)?;
    rows.collect::<Result<_, _>>().map_err(err)
}

/// Eén gebeurtenis die werk kan starten: (onderwerp, naam voor mensen, opdrachttekst).
type Kandidaat = (String, String, String);

/// De onderwerpen die nog niet in `event_runs` staan (nieuw sinds het aanzetten), met hun opdracht.
fn kandidaten(conn: &Connection, kind: &str) -> Result<Vec<Kandidaat>, String> {
    let gezien = |subject: &str| -> Result<bool, String> {
        conn.query_row("SELECT EXISTS (SELECT 1 FROM event_runs WHERE kind = ?1 AND subject = ?2)", params![kind, subject], |r| r.get(0)).map_err(err)
    };
    let mut out = Vec::new();
    for (subject, _) in onderwerpen(conn, kind)? {
        if gezien(&subject)? {
            continue;
        }
        let id: i64 = subject.split(':').nth(1).and_then(|x| x.parse().ok()).ok_or("onderwerp zonder nummer")?;
        out.push(match kind {
            FACTUUR_BETAALD => {
                let f = crate::facturatie::get(conn, id)?;
                let nummer = f.number.clone().unwrap_or_else(|| format!("#{id}"));
                (
                    subject,
                    format!("Factuur {nummer} van {} betaald", f.customer_name),
                    format!(
                        "Factuur {nummer} van {} ({}) is betaald. Schrijf een korte, persoonlijke bedankmail als concepttekst in je \
resultaat. Verstuur, boek of maak zelf niets; de gebruiker leest het concept bij Taken en verstuurt het zelf.",
                        f.customer_name,
                        crate::db::euro(f.totals.total_cents)
                    ),
                )
            }
            OFFERTE_GEACCEPTEERD => {
                let q = crate::offertes::get(conn, id)?;
                (
                    subject,
                    format!("Offerte {} van {} geaccepteerd", q.number, q.relation_name),
                    format!(
                        "Offerte {} ({}) voor {} is geaccepteerd. Zet op een rij wat er nu moet gebeuren (planning, wat de klant nog \
moet aanleveren) en schrijf een bevestigingsmail als concepttekst in je resultaat. Maak géén factuur of conceptfactuur: dat doet \
de gebruiker zelf bij Offertes → Factuur maken. Verstuur niets.",
                        q.number, q.title, q.relation_name
                    ),
                )
            }
            _ => {
                let name: String = conn.query_row("SELECT name FROM relations WHERE id = ?1", [id], |r| r.get(0)).map_err(err)?;
                (
                    subject,
                    format!("Nieuwe klant {name}"),
                    format!("{name} is nieuw als klant in Relaties. Schrijf een korte welkomstmail als concepttekst in je resultaat. Verstuur niets; de gebruiker leest het concept bij Taken en verstuurt het zelf."),
                )
            }
        });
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
                required_outputs: "een concepttekst in het resultaat (niets versturen of aanmaken)".into(),
                acceptance_criteria: String::new(),
                priority: 2,
            };
            match crate::werk::create_by(conn, paths, &work, ACTOR) {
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
        assert!(w.description.contains("2026-0001") && w.description.contains("concepttekst") && w.description.contains("Verstuur, boek of maak zelf niets"), "{}", w.description);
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
}
