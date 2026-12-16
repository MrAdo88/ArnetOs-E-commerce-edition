//! Vast rekengereedschap voor ondernemersrekenwerk (B511, één brein B208).
//!
//! Taalmodellen (ook 7B en 14B) maken fouten bij meerstaps hoofdrekenen zoals btw terugrekenen,
//! bundelmarges, break-even ROAS en herbestelpunten (gemeten in B510). Deze module rekent zulke
//! sommen deterministisch in vaste Rust-code uit (0% rekenfout, € 0, geen netwerk, geen database):
//!
//! 1. Als gereedschap `rekenen.zakelijk` in `werk.rs` voor elke agent (lokaal, alleen lezen).
//! 2. Als vooraf uitgerekend feit in `brain_core::feiten::verzamel` wanneer de gebruiker in de
//!    ARIA-chat zelf alle benodigde getallen geeft (nooit bij vragen over veranderende regels of
//!    twijfelachtige/onvolledige invoer).

use regex::Regex;
use serde_json::Value;
use std::sync::LazyLock;

const MAX_SAFE_MAG: f64 = 1e12;

/// Voer een vaste zakelijke berekening uit op basis van JSON-invoer (`soort` + velden).
pub fn bereken(input: &Value) -> Result<String, String> {
    let soort = input["soort"].as_str().unwrap_or("").trim().to_lowercase();
    match soort.as_str() {
        "marge" | "brutomarge" | "productmarge" => bereken_marge(input, false),
        "roas" | "break_even" | "break-even" | "breakeven" | "cpa" => bereken_marge(input, true),
        "btw" | "btw_terugrekenen" => bereken_btw(input),
        "bundel" | "bundelmarge" => bereken_bundel(input),
        "herbestelpunt" | "voorraad" | "reorder" => bereken_herbestelpunt(input),
        "buffer" | "runway" | "cashflow" => bereken_buffer(input),
        "korting" | "orderkorting" => bereken_korting(input),
        "" => Err("Geef 'soort' op: marge, roas, btw, bundel, herbestelpunt, buffer of korting".into()),
        other => Err(format!("Onbekende rekensoort '{other}'. Kies: marge, roas, btw, bundel, herbestelpunt, buffer of korting")),
    }
}

/// Bereken marge, contributiemarge, break-even CPA en break-even ROAS.
fn bereken_marge(input: &Value, focus_roas: bool) -> Result<String, String> {
    let verkoopprijs = req_pos(input, "verkoopprijs")?;
    let btw_pct = opt_non_neg(input, "btw_pct")?.unwrap_or(0.0);
    if btw_pct >= 100.0 {
        return Err("btw_pct moet onder 100 liggen".into());
    }
    let prijs_incl_btw = opt_bool(input, "prijs_incl_btw")?.unwrap_or(btw_pct > 0.0);
    if prijs_incl_btw && btw_pct == 0.0 {
        return Err("Geef btw_pct op (bijv. 21 of 9) wanneer prijs_incl_btw waar is; ARNET gokt geen btw-tarief".into());
    }
    let inkoop = opt_non_neg(input, "inkoop")?.unwrap_or(0.0);
    let verzendkosten = opt_non_neg(input, "verzendkosten")?.unwrap_or(0.0);
    let overige_kosten = opt_non_neg(input, "overige_kosten")?.unwrap_or(0.0);
    let directe_kosten_veld = opt_non_neg(input, "directe_kosten")?.unwrap_or(0.0);
    let betaalkosten_pct = opt_non_neg(input, "betaalkosten_pct")?.unwrap_or(0.0);
    if betaalkosten_pct >= 100.0 {
        return Err("betaalkosten_pct moet onder 100 liggen".into());
    }

    let (netto, btw_bedrag, verkoop_incl) = if prijs_incl_btw && btw_pct > 0.0 {
        let excl_cents = round_cents(verkoopprijs / (1.0 + btw_pct / 100.0))?;
        let incl_cents = round_cents(verkoopprijs)?;
        let btw_cents = incl_cents - excl_cents;
        (excl_cents as f64 / 100.0, btw_cents as f64 / 100.0, incl_cents as f64 / 100.0)
    } else {
        let excl_cents = round_cents(verkoopprijs)?;
        let btw_cents = round_cents(verkoopprijs * (btw_pct / 100.0))?;
        let incl_cents = excl_cents + btw_cents;
        (excl_cents as f64 / 100.0, btw_cents as f64 / 100.0, incl_cents as f64 / 100.0)
    };
    let betaalkosten = verkoop_incl * (betaalkosten_pct / 100.0);
    let totale_kosten = check_range(inkoop + verzendkosten + overige_kosten + directe_kosten_veld + betaalkosten, "totale kosten")?;
    let marge = check_range(netto - totale_kosten, "marge")?;
    let marge_pct = check_range((marge / netto) * 100.0, "margepercentage")?;

    let mut regels = Vec::new();
    if prijs_incl_btw && btw_pct > 0.0 {
        regels.push(format!(
            "Netto verkoopprijs excl. {} btw: {} ({} / {} = {}; btw: {})",
            pct(btw_pct),
            euro(netto),
            euro(verkoop_incl),
            factor_str(1.0 + btw_pct / 100.0),
            euro(netto),
            euro(btw_bedrag),
        ));
    } else if btw_pct > 0.0 {
        regels.push(format!(
            "Verkoopprijs excl. btw: {} (incl. {} btw: {}, btw: {})",
            euro(netto),
            pct(btw_pct),
            euro(verkoop_incl),
            euro(btw_bedrag),
        ));
    } else {
        regels.push(format!("Netto verkoopprijs excl. btw: {}", euro(netto)));
    }
    if betaalkosten > 0.0 {
        regels.push(format!(
            "Totale directe kosten: {} (incl. {} betaalkosten: {})",
            euro(totale_kosten),
            pct(betaalkosten_pct),
            euro(betaalkosten),
        ));
    } else {
        regels.push(format!("Totale directe kosten: {}", euro(totale_kosten)));
    }
    let marge_label = if focus_roas { "Contributiemarge" } else { "Brutomarge" };
    regels.push(format!(
        "{marge_label}: {} ({} van de netto verkoopprijs)",
        euro(marge),
        pct(marge_pct),
    ));
    if marge >= 0.01 {
        let roas_netto = check_range(netto / marge, "break-even ROAS")?;
        let roas_incl = check_range(verkoop_incl / marge, "break-even ROAS incl. btw")?;
        regels.push(format!("Maximale advertentiekosten per verkoop (break-even CPA): {}", euro(marge)));
        if btw_pct > 0.0 {
            regels.push(format!(
                "Break-even ROAS: {} op netto verkoopprijs (of {} op omzet incl. btw)",
                ratio(roas_netto),
                ratio(roas_incl),
            ));
        } else {
            regels.push(format!("Break-even ROAS: {} ({} / {})", ratio(roas_netto), euro(netto), euro(marge)));
        }
    } else {
        regels.push("Break-even CPA en ROAS: niet mogelijk (marge is onder € 0,01 of negatief; adverteren vergroot het verlies)".into());
    }
    Ok(regels.join("\n"))
}

fn bereken_btw(input: &Value) -> Result<String, String> {
    let bedrag = req_pos(input, "bedrag")?;
    let btw_pct = opt_non_neg(input, "btw_pct")?.ok_or("Geef 'btw_pct' op (bijv. 21, 9 of 0)")?;
    if btw_pct >= 100.0 {
        return Err("btw_pct moet onder 100 liggen".into());
    }
    let richting = input["richting"].as_str().unwrap_or("incl_naar_excl").trim().to_lowercase();
    match richting.as_str() {
        "incl_naar_excl" | "terugrekenen" | "excl" => {
            let factor = 1.0 + btw_pct / 100.0;
            let incl_cents = round_cents(bedrag)?;
            let excl_cents = round_cents(bedrag / factor)?;
            let btw_cents = incl_cents - excl_cents;
            Ok(format!(
                "Bedrag incl. {} btw: {}\nBedrag excl. btw: {} ({} / {})\nBtw-bedrag ({}): {}",
                pct(btw_pct),
                euro_cents(incl_cents),
                euro_cents(excl_cents),
                euro_cents(incl_cents),
                factor_str(factor),
                pct(btw_pct),
                euro_cents(btw_cents),
            ))
        }
        "excl_naar_incl" | "optellen" | "incl" => {
            let excl_cents = round_cents(bedrag)?;
            let btw_cents = round_cents(bedrag * (btw_pct / 100.0))?;
            let incl_cents = excl_cents + btw_cents;
            Ok(format!(
                "Bedrag excl. btw: {}\nBtw-bedrag ({}): {}\nBedrag incl. {} btw: {}",
                euro_cents(excl_cents),
                pct(btw_pct),
                euro_cents(btw_cents),
                pct(btw_pct),
                euro_cents(incl_cents),
            ))
        }
        other => Err(format!("Onbekende richting '{other}'. Kies 'incl_naar_excl' of 'excl_naar_incl'")),
    }
}

fn bereken_bundel(input: &Value) -> Result<String, String> {
    let prijzen = req_pos_vec(input, "prijzen")?;
    let som_prijzen = check_range(prijzen.iter().sum(), "som verkoopprijzen")?;
    let korting_pct = opt_non_neg(input, "korting_pct")?.unwrap_or(0.0);
    if korting_pct >= 100.0 {
        return Err("korting_pct moet onder 100 liggen".into());
    }
    let btw_pct = opt_non_neg(input, "btw_pct")?.unwrap_or(0.0);
    if btw_pct >= 100.0 {
        return Err("btw_pct moet onder 100 liggen".into());
    }
    let prijzen_incl_btw = opt_bool(input, "prijzen_incl_btw")?.unwrap_or(btw_pct > 0.0);
    if prijzen_incl_btw && btw_pct == 0.0 {
        return Err("Geef btw_pct op wanneer prijzen_incl_btw waar is; ARNET gokt geen btw-tarief".into());
    }
    let inkoop = match input.get("inkoopprijzen") {
        Some(v) if !v.is_null() => check_range(parse_non_neg_vec(v, "inkoopprijzen")?.iter().sum(), "inkoopprijzen")?,
        _ => opt_non_neg(input, "totale_inkoop")?.unwrap_or(0.0),
    };
    let verzendkosten = opt_non_neg(input, "verzendkosten")?.unwrap_or(0.0);
    let overige_kosten = opt_non_neg(input, "overige_kosten")?.unwrap_or(0.0);

    let korting = som_prijzen * (korting_pct / 100.0);
    let bundel_bruto = som_prijzen - korting;
    let bundel_netto = if prijzen_incl_btw && btw_pct > 0.0 {
        bundel_bruto / (1.0 + btw_pct / 100.0)
    } else {
        bundel_bruto
    };
    let totale_kosten = check_range(inkoop + verzendkosten + overige_kosten, "totale kosten")?;
    let marge = check_range(bundel_netto - totale_kosten, "bundelmarge")?;
    let marge_pct = check_range((marge / bundel_netto) * 100.0, "bundelmargepercentage")?;

    let mut regels = vec![
        format!("Som losse verkoopprijzen: {}", euro(som_prijzen)),
        format!("Bundelkorting ({}): {}", pct(korting_pct), euro(korting)),
    ];
    if prijzen_incl_btw && btw_pct > 0.0 {
        regels.push(format!(
            "Bundelprijs incl. {} btw: {} (netto excl. btw: {})",
            pct(btw_pct),
            euro(bundel_bruto),
            euro(bundel_netto),
        ));
    } else {
        regels.push(format!("Bundelprijs excl. btw: {}", euro(bundel_netto)));
    }
    regels.push(format!("Totale inkoop en directe kosten: {}", euro(totale_kosten)));
    regels.push(format!(
        "Brutomarge bundel: {} ({} van de netto bundelprijs)",
        euro(marge),
        pct(marge_pct),
    ));
    if marge >= 0.01 {
        let roas = check_range(bundel_netto / marge, "break-even ROAS")?;
        regels.push(format!("Break-even CPA: {} · break-even ROAS (netto): {}", euro(marge), ratio(roas)));
    }
    Ok(regels.join("\n"))
}

fn bereken_herbestelpunt(input: &Value) -> Result<String, String> {
    let verkoop_per_dag = req_pos(input, "verkoop_per_dag")?;
    let levertijd_dagen = opt_non_neg(input, "levertijd_dagen")?.ok_or("Geef 'levertijd_dagen' op (>= 0)")?;
    let veiligheid = opt_non_neg(input, "veiligheidsvoorraad")?.unwrap_or(0.0);
    let huidige = opt_non_neg(input, "huidige_voorraad")?;

    let herbestelpunt = check_range(verkoop_per_dag * levertijd_dagen + veiligheid, "herbestelpunt")?;
    let mut regels = vec![format!(
        "Herbestelpunt: {} stuks ({} × {} dagen + {} veiligheidsvoorraad)",
        aantal(herbestelpunt),
        aantal(verkoop_per_dag),
        aantal(levertijd_dagen),
        aantal(veiligheid),
    )];
    if let Some(voorraad) = huidige {
        let marge_stuks = check_range(voorraad - herbestelpunt, "voorraadmarge")?;
        let marge_dagen = check_range(marge_stuks / verkoop_per_dag, "marge in dagen")?;
        let dagen_totaal = check_range(voorraad / verkoop_per_dag, "voorraad in dagen")?;
        if marge_stuks > 0.0001 {
            regels.push(format!(
                "Huidige voorraad: {} stuks → nog {} stuks ({} dagen) marge tot het herbestelpunt (totale voorraad genoeg voor {} dagen)",
                aantal(voorraad),
                aantal(marge_stuks),
                aantal(marge_dagen),
                aantal(dagen_totaal),
            ));
        } else if marge_stuks.abs() <= 0.0001 {
            regels.push(format!(
                "Huidige voorraad: {} stuks → precies op het herbestelpunt: nu bijbestellen (totale voorraad genoeg voor {} dagen)",
                aantal(voorraad),
                aantal(dagen_totaal),
            ));
        } else {
            regels.push(format!(
                "Huidige voorraad: {} stuks → direct bijbestellen: {} stuks ({} dagen) onder het herbestelpunt (totale voorraad nog {} dagen)",
                aantal(voorraad),
                aantal(-marge_stuks),
                aantal(-marge_dagen),
                aantal(dagen_totaal),
            ));
        }
    }
    Ok(regels.join("\n"))
}

fn bereken_buffer(input: &Value) -> Result<String, String> {
    let saldo = opt_non_neg(input, "saldo")?.ok_or("Geef 'saldo' op (>= 0)")?;
    let vaste_lasten = req_pos(input, "vaste_lasten_per_maand")?;
    let uitgave = opt_non_neg(input, "eenmalige_uitgave")?.unwrap_or(0.0);
    let inkomsten = opt_non_neg(input, "verwachte_inkomsten")?.unwrap_or(0.0);

    let resterend = check_range(saldo + inkomsten - uitgave, "resterend saldo")?;
    let mut regels = vec![format!("Resterend saldo: {}", euro(resterend))];
    if resterend < 0.0 {
        regels.push(format!(
            "Tekort van {} — er blijft geen cashflow-buffer over bij vaste lasten van {} per maand",
            euro(-resterend),
            euro(vaste_lasten),
        ));
    } else {
        let maanden = check_range(resterend / vaste_lasten, "buffer in maanden")?;
        regels.push(format!(
            "Buffer (runway): {} maanden ({} / {} vaste lasten per maand)",
            aantal(maanden),
            euro(resterend),
            euro(vaste_lasten),
        ));
    }
    Ok(regels.join("\n"))
}

fn bereken_korting(input: &Value) -> Result<String, String> {
    let bedrag = req_pos(input, "bedrag")?;
    let korting_pct = opt_non_neg(input, "korting_pct")?.ok_or("Geef 'korting_pct' op (0 tot 100)")?;
    if korting_pct > 100.0 {
        return Err("korting_pct mag hooguit 100 zijn".into());
    }
    let btw_pct = opt_non_neg(input, "btw_pct")?.unwrap_or(0.0);
    if btw_pct >= 100.0 {
        return Err("btw_pct moet onder 100 liggen".into());
    }
    let inkoop = opt_non_neg(input, "inkoop")?;

    let bedrag_cents = round_cents(bedrag)?;
    let korting_cents = round_cents(bedrag * (korting_pct / 100.0))?;
    let na_korting_cents = bedrag_cents - korting_cents;
    let na_korting = na_korting_cents as f64 / 100.0;
    let label = if btw_pct > 0.0 { "Netto bedrag excl. btw na korting" } else { "Bedrag na korting" };
    let mut regels = vec![
        format!("Oorspronkelijk bedrag: {}", euro_cents(bedrag_cents)),
        format!("Korting ({}): {}", pct(korting_pct), euro_cents(korting_cents)),
        format!("{label}: {}", euro_cents(na_korting_cents)),
    ];
    if btw_pct > 0.0 {
        let btw_cents = round_cents(na_korting * (btw_pct / 100.0))?;
        regels.push(format!(
            "Btw ({}): {} · totaal incl. btw: {}",
            pct(btw_pct),
            euro_cents(btw_cents),
            euro_cents(na_korting_cents + btw_cents),
        ));
    }
    if let Some(ink) = inkoop {
        let marge = check_range(na_korting - ink, "resterende marge")?;
        if na_korting >= 0.01 {
            let mp = check_range((marge / na_korting) * 100.0, "margepercentage")?;
            regels.push(format!("Resterende brutomarge na korting: {} ({})", euro(marge), pct(mp)));
        } else {
            regels.push(format!("Resterende brutomarge na korting: {}", euro(marge)));
        }
    }
    Ok(regels.join("\n"))
}

// ------------------------------------------------ automatische herkenning uit een ARIA-vraag (B511)

static RE_PER_DAG: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?:\bverkoop(?:t|en)?\s+(?:gemiddeld\s+)?|\bgemiddeld\s+)(\d+(?:[.,]\d+)?)\s*(?:stuks?|eenheden|x)?\s*per\s+dag|\b(\d+(?:[.,]\d+)?)\s*(?:stuks?|eenheden)\s+per\s+dag").unwrap()
});
static RE_LEVERTIJD: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\blevertijd\s+(?:is\s+|van\s+)?(\d+(?:[.,]\d+)?)\s*dag").unwrap()
});
static RE_VEILIG_DAGEN: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\bveiligheidsvoorraad\s+(?:is\s+|van\s+)?\d+(?:[.,]\d+)?\s*dag").unwrap()
});
static RE_VEILIG_STUKS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\bveiligheidsvoorraad\s+(?:is\s+|van\s+)?(\d+(?:[.,]\d+)?)(?:\s*stuks?)?|\b(\d+(?:[.,]\d+)?)\s*stuks?\s+veiligheidsvoorraad").unwrap()
});
static RE_HUIDIGE_VOORRAAD: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\bhuidige\s+voorraad\s+(?:is\s+|van\s+|bedraagt\s+)?(\d+(?:[.,]\d+)?)").unwrap()
});
static RE_VOORRAAD_FALLBACK: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?:\bvoorraad\s+is|\bnu\s+nog|\bop\s+voorraad)\s*(?:is\s+|van\s+|nu\s+)?(\d+(?:[.,]\d+)?)|\b(?:heb|hebt|hebben)\s+(?:nu\s+)?(\d+(?:[.,]\d+)?)\s*stuks?\s+(?:op\s+)?voorraad").unwrap()
});
static RE_SALDO_REKENING: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?:\bsaldo(?:\s+van|\s+is)?|\bheb|\bheeft|\bstaat)\s*(?:nu\s+)?(?:€\s*)?(\d{1,3}(?:\.\d{3})*(?:,\d+)?|\d+(?:[.,]\d+)?)\s*(?:euro|€)?\s*(?:op\s+(?:de\s+|mijn\s+)?(?:zakelijke\s+)?rekening|op\s+de\s+bank|\bcash\b)").unwrap()
});
static RE_SALDO_LABEL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\bsaldo\s+(?:is\s+|van\s+)?(?:€\s*)?(\d{1,3}(?:\.\d{3})*(?:,\d+)?|\d+(?:[.,]\d+)?)").unwrap()
});
static RE_VASTE_LASTEN_MAAND: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\bvaste\s+lasten\s+(?:zijn\s+|van\s+|bedragen\s+)?(?:€\s*)?(\d{1,3}(?:\.\d{3})*(?:,\d+)?|\d+(?:[.,]\d+)?)\s*(?:euro|€)?\s*per\s+maand").unwrap()
});
static RE_BUFFER_UITGAVE: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?:\bleveranciers?factuur|\beenmalige\s+uitgave|\bvooruit\s+betalen(?:\s+van)?|\buitgave)\s+(?:van\s+)?(?:€\s*)?(\d{1,3}(?:\.\d{3})*(?:,\d+)?|\d+(?:[.,]\d+)?)").unwrap()
});
static RE_BUNDEL_VERKOOP: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\bverkoop(?:prijs)?\s*(?:is\s+|van\s+)?(?:€\s*)?(\d{1,3}(?:\.\d{3})*(?:,\d+)?|\d+(?:[.,]\d+)?)\s*(?:euro|€)?").unwrap()
});
static RE_BUNDEL_INKOOP: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\binkoop(?:prijs)?\s*(?:is\s+|van\s+)?(?:€\s*)?(\d{1,3}(?:\.\d{3})*(?:,\d+)?|\d+(?:[.,]\d+)?)\s*(?:euro|€)?").unwrap()
});
static RE_BUNDEL_KORTING: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(\d+(?:[.,]\d+)?)\s?%\s*(?:bundel)?korting|\b(?:bundel)?korting\s+(?:van\s+)?(\d+(?:[.,]\d+)?)\s?%").unwrap()
});
static RE_MARGE_VERKOOP: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?:\bverkoopprijs|\bverkoop\s+ik\s+voor|\bverkoop\s+voor)\s+(?:is\s+|van\s+)?(?:€\s*)?(\d{1,3}(?:\.\d{3})*(?:,\d+)?|\d+(?:[.,]\d+)?)").unwrap()
});
static RE_MARGE_INKOOP: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\binkoop(?:prijs|kosten)?\s+(?:is\s+|zijn\s+|van\s+)?(?:€\s*)?(\d{1,3}(?:\.\d{3})*(?:,\d+)?|\d+(?:[.,]\d+)?)").unwrap()
});
static RE_MARGE_VERZEND: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\b(?:verzend(?:kosten)?|verzending)\s+(?:is\s+|zijn\s+|van\s+)?(?:€\s*)?(\d{1,3}(?:\.\d{3})*(?:,\d+)?|\d+(?:[.,]\d+)?)").unwrap()
});
static RE_MARGE_DIRECT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\bdirecte\s+kosten(?:\s*\([^)]*\))?\s+(?:zijn\s+|is\s+|van\s+)?(?:€\s*)?(\d{1,3}(?:\.\d{3})*(?:,\d+)?|\d+(?:[.,]\d+)?)").unwrap()
});
static RE_BTW_INCL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\bincl(?:usief|\.)?\s+(\d+(?:[.,]\d+)?)\s?%\s*btw\b").unwrap()
});
static RE_BTW_EXCL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\bexcl(?:usief|\.)?\s+(\d+(?:[.,]\d+)?)\s?%\s*btw\b").unwrap()
});
static RE_KORTING_PCT: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(\d+(?:[.,]\d+)?)\s?%\s*korting|\bkorting\s+(?:van\s+)?(\d+(?:[.,]\d+)?)\s?%").unwrap()
});
static RE_KORTING_BEDRAG: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?:\border|\bbestelling|\bfactuur|\bofferte|\bbedrag|\borderbedrag)\s+(?:van\s+)?(?:€\s*(\d{1,3}(?:\.\d{3})*(?:,\d+)?|\d+(?:[.,]\d+)?)|(\d{1,3}(?:\.\d{3})*(?:,\d+)?|\d+(?:[.,]\d+)?)\s*(?:euro|eur|€))").unwrap()
});
static RE_BTW_LOS_INCL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?:€\s*(\d{1,3}(?:\.\d{3})*(?:,\d+)?|\d+(?:[.,]\d+)?)|(\d{1,3}(?:\.\d{3})*(?:,\d+)?|\d+(?:[.,]\d+)?)\s*(?:euro|eur|€))\s+incl(?:usief|\.)?\s+(\d+(?:[.,]\d+)?)\s?%\s*btw\b").unwrap()
});
static RE_BTW_LOS_EXCL: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?:€\s*(\d{1,3}(?:\.\d{3})*(?:,\d+)?|\d+(?:[.,]\d+)?)|(\d{1,3}(?:\.\d{3})*(?:,\d+)?|\d+(?:[.,]\d+)?)\s*(?:euro|eur|€))\s+excl(?:usief|\.)?\s+(\d+(?:[.,]\d+)?)\s?%\s*btw\b").unwrap()
});

/// Herkent een duidelijke ondernemersrekensom met eigen cijfers in een chatbericht en rekent die
/// deterministisch uit voor `brain_core::feiten::verzamel`.
///
/// Veiligheidsregels:
/// - Gaat de vraag over veranderende wettelijke regels of onbekende tarieven (`about_changing_rules`),
///   dan rekent ARNET niets uit (`None`) zodat Fase 5 intact blijft.
/// - Bij twijfel, extra niet-herkende kostenposten of ontbrekende getallen geeft deze functie altijd
///   `None` terug zodat er nooit een foutieve berekening aan ARIA wordt meegegeven.
pub fn bereken_uit_vraag(text: &str) -> Option<String> {
    if text.trim().len() < 12 || crate::geheugen::about_changing_rules(text) {
        return None;
    }
    let l = text.to_lowercase();
    if let Some(s) = detect_herbestelpunt(&l) {
        return Some(s);
    }
    if let Some(s) = detect_buffer(&l) {
        return Some(s);
    }
    if let Some(s) = detect_bundel(&l) {
        return Some(s);
    }
    if let Some(s) = detect_marge_of_roas(&l) {
        return Some(s);
    }
    if let Some(s) = detect_korting(&l) {
        return Some(s);
    }
    detect_btw_los(&l)
}

fn detect_herbestelpunt(l: &str) -> Option<String> {
    if !contains_any(l, &["herbestelpunt", "reorder", "bijbestellen", "veiligheidsvoorraad"]) {
        return None;
    }
    let per_dag = capture_re(l, &RE_PER_DAG)?;
    let levertijd = capture_re(l, &RE_LEVERTIJD)?;
    if RE_VEILIG_DAGEN.is_match(l) {
        return None;
    }
    let veiligheid = if l.contains("veiligheidsvoorraad") {
        capture_re(l, &RE_VEILIG_STUKS)?
    } else {
        0.0
    };
    let huidige = capture_re(l, &RE_HUIDIGE_VOORRAAD).or_else(|| capture_re(l, &RE_VOORRAAD_FALLBACK));
    let mut input = serde_json::json!({
        "soort": "herbestelpunt",
        "verkoop_per_dag": per_dag,
        "levertijd_dagen": levertijd,
        "veiligheidsvoorraad": veiligheid,
    });
    if let Some(h) = huidige {
        input["huidige_voorraad"] = serde_json::json!(h);
    }
    bereken(&input).ok()
}

fn detect_buffer(l: &str) -> Option<String> {
    if !contains_any(l, &["buffer", "runway", "vaste lasten", "maanden over"]) {
        return None;
    }
    if contains_any(l, &["per jaar", "klant betaalt", "inkomsten", "ontvang"]) {
        return None;
    }
    let saldo = capture_re(l, &RE_SALDO_REKENING).or_else(|| capture_re(l, &RE_SALDO_LABEL))?;
    let vaste_lasten = capture_re(l, &RE_VASTE_LASTEN_MAAND)?;
    let uitgaven = capture_all_re(l, &RE_BUFFER_UITGAVE);
    if uitgaven.len() > 1 {
        return None;
    }
    let uitgave = uitgaven.first().copied().unwrap_or(0.0);
    bereken(&serde_json::json!({
        "soort": "buffer",
        "saldo": saldo,
        "eenmalige_uitgave": uitgave,
        "vaste_lasten_per_maand": vaste_lasten,
    }))
    .ok()
}

fn detect_bundel(l: &str) -> Option<String> {
    if !l.contains("bundel") {
        return None;
    }
    if contains_any(l, &["verzend", "betaalkosten", "commissie", "fulfilment", "verpakking"]) {
        return None;
    }
    let prijzen = capture_all_re(l, &RE_BUNDEL_VERKOOP);
    let inkoopprijzen = capture_all_re(l, &RE_BUNDEL_INKOOP);
    if prijzen.len() < 2 || inkoopprijzen.len() != prijzen.len() {
        return None;
    }
    let korting_pct = if l.contains("korting") {
        capture_re(l, &RE_BUNDEL_KORTING)?
    } else {
        0.0
    };
    let btw_incl = capture_re(l, &RE_BTW_INCL);
    let mut input = serde_json::json!({
        "soort": "bundel",
        "prijzen": prijzen,
        "inkoopprijzen": inkoopprijzen,
        "korting_pct": korting_pct,
        "prijzen_incl_btw": btw_incl.is_some(),
    });
    if let Some(b) = btw_incl {
        input["btw_pct"] = serde_json::json!(b);
    }
    bereken(&input).ok()
}

fn detect_marge_of_roas(l: &str) -> Option<String> {
    if !contains_any(l, &["marge", "roas", "break-even", "breakeven", "cpa", "contributiemarge"]) {
        return None;
    }
    // Bij extra niet-geparste kostenposten of prijsvergelijkingen ("van X naar Y") niets voorrekenen.
    if contains_any(
        l,
        &[
            "betaalkosten", "commissie", "verpakking", "fulfilment", "overige kosten", "retour",
            "korting", "verhoog", "verlaag", " naar ",
        ],
    ) {
        return None;
    }
    let verkoopprijs = capture_re(l, &RE_MARGE_VERKOOP)?;
    let inkoop = capture_re(l, &RE_MARGE_INKOOP);
    let verzending = capture_re(l, &RE_MARGE_VERZEND);
    let directe = capture_re(l, &RE_MARGE_DIRECT);
    // Voorkom dubbeltelling wanneer zowel 'directe kosten' als een uitsplitsing ('inkoop') in de zin staat.
    if directe.is_some() && (inkoop.is_some() || verzending.is_some()) {
        return None;
    }
    if inkoop.is_none() && directe.is_none() {
        return None;
    }
    // Als er 'incl. X% btw' in de zin staat, mag dat alleen bij de verkoopprijs horen (niet bij inkoop).
    let btw_incl_hits = RE_BTW_INCL.find_iter(l).count();
    if btw_incl_hits > 1 {
        return None;
    }
    let btw_incl = if btw_incl_hits == 1 {
        let m_vp = RE_MARGE_VERKOOP.find(l)?;
        let m_btw = RE_BTW_INCL.find(l)?;
        if m_btw.start() < m_vp.start() || m_btw.start().saturating_sub(m_vp.end()) > 24 {
            return None;
        }
        capture_re(l, &RE_BTW_INCL)
    } else {
        None
    };
    let btw_excl = capture_re(l, &RE_BTW_EXCL);
    let focus_roas = contains_any(l, &["roas", "break-even", "breakeven", "cpa", "contributiemarge"])
        && !l.contains("brutomarge");
    let mut input = serde_json::json!({
        "soort": if focus_roas { "roas" } else { "marge" },
        "verkoopprijs": verkoopprijs,
        "inkoop": inkoop.unwrap_or(0.0),
        "verzendkosten": verzending.unwrap_or(0.0),
        "directe_kosten": directe.unwrap_or(0.0),
        "prijs_incl_btw": btw_incl.is_some(),
    });
    if let Some(b) = btw_incl.or(btw_excl) {
        input["btw_pct"] = serde_json::json!(b);
    }
    bereken(&input).ok()
}

fn detect_korting(l: &str) -> Option<String> {
    if !l.contains("korting") || l.contains("bundel") || l.contains("incl") {
        return None;
    }
    let korting_pct = capture_re(l, &RE_KORTING_PCT)?;
    let bedrag = capture_re(l, &RE_KORTING_BEDRAG)?;
    bereken(&serde_json::json!({
        "soort": "korting",
        "bedrag": bedrag,
        "korting_pct": korting_pct,
    }))
    .ok()
}

fn detect_btw_los(l: &str) -> Option<String> {
    if !l.contains("btw") {
        return None;
    }
    if let Some(caps) = RE_BTW_LOS_INCL.captures(l) {
        if contains_any(l, &["excl", "zonder btw", "netto", "terugreken", "hoeveel btw"]) {
            let bedrag = caps.get(1).or_else(|| caps.get(2)).and_then(|m| parse_nl_number(m.as_str()).ok())?;
            let btw_pct = parse_nl_number(caps.get(3)?.as_str()).ok()?;
            return bereken(&serde_json::json!({
                "soort": "btw",
                "bedrag": bedrag,
                "btw_pct": btw_pct,
                "richting": "incl_naar_excl",
            }))
            .ok();
        }
    }
    if let Some(caps) = RE_BTW_LOS_EXCL.captures(l) {
        if contains_any(l, &["incl", "met btw", "totaal", "hoeveel btw"]) {
            let bedrag = caps.get(1).or_else(|| caps.get(2)).and_then(|m| parse_nl_number(m.as_str()).ok())?;
            let btw_pct = parse_nl_number(caps.get(3)?.as_str()).ok()?;
            return bereken(&serde_json::json!({
                "soort": "btw",
                "bedrag": bedrag,
                "btw_pct": btw_pct,
                "richting": "excl_naar_incl",
            }))
            .ok();
        }
    }
    None
}

// ---------------------------------------------------------------- hulpfuncties (invoer & opmaak)

fn contains_any(haystack: &str, needles: &[&str]) -> bool {
    needles.iter().any(|n| haystack.contains(n))
}

fn capture_re(text: &str, re: &Regex) -> Option<f64> {
    let caps = re.captures(text)?;
    for i in 1..caps.len() {
        if let Some(m) = caps.get(i) {
            if let Ok(v) = parse_nl_number(m.as_str()) {
                return Some(v);
            }
        }
    }
    None
}

fn capture_all_re(text: &str, re: &Regex) -> Vec<f64> {
    re.captures_iter(text)
        .filter_map(|c| {
            (1..c.len())
                .filter_map(|i| c.get(i))
                .find_map(|m| parse_nl_number(m.as_str()).ok())
        })
        .collect()
}

fn check_range(v: f64, label: &str) -> Result<f64, String> {
    if !v.is_finite() || v.abs() > MAX_SAFE_MAG {
        return Err(format!("Uitkomst voor '{label}' ligt buiten het toegestane bereik"));
    }
    Ok(v)
}

fn round_cents(v: f64) -> Result<i64, String> {
    let v = check_range(v, "bedrag")?;
    Ok((v * 100.0).round() as i64)
}

fn req_pos(input: &Value, key: &str) -> Result<f64, String> {
    let v = opt_num(input, key)?.ok_or_else(|| format!("Geef '{key}' op (> 0)"))?;
    if v <= 0.0 {
        return Err(format!("'{key}' moet groter dan 0 zijn"));
    }
    Ok(v)
}

fn opt_non_neg(input: &Value, key: &str) -> Result<Option<f64>, String> {
    let Some(v) = opt_num(input, key)? else { return Ok(None) };
    if v < 0.0 {
        return Err(format!("'{key}' mag niet negatief zijn"));
    }
    Ok(Some(v))
}

fn opt_bool(input: &Value, key: &str) -> Result<Option<bool>, String> {
    let Some(val) = input.get(key) else { return Ok(None) };
    match val {
        Value::Null => Ok(None),
        Value::Bool(b) => Ok(Some(*b)),
        Value::String(s) => match s.trim().to_lowercase().as_str() {
            "true" | "ja" => Ok(Some(true)),
            "false" | "nee" => Ok(Some(false)),
            _ => Err(format!("'{key}' moet waar of onwaar (true/false) zijn")),
        },
        _ => Err(format!("'{key}' moet waar of onwaar (true/false) zijn")),
    }
}

fn opt_num(input: &Value, key: &str) -> Result<Option<f64>, String> {
    let Some(val) = input.get(key) else { return Ok(None) };
    if val.is_null() {
        return Ok(None);
    }
    parse_value_num(val, key).map(Some)
}

fn req_pos_vec(input: &Value, key: &str) -> Result<Vec<f64>, String> {
    let val = input.get(key).ok_or_else(|| format!("Geef '{key}' op als lijst van bedragen"))?;
    let vec = parse_non_neg_vec(val, key)?;
    if vec.is_empty() {
        return Err(format!("'{key}' mag niet leeg zijn"));
    }
    if vec.iter().any(|&x| x <= 0.0) {
        return Err(format!("Alle bedragen in '{key}' moeten groter dan 0 zijn"));
    }
    Ok(vec)
}

fn parse_non_neg_vec(val: &Value, key: &str) -> Result<Vec<f64>, String> {
    let arr = val.as_array().ok_or_else(|| format!("'{key}' moet een lijst van getallen zijn"))?;
    if arr.len() > 50 {
        return Err(format!("'{key}' mag hooguit 50 getallen bevatten"));
    }
    let mut out = Vec::with_capacity(arr.len());
    for item in arr {
        let v = parse_value_num(item, key)?;
        if v < 0.0 {
            return Err(format!("Waarden in '{key}' mogen niet negatief zijn"));
        }
        out.push(v);
    }
    Ok(out)
}

fn parse_value_num(val: &Value, key: &str) -> Result<f64, String> {
    let v = match val {
        Value::Number(n) => n.as_f64().ok_or_else(|| format!("Ongeldig getal voor '{key}'"))?,
        Value::String(s) => parse_nl_number(s).map_err(|_| format!("Ongeldig getal voor '{key}': {s}"))?,
        _ => return Err(format!("'{key}' moet een getal zijn")),
    };
    check_range(v, key)
}

/// Parst Nederlandse en Engelse getallen zoals `"60,50"`, `"€ 1.200,50"`, `"18.000"`, `"0.125"`, `"15%"` of `"4.50"`.
pub fn parse_nl_number(raw: &str) -> Result<f64, String> {
    static THOUSANDS_ONLY: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"^-?[1-9]\d{0,2}(?:\.\d{3})+$").unwrap());
    let s = raw
        .trim()
        .trim_start_matches('€')
        .trim_end_matches('%')
        .trim()
        .replace(' ', "");
    if s.is_empty() {
        return Err("Leeg getal".into());
    }
    let normalized = if s.contains(',') && s.contains('.') {
        if s.rfind(',') > s.rfind('.') {
            s.replace('.', "").replace(',', ".")
        } else {
            s.replace(',', "")
        }
    } else if s.contains(',') {
        s.replace(',', ".")
    } else if THOUSANDS_ONLY.is_match(&s) {
        // Nederlands duizendtal (`18.000`, `1.200`); begint nooit met `0` (`0.125` blijft decimaal).
        s.replace('.', "")
    } else {
        s
    };
    let v: f64 = normalized.parse().map_err(|_| format!("Geen geldig getal: {raw}"))?;
    if !v.is_finite() {
        return Err(format!("Geen eindig getal: {raw}"));
    }
    Ok(v)
}

/// Nederlandse euro-opmaak op hele centen (`€ 1.020,00`, `-€ 5,50`).
pub fn euro(v: f64) -> String {
    let cents = (v * 100.0).round() as i64;
    euro_cents(cents)
}

fn euro_cents(cents: i64) -> String {
    let sign = if cents < 0 { "-" } else { "" };
    let abs = cents.unsigned_abs();
    let euros = abs / 100;
    let rem = abs % 100;
    format!("{sign}€ {},{rem:02}", format_thousands(euros))
}

fn format_thousands(n: u64) -> String {
    let s = n.to_string();
    let mut out = String::with_capacity(s.len() + s.len() / 3);
    for (i, ch) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            out.push('.');
        }
        out.push(ch);
    }
    out
}

fn pct(v: f64) -> String {
    let tenths = (v * 10.0).round() as i64;
    let sign = if tenths < 0 { "-" } else { "" };
    let abs = tenths.unsigned_abs();
    if abs % 10 == 0 {
        format!("{sign}{}%", abs / 10)
    } else {
        format!("{sign}{},{}%", abs / 10, abs % 10)
    }
}

fn ratio(v: f64) -> String {
    let hundredths = (v * 100.0).round() as i64;
    let sign = if hundredths < 0 { "-" } else { "" };
    let abs = hundredths.unsigned_abs();
    format!("{sign}{},{:02}", abs / 100, abs % 100)
}

fn factor_str(v: f64) -> String {
    let thousandths = (v * 1000.0).round() as i64;
    if thousandths % 10 == 0 {
        ratio(v)
    } else {
        let sign = if thousandths < 0 { "-" } else { "" };
        let abs = thousandths.unsigned_abs();
        format!("{sign}{},{:03}", abs / 1000, abs % 1000)
    }
}

fn aantal(v: f64) -> String {
    let tenths = (v * 10.0).round() as i64;
    let sign = if tenths < 0 { "-" } else { "" };
    let abs = tenths.unsigned_abs();
    if abs % 10 == 0 {
        format!("{sign}{}", format_thousands(abs / 10))
    } else {
        format!("{sign}{},{}", format_thousands(abs / 10), abs % 10)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn alle_zes_dark_horse_rekentaken_exact_via_tool() {
        let dh01 = bereken(&json!({
            "soort": "marge", "verkoopprijs": 60.50, "btw_pct": 21, "prijs_incl_btw": true,
            "inkoop": 22, "verzendkosten": 4.50
        }))
        .unwrap();
        assert!(dh01.contains("€ 50,00") && dh01.contains("€ 23,50") && dh01.contains("47%"), "{dh01}");

        let dh02 = bereken(&json!({
            "soort": "roas", "verkoopprijs": 40, "directe_kosten": 16
        }))
        .unwrap();
        assert!(dh02.contains("€ 24,00") && dh02.contains("1,67"), "{dh02}");

        let dh03 = bereken(&json!({
            "soort": "buffer", "saldo": "18.000", "eenmalige_uitgave": "9.000", "vaste_lasten_per_maand": "4.500"
        }))
        .unwrap();
        assert!(dh03.contains("€ 9.000,00") && dh03.contains("2 maanden"), "{dh03}");

        let dh05 = bereken(&json!({
            "soort": "bundel", "prijzen": [30, 20], "inkoopprijzen": [10, 8], "korting_pct": 10
        }))
        .unwrap();
        assert!(dh05.contains("€ 45,00") && dh05.contains("€ 18,00") && dh05.contains("€ 27,00") && dh05.contains("60%"), "{dh05}");

        let dh06 = bereken(&json!({
            "soort": "herbestelpunt", "verkoop_per_dag": 6, "levertijd_dagen": 10,
            "veiligheidsvoorraad": 20, "huidige_voorraad": 92
        }))
        .unwrap();
        assert!(dh06.contains("80 stuks") && dh06.contains("12 stuks") && dh06.contains("2 dagen"), "{dh06}");

        let dh08 = bereken(&json!({
            "soort": "korting", "bedrag": "1.200", "korting_pct": 15
        }))
        .unwrap();
        assert!(dh08.contains("€ 180,00") && dh08.contains("€ 1.020,00"), "{dh08}");
    }

    #[test]
    fn btw_getalparsing_en_randgevallen_zonder_gokken_of_overflow() {
        // 0.125 en 0.500 blijven decimalen (nooit 125 of 500!), 18.000 blijft 18000.
        assert!((parse_nl_number("0.125").unwrap() - 0.125).abs() < 1e-9);
        assert!((parse_nl_number("0.500").unwrap() - 0.5).abs() < 1e-9);
        assert!((parse_nl_number("18.000").unwrap() - 18000.0).abs() < 1e-9);
        assert!((parse_nl_number("€ 1.200,50").unwrap() - 1200.5).abs() < 1e-9);

        // Cent-consistent btw terugrekenen (€ 1,05 bij 20%: € 0,88 + € 0,17 = € 1,05).
        let btw_cent = bereken(&json!({"soort": "btw", "bedrag": 1.05, "btw_pct": 20})).unwrap();
        assert!(btw_cent.contains("€ 0,88") && btw_cent.contains("€ 0,17"), "{btw_cent}");
        let btw_0 = bereken(&json!({"soort": "btw", "bedrag": 50, "btw_pct": 0})).unwrap();
        assert!(btw_0.contains("€ 50,00") && btw_0.contains("€ 0,00"), "{btw_0}");
        let btw_125 = bereken(&json!({"soort": "btw", "bedrag": 112.50, "btw_pct": 12.5})).unwrap();
        assert!(btw_125.contains("1,125") && btw_125.contains("€ 100,00"), "{btw_125}");

        // String "false" voor prijs_incl_btw wordt netjes als false gelezen; onzin wordt geweigerd.
        let excl_str = bereken(&json!({"soort": "marge", "verkoopprijs": 50, "btw_pct": 21, "prijs_incl_btw": "false", "inkoop": 20})).unwrap();
        assert!(excl_str.contains("€ 30,00") && excl_str.contains("60%"), "{excl_str}");
        assert!(bereken(&json!({"soort": "marge", "verkoopprijs": 50, "prijs_incl_btw": "misschien"})).is_err());

        // inkoopprijzen: null valt terug op totale_inkoop.
        let bn = bereken(&json!({"soort": "bundel", "prijzen": [30, 20], "inkoopprijzen": null, "totale_inkoop": 18, "korting_pct": 10})).unwrap();
        assert!(bn.contains("€ 27,00") && bn.contains("60%"), "{bn}");

        // Extreme uitkomsten geven nette fout i.p.v. i64-overflow.
        assert!(bereken(&json!({"soort": "herbestelpunt", "verkoop_per_dag": 1e9, "levertijd_dagen": 1e9})).is_err());

        // Negatieve marge of marge < 0,01 geeft geen break-even ROAS.
        let verlies = bereken(&json!({"soort": "roas", "verkoopprijs": 20, "directe_kosten": 25})).unwrap();
        assert!(verlies.contains("-€ 5,00") && verlies.contains("niet mogelijk"), "{verlies}");

        // 100% korting met inkoop geeft geen misleidende (0%).
        let k100 = bereken(&json!({"soort": "korting", "bedrag": 100, "korting_pct": 100, "inkoop": 10})).unwrap();
        assert!(k100.contains("-€ 10,00") && !k100.contains("(0%)"), "{k100}");

        // Geen btw-tarief gokken wanneer prijs_incl_btw waar is.
        assert!(bereken(&json!({"soort": "marge", "verkoopprijs": 50, "prijs_incl_btw": true})).unwrap_err().contains("gokt geen btw-tarief"));
    }

    #[test]
    fn aria_vraag_herkenning_rekent_alle_zes_sommen_en_weigert_valse_positieven() {
        let q1 = "Mijn verkoopprijs is 60,50 euro incl. 21% btw, mijn inkoopprijs is 22,00 euro excl. btw en verzendkosten zijn 4,50 euro excl. btw. Bereken de netto verkoopprijs excl. btw, de brutomarge in euro en het margepercentage.";
        let r1 = bereken_uit_vraag(q1).unwrap();
        assert!(r1.contains("€ 50,00") && r1.contains("€ 23,50") && r1.contains("47%"), "{r1}");

        // Ook als inkoopprijs VÓÓR verkoopprijs staat (mag nooit inkoopprijs als verkoopprijs pakken!).
        let q1_rev = "Bij een inkoopprijs van 22 euro, verzendkosten 4,50 euro en een verkoopprijs van 60,50 euro incl. 21% btw: wat is mijn marge?";
        let r1_rev = bereken_uit_vraag(q1_rev).unwrap();
        assert!(r1_rev.contains("€ 50,00") && r1_rev.contains("€ 23,50") && r1_rev.contains("47%"), "{r1_rev}");

        let q2 = "Een bestelling heeft een verkoopprijs van 40 euro excl. btw en directe kosten (inkoop plus verzending) van 16 euro. Wat zijn mijn maximale advertentiekosten per verkoop en mijn break-even ROAS?";
        let r2 = bereken_uit_vraag(q2).unwrap();
        assert!(r2.contains("€ 24,00") && r2.contains("1,67"), "{r2}");

        let q3 = "Ik heb 18.000 euro op de zakelijke rekening, moet een leveranciersfactuur van 9.000 euro vooruit betalen en mijn vaste lasten zijn 4.500 euro per maand. Hoeveel maanden buffer blijft er over?";
        let r3 = bereken_uit_vraag(q3).unwrap();
        assert!(r3.contains("€ 9.000,00") && r3.contains("2 maanden"), "{r3}");

        let q5 = "Ik wil een bundel maken van artikel A (verkoop 30 euro, inkoop 10 euro) en artikel B (verkoop 20 euro, inkoop 8 euro) met 10% bundelkorting. Wat zijn de bundelprijs, de totale inkoop, de brutomarge en het margepercentage?";
        let r5 = bereken_uit_vraag(q5).unwrap();
        assert!(r5.contains("€ 45,00") && r5.contains("€ 18,00") && r5.contains("€ 27,00") && r5.contains("60%"), "{r5}");

        let q6 = "Een artikel verkoopt gemiddeld 6 stuks per dag, de levertijd is 10 dagen, de veiligheidsvoorraad is 20 stuks en mijn huidige voorraad is 92 stuks. Wat is het herbestelpunt?";
        let r6 = bereken_uit_vraag(q6).unwrap();
        assert!(r6.contains("80 stuks") && r6.contains("12 stuks") && r6.contains("2 dagen"), "{r6}");

        let q8 = "Een grote klant wil 15% korting op een order van 1.200 euro excl. btw als we vandaag nog verzenden.";
        let r8 = bereken_uit_vraag(q8).unwrap();
        assert!(r8.contains("€ 180,00") && r8.contains("€ 1.020,00"), "{r8}");

        let q_btw = "Ik betaal € 60,50 incl. 21% btw, hoeveel is dat excl. btw?";
        let r_btw = bereken_uit_vraag(q_btw).unwrap();
        assert!(r_btw.contains("€ 50,00") && r_btw.contains("€ 10,50"), "{r_btw}");

        // Strikte afwijzing van valse positieven, factuurnummers, onvolledige kostenposten en regelvragen:
        for niet_rekenen in [
            "Hoi!",
            "Wat is het btw-tarief op een e-book?",
            "Ik breid mijn webshop uit naar Duitsland: vanaf welk drempelbedrag voor de EU-btw moet ik me daar registreren of OSS gebruiken?",
            "Ik verkoop een e-book voor 20 euro excl. btw, hoeveel btw reken ik erbij?",
            "Klant vroeg om 15% korting op factuur 2026001, zal ik akkoord gaan?",
            "Klant wil 10% korting op order 1042, wat vind je?",
            "Bij een bestelling van 3 stuks geef ik 10% korting",
            "Verkoopprijs 60,50 euro incl. 21% btw, inkoop 22 euro en 15% bol commissie: wat is mijn marge?",
            "Verkoopprijs 40 euro, directe kosten 16 euro (waarvan inkoop 12 euro): wat is mijn ROAS?",
            "Als ik mijn verkoopprijs verhoog van 40 naar 50 euro bij inkoop 20 euro, wat is mijn marge?",
            "Mijn vaste lasten zijn 54.000 euro per jaar en saldo 18.000 euro op de rekening: hoeveel buffer?",
            "Veiligheidsvoorraad van 5 dagen, 6 stuks per dag en levertijd 10 dagen: wat is mijn herbestelpunt?",
            "Mijn advertentie heeft een hoge CTR van 3,8% maar de productpagina converteert maar 0,4%.",
            "Wat zegt het beleid van bol?",
        ] {
            assert!(bereken_uit_vraag(niet_rekenen).is_none(), "moest None zijn: {niet_rekenen}");
        }
    }

    #[test]
    fn feiten_verzamel_geeft_exacte_berekening_mee_maar_nooit_bij_regelvragen() {
        let d = tempfile::tempdir().unwrap();
        let p = crate::store::Paths { config_dir: d.path().join("c"), data_dir: d.path().join("d") };
        let conn = crate::db::open(&p).unwrap();
        let s = crate::store::Settings::default();
        let o = crate::brain_core::feiten::Onderwerpen::default();
        let vraag = "Mijn verkoopprijs is 60,50 euro incl. 21% btw, inkoop 22 euro en verzendkosten 4,50 euro. Wat is mijn brutomarge?";
        let f = crate::brain_core::feiten::verzamel(&conn, &p, &s, &o, vraag, vraag);
        assert!(f.contains("Exacte berekening door ARNET") && f.contains("€ 50,00") && f.contains("€ 23,50") && f.contains("47%"), "{f}");

        let regel = "Ik verkoop een e-book voor 20 euro excl. btw, hoeveel btw reken ik erbij?";
        let f_regel = crate::brain_core::feiten::verzamel(&conn, &p, &s, &o, regel, regel);
        assert!(!f_regel.contains("Exacte berekening door ARNET"), "{f_regel}");
    }
}
