//! Wekelijkse CEO-Scorecard & Bedrijfsgezondheidsscore (0–100):
//!
//! Combineert 5 echte lokale pijlers zonder ooit cijfers te verzinnen:
//! 1. Liquiditeit & Cashflow (`cashflow`)
//! 2. Debiteuren & Betalingsdiscipline (`herinneringen` + `facturatie`)
//! 3. Voorraad & Webshop (`shopify`)
//! 4. Klantretentie & Spreiding (`klant_rfm`)
//! 5. Team & Automatisering (`agents`, `approvals`, `regels`)
//!
//! Als een pijler nog geen lokale gegevens heeft (bijv. geen bankafschrift of geen webshop),
//! krijgt die eerlijk `score: None` ("Niet gemeten") en telt hij NIET mee in het gemiddelde.
//! Geeft daarnaast de Top 3 acties voor deze week én een kant-en-klare WhatsApp-samenvatting.

use crate::agents;
use crate::approvals;
use crate::cashflow;
use crate::db::euro;
use crate::herinneringen;
use crate::klant_rfm;
use crate::notify;
use crate::regels;
use crate::shopify;
use crate::store::{append_log, Paths};
use chrono::{Local, NaiveDate};
use rusqlite::Connection;
use serde::{Deserialize, Serialize};

const ACTOR: &str = "CEO-Scorecard";

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct ScorecardPillar {
    pub id: String,
    pub label: String,
    /// 0..=100, of `None` als deze pijler nog geen echte lokale gegevens heeft.
    pub score: Option<i64>,
    /// "goed" | "let_op" | "actie" | "onbekend"
    pub tone: String,
    pub summary: String,
    pub target_page: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct TopAction {
    pub priority: i64,
    pub title: String,
    pub detail: String,
    pub target_page: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct CeoScorecard {
    pub generated_date: String,
    /// Gemiddelde score (0–100) over de gemeten pijlers; `None` als er 0 pijlers gemeten zijn.
    pub overall_score: Option<i64>,
    pub overall_label: String,
    pub measured_pillars: usize,
    pub total_pillars: usize,
    pub pillars: Vec<ScorecardPillar>,
    pub top_actions: Vec<TopAction>,
    pub whatsapp_text: String,
}

fn tone_of(score: Option<i64>) -> &'static str {
    match score {
        None => "onbekend",
        Some(s) if s >= 75 => "goed",
        Some(s) if s >= 50 => "let_op",
        Some(_) => "actie",
    }
}

fn overall_label(score: Option<i64>) -> &'static str {
    match score {
        None => "Nog te weinig gegevens om een score te berekenen",
        Some(s) if s >= 80 => "Sterk gezond bedrijf",
        Some(s) if s >= 65 => "Stabiel — enkele aandachtspunten",
        Some(s) if s >= 45 => "Kwetsbaar — pak de top 3 acties aan",
        Some(_) => "Actie vereist — liquiditeit of operatie onder druk",
    }
}

pub fn build(conn: &Connection) -> Result<CeoScorecard, String> {
    build_at(conn, Local::now().date_naive())
}

pub fn build_at(conn: &Connection, today: NaiveDate) -> Result<CeoScorecard, String> {
    let today_s = today.format("%Y-%m-%d").to_string();
    let mut pillars = Vec::with_capacity(5);
    let mut actions: Vec<(i64, TopAction)> = Vec::new();

    // 1. Liquiditeit & Cashflow
    let cf = cashflow::overview_at(conn, 60, today)?;
    let (cf_score, cf_summary) = match cf.free_cash_cents {
        None => (
            None,
            "Nog geen bankafschrift ingelezen; lees een afschrift in bij Bank voor je echte cashflow-score.".into(),
        ),
        Some(free) => {
            let mut s: i64 = 90;
            if cf.lowest_balance_cents.is_some_and(|l| l < 0) {
                s -= 55;
                actions.push((
                    100,
                    TopAction {
                        priority: 1,
                        title: "Voorkom dreigend cashflow-tekort".into(),
                        detail: format!(
                            "Verwacht saldo zakt rond {} naar {}. Controleer open facturen en vaste lasten.",
                            cf.lowest_balance_date.as_deref().unwrap_or("-"),
                            euro(cf.lowest_balance_cents.unwrap_or(0))
                        ),
                        target_page: "finance".into(),
                    },
                ));
            } else if free < cashflow::DEFAULT_BUFFER_CENTS {
                s -= 25;
                actions.push((
                    75,
                    TopAction {
                        priority: 2,
                        title: "Versterk je liquiditeitsbuffer".into(),
                        detail: format!("Vrij besteedbaar saldo is {} (onder €1.000,00 buffer).", euro(free)),
                        target_page: "finance".into(),
                    },
                ));
            }
            if cf.overdue_payables_count > 0 {
                s -= (cf.overdue_payables_count as i64 * 10).min(25);
            }
            if cf.runway_months.is_some_and(|m| m < 3.0) {
                s -= 15;
            }
            let clamped = s.clamp(0, 100);
            (
                Some(clamped),
                format!(
                    "Vrij saldo: {} · Laagste punt (60 dgn): {}",
                    euro(free),
                    cf.lowest_balance_cents.map(euro).unwrap_or_else(|| "onbekend".into())
                ),
            )
        }
    };
    pillars.push(ScorecardPillar {
        id: "cashflow".into(),
        label: "Liquiditeit & Cashflow".into(),
        score: cf_score,
        tone: tone_of(cf_score).into(),
        summary: cf_summary,
        target_page: "finance".into(),
    });

    // 2. Debiteuren & Facturen
    let rem = herinneringen::overview_at(conn, today)?;
    let total_open_inv = cf.open_receivables_count;
    let (inv_score, inv_summary) = if total_open_inv == 0 && rem.overdue_count == 0 {
        (Some(100), "Geen vervallen of openstaande verkoopfacturen.".into())
    } else if rem.overdue_count == 0 {
        (
            Some(92),
            format!("{total_open_inv} open factu(u)r(en) ({}), allemaal binnen betaaltermijn.", euro(cf.open_receivables_cents)),
        )
    } else {
        let mut s: i64 = 85 - (rem.overdue_count as i64 * 15).min(60);
        if rem.candidates.iter().any(|c| c.days_overdue >= 21) {
            s -= 15;
        }
        actions.push((
            90,
            TopAction {
                priority: 1,
                title: format!("Volg {} vervallen factu(u)r(en) op ({})", rem.overdue_count, euro(rem.overdue_total_cents)),
                detail: format!("{} factu(u)r(en) klaar voor een herinneringsvoorstel in de 3-staps keten.", rem.actionable_count),
                target_page: "invoices".into(),
            },
        ));
        (
            Some(s.clamp(0, 100)),
            format!("{} vervallen factu(u)r(en), totaal {}.", rem.overdue_count, euro(rem.overdue_total_cents)),
        )
    };
    pillars.push(ScorecardPillar {
        id: "facturen".into(),
        label: "Debiteuren & Facturen".into(),
        score: inv_score,
        tone: tone_of(inv_score).into(),
        summary: inv_summary,
        target_page: "invoices".into(),
    });

    // 3. Voorraad & Webshop
    let shop = shopify::summary(conn)?;
    let (shop_score, shop_summary) = if shop.last_sync.is_none() {
        (None, "Nog geen webshop gesynchroniseerd.".into())
    } else {
        let low = shop.low_stock.len();
        let s = (100 - (low as i64 * 15)).clamp(20, 100);
        if low > 0 {
            actions.push((
                70,
                TopAction {
                    priority: 2,
                    title: format!("Vul voorraad aan voor {low} product(en)"),
                    detail: format!("Bijna op: {}", shop.low_stock.iter().take(4).cloned().collect::<Vec<_>>().join(", ")),
                    target_page: "webshop".into(),
                },
            ));
        }
        (
            Some(s),
            if low == 0 {
                format!("{} producten gecontroleerd; geen voorraadrisico.", shop.product_count)
            } else {
                format!("{low} van {} producten bijna uitverkocht.", shop.product_count)
            },
        )
    };
    pillars.push(ScorecardPillar {
        id: "voorraad".into(),
        label: "Voorraad & Webshop".into(),
        score: shop_score,
        tone: tone_of(shop_score).into(),
        summary: shop_summary,
        target_page: "webshop".into(),
    });

    // 4. Klantretentie & Spreiding (RFM)
    let rfm = klant_rfm::overview_at(conn, today)?;
    let (rfm_score, rfm_summary) = if rfm.total_customers == 0 {
        (None, "Nog geen verstuurde of betaalde facturen voor klantanalyse.".into())
    } else {
        let mut s: i64 = 70;
        if let Some(rep) = rfm.repeat_rate_pct {
            if rep >= 40 {
                s += 20;
            } else if rep >= 20 {
                s += 10;
            }
        }
        if rfm.top_customer_share_pct.is_some_and(|p| p >= 50) {
            s -= 20;
        }
        if rfm.at_risk_count > 0 {
            s -= (rfm.at_risk_count as i64 * 8).min(25);
            actions.push((
                65,
                TopAction {
                    priority: 2,
                    title: format!("Win-Back kans bij {} klant(en)", rfm.at_risk_count),
                    detail: format!("Historische omzet: {}. Zet met 1 klik een voorstel klaar bij Relaties.", euro(rfm.at_risk_revenue_cents)),
                    target_page: "relations".into(),
                },
            ));
        }
        (
            Some(s.clamp(0, 100)),
            format!(
                "{} klanten · {}% terugkerend · {} risico/slapend",
                rfm.total_customers,
                rfm.repeat_rate_pct.unwrap_or(0),
                rfm.at_risk_count
            ),
        )
    };
    pillars.push(ScorecardPillar {
        id: "klanten".into(),
        label: "Klantretentie (RFM)".into(),
        score: rfm_score,
        tone: tone_of(rfm_score).into(),
        summary: rfm_summary,
        target_page: "relations".into(),
    });

    // 5. Team, Goedkeuringen & Automatisering
    let all_agents = agents::list(conn)?;
    let pending = approvals::pending_count(conn)?;
    let active_rules = regels::list(conn)?.into_iter().filter(|r| r.active).count();
    let done: i64 = all_agents.iter().map(|a| a.kpi.done).sum();
    let failed: i64 = all_agents.iter().map(|a| a.kpi.failed).sum();
    let mut ops_score: i64 = 85;
    if done + failed >= 4 {
        let fail_pct = (failed * 100) / (done + failed);
        ops_score -= (fail_pct / 2).min(45);
    }
    if pending >= 5 {
        ops_score -= 15;
        actions.push((
            80,
            TopAction {
                priority: 2,
                title: format!("Werk {pending} wachtende goedkeuringen bij"),
                detail: "Agents wachten op jouw beslissing bij Goedkeuringen.".into(),
                target_page: "approvals".into(),
            },
        ));
    }
    if active_rules > 0 {
        ops_score = (ops_score + 10).min(100);
    }
    let ops_clamped = ops_score.clamp(0, 100);
    pillars.push(ScorecardPillar {
        id: "team".into(),
        label: "Agents & Automatisering".into(),
        score: Some(ops_clamped),
        tone: tone_of(Some(ops_clamped)).into(),
        summary: format!(
            "{} afgerond, {} mislukt · {} wachtend op akkoord · {} actieve Als-Dan regels",
            done, failed, pending, active_rules
        ),
        target_page: "approvals".into(),
    });

    // Standaard opbouwende tip als er nog <3 acties zijn
    if actions.is_empty() && cf.bank_balance_cents.is_none() {
        actions.push((
            50,
            TopAction {
                priority: 3,
                title: "Lees je eerste bankafschrift in".into(),
                detail: "Dan rekent ARNET automatisch je echte vrije saldo, runway en vaste lasten uit.".into(),
                target_page: "bank".into(),
            },
        ));
    }
    if active_rules == 0 {
        actions.push((
            40,
            TopAction {
                priority: 3,
                title: "Zet een Als-Dan bedrijfsregel aan".into(),
                detail: "Laat ARNET automatisch signaleren bij vervallen facturen of een lage buffer.".into(),
                target_page: "automations".into(),
            },
        ));
    }

    actions.sort_by_key(|a| std::cmp::Reverse(a.0));
    let top_actions: Vec<TopAction> = actions
        .into_iter()
        .take(3)
        .enumerate()
        .map(|(i, (_, mut a))| {
            a.priority = (i + 1) as i64;
            a
        })
        .collect();

    let measured: Vec<i64> = pillars.iter().filter_map(|p| p.score).collect();
    let measured_pillars = measured.len();
    let overall_score = (!measured.is_empty())
        .then(|| (measured.iter().sum::<i64>() + (measured.len() as i64 / 2)) / measured.len() as i64);
    let label = overall_label(overall_score).to_string();

    let mut wa = vec![format!(
        "*ARNET CEO-Scorecard ({today_s})*\nScore: {} ({label} — {measured_pillars}/{} pijlers gemeten)",
        overall_score.map(|s| format!("{s}/100")).unwrap_or_else(|| "onbekend".into()),
        pillars.len()
    )];
    for p in &pillars {
        wa.push(format!(
            "• {}: {} — {}",
            p.label,
            p.score.map(|s| format!("{s}/100")).unwrap_or_else(|| "niet gemeten".into()),
            p.summary
        ));
    }
    if !top_actions.is_empty() {
        wa.push("\n*Top acties deze week:*".into());
        for a in &top_actions {
            wa.push(format!("{}. {} — {}", a.priority, a.title, a.detail));
        }
    }
    let whatsapp_text = wa.join("\n");

    Ok(CeoScorecard {
        generated_date: today_s,
        overall_score,
        overall_label: label,
        measured_pillars,
        total_pillars: pillars.len(),
        pillars,
        top_actions,
        whatsapp_text,
    })
}

/// Zet de actuele CEO-Scorecard als melding in de meldingswachtrij (wordt via geconfigureerde kanalen bezorgd).
pub fn enqueue_notification(conn: &Connection, paths: &Paths) -> Result<CeoScorecard, String> {
    let sc = build(conn)?;
    let key = format!("scorecard:{}", sc.generated_date);
    let _ = notify::enqueue(conn, "scorecard", &key, &sc.whatsapp_text)?;
    append_log(
        paths,
        ACTOR,
        "CEO-Scorecard klaargezet als melding",
        &format!("Score: {}", sc.overall_score.map(|s| format!("{s}/100")).unwrap_or_else(|| "onbekend".into())),
    )?;
    Ok(sc)
}

pub fn summary_text(conn: &Connection) -> Result<String, String> {
    Ok(build(conn)?.whatsapp_text)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db;

    #[test]
    fn scorecard_scores_only_measured_pillars_honestly() {
        let conn = db::open_in_memory().unwrap();
        let today = NaiveDate::from_ymd_opt(2026, 11, 25).unwrap();
        let sc = build_at(&conn, today).unwrap();
        assert_eq!(sc.total_pillars, 5);
        assert_eq!(sc.measured_pillars, 2, "alleen facturen en team gemeten zonder bank/shop/klanten");
        assert!(sc.overall_score.is_some());
        assert!(sc.whatsapp_text.contains("ARNET CEO-Scorecard"));

        // Voeg een krap banksaldo toe -> cashflow pijler wordt gemeten en voegt actie toe
        conn.execute(
            "INSERT INTO bank_accounts (iban, balance_cents, balance_day, updated_at) VALUES ('NL91ABNA0417164300', 40000, '2026-11-24', '2026-11-24T10:00:00Z')",
            [],
        ).unwrap();
        let sc2 = build_at(&conn, today).unwrap();
        assert_eq!(sc2.measured_pillars, 3);
        assert!(sc2.top_actions.iter().any(|a| a.title.contains("liquiditeitsbuffer")));
    }
}
