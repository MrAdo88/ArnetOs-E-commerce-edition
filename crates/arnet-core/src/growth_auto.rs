//! Growth Commander fase 10.4: experimenten, trendradar, geplande analyses en de autopilot.
//!
//! Eerlijkheidsregels:
//! - Een experiment krijgt pas een winnaar als élke variant de vooraf gekozen minimale steekproef
//!   heeft, er genoeg aankopen zijn voor een betrouwbare vergelijking en het verschil statistisch
//!   significant is (tweezijdige toets op twee proporties, p < 0,05, gecorrigeerd voor meer varianten).
//!   Anders staat er "nog geen winnaar", nooit een gok.
//! - De trendradar gebruikt alleen eigen gegevens (Search Console en winkelverkopen) en vergelijkt
//!   twee even lange periodes. Voor trends buiten de winkel (Google Trends, TikTok) bestaat geen
//!   gratis officiële koppeling; ARNET verzint daar niets bij.
//! - De autopilot doet nooit iets dat geld kost. Hij zet alleen geplande video's uit de kalender op
//!   YouTube (privé), hooguit het ingestelde aantal per dag, en alles staat in het actielogboek.

use crate::approvals;
use crate::db::{err, today};
use crate::growth::{self, AGENT_ID, PAID_STATUS_SQL};
use crate::growth_content::{self, has_placeholder};
use crate::store::{append_log, emergency_active, now, Paths, Settings};
use chrono::{Duration, NaiveDate};
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};

/// utm_campaign van experimentlinks begint hiermee (zo haalt measure.rs ze los op uit GA4).
pub const CAMPAIGN_PREFIX: &str = "arnet-exp-";
/// Voorgestelde minimale steekproef: bezoekers per variant.
pub const DEFAULT_MIN_PER_VARIANT: i64 = 200;
/// Minimaal aantal aankopen én niet-aankopen per variant voor de toets (normale benadering).
pub const MIN_CONVERSIONS: i64 = 5;
/// Significantieniveau (tweezijdig).
pub const ALPHA: f64 = 0.05;
/// Bij zoveel keer de minimale steekproef zonder significant verschil: "geen verschil" (experiment klaar).
pub const NO_DIFFERENCE_FACTOR: i64 = 3;
const LABELS: [&str; 3] = ["A", "B", "C"];
/// Wie de autopilot-goedkeuringen geeft (zichtbaar bij de goedkeuring en in het logboek).
pub const AUTOPILOT: &str = "Autopilot (Groei)";
const AUTOPILOT_INTERVAL_MINUTES: i64 = 60;

// --- Statistiek ---

/// Standaardnormale verdelingsfunctie via de erf-benadering van Abramowitz & Stegun (7.1.26, fout < 1,5e-7).
fn normal_cdf(z: f64) -> f64 {
    let x = z.abs() / std::f64::consts::SQRT_2;
    let t = 1.0 / (1.0 + 0.327_591_1 * x);
    let poly = t * (0.254_829_592 + t * (-0.284_496_736 + t * (1.421_413_741 + t * (-1.453_152_027 + t * 1.061_405_429))));
    let erf = 1.0 - poly * (-x * x).exp();
    if z >= 0.0 {
        0.5 * (1.0 + erf)
    } else {
        0.5 * (1.0 - erf)
    }
}

/// Tweezijdige p-waarde van het verschil tussen twee proporties (gepoolde z-toets).
pub fn two_proportion_p(c1: i64, n1: i64, c2: i64, n2: i64) -> Option<f64> {
    if n1 <= 0 || n2 <= 0 {
        return None;
    }
    let (p1, p2) = (c1 as f64 / n1 as f64, c2 as f64 / n2 as f64);
    let pool = (c1 + c2) as f64 / (n1 + n2) as f64;
    let se = (pool * (1.0 - pool) * (1.0 / n1 as f64 + 1.0 / n2 as f64)).sqrt();
    if se == 0.0 {
        return Some(1.0);
    }
    let z = (p1 - p2) / se;
    Some((2.0 * (1.0 - normal_cdf(z.abs()))).clamp(0.0, 1.0))
}

fn pct(c: i64, n: i64) -> f64 {
    if n == 0 {
        0.0
    } else {
        c as f64 * 100.0 / n as f64
    }
}

fn nl(x: f64, decimals: usize) -> String {
    format!("{x:.decimals$}").replace('.', ",")
}

// --- Experimenten ---

#[derive(Clone, Debug, Deserialize)]
pub struct NewExperiment {
    pub product_id: i64,
    pub name: String,
    pub hypothesis: String,
    /// Beschrijving per variant (2 of 3), in volgorde A, B, C.
    pub variants: Vec<String>,
    pub min_per_variant: i64,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Variant {
    pub id: i64,
    pub label: String,
    pub description: String,
    pub campaign: String,
    /// Link met UTM-codes (alleen als het product een link heeft).
    pub link: Option<String>,
    pub visitors: Option<i64>,
    pub conversions: Option<i64>,
    /// ga4 | handmatig | geen
    pub source: String,
    pub rate_pct: Option<f64>,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Verdict {
    /// geen_gegevens | te_weinig_gegevens | geen_duidelijk_verschil | winnaar | geen_verschil
    pub state: String,
    pub text: String,
    pub p_value: Option<f64>,
    /// Label van de beste variant (alleen bij een winnaar).
    pub winner: Option<String>,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Experiment {
    pub id: i64,
    pub product_id: i64,
    pub product_name: String,
    pub name: String,
    pub hypothesis: String,
    pub min_per_variant: i64,
    /// loopt | winnaar | geen_verschil | gestopt
    pub status: String,
    pub winner_id: Option<i64>,
    pub conclusion: String,
    pub start_day: String,
    pub created_at: String,
    pub checked_at: Option<String>,
    pub ended_at: Option<String>,
    pub variants: Vec<Variant>,
    /// Beoordeling op de huidige cijfers (ook bij een afgerond experiment, ter controle).
    pub verdict: Verdict,
}

pub fn create_experiment(conn: &Connection, paths: &Paths, input: NewExperiment) -> Result<Experiment, String> {
    let name = input.name.trim();
    let hypothesis = input.hypothesis.trim();
    if name.is_empty() || name.chars().count() > 80 {
        return Err("Geef het experiment een naam (hooguit 80 tekens)".into());
    }
    if hypothesis.chars().count() < 10 || hypothesis.chars().count() > 500 {
        return Err("Schrijf de hypothese op: wat verwacht je en waarom? (10 tot 500 tekens)".into());
    }
    let variants: Vec<&str> = input.variants.iter().map(|v| v.trim()).collect();
    if !(2..=3).contains(&variants.len()) {
        return Err("Een experiment heeft 2 of 3 varianten".into());
    }
    if variants.iter().any(|v| v.is_empty() || v.chars().count() > 200) {
        return Err("Beschrijf elke variant (hooguit 200 tekens)".into());
    }
    for (i, v) in variants.iter().enumerate() {
        if variants[..i].iter().any(|w| w.eq_ignore_ascii_case(v)) {
            return Err("Twee varianten zijn hetzelfde; dan valt er niets te vergelijken".into());
        }
    }
    if !(30..=100_000).contains(&input.min_per_variant) {
        return Err("De minimale steekproef ligt tussen 30 en 100.000 bezoekers per variant".into());
    }
    let product = growth::get_product(conn, input.product_id)?;
    let t = now();
    let tx = conn.unchecked_transaction().map_err(err)?;
    tx.execute(
        "INSERT INTO growth_experiments (product_id, name, hypothesis, min_per_variant, status, start_day, created_at) VALUES (?1, ?2, ?3, ?4, 'loopt', ?5, ?6)",
        params![product.id, name, hypothesis, input.min_per_variant, today(), t],
    )
    .map_err(err)?;
    let id = tx.last_insert_rowid();
    for (label, description) in LABELS.iter().zip(&variants) {
        tx.execute(
            "INSERT INTO growth_variants (experiment_id, label, description, campaign) VALUES (?1, ?2, ?3, ?4)",
            params![id, label, description, format!("{CAMPAIGN_PREFIX}{id}-{}", label.to_lowercase())],
        )
        .map_err(err)?;
    }
    tx.commit().map_err(err)?;
    append_log(paths, "gebruiker", "Experiment gestart", &format!("{}: {name} ({} varianten, minimaal {} bezoekers per variant)", product.name, variants.len(), input.min_per_variant))?;
    get_experiment(conn, id)
}

struct Row {
    id: i64,
    product_id: i64,
    product_name: String,
    product_url: String,
    name: String,
    hypothesis: String,
    min_per_variant: i64,
    status: String,
    winner_id: Option<i64>,
    conclusion: String,
    start_day: String,
    created_at: String,
    checked_at: Option<String>,
    ended_at: Option<String>,
}

const EXP_SELECT: &str = "SELECT e.id, e.product_id, p.name, p.url, e.name, e.hypothesis, e.min_per_variant, e.status, e.winner_id, e.conclusion, \
                          e.start_day, e.created_at, e.checked_at, e.ended_at FROM growth_experiments e JOIN growth_products p ON p.id = e.product_id";

fn exp_row(r: &rusqlite::Row) -> rusqlite::Result<Row> {
    Ok(Row {
        id: r.get(0)?,
        product_id: r.get(1)?,
        product_name: r.get(2)?,
        product_url: r.get(3)?,
        name: r.get(4)?,
        hypothesis: r.get(5)?,
        min_per_variant: r.get(6)?,
        status: r.get(7)?,
        winner_id: r.get(8)?,
        conclusion: r.get(9)?,
        start_day: r.get(10)?,
        created_at: r.get(11)?,
        checked_at: r.get(12)?,
        ended_at: r.get(13)?,
    })
}

/// Zijn de experimentcijfers uit GA4 opgehaald nadat het experiment begon? Dan betekent "geen rij"
/// echt 0 bezoekers. (Eigen tijdstempel: een Search Console-ronde telt hier niet mee.)
fn ga4_covers(conn: &Connection, created_at: &str) -> Result<bool, String> {
    let last: Option<String> = conn.query_row("SELECT exp_sync FROM ga_sync WHERE id = 1", [], |r| r.get(0)).optional().map_err(err)?.flatten();
    Ok(last.is_some_and(|l| l.as_str() >= created_at))
}

fn variants(conn: &Connection, row: &Row) -> Result<Vec<Variant>, String> {
    let covered = ga4_covers(conn, &row.created_at)?;
    let mut stmt = conn
        .prepare(
            "SELECT v.id, v.label, v.description, v.campaign, v.manual_visitors, v.manual_conversions, g.sessions, g.purchases
             FROM growth_variants v LEFT JOIN ga_experiments g ON g.campaign = v.campaign WHERE v.experiment_id = ?1 ORDER BY v.label",
        )
        .map_err(err)?;
    let rows = stmt
        .query_map([row.id], |r| {
            Ok((
                r.get::<_, i64>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, String>(3)?,
                r.get::<_, Option<i64>>(4)?,
                r.get::<_, Option<i64>>(5)?,
                r.get::<_, Option<i64>>(6)?,
                r.get::<_, Option<i64>>(7)?,
            ))
        })
        .map_err(err)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(err)?;
    Ok(rows
        .into_iter()
        .map(|(id, label, description, campaign, mv, mc, gs, gp)| {
            let (visitors, conversions, source) = match (mv, mc, gs, covered) {
                (Some(v), c, _, _) => (Some(v), Some(c.unwrap_or(0)), "handmatig"),
                (None, _, Some(s), _) => (Some(s), Some(gp.unwrap_or(0)), "ga4"),
                (None, _, None, true) => (Some(0), Some(0), "ga4"),
                _ => (None, None, "geen"),
            };
            let link = (!row.product_url.trim().is_empty())
                .then(|| {
                    crate::utm::build(&crate::utm::NewLink {
                        base: row.product_url.clone(),
                        source: "arnet".into(),
                        medium: "experiment".into(),
                        campaign: campaign.clone(),
                        term: String::new(),
                        content: label.to_lowercase(),
                    })
                    .ok()
                })
                .flatten();
            Variant {
                id,
                rate_pct: visitors.zip(conversions).filter(|(v, _)| *v > 0).map(|(v, c)| pct(c, v)),
                label,
                description,
                campaign,
                link,
                visitors,
                conversions,
                source: source.into(),
            }
        })
        .collect())
}

/// Beoordeelt de cijfers. Geeft alleen een winnaar bij voldoende gegevens én een significant verschil.
pub fn verdict(variants: &[Variant], min_per_variant: i64) -> Verdict {
    let none = |state: &str, text: String| Verdict { state: state.into(), text, p_value: None, winner: None };
    let missing: Vec<&str> = variants.iter().filter(|v| v.visitors.is_none()).map(|v| v.label.as_str()).collect();
    if !missing.is_empty() {
        return none(
            "geen_gegevens",
            format!("Nog geen cijfers voor variant {}. Deel de experimentlinks en wacht op de volgende GA4-ophaalronde, of vul de cijfers zelf in.", missing.join(" en ")),
        );
    }
    let data: Vec<(&str, i64, i64)> = variants.iter().map(|v| (v.label.as_str(), v.visitors.unwrap_or(0), v.conversions.unwrap_or(0))).collect();
    let short: Vec<String> = data.iter().filter(|d| d.1 < min_per_variant).map(|d| format!("{} heeft {} van de {}", d.0, d.1, min_per_variant)).collect();
    if !short.is_empty() {
        return none("te_weinig_gegevens", format!("Nog te weinig bezoekers: variant {}. Pas daarna wordt er vergeleken.", short.join(", ")));
    }
    let enough_for_no_difference = data.iter().all(|d| d.1 >= NO_DIFFERENCE_FACTOR * min_per_variant);
    let thin: Vec<&str> = data.iter().filter(|d| d.2 < MIN_CONVERSIONS || d.1 - d.2 < MIN_CONVERSIONS).map(|d| d.0).collect();
    if !thin.is_empty() {
        let text = format!(
            "Te weinig aankopen voor een betrouwbare vergelijking (minimaal {MIN_CONVERSIONS} per variant; te weinig bij {}).",
            thin.join(", ")
        );
        return if enough_for_no_difference {
            none("geen_verschil", format!("{text} Ook na {}× de minimale steekproef: er is geen winnaar aan te wijzen.", NO_DIFFERENCE_FACTOR))
        } else {
            none("te_weinig_gegevens", text)
        };
    }
    let mut sorted = data.clone();
    sorted.sort_by(|a, b| pct(b.2, b.1).total_cmp(&pct(a.2, a.1)));
    let best = sorted[0];
    let alpha = ALPHA / (data.len() - 1) as f64;
    let worst_p = sorted[1..].iter().filter_map(|o| two_proportion_p(best.2, best.1, o.2, o.1)).fold(0.0_f64, f64::max);
    let rates = sorted.iter().map(|d| format!("{} {}% ({} van {})", d.0, nl(pct(d.2, d.1), 2), d.2, d.1)).collect::<Vec<_>>().join(" · ");
    let tie = sorted[1..].iter().any(|o| pct(o.2, o.1) >= pct(best.2, best.1));
    if !tie && worst_p < alpha {
        return Verdict {
            state: "winnaar".into(),
            text: format!("Variant {} wint: {rates}. Het verschil is significant (p = {}, grens {}).", best.0, nl(worst_p, 4), nl(alpha, 3)),
            p_value: Some(worst_p),
            winner: Some(best.0.to_string()),
        };
    }
    if enough_for_no_difference {
        return Verdict {
            state: "geen_verschil".into(),
            text: format!("Geen betrouwbaar verschil na {}× de minimale steekproef: {rates} (p = {}). Kies wat het makkelijkst is.", NO_DIFFERENCE_FACTOR, nl(worst_p, 4)),
            p_value: Some(worst_p),
            winner: None,
        };
    }
    Verdict {
        state: "geen_duidelijk_verschil".into(),
        text: format!("Nog geen duidelijk verschil: {rates} (p = {}, nodig: onder {}). Het experiment loopt door.", nl(worst_p, 4), nl(alpha, 3)),
        p_value: Some(worst_p),
        winner: None,
    }
}

fn build(conn: &Connection, row: Row) -> Result<Experiment, String> {
    let variants = variants(conn, &row)?;
    let verdict = verdict(&variants, row.min_per_variant);
    Ok(Experiment {
        id: row.id,
        product_id: row.product_id,
        product_name: row.product_name,
        name: row.name,
        hypothesis: row.hypothesis,
        min_per_variant: row.min_per_variant,
        status: row.status,
        winner_id: row.winner_id,
        conclusion: row.conclusion,
        start_day: row.start_day,
        created_at: row.created_at,
        checked_at: row.checked_at,
        ended_at: row.ended_at,
        variants,
        verdict,
    })
}

pub fn get_experiment(conn: &Connection, id: i64) -> Result<Experiment, String> {
    let row = conn.query_row(&format!("{EXP_SELECT} WHERE e.id = ?1"), [id], exp_row).map_err(|_| format!("Experiment {id} bestaat niet"))?;
    build(conn, row)
}

/// Lopende experimenten eerst, daarna de nieuwste.
pub fn experiments(conn: &Connection, product_id: Option<i64>) -> Result<Vec<Experiment>, String> {
    let mut stmt = conn
        .prepare(&format!("{EXP_SELECT} WHERE ?1 IS NULL OR e.product_id = ?1 ORDER BY e.status = 'loopt' DESC, e.id DESC LIMIT 50"))
        .map_err(err)?;
    let rows = stmt.query_map([product_id], exp_row).map_err(err)?.collect::<Result<Vec<_>, _>>().map_err(err)?;
    rows.into_iter().map(|r| build(conn, r)).collect()
}

/// Cijfers zelf invullen (bijv. uit een ander platform); `None` wist ze en gebruikt weer GA4.
pub fn set_manual(conn: &Connection, paths: &Paths, variant_id: i64, numbers: Option<(i64, i64)>) -> Result<Experiment, String> {
    let (exp_id, label, status): (i64, String, String) = conn
        .query_row(
            "SELECT v.experiment_id, v.label, e.status FROM growth_variants v JOIN growth_experiments e ON e.id = v.experiment_id WHERE v.id = ?1",
            [variant_id],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .map_err(|_| "Deze variant bestaat niet".to_string())?;
    if status != "loopt" {
        return Err("Dit experiment is afgerond; de cijfers liggen vast".into());
    }
    if let Some((v, c)) = numbers {
        if v < 0 || c < 0 || c > v {
            return Err("Aankopen kunnen niet negatief zijn en niet meer dan het aantal bezoekers".into());
        }
    }
    conn.execute(
        "UPDATE growth_variants SET manual_visitors = ?1, manual_conversions = ?2 WHERE id = ?3",
        params![numbers.map(|n| n.0), numbers.map(|n| n.1), variant_id],
    )
    .map_err(err)?;
    let detail = match numbers {
        Some((v, c)) => format!("experiment {exp_id}, variant {label}: {v} bezoekers, {c} aankopen (zelf ingevuld)"),
        None => format!("experiment {exp_id}, variant {label}: weer cijfers uit GA4"),
    };
    append_log(paths, "gebruiker", "Experimentcijfers ingevuld", &detail)?;
    get_experiment(conn, exp_id)
}

/// Beoordeelt een lopend experiment; bij een winnaar of "geen verschil" wordt het afgerond.
pub fn evaluate(conn: &Connection, paths: &Paths, id: i64, by: &str) -> Result<Experiment, String> {
    let e = get_experiment(conn, id)?;
    if e.status != "loopt" {
        return Ok(e);
    }
    let t = now();
    conn.execute("UPDATE growth_experiments SET checked_at = ?1 WHERE id = ?2", params![t, id]).map_err(err)?;
    let finished = match e.verdict.state.as_str() {
        "winnaar" => Some("winnaar"),
        "geen_verschil" => Some("geen_verschil"),
        _ => None,
    };
    if let Some(status) = finished {
        let winner_id = e.verdict.winner.as_ref().and_then(|w| e.variants.iter().find(|v| &v.label == w)).map(|v| v.id);
        let n = conn
            .execute(
                "UPDATE growth_experiments SET status = ?1, winner_id = ?2, conclusion = ?3, ended_at = ?4 WHERE id = ?5 AND status = 'loopt'",
                params![status, winner_id, e.verdict.text, t, id],
            )
            .map_err(err)?;
        if n == 1 {
            let action = if status == "winnaar" { "Experiment afgerond: winnaar" } else { "Experiment afgerond: geen verschil" };
            append_log(paths, by, action, &format!("{} — {}: {}", e.product_name, e.name, e.verdict.text))?;
            // Groeigeheugen: de conclusie blijft bewaard, ook als het experiment later verdwijnt.
            crate::growth_memory::record_experiment(conn, paths, &get_experiment(conn, id)?)?;
        }
    }
    get_experiment(conn, id)
}

pub fn stop_experiment(conn: &Connection, paths: &Paths, id: i64) -> Result<Experiment, String> {
    let e = get_experiment(conn, id)?;
    let n = conn
        .execute(
            "UPDATE growth_experiments SET status = 'gestopt', conclusion = ?1, ended_at = ?2 WHERE id = ?3 AND status = 'loopt'",
            params![format!("Gestopt door jou, zonder conclusie. Stand op dat moment: {}", e.verdict.text), now(), id],
        )
        .map_err(err)?;
    if n == 0 {
        return Err("Dit experiment loopt niet meer".into());
    }
    append_log(paths, "gebruiker", "Experiment gestopt", &format!("{} — {}", e.product_name, e.name))?;
    get_experiment(conn, id)
}

// --- Trendradar ---

/// Minimaal aantal vertoningen in Google voor een zoekwoord-trend.
pub const MIN_TREND_IMPRESSIONS: i64 = 50;
/// Minimaal aantal verkochte stuks voor een verkoop-trend.
pub const MIN_TREND_UNITS: i64 = 3;
/// Lengte van een verkoopperiode (dagen).
pub const SALES_DAYS: i64 = 14;

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct TrendSignal {
    /// zoekwoorden | verkoop
    pub source: String,
    pub key: String,
    /// stijgt | daalt | nieuw
    pub direction: String,
    pub now: i64,
    pub before: i64,
    /// vertoningen | stuks
    pub unit: String,
    pub period_now: String,
    pub period_before: String,
    pub text: String,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct TrendRadar {
    pub signals: Vec<TrendSignal>,
    /// Waarom er (een deel) ontbreekt, en wat ARNET bewust niet doet.
    pub notes: Vec<String>,
}

fn change_pct(now: i64, before: i64) -> String {
    if before == 0 {
        "nieuw".into()
    } else {
        let p = (now - before) as f64 * 100.0 / before as f64;
        format!("{}{}%", if p >= 0.0 { "+" } else { "" }, nl(p, 0))
    }
}

/// Periodes van Search Console: (van, tot, vorige van, vorige tot).
type Periods = (Option<String>, Option<String>, Option<String>, Option<String>);

fn search_trends(conn: &Connection, notes: &mut Vec<String>) -> Result<Vec<TrendSignal>, String> {
    let periods: Option<Periods> = conn
        .query_row("SELECT gsc_from, gsc_to, gsc_prev_from, gsc_prev_to FROM ga_sync WHERE id = 1", [], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))
        .optional()
        .map_err(err)?;
    let Some((Some(from), Some(to), Some(pfrom), Some(pto))) = periods else {
        notes.push("Zoekwoord-trends: koppel Search Console en haal de cijfers op (Groei → Meten).".into());
        return Ok(vec![]);
    };
    let (period_now, period_before) = (format!("{from} t/m {to}"), format!("{pfrom} t/m {pto}"));
    let mut out = Vec::new();
    let mut stmt = conn
        .prepare("SELECT q.query, q.impressions, p.impressions FROM gsc_queries q LEFT JOIN gsc_queries_prev p ON p.query = q.query")
        .map_err(err)?;
    let rows = stmt
        .query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?, r.get::<_, Option<i64>>(2)?)))
        .map_err(err)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(err)?;
    for (query, now, before) in rows {
        let signal = |direction: &str, before: i64, text: String| TrendSignal {
            source: "zoekwoorden".into(),
            key: query.clone(),
            direction: direction.into(),
            now,
            before,
            unit: "vertoningen".into(),
            period_now: period_now.clone(),
            period_before: period_before.clone(),
            text,
        };
        match before {
            None if now >= MIN_TREND_IMPRESSIONS => out.push(signal(
                "nieuw",
                0,
                format!("\"{query}\": {now} vertoningen in Google; stond de periode ervoor niet in je top 250 zoekwoorden."),
            )),
            Some(b) if now >= MIN_TREND_IMPRESSIONS && now * 2 >= b * 3 => {
                out.push(signal("stijgt", b, format!("\"{query}\": {b} → {now} vertoningen in Google ({}).", change_pct(now, b))))
            }
            Some(b) if b >= MIN_TREND_IMPRESSIONS && now * 2 <= b => {
                out.push(signal("daalt", b, format!("\"{query}\": {b} → {now} vertoningen in Google ({}).", change_pct(now, b))))
            }
            _ => {}
        }
    }
    Ok(out)
}

fn sales_trends(conn: &Connection, day: NaiveDate, notes: &mut Vec<String>) -> Result<Vec<TrendSignal>, String> {
    let synced: Option<String> = conn.query_row("SELECT last_sync FROM shopify_sync WHERE id = 1", [], |r| r.get(0)).optional().map_err(err)?.flatten();
    if synced.is_none() {
        notes.push("Verkoop-trends: koppel Shopify (Instellingen) zodat ARNET je verkopen kan lezen.".into());
        return Ok(vec![]);
    }
    let f = |d: NaiveDate| d.format("%Y-%m-%d").to_string();
    let now_from = day - Duration::days(SALES_DAYS - 1);
    let before_from = now_from - Duration::days(SALES_DAYS);
    let before_to = now_from - Duration::days(1);
    let (period_now, period_before) = (format!("{} t/m {}", f(now_from), f(day)), format!("{} t/m {}", f(before_from), f(before_to)));
    let mut stmt = conn
        .prepare(&format!(
            "SELECT MAX(l.title),
                    SUM(CASE WHEN o.day >= ?2 THEN l.quantity ELSE 0 END),
                    SUM(CASE WHEN o.day < ?2 THEN l.quantity ELSE 0 END)
             FROM shopify_order_lines l JOIN shopify_orders o ON o.id = l.order_id
             WHERE o.day BETWEEN ?1 AND ?3 AND o.cancelled = 0 AND {PAID_STATUS_SQL}
             GROUP BY COALESCE(l.product_id, l.title)"
        ))
        .map_err(err)?;
    let rows = stmt
        .query_map(params![f(before_from), f(now_from), f(day)], |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?, r.get::<_, i64>(2)?)))
        .map_err(err)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(err)?;
    let mut out = Vec::new();
    for (title, now, before) in rows {
        let direction = if now >= MIN_TREND_UNITS && now * 2 >= before * 3 {
            if before == 0 { "nieuw" } else { "stijgt" }
        } else if before >= MIN_TREND_UNITS && now * 2 <= before {
            "daalt"
        } else {
            continue;
        };
        let text = if direction == "nieuw" {
            format!("{title}: {now} verkocht in de laatste {SALES_DAYS} dagen, 0 in de {SALES_DAYS} dagen ervoor.")
        } else {
            format!("{title}: {before} → {now} verkocht per {SALES_DAYS} dagen ({}).", change_pct(now, before))
        };
        out.push(TrendSignal {
            source: "verkoop".into(),
            key: title,
            direction: direction.into(),
            now,
            before,
            unit: "stuks".into(),
            period_now: period_now.clone(),
            period_before: period_before.clone(),
            text,
        });
    }
    Ok(out)
}

/// Stijgers en dalers uit je eigen gegevens: twee even lange periodes naast elkaar.
pub fn trends_at(conn: &Connection, day: NaiveDate) -> Result<TrendRadar, String> {
    let mut notes = Vec::new();
    let mut signals = search_trends(conn, &mut notes)?;
    signals.extend(sales_trends(conn, day, &mut notes)?);
    // Grootste verandering eerst (relatief), nieuw bovenaan.
    let weight = |s: &TrendSignal| if s.before == 0 { f64::MAX } else { (s.now - s.before).abs() as f64 / s.before as f64 };
    signals.sort_by(|a, b| weight(b).total_cmp(&weight(a)).then(b.now.cmp(&a.now)));
    signals.truncate(30);
    notes.push("Trends buiten je winkel (Google Trends, TikTok) hebben geen gratis officiële koppeling; ARNET laat die bewust weg in plaats van te gokken.".into());
    Ok(TrendRadar { signals, notes })
}

pub fn trends(conn: &Connection) -> Result<TrendRadar, String> {
    trends_at(conn, chrono::Local::now().date_naive())
}

// --- Geplande analyses (stand Geassisteerd en Autopilot) ---

fn schedule_value(conn: &Connection, col: &str) -> Result<Option<String>, String> {
    conn.query_row(&format!("SELECT {col} FROM growth_schedule WHERE id = 1"), [], |r| r.get(0)).optional().map_err(err).map(Option::flatten)
}

fn schedule_set(conn: &Connection, col: &str) -> Result<(), String> {
    conn.execute(&format!("INSERT INTO growth_schedule (id, {col}) VALUES (1, ?1) ON CONFLICT(id) DO UPDATE SET {col} = ?1"), [now()]).map_err(err)?;
    Ok(())
}

/// Eén keer per (lokale) dag. Tijden worden in UTC bewaard; de dag telt in de tijdzone van de pc.
pub fn analysis_due(conn: &Connection) -> Result<bool, String> {
    let local_day = |t: &str| chrono::DateTime::parse_from_rfc3339(t).ok().map(|t| t.with_timezone(&chrono::Local).date_naive());
    Ok(schedule_value(conn, "last_analysis")?.and_then(|l| local_day(&l)).map_or(true, |d| d < chrono::Local::now().date_naive()))
}

#[derive(Debug, Default, PartialEq)]
pub struct Scheduled {
    pub analyzed: usize,
    pub failed: usize,
    pub experiments_finished: usize,
}

/// Analyseert alle producten en beoordeelt lopende experimenten. Wordt vooraf als gedaan gemarkeerd,
/// zodat een fout niet elke ronde opnieuw geprobeerd wordt.
pub fn scheduled(conn: &Connection, paths: &Paths, settings: &Settings) -> Result<Scheduled, String> {
    if emergency_active(paths) {
        return Err("Noodstop actief".into());
    }
    schedule_set(conn, "last_analysis")?;
    let mut report = Scheduled::default();
    for p in growth::list_products(conn)? {
        if emergency_active(paths) {
            break;
        }
        match growth::analyze_product_by(conn, paths, settings, p.id, "gepland") {
            Ok(r) if r.status == "klaar" => report.analyzed += 1,
            _ => report.failed += 1,
        }
    }
    let running: Vec<i64> = experiments(conn, None)?.into_iter().filter(|e| e.status == "loopt").map(|e| e.id).collect();
    for id in running {
        if evaluate(conn, paths, id, AGENT_ID)?.status != "loopt" {
            report.experiments_finished += 1;
        }
    }
    Ok(report)
}

// --- Autopilot ---

pub fn autopilot_due(conn: &Connection) -> Result<bool, String> {
    // Zelfde notatie als store::now() (UTC), zodat de vergelijking als tekst klopt.
    let cutoff = (chrono::Utc::now() - Duration::minutes(AUTOPILOT_INTERVAL_MINUTES)).format("%Y-%m-%dT%H:%M:%S").to_string();
    Ok(schedule_value(conn, "last_autopilot")?.map_or(true, |l| l < cutoff))
}

/// Video's die de autopilot op deze (lokale) dag al aanvroeg. `created_at` staat in UTC.
pub fn autopilot_used_today(conn: &Connection, day: &str) -> Result<i64, String> {
    let date = NaiveDate::parse_from_str(day, "%Y-%m-%d").map_err(|_| format!("Ongeldige datum: {day}"))?;
    let utc = |d: NaiveDate| {
        d.and_hms_opt(0, 0, 0)
            .and_then(|t| t.and_local_timezone(chrono::Local).earliest())
            .map(|t| t.with_timezone(&chrono::Utc).format("%Y-%m-%dT%H:%M:%SZ").to_string())
            .unwrap_or_default()
    };
    conn.query_row(
        "SELECT COUNT(*) FROM growth_publications WHERE auto = 1 AND created_at >= ?1 AND created_at < ?2",
        params![utc(date), utc(date + Duration::days(1))],
        |r| r.get(0),
    )
    .map_err(err)
}

#[derive(Debug, Default, PartialEq)]
pub struct AutopilotReport {
    pub approved: usize,
    pub skipped: Vec<String>,
}

/// Stand Autopilot: geplande video-ideeën (dag ≤ vandaag) met een gemaakte video gaan privé naar
/// YouTube, hooguit `growth_autopilot_max_per_day` per dag. De goedkeuring wordt namens de autopilot
/// gegeven en vastgelegd; de upload zelf doet de runtime daarna zoals bij een gewone goedkeuring.
/// Een idee dat ooit is afgewezen of mislukt, probeert de autopilot niet opnieuw.
pub fn autopilot(conn: &Connection, paths: &Paths, settings: &Settings, day: &str) -> Result<AutopilotReport, String> {
    let mut report = AutopilotReport::default();
    if settings.growth_mode != "autopilot" || settings.growth_autopilot_max_per_day <= 0 || emergency_active(paths) {
        return Ok(report);
    }
    schedule_set(conn, "last_autopilot")?;
    if growth_content::youtube_account(conn)?.is_none() {
        return Ok(report);
    }
    let mut left = settings.growth_autopilot_max_per_day - autopilot_used_today(conn, day)?;
    if left <= 0 {
        return Ok(report);
    }
    let mut stmt = conn
        .prepare(
            "SELECT i.id, i.hook, i.caption, i.cta, a.id
             FROM growth_plan_items i
             JOIN growth_assets a ON a.id = (SELECT MAX(id) FROM growth_assets WHERE plan_item_id = i.id AND kind = 'video')
             WHERE i.status = 'concept' AND i.day <= ?1 AND i.channel LIKE '%YouTube%'
               AND NOT EXISTS (SELECT 1 FROM growth_publications g WHERE g.plan_item_id = i.id AND g.platform = 'youtube')
             ORDER BY i.day, i.id",
        )
        .map_err(err)?;
    let items = stmt
        .query_map([day], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?, r.get::<_, String>(3)?, r.get::<_, i64>(4)?)))
        .map_err(err)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(err)?;
    for (item, hook, caption, cta, asset) in items {
        if left <= 0 || emergency_active(paths) {
            break;
        }
        if has_placeholder(&hook) || has_placeholder(&caption) || has_placeholder(&cta) {
            report.skipped.push(format!("idee {item}: er staan nog [invulplekken] in"));
            continue;
        }
        let title: String = hook.chars().take(100).collect();
        let description = [caption.trim(), cta.trim()].iter().filter(|s| !s.is_empty()).copied().collect::<Vec<_>>().join("\n\n");
        let publication = match growth_content::propose_youtube(conn, paths, asset, &title, &description, "private") {
            Ok(p) => p,
            Err(e) => {
                report.skipped.push(format!("idee {item}: {e}"));
                continue;
            }
        };
        let approval = publication.approval_id.ok_or("Geen goedkeuring bij de plaatsing")?;
        conn.execute("UPDATE growth_publications SET auto = 1 WHERE id = ?1", [publication.id]).map_err(err)?;
        approvals::decide(conn, paths, approval, true, AUTOPILOT)?;
        append_log(
            paths,
            AUTOPILOT,
            "Video automatisch goedgekeurd",
            &format!(
                "\"{title}\" (privé) — binnen de autopilot-limiet van {} per dag; geen kosten",
                settings.growth_autopilot_max_per_day
            ),
        )?;
        report.approved += 1;
        left -= 1;
    }
    if !report.skipped.is_empty() {
        append_log(paths, AUTOPILOT, "Ideeën overgeslagen", &report.skipped.join(" · "))?;
    }
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::open_in_memory;
    use crate::growth::{make_plan, save_product, ProductInput};
    use crate::store::{read_log, set_emergency_stop};

    fn setup() -> (tempfile::TempDir, Paths, Connection) {
        let d = tempfile::tempdir().unwrap();
        let p = Paths { config_dir: d.path().join("c"), data_dir: d.path().join("d") };
        (d, p, open_in_memory().unwrap())
    }

    fn product(conn: &Connection, p: &Paths) -> i64 {
        save_product(conn, p, None, ProductInput { name: "Bamboe hoes".into(), url: "https://winkel.nl/products/hoes".into(), ..Default::default() }).unwrap().id
    }

    fn new_exp(product_id: i64, min: i64) -> NewExperiment {
        NewExperiment {
            product_id,
            name: "Opening".into(),
            hypothesis: "Een vraag als opening levert meer aankopen op dan een stelling.".into(),
            variants: vec!["Vraag".into(), "Stelling".into()],
            min_per_variant: min,
        }
    }

    fn v(label: &str, n: i64, c: i64) -> Variant {
        Variant {
            id: 0,
            label: label.into(),
            description: String::new(),
            campaign: String::new(),
            link: None,
            visitors: Some(n),
            conversions: Some(c),
            source: "handmatig".into(),
            rate_pct: None,
        }
    }

    #[test]
    fn p_waarde_klopt() {
        // Gecontroleerd met Python (math.erfc): 50/1000 tegen 80/1000 → p ≈ 0,00651
        let p = two_proportion_p(50, 1000, 80, 1000).unwrap();
        assert!((p - 0.006_51).abs() < 0.000_05, "{p}");
        assert!((two_proportion_p(50, 1000, 50, 1000).unwrap() - 1.0).abs() < 1e-6);
        assert_eq!(two_proportion_p(0, 0, 1, 10), None);
        assert!((normal_cdf(1.959_964) - 0.975).abs() < 1e-6);
    }

    #[test]
    fn winnaar_alleen_bij_genoeg_gegevens() {
        // Te weinig bezoekers, ook al lijkt B veel beter
        assert_eq!(verdict(&[v("A", 150, 2), v("B", 300, 30)], 200).state, "te_weinig_gegevens");
        // Genoeg bezoekers, te weinig aankopen
        let x = verdict(&[v("A", 200, 1), v("B", 200, 4)], 200);
        assert_eq!(x.state, "te_weinig_gegevens");
        assert!(x.text.contains("Te weinig aankopen"));
        // Significant verschil
        let x = verdict(&[v("A", 1000, 50), v("B", 1000, 80)], 200);
        assert_eq!((x.state.as_str(), x.winner.as_deref()), ("winnaar", Some("B")));
        assert!(x.text.contains("B 8,00%") && x.text.contains("p = 0,0065"), "{}", x.text);
        // Klein verschil: loopt door, en na 3× de steekproef: geen verschil
        assert_eq!(verdict(&[v("A", 400, 20), v("B", 400, 24)], 200).state, "geen_duidelijk_verschil");
        assert_eq!(verdict(&[v("A", 600, 30), v("B", 600, 33)], 200).state, "geen_verschil");
        // Drie varianten: strengere grens (0,025). p ≈ 0,04 is dan geen winnaar.
        let p = two_proportion_p(60, 1000, 40, 1000).unwrap();
        assert!(p > 0.025 && p < 0.05, "{p}");
        assert_eq!(verdict(&[v("A", 1000, 60), v("B", 1000, 40)], 200).state, "winnaar");
        assert_eq!(verdict(&[v("A", 1000, 60), v("B", 1000, 40), v("C", 1000, 39)], 400).state, "geen_duidelijk_verschil");
        // Geen cijfers is geen nul
        let mut missing = v("B", 0, 0);
        missing.visitors = None;
        assert_eq!(verdict(&[v("A", 10, 1), missing], 200).state, "geen_gegevens");
    }

    #[test]
    fn experiment_met_links_ga4_en_handmatige_cijfers() {
        let (_d, p, conn) = setup();
        let id = product(&conn, &p);
        assert!(create_experiment(&conn, &p, NewExperiment { variants: vec!["Zelfde".into(), "zelfde".into()], ..new_exp(id, 200) }).unwrap_err().contains("hetzelfde"));
        assert!(create_experiment(&conn, &p, NewExperiment { min_per_variant: 10, ..new_exp(id, 200) }).is_err());
        assert!(create_experiment(&conn, &p, NewExperiment { hypothesis: "kort".into(), ..new_exp(id, 200) }).is_err());
        let e = create_experiment(&conn, &p, new_exp(id, 200)).unwrap();
        assert_eq!(e.status, "loopt");
        assert_eq!(e.variants[0].campaign, format!("arnet-exp-{}-a", e.id));
        assert_eq!(
            e.variants[1].link.as_deref(),
            Some(format!("https://winkel.nl/products/hoes?utm_source=arnet&utm_medium=experiment&utm_campaign=arnet-exp-{}-b&utm_content=b", e.id).as_str())
        );
        // Nog niet opgehaald: geen gegevens (geen nul)
        assert_eq!(e.verdict.state, "geen_gegevens");
        assert_eq!(e.variants[0].source, "geen");
        // Alleen Search Console opgehaald: nog steeds geen gegevens
        conn.execute("INSERT INTO ga_sync (id, last_sync) VALUES (1, '2999-01-01T00:00:00Z')", []).unwrap();
        assert_eq!(get_experiment(&conn, e.id).unwrap().verdict.state, "geen_gegevens");
        // GA4-experimentcijfers opgehaald na de start: variant zonder rij = 0 bezoekers
        conn.execute("UPDATE ga_sync SET exp_sync = '2999-01-01T00:00:00Z'", []).unwrap();
        conn.execute("INSERT INTO ga_experiments VALUES (?1, 1000, 50)", [&e.variants[0].campaign]).unwrap();
        let e = get_experiment(&conn, e.id).unwrap();
        assert_eq!((e.variants[0].visitors, e.variants[1].visitors), (Some(1000), Some(0)));
        assert_eq!(e.variants[1].source, "ga4");
        assert_eq!(e.verdict.state, "te_weinig_gegevens");
        // Handmatig invullen voor B
        assert!(set_manual(&conn, &p, e.variants[1].id, Some((10, 11))).is_err());
        let e = set_manual(&conn, &p, e.variants[1].id, Some((1000, 80))).unwrap();
        assert_eq!(e.variants[1].source, "handmatig");
        assert_eq!(e.verdict.winner.as_deref(), Some("B"));
        // Beoordelen rondt af en legt vast
        let e = evaluate(&conn, &p, e.id, "gebruiker").unwrap();
        assert_eq!(e.status, "winnaar");
        assert_eq!(e.winner_id, Some(e.variants[1].id));
        assert!(e.conclusion.contains("Variant B wint"));
        assert!(read_log(&p, 100).unwrap().iter().any(|l| l.action == "Experiment afgerond: winnaar"));
        // Afgerond: cijfers liggen vast, stoppen kan niet meer
        assert!(set_manual(&conn, &p, e.variants[0].id, Some((5, 1))).is_err());
        assert!(stop_experiment(&conn, &p, e.id).is_err());
        assert_eq!(evaluate(&conn, &p, e.id, "gebruiker").unwrap().status, "winnaar");
    }

    #[test]
    fn stoppen_zonder_conclusie() {
        let (_d, p, conn) = setup();
        let id = product(&conn, &p);
        let e = create_experiment(&conn, &p, new_exp(id, 200)).unwrap();
        let e = stop_experiment(&conn, &p, e.id).unwrap();
        assert_eq!(e.status, "gestopt");
        assert!(e.conclusion.starts_with("Gestopt door jou"));
        assert_eq!(experiments(&conn, Some(id)).unwrap().len(), 1);
    }

    fn order(conn: &Connection, id: &str, day: &str, title: &str, qty: i64, status: &str) {
        conn.execute(
            "INSERT INTO shopify_orders (id, name, created_at, day, financial_status, cancelled, total_cents, tax_cents, tax_lines) VALUES (?1, ?1, ?2, ?2, ?3, 0, 1000, 0, '')",
            params![id, day, status],
        )
        .unwrap();
        conn.execute("INSERT INTO shopify_order_lines (order_id, product_id, title, quantity, total_cents) VALUES (?1, ?2, ?2, ?3, 1000)", params![id, title, qty]).unwrap();
    }

    #[test]
    fn trendradar_uit_eigen_gegevens() {
        let (_d, _p, conn) = setup();
        let day = NaiveDate::from_ymd_opt(2026, 10, 25).unwrap();
        // Niets gekoppeld: alleen uitleg, geen signalen
        let r = trends_at(&conn, day).unwrap();
        assert!(r.signals.is_empty());
        assert_eq!(r.notes.len(), 3);
        // Zoekwoorden
        conn.execute("INSERT INTO ga_sync (id, gsc_from, gsc_to, gsc_prev_from, gsc_prev_to) VALUES (1, '2026-09-25', '2026-10-22', '2026-08-28', '2026-09-24')", []).unwrap();
        for (q, now, before) in [("bamboe hoes", 300, Some(100)), ("hoes iphone", 40, Some(200)), ("eco hoes", 80, None), ("stabiel", 100, Some(90)), ("klein", 20, None)] {
            conn.execute("INSERT INTO gsc_queries VALUES (?1, 1, ?2, 5.0)", params![q, now]).unwrap();
            if let Some(b) = before {
                conn.execute("INSERT INTO gsc_queries_prev VALUES (?1, 1, ?2, 5.0)", params![q, b]).unwrap();
            }
        }
        // Verkopen: laatste 14 dagen (12 t/m 25 okt) tegen de 14 dagen ervoor
        conn.execute("INSERT INTO shopify_sync (id, shop_name, currency, last_sync) VALUES (1, 'W', 'EUR', '2026-10-25T10:00:00')", []).unwrap();
        order(&conn, "1", "2026-10-20", "Borstel", 6, "PAID");
        order(&conn, "2", "2026-10-01", "Borstel", 2, "PAID");
        order(&conn, "3", "2026-10-02", "Zeep", 8, "PAID");
        order(&conn, "4", "2026-10-21", "Zeep", 1, "PAID");
        order(&conn, "5", "2026-10-21", "Onbetaald", 9, "PENDING");
        order(&conn, "6", "2026-09-01", "Oud", 9, "PAID");
        let r = trends_at(&conn, day).unwrap();
        let find = |k: &str| r.signals.iter().find(|s| s.key == k).map(|s| s.direction.as_str());
        assert_eq!(find("bamboe hoes"), Some("stijgt"));
        assert_eq!(find("hoes iphone"), Some("daalt"));
        assert_eq!(find("eco hoes"), Some("nieuw"));
        assert_eq!(find("stabiel"), None);
        assert_eq!(find("klein"), None);
        assert_eq!(find("Borstel"), Some("stijgt"));
        assert_eq!(find("Zeep"), Some("daalt"));
        assert_eq!(find("Onbetaald"), None);
        assert_eq!(find("Oud"), None);
        let b = r.signals.iter().find(|s| s.key == "Borstel").unwrap();
        assert_eq!((b.now, b.before, b.period_now.as_str()), (6, 2, "2026-10-12 t/m 2026-10-25"));
        assert!(b.text.contains("+200%"), "{}", b.text);
        assert_eq!(r.notes.len(), 1, "{:?}", r.notes);
        // Nieuw staat bovenaan
        assert_eq!(r.signals[0].direction, "nieuw");
    }

    #[test]
    fn geplande_analyse_een_keer_per_dag() {
        let (_d, p, conn) = setup();
        let id = product(&conn, &p);
        let e = create_experiment(&conn, &p, new_exp(id, 200)).unwrap();
        for vr in &e.variants {
            conn.execute("UPDATE growth_variants SET manual_visitors = 600, manual_conversions = 30 WHERE id = ?1", [vr.id]).unwrap();
        }
        assert!(analysis_due(&conn).unwrap());
        let r = scheduled(&conn, &p, &Settings::default()).unwrap();
        assert_eq!(r, Scheduled { analyzed: 1, failed: 0, experiments_finished: 1 });
        assert!(!analysis_due(&conn).unwrap());
        assert_eq!(growth::runs(&conn, id).unwrap()[0].trigger, "gepland");
        assert_eq!(get_experiment(&conn, e.id).unwrap().status, "geen_verschil");
        conn.execute("UPDATE growth_schedule SET last_analysis = '2020-01-01T08:00:00Z'", []).unwrap();
        assert!(analysis_due(&conn).unwrap());
        set_emergency_stop(&p, true, "test").unwrap();
        assert!(scheduled(&conn, &p, &Settings::default()).is_err());
    }

    fn autopilot_setup(conn: &Connection, p: &Paths, dir: &std::path::Path) -> (i64, Vec<crate::growth::PlanItem>) {
        let id = product(conn, p);
        // Plan dat 10 dagen geleden begon: video-ideeën op -10, -6, -3 en +1 dagen.
        let start = (chrono::Local::now().date_naive() - Duration::days(10)).format("%Y-%m-%d").to_string();
        let items = make_plan(conn, p, &Settings::default(), &crate::ai::Endpoints::default(), id, &start).unwrap();
        conn.execute("INSERT INTO youtube_account (id, channel_id, channel_title, connected_at) VALUES (1, 'UC1', 'Bamboe TV', '2026-10-25T10:00:00')", []).unwrap();
        for it in items.iter().filter(|i| i.channel.contains("YouTube")) {
            let f = dir.join(format!("v{}.mp4", it.id));
            std::fs::write(&f, b"video").unwrap();
            growth_content::add_asset(conn, id, Some(it.id), "video", &f, Some(10.0)).unwrap();
        }
        (id, items)
    }

    #[test]
    fn autopilot_binnen_de_daglimiet_en_nooit_opnieuw() {
        let (d, p, conn) = setup();
        let (_id, items) = autopilot_setup(&conn, &p, d.path());
        let day = today();
        let mut s = Settings { growth_mode: "autopilot".into(), growth_autopilot_max_per_day: 1, ..Default::default() };
        // Geassisteerd: doet niets
        assert_eq!(autopilot(&conn, &p, &Settings { growth_mode: "geassisteerd".into(), ..s.clone() }, &day).unwrap(), AutopilotReport::default());
        // Idee 3 en 4 ingevuld; idee 1 heeft nog [invulplekken] (de autopilot plaatst alleen wat jij invulde)
        growth_content::update_plan_item(&conn, &p, items[2].id, "Zo werkt de hoes in 15 seconden.", "Kijk mee", "Bekijk de hoes").unwrap();
        growth_content::update_plan_item(&conn, &p, items[3].id, "Past hij op elke iPhone? Het eerlijke antwoord.", "Uitleg", "Bekijk de hoes").unwrap();
        let r = autopilot(&conn, &p, &s, &day).unwrap();
        assert_eq!(r.approved, 1, "{:?}", r.skipped);
        assert!(r.skipped.iter().any(|x| x.contains("invulplekken")));
        let pubs = growth_content::publications(&conn, None).unwrap();
        assert_eq!(pubs.len(), 1);
        assert!(pubs[0].auto && pubs[0].privacy == "private");
        assert_eq!(pubs[0].plan_item_id, Some(items[2].id));
        let a = approvals::get(&conn, pubs[0].approval_id.unwrap()).unwrap();
        assert_eq!((a.status.as_str(), a.decided_by.as_deref()), (approvals::GOEDGEKEURD, Some(AUTOPILOT)));
        assert!(read_log(&p, 100).unwrap().iter().any(|l| l.action == "Video automatisch goedgekeurd"));
        // Daglimiet van 1 bereikt; ook het interval loopt (in elke tijdzone; tijden staan in UTC)
        assert!(!autopilot_due(&conn).unwrap());
        let two_hours_ago = (chrono::Utc::now() - Duration::hours(2)).format("%Y-%m-%dT%H:%M:%SZ").to_string();
        conn.execute("UPDATE growth_schedule SET last_autopilot = ?1", [&two_hours_ago]).unwrap();
        assert!(autopilot_due(&conn).unwrap());
        conn.execute("UPDATE growth_schedule SET last_autopilot = ?1", [now()]).unwrap();
        assert_eq!(autopilot(&conn, &p, &s, &day).unwrap().approved, 0);
        assert_eq!(autopilot_used_today(&conn, &day).unwrap(), 1);
        // Hogere limiet: idee 4 volgt. Idee 3 (afgewezen) komt niet opnieuw, idee 6 (morgen) nog niet.
        conn.execute("UPDATE growth_publications SET status = 'afgewezen'", []).unwrap();
        s.growth_autopilot_max_per_day = 5;
        assert_eq!(autopilot(&conn, &p, &s, &day).unwrap().approved, 1);
        let pubs = growth_content::publications(&conn, None).unwrap();
        assert_eq!(pubs.len(), 2);
        assert_eq!(pubs[0].plan_item_id, Some(items[3].id));
        assert_eq!(autopilot(&conn, &p, &s, &day).unwrap().approved, 0);
    }

    #[test]
    fn autopilot_niet_bij_noodstop_of_zonder_youtube() {
        let (d, p, conn) = setup();
        autopilot_setup(&conn, &p, d.path());
        let s = Settings { growth_mode: "autopilot".into(), growth_autopilot_max_per_day: 5, ..Default::default() };
        set_emergency_stop(&p, true, "test").unwrap();
        assert_eq!(autopilot(&conn, &p, &s, &today()).unwrap().approved, 0);
        set_emergency_stop(&p, false, "test").unwrap();
        conn.execute("DELETE FROM youtube_account", []).unwrap();
        assert_eq!(autopilot(&conn, &p, &s, &today()).unwrap().approved, 0);
        assert!(growth_content::publications(&conn, None).unwrap().is_empty());
        assert!(approvals::list(&conn, None, 10).unwrap().is_empty());
    }
}
