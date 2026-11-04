//! Fase 2F: explainable, deterministic QA for local AI research answers.
//!
//! This is NOT a factual truth oracle or a model-grade percentage. It checks
//! literal citations, question/answer coverage, independent available tool
//! sources, and contradictions between an earlier internal stock report and
//! the fresh read-only snapshot. Warnings are shown with the AI draft; they
//! never authorize auto-actions or hide uncertainty. No network or model call.

use crate::reasoning_loop::ReasoningRun;
use crate::research_tools::ResearchSnapshot;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct QualityAudit {
    pub beoordeling: String,
    pub aantal_vragen: usize,
    pub aantal_antwoorden: usize,
    pub unieke_bewijsfragmenten: usize,
    pub onderbouwende_toolbronnen: usize,
    pub waarschuwingen: Vec<String>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ModelMetrics {
    /// Wall-clock time spent in both local generation passes combined.
    pub elapsed_ms: u64,
    /// None if the local adapter did not provide reliable usage for each pass.
    pub input_tokens: Option<u64>,
    pub output_tokens: Option<u64>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct AuditedAdvice {
    pub analysis: ReasoningRun,
    pub quality: QualityAudit,
    pub metrics: ModelMetrics,
}

fn old_stock(source: &str) -> Option<i64> {
    // The older specialist's report is not authoritative after inventory changes.
    // Only compare a *structured* internal source line, never free-form LLM text.
    source.lines().find(|s| s.starts_with("[shopify/DONE]"))
        .and_then(|line| line.split("voorraad ").nth(1))
        .and_then(|v| v.split_whitespace().next())
        .and_then(|v| v.parse::<i64>().ok())
}

fn new_stock(snapshot: &ResearchSnapshot) -> Option<i64> {
    snapshot.facts.iter().find(|f| f.tool == "shopify.stock_snapshot")
        .and_then(|f| f.statement.split("voorraad=").nth(1))
        .and_then(|v| v.split_whitespace().next())
        .and_then(|v| v.parse::<i64>().ok())
}

/// Review a completed two-pass run without asking for another model call.
/// Strict failures stop persistence; caveats remain visible in the saved audit.
pub fn assess(
    run: &ReasoningRun,
    source: &str,
    snapshot: &ResearchSnapshot,
) -> Result<QualityAudit, String> {
    if run.model_aanroepen != 2 || run.vragen.is_empty() || run.vragen.len() > 3
        || run.vragen.len() != run.antwoorden.len()
        || snapshot.facts.is_empty() || snapshot.facts.len() > 3 {
        return Err("Kwaliteitscontrole: onvolledig of onbegrensd onderzoek".into());
    }

    let cited = run.vragen.iter().map(|q| q.bewijs.as_str())
        .chain(run.antwoorden.iter().map(|a| a.bewijs.as_str()))
        .chain(run.advies.bewijs.iter().map(String::as_str))
        .collect::<BTreeSet<_>>();
    if cited.is_empty() || cited.iter().any(|frag| frag.is_empty() || !source.contains(frag)) {
        return Err("Kwaliteitscontrole: onderzoek verwijst naar onbewezen citaten".into());
    }
    if run.vragen.iter().zip(&run.antwoorden).any(|(q,a)| q.vraag != a.vraag) {
        return Err("Kwaliteitscontrole: ontbrekend of afwijkend antwoord".into());
    }

    let supporting = snapshot.facts.iter()
        .filter(|f| cited.iter().any(|fragment| f.statement.contains(*fragment)))
        .map(|f| f.source).collect::<BTreeSet<_>>();
    let mut warnings = Vec::new();

    if supporting.is_empty() {
        warnings.push("AI citeert geen rechtstreeks fragment uit de aanvullende actuele toolbronnen".to_string());
    }
    if let (Some(old), Some(current)) = (old_stock(source), new_stock(snapshot)) {
        if old != current {
            warnings.push(format!(
                "Voorraadverschil: eerder intern rapport {old} stuks, actuele lokale snapshot {current} stuks; controleer beide tijdstippen"
            ));
        }
    }
    if snapshot.facts.iter().any(|f| f.statement.contains("ONBEKEND")) {
        warnings.push("Aanvullende bedrijfsgegevens ontbreken; bereken geen harde winst of prognose".into());
    }
    if run.advies.zekerheid == "hoog" && supporting.len() < 2
        && snapshot.facts.len() > 1 {
        warnings.push("Hoge modelzekerheid heeft minder dan twee onderbouwende onafhankelijke toolbronnen".into());
    }

    let rating = if warnings.is_empty() {
        "Bronverwijzingen gecontroleerd; inhoudelijke beoordeling blijft vereist"
    } else {
        "Aanvullende menselijke controle aanbevolen"
    };
    Ok(QualityAudit {
        beoordeling: rating.into(),
        aantal_vragen: run.vragen.len(),
        aantal_antwoorden: run.antwoorden.len(),
        unieke_bewijsfragmenten: cited.len(),
        onderbouwende_toolbronnen: supporting.len(),
        waarschuwingen: warnings,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::local_reasoning::LocalAdvice;
    use crate::reasoning_loop::{ResearchQuestion, ResearchAnswer};
    use crate::research_tools::ResearchFinding;

    fn report() -> &'static str {
        "ARNET INTERNE GEDELEGEERDE BEVINDINGEN\n[shopify/DONE] Shopify: product-id p1; voorraad 2 stuks; geslaagde sync\n[finance/DONE] Finance: marge onbekend\nARNET READ-ONLY ONDERZOEK\nvoorraad=2 stuks; status=ACTIVE\nverschil=1499 cent"
    }
    fn snapshot(count: i64) -> ResearchSnapshot {
        ResearchSnapshot { facts: vec![
            ResearchFinding {
                tool: "shopify.stock_snapshot", specialist: "shopify",
                source: "shopify_products/shopify_sync",
                statement: format!("product-id=p1; voorraad={count} stuks; status=ACTIVE"),
            },
            ResearchFinding {
                tool: "finance.product_cost", specialist: "finance",
                source: "product_costs/shopify_products",
                statement: "product-id=p1; verschil=1499 cent".into(),
            },
        ] }
    }
    fn analysis() -> ReasoningRun {
        ReasoningRun {
            vragen: vec![ResearchQuestion {
                vraag:"Is de voorraad laag?".into(),bewijs:"voorraad=2 stuks".into(),
            }],
            antwoorden: vec![ResearchAnswer {
                vraag:"Is de voorraad laag?".into(),
                antwoord:"Twee geregistreerde stuks; leverdatum onbekend".into(),
                bewijs:"voorraad=2 stuks".into(),onzekerheid:"middel".into(),
            }],
            advies: LocalAdvice {
                hypothese:"Voorraad kan snel opraken".into(),zekerheid:"laag".into(),
                bewijs:vec!["verschil=1499 cent".into()],
                alternatieven:vec!["Controleer leverancier".into()],
                aanbevelingen:vec!["Vraag een actuele leverdatum".into()],
            },
            model_aanroepen:2,
            status:"Conceptadvies; geen acties uitgevoerd".into(),
        }
    }
    #[test]
    fn grounded_multisource_evidence_reports_coverage() {
        let audit=assess(&analysis(),report(),&snapshot(2)).unwrap();
        assert_eq!(audit.aantal_vragen,1);
        assert_eq!(audit.aantal_antwoorden,1);
        assert_eq!(audit.unieke_bewijsfragmenten,2);
        assert_eq!(audit.onderbouwende_toolbronnen,2);
        assert!(audit.waarschuwingen.is_empty());
    }
    #[test]
    fn changed_inventory_is_flagged_without_claiming_failure_or_success() {
        let audit=assess(&analysis(),report(),&snapshot(1)).unwrap();
        assert!(audit.waarschuwingen.iter().any(|w|w.contains("Voorraadverschil")));
        assert!(audit.beoordeling.contains("menselijke controle"));
    }
    #[test]
    fn unverifiable_quote_and_changed_question_are_rejected() {
        let mut a=analysis();
        a.advies.bewijs[0]="niet gerapporteerde omzet".into();
        assert!(assess(&a,report(),&snapshot(2)).is_err());
        let mut a=analysis();
        a.antwoorden[0].vraag="Koop in".into();
        assert!(assess(&a,report(),&snapshot(2)).is_err());
    }
    #[test]
    fn limited_sources_and_missing_costs_require_human_review() {
        let mut s=snapshot(2);
        s.facts[1].statement="product-id=p1; brutoverschil=ONBEKEND".into();
        let audit=assess(&analysis(),report(),&s).unwrap();
        assert!(audit.waarschuwingen.iter().any(|w|w.contains("ontbreken")));
        let mut a=analysis();
        a.advies.zekerheid="hoog".into();
        let audit=assess(&a,report(),&s).unwrap();
        assert!(audit.waarschuwingen.iter().any(|w|w.contains("Hoge modelzekerheid")));
    }
    #[test]
    fn incomplete_run_and_untrusted_evidence_do_not_pass() {
        let mut a=analysis();
        a.model_aanroepen=4;
        assert!(assess(&a,report(),&snapshot(2)).is_err());
        let mut a=analysis();
        a.vragen.push(a.vragen[0].clone());
        assert!(assess(&a,report(),&snapshot(2)).is_err());
    }
}
