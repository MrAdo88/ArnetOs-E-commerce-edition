//! FinOps C3: verified per-generation OpenRouter metering, never trusted user-entered invoices.
//! We fetch a generation record from a fixed, authenticated HTTPS endpoint, match the
//! exact provider generation id and model, and preserve the source USD amount. No FX
//! assumptions or automatic refund of uncertain spend. The operator explicitly confirms
//! a documented USD→EUR conversion before mutating any EUR spending totals.

use crate::db::err;
use crate::secrets;
use crate::store::{now, Paths};
use rusqlite::{params, Connection, OptionalExtension, TransactionBehavior};
use serde::Serialize;
use serde_json::Value;
use std::io::Read;
use std::time::Duration;

const OPENROUTER_GENERATION: &str = "https://openrouter.ai/api/v1/generation";
const MAX_BODY: u64 = 256_000;

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct ReconcileCandidate {
    pub reservation_id: i64,
    pub agent_id: String,
    pub day: String,
    pub model: String,
    pub reservation_status: String,
    pub provider_request_id: String,
    pub reserved_millicents: Option<i64>,
    pub receipt_status: Option<String>,
    pub billed_microusd: Option<i64>,
    pub verified_at: Option<String>,
    pub settled_eur_millicents: Option<i64>,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct VerifiedReceipt {
    pub reservation_id: i64,
    pub provider: String,
    pub provider_request_id: String,
    pub model: String,
    pub billed_microusd: i64,
    pub prompt_tokens: i64,
    pub completion_tokens: i64,
    pub verified_at: String,
    pub source: String,
    pub status: String,
    pub fx_eur_per_usd_ppm: Option<i64>,
    pub fx_source: Option<String>,
    pub settled_eur_millicents: Option<i64>,
    pub settled_at: Option<String>,
    pub settled_by: Option<String>,
}

#[derive(Clone, Debug)]
struct Statement {
    request_id: String,
    model: String,
    billed_microusd: i64,
    prompt_tokens: i64,
    completion_tokens: i64,
}

pub fn candidates(conn: &Connection) -> Result<Vec<ReconcileCandidate>, String> {
    let mut stmt = conn.prepare(
        "SELECT r.id, r.agent_id, r.day, r.model, r.status, l.request_id,
                r.reserved_millicents, f.status, f.billed_microusd, f.verified_at,
                f.settled_eur_millicents
         FROM ai_budget_reservations r
         JOIN ai_finops_request_links l ON l.reservation_id = r.id
         LEFT JOIN ai_finops_receipts f ON f.reservation_id = r.id
         WHERE r.provider = 'openrouter' ORDER BY r.id DESC LIMIT 100",
    ).map_err(err)?;
    let rows = stmt.query_map([], |r| Ok(ReconcileCandidate {
        reservation_id: r.get(0)?,
        agent_id: r.get(1)?,
        day: r.get(2)?,
        model: r.get(3)?,
        reservation_status: r.get(4)?,
        provider_request_id: r.get(5)?,
        reserved_millicents: r.get(6)?,
        receipt_status: r.get(7)?,
        billed_microusd: r.get(8)?,
        verified_at: r.get(9)?,
        settled_eur_millicents: r.get(10)?,
    })).map_err(err)?;
    rows.collect::<Result<Vec<_>, _>>().map_err(err)
}

fn stored_receipt(conn: &Connection, id: i64) -> Result<Option<VerifiedReceipt>, String> {
    conn.query_row(
        "SELECT reservation_id, provider, request_id, model, billed_microusd, prompt_tokens,
                completion_tokens, verified_at, source, status, fx_eur_per_usd_ppm,
                fx_source, settled_eur_millicents, settled_at, settled_by
         FROM ai_finops_receipts WHERE reservation_id = ?1",
        [id], |r| Ok(VerifiedReceipt {
            reservation_id: r.get(0)?,
            provider: r.get(1)?,
            provider_request_id: r.get(2)?,
            model: r.get(3)?,
            billed_microusd: r.get(4)?,
            prompt_tokens: r.get(5)?,
            completion_tokens: r.get(6)?,
            verified_at: r.get(7)?,
            source: r.get(8)?,
            status: r.get(9)?,
            fx_eur_per_usd_ppm: r.get(10)?,
            fx_source: r.get(11)?,
            settled_eur_millicents: r.get(12)?,
            settled_at: r.get(13)?,
            settled_by: r.get(14)?,
        }),
    ).optional().map_err(err)
}

fn linked_request(conn: &Connection, id: i64) -> Result<(String, String), String> {
    conn.query_row(
        "SELECT l.request_id, r.model FROM ai_finops_request_links l
         JOIN ai_budget_reservations r ON r.id = l.reservation_id
         WHERE l.reservation_id = ?1 AND r.provider = 'openrouter' AND l.provider = 'openrouter'",
        [id], |r| Ok((r.get(0)?, r.get(1)?)),
    ).optional().map_err(err)?
        .ok_or_else(|| "Geen gekoppelde OpenRouter-generatie gevonden; automatische verificatie onmogelijk".into())
}

fn unique_generation(conn: &Connection, id: i64, generation: &str) -> Result<(), String> {
    let occurrences: i64 = conn.query_row(
        "SELECT COUNT(*) FROM ai_finops_request_links
         WHERE provider = 'openrouter' AND request_id = ?1",
        [generation], |r| r.get(0),
    ).map_err(err)?;
    let owner: Option<i64> = conn.query_row(
        "SELECT reservation_id FROM ai_finops_request_links
         WHERE provider = 'openrouter' AND request_id = ?1 AND reservation_id = ?2",
        params![generation, id], |r| r.get(0),
    ).optional().map_err(err)?;
    if occurrences != 1 || owner != Some(id) {
        return Err("OpenRouter-generatie-ID is dubbel of niet uniek gekoppeld; geen automatische afrekening".into());
    }
    Ok(())
}

/// USD amount is parsed from the authoritative provider response, never from UI input.
/// Rounded *up* to whole USD micro-units; hidden tax/other invoices are still possible.
fn parse_statement(data: &Value, expected_id: &str, expected_model: &str) -> Result<Statement, String> {
    let item = &data["data"];
    if item["id"].as_str() != Some(expected_id) {
        return Err("Providerantwoord bevat een ander generatie-ID".into());
    }
    if item["model"].as_str() != Some(expected_model) {
        return Err("Providerantwoord noemt een ander model; handmatige factuurcontrole noodzakelijk".into());
    }
    if item["is_byok"].as_bool() != Some(false) {
        return Err("BYOK of onbekende externe facturering: geen automatische providerafstemming".into());
    }
    let dollars = item["total_cost"].as_f64().or_else(|| {
        item["total_cost"].as_str().and_then(|s| s.parse::<f64>().ok())
    }).ok_or("Providerkosten zijn niet numeriek")?;
    if !dollars.is_finite() || !(0.0..=1_000_000.0).contains(&dollars) {
        return Err("Providerkosten zijn ongeldig".into());
    }
    let tokens = |native: &str, fallback: &str| -> Result<i64, String> {
        let amount = item[native].as_u64().or_else(|| item[fallback].as_u64())
            .ok_or("Provider meldt geen betrouwbaar tokenverbruik")?;
        i64::try_from(amount).map_err(|_| "Provider meldt te veel tokens".into())
    };
    Ok(Statement {
        request_id: expected_id.to_string(),
        model: expected_model.to_string(),
        billed_microusd: (dollars * 1_000_000.0).ceil() as i64,
        prompt_tokens: tokens("native_tokens_prompt", "tokens_prompt")?,
        completion_tokens: tokens("native_tokens_completion", "tokens_completion")?,
    })
}

/// Fixed endpoint, private key only from OS keyring, no redirects or paid inference.
/// Never transmit prompt text or accept user-supplied URLs.
fn provider_statement(generation: &str, model: &str) -> Result<Statement, String> {
    if generation.len() < 4 || generation.len() > 150
        || !generation.bytes().all(|b| b.is_ascii_alphanumeric() || b"._:-".contains(&b)) {
        return Err("Ongeldig provider-generatie-ID".into());
    }
    let key = secrets::get("openrouter_api_key")?
        .ok_or("Voor verificatie is de bestaande OpenRouter API-sleutel nodig")?;
    let url = format!("{OPENROUTER_GENERATION}?id={generation}");
    let response = crate::http::agent_with(|b| b.timeout(Duration::from_secs(15)).redirects(0))
        .get(&url).set("Authorization", &format!("Bearer {key}"))
        .set("Accept", "application/json")
        .call().map_err(|_| "OpenRouter kon de generatie niet controleren; reservering blijft staan")?;
    let mut buf = Vec::new();
    response.into_reader().take(MAX_BODY + 1).read_to_end(&mut buf)
        .map_err(|_| "Providerantwoord kon niet worden gelezen")?;
    if buf.len() as u64 > MAX_BODY {
        return Err("Providerantwoord is te groot".into());
    }
    let payload: Value = serde_json::from_slice(&buf)
        .map_err(|_| "Providerantwoord is geen geldige JSON")?;
    parse_statement(&payload, generation, model)
}

/// Phase C3a: authenticated per-generation evidence. This intentionally does not
/// modify EUR spending, settle uncertain rows or invent an FX rate.
fn save_statement(conn: &Connection, id: i64, data: &Statement) -> Result<VerifiedReceipt, String> {
    let tx = rusqlite::Transaction::new_unchecked(conn, TransactionBehavior::Immediate).map_err(err)?;
    let (generation, model) = linked_request(&tx, id)?;
    unique_generation(&tx, id, &generation)?;
    if generation != data.request_id || model != data.model {
        return Err("Ontvangen providerbewijs hoort bij een ander verzoek/model".into());
    }
    tx.execute(
        "INSERT INTO ai_finops_receipts
         (reservation_id, provider, request_id, model, billed_microusd, prompt_tokens,
          completion_tokens, verified_at, source, status)
         VALUES (?1, 'openrouter', ?2, ?3, ?4, ?5, ?6, ?7, ?8, 'verified_usd')
         ON CONFLICT(reservation_id) DO NOTHING",
        params![id, generation, model, data.billed_microusd, data.prompt_tokens,
            data.completion_tokens, now(), OPENROUTER_GENERATION],
    ).map_err(err)?;
    let saved = stored_receipt(&tx, id)?.ok_or("Providerbewijs kon niet worden opgeslagen")?;
    if saved.provider_request_id != data.request_id || saved.model != data.model
        || saved.billed_microusd != data.billed_microusd
        || saved.prompt_tokens != data.prompt_tokens || saved.completion_tokens != data.completion_tokens {
        return Err("Providerbewijs is na eerdere verificatie veranderd; afwijking moet worden onderzocht".into());
    }
    tx.commit().map_err(err)?;
    Ok(saved)
}

pub fn verify_openrouter(conn: &Connection, id: i64) -> Result<VerifiedReceipt, String> {
    if id <= 0 { return Err("Ongeldig reserveringsnummer".into()); }
    if let Some(receipt) = stored_receipt(conn, id)? {
        return Ok(receipt); // immutable snapshot; never overwrite a previously verified receipt
    }
    let (generation, model) = linked_request(conn, id)?;
    unique_generation(conn, id, &generation)?;
    let data = provider_statement(&generation, &model)?;
    save_statement(conn, id, &data)
}

/// C3b: a human-approved, documented EUR conversion of the independently
/// retrieved USD provider amount. No UI value can override the provider USD amount.
pub fn approve_eur_conversion(
    conn: &Connection, _paths: &Paths, id: i64, fx_eur_per_usd_ppm: i64,
    fx_source: &str, by: &str,
) -> Result<VerifiedReceipt, String> {
    if by != crate::agentconfig::USER {
        return Err("Alleen de gebruiker mag een providerafrekening bevestigen".into());
    }
    if !(100_000..=3_000_000).contains(&fx_eur_per_usd_ppm) {
        return Err("Vul een controleerbare EUR-per-USD koers in (0,1–3,0)".into());
    }
    let source = fx_source.trim();
    if !(8..=180).contains(&source.len()) || source.chars().any(char::is_control) {
        return Err("Vermeld een controleerbare wisselkoersbron en datum (8–180 tekens)".into());
    }
    let tx = rusqlite::Transaction::new_unchecked(conn, TransactionBehavior::Immediate).map_err(err)?;
    let receipt = stored_receipt(&tx, id)?.ok_or("Er is geen geverifieerd providerbewijs; niets vrijgeven")?;
    if receipt.status == "settled_eur" {
        return Ok(receipt); // idempotent: no duplicate usage row or charge
    }
    let (generation, model) = linked_request(&tx, id)?;
    unique_generation(&tx, id, &generation)?;
    if receipt.provider_request_id != generation || receipt.model != model {
        return Err("Providerbewijs komt niet overeen met het ARNET-verzoek".into());
    }
    // 1 USD micro-unit = 1e-6 USD, fx is EUR/USD in parts-per-million.
    // EUR milli-cents = ceil(microusd * fx_ppm / 1e9).
    let numerator = i128::from(receipt.billed_microusd) * i128::from(fx_eur_per_usd_ppm);
    let amount = i64::try_from((numerator / 1_000_000_000) + i128::from(numerator % 1_000_000_000 != 0))
        .map_err(|_| "Omrekening levert een te hoog bedrag op")?;
    let (agent, day, provider, old_status, prior_usage): (String, String, String, String, Option<i64>) = tx.query_row(
        "SELECT agent_id, day, provider, status, settled_usage_id
         FROM ai_budget_reservations WHERE id = ?1",
        [id], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?)),
    ).map_err(err)?;
    if provider != "openrouter" { return Err("Onjuiste AI-provider voor dit bewijs".into()); }
    let link_kind: String = tx.query_row(
        "SELECT kind FROM ai_finops_request_links WHERE reservation_id = ?1",
        [id], |r| r.get(0),
    ).map_err(err)?;
    let usage_id = if let Some(existing) = prior_usage {
        let affected = tx.execute(
            "UPDATE ai_usage SET input_tokens = ?1, output_tokens = ?2, cost_millicents = ?3
             WHERE id = ?4 AND agent_id = ?5 AND provider = 'openrouter'",
            params![receipt.prompt_tokens, receipt.completion_tokens, amount, existing, agent],
        ).map_err(err)?;
        if affected != 1 { return Err("Eerdere AI-verbruiksregel kon niet veilig worden bijgewerkt".into()); }
        existing
    } else {
        if !matches!(old_status.as_str(), "pending" | "uncertain") {
            return Err("Reservering heeft een ongeldige afrekenstatus".into());
        }
        tx.execute(
            "INSERT INTO ai_usage
             (agent_id, day, created_at, provider, model, input_tokens, output_tokens, cost_millicents, kind)
             VALUES (?1, ?2, ?3, 'openrouter', ?4, ?5, ?6, ?7, ?8)",
            params![agent, day, now(), model, receipt.prompt_tokens,
                receipt.completion_tokens, amount, link_kind],
        ).map_err(err)?;
        tx.last_insert_rowid()
    };
    let updated = tx.execute(
        "UPDATE ai_budget_reservations
         SET status = 'settled', settled_usage_id = ?1
         WHERE id = ?2 AND status IN ('pending', 'uncertain', 'settled')",
        params![usage_id, id],
    ).map_err(err)?;
    if updated != 1 { return Err("Reservering kon niet veilig worden afgesloten".into()); }
    let changed = tx.execute(
        "UPDATE ai_finops_receipts
         SET status = 'settled_eur', fx_eur_per_usd_ppm = ?1, fx_source = ?2,
             settled_eur_millicents = ?3, settled_at = ?4, settled_by = ?5
         WHERE reservation_id = ?6 AND status = 'verified_usd'",
        params![fx_eur_per_usd_ppm, source, amount, now(), by, id],
    ).map_err(err)?;
    if changed != 1 { return Err("Providerbewijs is al door een ander proces afgehandeld".into()); }
    let result = stored_receipt(&tx, id)?.ok_or("Afrekening niet gevonden")?;
    tx.commit().map_err(err)?;
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::today;
    use crate::store::Paths;
    use std::fs;

    fn setup() -> (tempfile::TempDir, Paths, Connection) {
        let tmp = tempfile::tempdir().unwrap();
        let paths = Paths { config_dir: tmp.path().join("config"), data_dir: tmp.path().join("data") };
        fs::create_dir_all(&paths.data_dir).unwrap();
        let conn = crate::db::open(&paths).unwrap();
        (tmp, paths, conn)
    }

    fn linked(conn: &Connection, id: i64, model: &str, state: &str, usage_id: Option<i64>) {
        conn.execute(
            "INSERT INTO ai_budget_reservations (id, agent_id, day, created_at, provider, model,
                reserved_tokens, reserved_millicents, status, settled_usage_id)
             VALUES (?1, 'ceo', ?2, ?3, 'openrouter', ?4, 1000, 800, ?5, ?6)",
            params![id, today(), now(), model, state, usage_id],
        ).unwrap();
        conn.execute(
            "INSERT INTO ai_finops_request_links (reservation_id, provider, request_id, kind, recorded_at)
             VALUES (?1, 'openrouter', ?2, 'test', ?3)",
            params![id, format!("gen-{id}"), now()],
        ).unwrap();
    }

    fn evidence(id: i64, amount: f64) -> Statement {
        parse_statement(&serde_json::json!({"data":{
            "id": format!("gen-{id}"), "model": "vendor/m",
            "is_byok":false, "total_cost":amount,
            "native_tokens_prompt":40, "native_tokens_completion":20
        }}), &format!("gen-{id}"), "vendor/m").unwrap()
    }

    #[test]
    fn exact_generation_and_non_byok_required() {
        let mut response = serde_json::json!({"data":{
            "id":"gen-7", "model":"vendor/m", "is_byok":false,
            "total_cost":0.0015, "native_tokens_prompt":40, "native_tokens_completion":20
        }});
        assert!(parse_statement(&response, "gen-8", "vendor/m").is_err());
        assert!(parse_statement(&response, "gen-7", "vendor/other").is_err());
        response["data"]["is_byok"] = serde_json::json!(true);
        assert!(parse_statement(&response, "gen-7", "vendor/m").is_err());
        response["data"]["is_byok"] = serde_json::json!(false);
        response["data"]["total_cost"] = serde_json::json!(-1.0);
        assert!(parse_statement(&response, "gen-7", "vendor/m").is_err());
    }

    #[test]
    fn verify_then_explicit_fx_settles_old_day_and_preserves_proof() {
        let (_t, p, conn) = setup();
        linked(&conn, 1, "vendor/m", "uncertain", None);
        let evidence = evidence(1, 0.0015);
        let verified = save_statement(&conn, 1, &evidence).unwrap();
        assert_eq!(verified.status, "verified_usd");
        assert_eq!(verified.billed_microusd, 1500);
        assert_eq!(conn.query_row(
            "SELECT status FROM ai_budget_reservations WHERE id=1", [], |r| r.get::<_, String>(0)
        ).unwrap(), "uncertain");
        assert!(approve_eur_conversion(&conn, &p, 1, 900_000, "ECB rate 2026-11-04", "agent").is_err());
        assert!(approve_eur_conversion(&conn, &p, 1, 900_000, "bad", "gebruiker").is_err());
        let converted = approve_eur_conversion(&conn, &p, 1, 900_000, "ECB rate 2026-11-04", "gebruiker").unwrap();
        assert_eq!(converted.status, "settled_eur");
        assert_eq!(converted.settled_eur_millicents, Some(2));
        let again = approve_eur_conversion(&conn, &p, 1, 900_000, "ECB rate 2026-11-04", "gebruiker").unwrap();
        assert_eq!(again, converted);
        let n: i64 = conn.query_row("SELECT COUNT(*) FROM ai_usage WHERE provider = 'openrouter'", [], |r| r.get(0)).unwrap();
        assert_eq!(n, 1);
        drop(conn);
        assert_eq!(stored_receipt(&crate::db::open(&p).unwrap(), 1).unwrap(), Some(converted));
    }

    #[test]
    fn settled_estimate_is_replaced_only_after_provider_evidence_and_approval() {
        let (_t, p, conn) = setup();
        conn.execute(
            "INSERT INTO ai_usage (agent_id, day, created_at, provider, model, input_tokens,
             output_tokens, cost_millicents, kind)
             VALUES ('ceo', ?1, ?2, 'openrouter', 'vendor/m', 100, 100, 5000, 'test')",
            params![today(), now()],
        ).unwrap();
        let id = conn.last_insert_rowid();
        linked(&conn, 5, "vendor/m", "settled", Some(id));
        let verified = save_statement(&conn, 5, &evidence(5, 0.002)).unwrap();
        assert_eq!(verified.status, "verified_usd");
        let old: i64 = conn.query_row("SELECT cost_millicents FROM ai_usage WHERE id=?1", [id], |r| r.get(0)).unwrap();
        assert_eq!(old, 5000);
        approve_eur_conversion(&conn, &p, 5, 1_000_000, "ECB 2026-11-04 USD EUR", "gebruiker").unwrap();
        let (new_cost, n): (i64, i64) = conn.query_row(
            "SELECT cost_millicents, input_tokens FROM ai_usage WHERE id=?1",
            [id], |r| Ok((r.get(0)?, r.get(1)?)),
        ).unwrap();
        assert_eq!((new_cost, n), (2, 40));
    }

    #[test]
    fn conflicting_or_duplicate_generation_link_fails_closed() {
        let (_t, _p, conn) = setup();
        linked(&conn, 1, "vendor/m", "uncertain", None);
        linked(&conn, 2, "vendor/m", "uncertain", None);
        conn.execute("UPDATE ai_finops_request_links SET request_id='gen-1' WHERE reservation_id=2", []).unwrap();
        assert!(save_statement(&conn, 1, &evidence(1, 0.01)).is_err());
        let count: i64 = conn.query_row("SELECT COUNT(*) FROM ai_finops_receipts", [], |r| r.get(0)).unwrap();
        assert_eq!(count, 0);
    }

    #[test]
    fn unknown_request_cannot_be_verified_or_settled() {
        let (_t, p, conn) = setup();
        assert!(linked_request(&conn, 555).is_err());
        assert!(approve_eur_conversion(&conn, &p, 555, 900_000, "ECB rate 2026-11-04", "gebruiker").is_err());
    }
}
