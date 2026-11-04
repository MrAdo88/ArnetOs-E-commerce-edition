//! C5: a consistent READ-ONLY, on-device FinOps ledger integrity review.
//! No paid provider requests, no approval/ledger mutations and no release
//! certificate: this report cannot demonstrate cross-machine completeness,
//! actual provider invoices or native Windows/macOS/Linux acceptance.

use crate::db::err;
use crate::store::now;
use rusqlite::{Connection, TransactionBehavior};
use serde::Serialize;

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct FinopsFinding {
    pub code: String,
    pub severity: String,
    pub count: i64,
    pub explanation: String,
    pub next_action: String,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct FinopsAuditReport {
    pub checked_at: String,
    pub scope: String,
    pub ledger_state: String,
    pub release_gate: String,
    pub blockers: Vec<FinopsFinding>,
    pub warnings: Vec<FinopsFinding>,
}

fn count(conn: &Connection, query: &str) -> Result<i64, String> {
    conn.query_row(query, [], |r| r.get(0)).map_err(err)
}

fn add(
    dest: &mut Vec<FinopsFinding>, code: &str, severity: &str, count: i64,
    explanation: &str, action: &str,
) {
    if count != 0 {
        dest.push(FinopsFinding {
            code: code.into(), severity: severity.into(), count,
            explanation: explanation.into(), next_action: action.into(),
        });
    }
}

fn inspect(conn: &Connection) -> Result<FinopsAuditReport, String> {
    let mut blockers = Vec::new();
    let mut warnings = Vec::new();
    let mut add_block = |code: &str, n: i64, why: &str, action: &str| {
        add(&mut blockers, code, "block", n, why, action);
    };
    let mut add_warn = |code: &str, n: i64, why: &str, action: &str| {
        add(&mut warnings, code, "warning", n, why, action);
    };

    add_block(
        "uncertain_reservations",
        count(conn, "SELECT COUNT(*) FROM ai_budget_reservations WHERE status = 'uncertain'")?,
        "AI-verzoeken met mogelijk betaalde maar nog onbekende kosten houden hun reservering vast.",
        "Controleer het providerbewijs en rond de afrekening expliciet af; geef nooit automatisch vrij.",
    );
    add_block(
        "pending_reservations",
        count(conn, "SELECT COUNT(*) FROM ai_budget_reservations WHERE status = 'pending'")?,
        "Lopende of na een crash onafgemaakte AI-aanroepen zijn nog niet definitief afgerekend.",
        "Controleer de betreffende aanvragen en bewijsstatus voordat je budget vrijgeeft.",
    );
    add_block(
        "settled_without_usage",
        count(conn, "SELECT COUNT(*) FROM ai_budget_reservations WHERE status='settled' AND settled_usage_id IS NULL")?,
        "Een als afgerekend gemarkeerde aanvraag heeft geen gekoppelde verbruiksregel.",
        "Onderzoek de lokale SQLite-historie; wijzig geen bedragen zonder providerbewijs.",
    );
    add_block(
        "duplicate_provider_request_id",
        count(conn, "SELECT COUNT(*) FROM (
            SELECT provider, request_id FROM ai_finops_request_links
            GROUP BY provider, request_id HAVING COUNT(*) > 1
        )")?,
        "Eén provider-generatie-ID is aan meerdere reserveringen gekoppeld; dubbeltelling is mogelijk.",
        "Onderzoek de dubbele koppelingen en raadpleeg originele providerrecords.",
    );
    add_block(
        "provider_link_mismatch",
        count(conn, "SELECT COUNT(*) FROM ai_finops_request_links l
            JOIN ai_budget_reservations r ON r.id=l.reservation_id
            WHERE l.provider != r.provider")?,
        "De provider op het reserveringslogboek komt niet overeen met de provider van het verzoek-ID.",
        "Vergelijk de opgeslagen generatie en provider voordat je afrekent.",
    );
    add_block(
        "receipt_identity_mismatch",
        count(conn, "SELECT COUNT(*) FROM ai_finops_receipts f
            JOIN ai_budget_reservations r ON r.id=f.reservation_id
            LEFT JOIN ai_finops_request_links l ON l.reservation_id=r.id
            WHERE l.reservation_id IS NULL OR l.request_id != f.request_id
                OR l.provider != f.provider OR r.provider != f.provider OR r.model != f.model")?,
        "Het opgeslagen providerbewijs hoort niet aantoonbaar bij dezelfde reservering, provider en model.",
        "Behandel de betreffende bedragen als onzeker; herstel alleen na onafhankelijk bewijs.",
    );
    add_block(
        "usd_receipts_unconverted",
        count(conn, "SELECT COUNT(*) FROM ai_finops_receipts WHERE status = 'verified_usd'")?,
        "Een geverifieerd USD-providerbewijs is nog niet expliciet omgerekend en bevestigd in EUR.",
        "Controleer een gedocumenteerde EUR-per-USD-koers en bevestig handmatig, of behoud de reservering.",
    );
    add_block(
        "settlement_inconsistent",
        count(conn, "SELECT COUNT(*) FROM ai_finops_receipts f
            JOIN ai_budget_reservations r ON r.id=f.reservation_id
            LEFT JOIN ai_usage u ON u.id=r.settled_usage_id
            WHERE f.status='settled_eur'
              AND (r.status != 'settled' OR r.settled_usage_id IS NULL
               OR u.id IS NULL OR f.settled_eur_millicents IS NULL
               OR u.cost_millicents IS NULL OR u.cost_millicents != f.settled_eur_millicents
               OR u.agent_id != r.agent_id OR u.provider != r.provider
               OR u.model != r.model OR u.day != r.day
               OR u.input_tokens != f.prompt_tokens OR u.output_tokens != f.completion_tokens)")?,
        "Een bevestigde EUR-afrekening is niet consistent met het originele AI-verbruik.",
        "Stop automatische afstemming en onderzoek de provider- en EUR-verbruiksregels.",
    );
    add_block(
        "unknown_cloud_cost",
        count(conn, "SELECT COUNT(*) FROM ai_usage
            WHERE cost_millicents IS NULL AND provider NOT IN ('ollama','arnet_llm')")?,
        "Betaalde of externe cloudverbruiksregels hebben geen betrouwbare kostenregistratie.",
        "Controleer modelprijzen en providerfactuur, niet omzetten naar nul kosten.",
    );

    add_warn(
        "cloud_usage_without_reservation",
        count(conn, "SELECT COUNT(*) FROM ai_usage u
            WHERE u.provider NOT IN ('ollama','arnet_llm')
              AND NOT EXISTS (
                  SELECT 1 FROM ai_budget_reservations r WHERE r.settled_usage_id = u.id
              )")?,
        "Historische of onbegrensde cloudverbruiksregels vallen buiten de atomaire reserveringskoppeling.",
        "Beoordeel de betrokken legacy-providerroutes; het C1-budget dekt niet alle paden.",
    );
    add_warn(
        "no_global_money_limit",
        count(conn, "SELECT CASE WHEN EXISTS (
            SELECT 1 FROM ai_finops_policy
            WHERE cents_per_request IS NOT NULL OR cents_per_day IS NOT NULL
              OR cents_per_month IS NOT NULL
        ) THEN 0 ELSE 1 END")?,
        "Er is geen geldlimiet op organisatieniveau ingesteld.",
        "Overweeg een expliciete dag-, maand- of per-verzoeklimiet via AI Connect.",
    );
    add_warn(
        "no_organization_cost_evidence",
        count(conn, "SELECT CASE WHEN EXISTS (
            SELECT 1 FROM ai_finops_account_cost_snapshots
        ) THEN 0 ELSE 1 END")?,
        "Er zijn nog geen externe organisatiekostenrapporten opgeslagen.",
        "Haal waar bevoegd een read-only rapport op met een aparte admin-sleutel.",
    );
    add_warn(
        "provider_cost_revision",
        count(conn, "SELECT COUNT(*) FROM (
            SELECT provider, utc_day FROM ai_finops_account_cost_snapshots
            GROUP BY provider, utc_day HAVING COUNT(DISTINCT amount_microusd) > 1
        )")?,
        "De provider heeft op een eerdere UTC-dag een afwijkend kostenbedrag gemeld.",
        "Vergelijk de momentopnames; latere correcties zijn niet vanzelf factuurfouten.",
    );
    add_warn(
        "stale_or_unknown_provider_coverage",
        count(conn, "SELECT COUNT(*) FROM ai_finops_account_cost_snapshots s
            WHERE s.id IN (
                SELECT MAX(id) FROM ai_finops_account_cost_snapshots
                GROUP BY provider, utc_day
            ) AND s.coverage != 'reported'")?,
        "Een of meer organisatiekostenmomentopnames zijn onvolledig of hebben onbekende versheid.",
        "Controleer opnieuw op een latere datum; OpenAI vermeldt geen vergelijkbare versheidsstempel.",
    );

    let ledger_state = if blockers.is_empty() { "no_local_discrepancies" }
        else { "requires_attention" };
    Ok(FinopsAuditReport {
        checked_at: now(),
        scope: "local_sqlite_only".into(),
        ledger_state: ledger_state.into(),
        release_gate: "native_and_real_provider_acceptance_required".into(),
        blockers, warnings,
    })
}

/// Open one deferred snapshot for a consistent local audit, then roll back.
/// The absence of local discrepancies does NOT equal permission to ship.
pub fn audit(conn: &Connection) -> Result<FinopsAuditReport, String> {
    let tx = rusqlite::Transaction::new_unchecked(conn, TransactionBehavior::Deferred).map_err(err)?;
    let result = inspect(&tx)?;
    tx.rollback().map_err(err)?;
    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::open_in_memory;
    use rusqlite::params;

    fn has(items: &[FinopsFinding], code: &str) -> bool {
        items.iter().any(|x| x.code == code)
    }

    fn reservation(conn: &Connection, provider: &str, status: &str) -> i64 {
        conn.execute(
            "INSERT INTO ai_budget_reservations (
                agent_id, day, created_at, provider, model, reserved_tokens,
                reserved_millicents, status
            ) VALUES ('ceo','2026-11-04','2026-11-04T10:00:00Z',?1,'vendor/test',100,2000,?2)",
            params![provider, status],
        ).unwrap();
        conn.last_insert_rowid()
    }

    fn link(conn: &Connection, id: i64, req: &str) {
        conn.execute(
            "INSERT INTO ai_finops_request_links
             (reservation_id,provider,request_id,kind,recorded_at)
             VALUES (?1,'openrouter',?2,'test','2026-11-04T10:01:00Z')",
            params![id, req],
        ).unwrap();
    }

    #[test]
    fn blank_ledger_is_not_a_release_pass_and_is_read_only() {
        let c = open_in_memory().unwrap();
        let before: i64 = c.query_row("SELECT total_changes()", [], |r| r.get(0)).unwrap();
        let report = audit(&c).unwrap();
        let after: i64 = c.query_row("SELECT total_changes()", [], |r| r.get(0)).unwrap();
        assert_eq!(before, after, "audit should not mutate any table");
        assert!(report.blockers.is_empty());
        assert_eq!(report.ledger_state, "no_local_discrepancies");
        assert_eq!(report.release_gate, "native_and_real_provider_acceptance_required");
        assert!(has(&report.warnings, "no_global_money_limit"));
        assert!(has(&report.warnings, "no_organization_cost_evidence"));
    }

    #[test]
    fn uncertain_pending_and_duplicate_ids_block_ledger_integrity() {
        let c=open_in_memory().unwrap();
        let a=reservation(&c, "openrouter", "uncertain");
        let b=reservation(&c, "openrouter", "pending");
        link(&c, a, "gen-1");
        link(&c, b, "gen-1");
        let r=audit(&c).unwrap();
        assert_eq!(r.ledger_state, "requires_attention");
        assert!(has(&r.blockers, "uncertain_reservations"));
        assert!(has(&r.blockers, "pending_reservations"));
        assert!(has(&r.blockers, "duplicate_provider_request_id"));
    }

    #[test]
    fn mismatched_link_or_receipt_and_usd_only_are_blocked() {
        let c=open_in_memory().unwrap();
        let a=reservation(&c,"openrouter","settled");
        link(&c,a,"gen-9");
        c.execute(
            "INSERT INTO ai_finops_receipts (
                reservation_id,provider,request_id,model,billed_microusd,
                prompt_tokens,completion_tokens,verified_at,source,status
            ) VALUES (?1,'openrouter','gen-other','vendor/test',1500,20,10,
                '2026-11-04T10:00:00Z','official','verified_usd')",
            [a],
        ).unwrap();
        let r=audit(&c).unwrap();
        assert!(has(&r.blockers,"settled_without_usage"));
        assert!(has(&r.blockers,"receipt_identity_mismatch"));
        assert!(has(&r.blockers,"usd_receipts_unconverted"));
    }

    #[test]
    fn settled_eur_receipt_must_match_exact_usage_and_original_day() {
        let c=open_in_memory().unwrap();
        let id=reservation(&c,"openrouter","uncertain");
        link(&c,id,"gen-10");
        c.execute(
            "INSERT INTO ai_usage
            (agent_id,day,created_at,provider,model,input_tokens,output_tokens,cost_millicents,kind)
             VALUES ('ceo','2026-11-04','2026-11-04T10:00:00Z','openrouter','vendor/test',20,10,2,'test')", [],
        ).unwrap();
        let usage=c.last_insert_rowid();
        c.execute("UPDATE ai_budget_reservations SET status='settled',settled_usage_id=?1 WHERE id=?2",
                  params![usage,id]).unwrap();
        c.execute(
            "INSERT INTO ai_finops_receipts (
               reservation_id,provider,request_id,model,billed_microusd,
               prompt_tokens,completion_tokens,verified_at,source,status,
               fx_eur_per_usd_ppm,fx_source,settled_eur_millicents,settled_at,settled_by
            ) VALUES (?1,'openrouter','gen-10','vendor/test',1500,20,10,
              '2026-11-04T10:01:00Z','official','settled_eur',900000,'ECB 2026-11-04',2,
              '2026-11-04T10:02:00Z','gebruiker')",
            [id],
        ).unwrap();
        assert!(!has(&audit(&c).unwrap().blockers,"settlement_inconsistent"));
        c.execute("UPDATE ai_usage SET day='2026-11-05' WHERE id=?1",[usage]).unwrap();
        assert!(has(&audit(&c).unwrap().blockers,"settlement_inconsistent"));
        c.execute("UPDATE ai_usage SET day='2026-11-04',cost_millicents=NULL WHERE id=?1",[usage]).unwrap();
        assert!(has(&audit(&c).unwrap().blockers,"settlement_inconsistent"));
    }

    #[test]
    fn unknown_cloud_cost_is_blocked_but_free_local_usage_is_not() {
        let c=open_in_memory().unwrap();
        for provider in ["ollama","openai"] {
            c.execute(
                "INSERT INTO ai_usage
                 (agent_id,day,created_at,provider,model,input_tokens,output_tokens,cost_millicents,kind)
                 VALUES ('ceo','2026-11-04','2026-11-04T10:00:00Z',?1,'m',10,20,NULL,'test')",
                [provider],
            ).unwrap();
        }
        let audit=audit(&c).unwrap();
        assert_eq!(audit.blockers.iter().find(|x| x.code=="unknown_cloud_cost").unwrap().count,1);
        assert!(has(&audit.warnings,"cloud_usage_without_reservation"));
    }

    #[test]
    fn revised_and_partial_organization_reports_are_warnings_not_arbitrary_eur_debits() {
        let c=open_in_memory().unwrap();
        for (value,coverage) in [(1500,"partial"),(2500,"reported")] {
            c.execute(
                "INSERT INTO ai_finops_account_cost_snapshots
                 (provider,utc_day,amount_microusd,source,source_refreshed_at,coverage,captured_at)
                 VALUES ('anthropic','2026-11-01',?1,'official',?2,?3,'2026-11-04T10:00:00Z')",
                params![value,format!("2026-11-04T10:00:0{value}Z"),coverage],
            ).unwrap();
        }
        let r=audit(&c).unwrap();
        assert!(has(&r.warnings,"provider_cost_revision"));
        assert!(!has(&r.blockers,"unknown_cloud_cost"));
        assert!(has(&r.warnings,"no_global_money_limit"));
    }
}
