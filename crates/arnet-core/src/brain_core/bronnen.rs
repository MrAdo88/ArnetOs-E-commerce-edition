//! B399 (ARIA-feedback fase 5): eerlijke bronregel onder antwoorden met cijfers en feiten,
//! plus gedetailleerde uitleg op "waar komt dat vandaan?".
//!
//! Zeven bronsoorten:
//! - `koppeling` (met ophaaltijd)
//! - `administratie` (facturen, goedkeuringen, taken, logboek, automatiseringen, verkoopoverzicht)
//! - `kennisbank` (winkelvoorwaarden / kennisbank)
//! - `geheugen` (goedgekeurd geheugen en koppelingsvoorkeuren)
//! - `eigen_opgave` (cijfers die de gebruiker zelf in het gesprek noemde)
//! - `internet` (met link)
//! - `eigen_inschatting` (altijd gemarkeerd als er geen gemeten bron is)
//!
//! Weg bij groeten en gewone uitleg zonder cijfers of feiten.

use crate::db::err;
use crate::store::now;
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Bron {
    /// koppeling | administratie | kennisbank | geheugen | eigen_opgave | internet | eigen_inschatting
    pub soort: String,
    pub label: String,
    pub detail: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct BronOverzicht {
    pub short_line: String,
    pub items: Vec<Bron>,
}

/// Bevat het antwoord concrete cijfers, bedragen, percentages, links of duidelijke feitelijke/inschatting-uitspraken?
/// Bij groeten en gewone uitleg zonder cijfers of feiten blijft dit `false` zodat er geen ruis onder staat.
pub fn heeft_cijfers_of_feiten(answer: &str) -> bool {
    let trimmed = answer.trim();
    if trimmed.is_empty() {
        return false;
    }
    let lower = trimmed.to_lowercase();
    if lower.contains("http://") || lower.contains("https://") {
        return true;
    }
    if lower.contains('€') || lower.contains('%') {
        return true;
    }
    // Concrete cijfers (losse opsommingsnummers zoals "1. " aan het begin van een regel tellen niet op zichzelf mee).
    let has_data_number = trimmed.split('\n').any(|line| {
        let rest = line.trim_start();
        let after_bullet = rest
            .strip_prefix("- ")
            .or_else(|| rest.strip_prefix("• "))
            .or_else(|| {
                let digits = rest.chars().take_while(|c| c.is_ascii_digit()).count();
                if digits > 0 && digits <= 2 {
                    rest[digits..].strip_prefix(". ").or_else(|| rest[digits..].strip_prefix(") "))
                } else {
                    None
                }
            })
            .unwrap_or(rest);
        after_bullet.chars().any(|c| c.is_ascii_digit())
    });
    if has_data_number {
        return true;
    }
    const MARKERS: &[&str] = &[
        "grofweg",
        "inschatting",
        "gemiddeld in de branche",
        "winkelvoorwaarden",
        "volgens je voorwaarden",
        "goedgekeurd geheugen",
        "uitverkocht",
        "op voorraad",
        "openstaande factuur",
        "openstaande facturen",
        "openstaande goedkeuring",
        "openstaande goedkeuringen",
    ];
    MARKERS.iter().any(|m| lower.contains(m))
}

fn format_sync_time(iso: &str) -> String {
    if let Ok(dt) = chrono::DateTime::parse_from_rfc3339(iso) {
        let local = dt.with_timezone(&chrono::Local);
        let today = chrono::Local::now().date_naive();
        if local.date_naive() == today {
            return local.format("%H:%M").to_string();
        }
        return local.format("%d-%m %H:%M").to_string();
    }
    iso.chars().take(16).collect()
}

fn extract_urls(text: &str) -> Vec<String> {
    let mut urls = Vec::new();
    for token in text.split_whitespace() {
        let cleaned = token.trim_matches(|c: char| matches!(c, '(' | ')' | '[' | ']' | '<' | '>' | ',' | '.' | ';' | ':' | '"' | '\''));
        if (cleaned.starts_with("https://") || cleaned.starts_with("http://")) && !urls.iter().any(|u| u == cleaned) {
            urls.push(cleaned.to_string());
            if urls.len() >= 3 {
                break;
            }
        }
    }
    urls
}

fn user_gave_numbers(user_text: &str) -> bool {
    user_text.contains('€') || user_text.contains('%') || user_text.chars().any(|c| c.is_ascii_digit())
}

fn looks_like_estimate(answer_lower: &str) -> bool {
    const HINTS: &[&str] = &[
        "grofweg",
        "inschatting",
        "algemene ervaring",
        "geen bron",
        "gemiddeld in de branche",
        "richtwaarde",
        "ongeveer",
        "vaak tussen",
        "roughly",
        "estimate",
    ];
    HINTS.iter().any(|h| answer_lower.contains(h))
}

/// Stelt het echte bronoverzicht samen op basis van wat ARNET daadwerkelijk meegaf.
/// Geeft `None` terug bij groeten en uitleg zonder cijfers of feiten.
pub fn bepaal(
    conn: &Connection,
    feiten: &str,
    kennis: &str,
    user_text: &str,
    answer: &str,
    direct_shop: bool,
) -> Option<BronOverzicht> {
    if !direct_shop && !heeft_cijfers_of_feiten(answer) {
        return None;
    }
    let answer_lower = answer.to_lowercase();
    let feiten_lower = feiten.to_lowercase();
    let no_facts = feiten.trim().is_empty() || feiten_lower.starts_with("(geen cijfers nodig");
    let mut items: Vec<Bron> = Vec::new();

    // 1. Koppeling (met echte ophaaltijd)
    if direct_shop || (!no_facts && (feiten_lower.contains("shopify") || feiten_lower.contains("webshop") || feiten_lower.contains("bestelling") || feiten_lower.contains("producten") || feiten_lower.contains("verkoop"))) {
        if let Ok(shop) = crate::shopify::summary(conn) {
            if let Some(sync) = shop.last_sync.as_deref() {
                let tijd = format_sync_time(sync);
                let naam = shop.shop_name.unwrap_or_else(|| "Shopify".into());
                items.push(Bron {
                    soort: "koppeling".into(),
                    label: format!("Shopify ({tijd})"),
                    detail: format!("Koppeling {naam} — laatst opgehaald op {tijd} ({} producten).", shop.product_count),
                });
            }
        }
    }
    if !no_facts && feiten_lower.contains("woocommerce") {
        if let Ok(w) = crate::woo::status(conn) {
            if let Some(sync) = w.last_sync.as_deref() {
                let tijd = format_sync_time(sync);
                items.push(Bron {
                    soort: "koppeling".into(),
                    label: format!("WooCommerce ({tijd})"),
                    detail: format!("Koppeling WooCommerce — laatst opgehaald op {tijd} ({} producten).", w.items),
                });
            }
        }
    }
    if !no_facts && feiten_lower.contains("bol.com") {
        if let Ok(b) = crate::bol::status(conn) {
            if let Some(sync) = b.last_sync.as_deref() {
                let tijd = format_sync_time(sync);
                items.push(Bron {
                    soort: "koppeling".into(),
                    label: format!("bol.com ({tijd})"),
                    detail: format!("Koppeling bol.com — laatst opgehaald op {tijd} ({} aanbiedingen).", b.offers),
                });
            }
        }
    }

    // 2. Administratie (eigen ARNET-gegevens)
    if !no_facts {
        let mut admin_parts: Vec<&str> = Vec::new();
        if feiten_lower.contains("- facturen:") {
            admin_parts.push("facturen");
        }
        if feiten_lower.contains("- goedkeuringen:") {
            admin_parts.push("goedkeuringen");
        }
        if feiten_lower.contains("- taken:") || feiten_lower.contains("opdrachten die nu bij de gebruiker liggen") {
            admin_parts.push("taken & opdrachten");
        }
        if feiten_lower.contains("- actielogboek") {
            admin_parts.push("actielogboek");
        }
        if feiten_lower.contains("- automatiseringen") || feiten_lower.contains("automatiseringsvoorstellen") {
            admin_parts.push("automatiseringen");
        }
        if feiten_lower.contains("- verkoop ") || feiten_lower.contains("- best verkopende") {
            admin_parts.push("verkoopcijfers");
        }
        if !admin_parts.is_empty() {
            items.push(Bron {
                soort: "administratie".into(),
                label: "Administratie".into(),
                detail: format!("Eigen ARNET-administratie ({}).", admin_parts.join(", ")),
            });
        }
    }

    // 3. Winkelvoorwaarden / kennisbank
    let has_kennisbank = !kennis.trim().is_empty()
        && (kennis.contains("Kennisbank") || kennis.contains("voorwaarden") || kennis.contains("Leren") || answer_lower.contains("winkelvoorwaarden"));
    if has_kennisbank {
        items.push(Bron {
            soort: "kennisbank".into(),
            label: "Winkelvoorwaarden / kennisbank".into(),
            detail: "Eigen winkelvoorwaarden en kennisbank uit ARNET.".into(),
        });
    }

    // 4. Goedgekeurd geheugen
    let has_geheugen = (!no_facts && feiten_lower.contains("voorkeuren"))
        || (!kennis.trim().is_empty() && !has_kennisbank)
        || kennis.contains("Geheugen")
        || kennis.contains("voorkeur");
    if has_geheugen {
        items.push(Bron {
            soort: "geheugen".into(),
            label: "Goedgekeurd geheugen".into(),
            detail: "Eerder door jou goedgekeurde voorkeuren en afspraken in het geheugen.".into(),
        });
    }

    // 5. Internet (met link)
    let urls = extract_urls(answer);
    if !urls.is_empty() {
        let first_host = urls[0]
            .trim_start_matches("https://")
            .trim_start_matches("http://")
            .split('/')
            .next()
            .unwrap_or("internet");
        items.push(Bron {
            soort: "internet".into(),
            label: format!("Internet ({first_host})"),
            detail: format!("Genoemde weblink(s): {}", urls.join(", ")),
        });
    }

    // 6. Eigen opgave van de gebruiker
    if user_gave_numbers(user_text) && items.is_empty() && !looks_like_estimate(&answer_lower) {
        items.push(Bron {
            soort: "eigen_opgave".into(),
            label: "Eigen opgave".into(),
            detail: "Gebaseerd op de cijfers die je zelf in je bericht opgaf.".into(),
        });
    }

    // 7. Eigen inschatting (altijd gemarkeerd)
    let has_hard_source = items.iter().any(|b| matches!(b.soort.as_str(), "koppeling" | "administratie" | "kennisbank" | "geheugen" | "internet" | "eigen_opgave"));
    if !has_hard_source || looks_like_estimate(&answer_lower) {
        items.push(Bron {
            soort: "eigen_inschatting".into(),
            label: "Eigen inschatting (geen gemeten bron)".into(),
            detail: "Globale inschatting of algemene ervaring van het taalmodel — niet gemeten uit jouw gekoppelde gegevens.".into(),
        });
    }

    if items.is_empty() {
        return None;
    }

    let labels: Vec<&str> = items.iter().map(|b| b.label.as_str()).collect();
    let short_line = format!("Bron: {}", labels.join(" · "));
    Some(BronOverzicht { short_line, items })
}

/// Vraagt de gebruiker naar de herkomst van het vorige antwoord ("waar komt dat vandaan?")?
pub fn vraagt_bron(text: &str) -> bool {
    let t = text
        .trim()
        .to_lowercase()
        .trim_end_matches(['?', '!', '.', ' '])
        .to_string();
    const EXACT: &[&str] = &[
        "waar komt dat vandaan",
        "waar komt dit vandaan",
        "waar komen die cijfers vandaan",
        "waar komen deze cijfers vandaan",
        "waar haal je dat vandaan",
        "waar haal je dit vandaan",
        "waar baseer je dat op",
        "waarop baseer je dat",
        "wat is je bron",
        "wat zijn je bronnen",
        "welke bron gebruikte je",
        "welke bronnen gebruikte je",
        "welke bronnen heb je gebruikt",
        "welke bron heb je gebruikt",
        "toon je bronnen",
        "geef je bronnen",
        "where does that come from",
        "where did that come from",
        "what is your source",
        "what are your sources",
    ];
    EXACT.iter().any(|p| t == *p)
}

fn kind_label(soort: &str) -> &'static str {
    match soort {
        "koppeling" => "Koppeling",
        "administratie" => "Administratie",
        "kennisbank" => "Winkelvoorwaarden / kennisbank",
        "geheugen" => "Goedgekeurd geheugen",
        "eigen_opgave" => "Eigen opgave",
        "internet" => "Internet",
        "eigen_inschatting" => "Eigen inschatting",
        _ => "Bron",
    }
}

/// Gedetailleerde uitleg van het bronoverzicht als de gebruiker "waar komt dat vandaan?" vraagt.
pub fn details_tekst(ov: Option<&BronOverzicht>, english: bool) -> String {
    match ov {
        Some(o) if !o.items.is_empty() => {
            let head = if english {
                "Sources used for my previous answer:"
            } else {
                "Dit zijn de bronnen achter mijn vorige antwoord:"
            };
            let lines: Vec<String> = o
                .items
                .iter()
                .map(|b| format!("- {} ({}): {}", b.label, kind_label(&b.soort), b.detail))
                .collect();
            format!("{head}\n{}", lines.join("\n"))
        }
        _ => {
            if english {
                "My previous answer did not use measured figures or external sources — it was general explanation or a conversational reply.".into()
            } else {
                "Bij mijn vorige antwoord zijn geen gemeten cijfers of koppelingen gebruikt — het was een gewone reactie of algemene uitleg.".into()
            }
        }
    }
}

pub fn save(conn: &Connection, message_id: i64, ov: &BronOverzicht) -> Result<(), String> {
    let details_json = serde_json::to_string(&ov.items).map_err(|e| e.to_string())?;
    conn.execute(
        "INSERT OR REPLACE INTO message_sources (message_id, short_line, details_json, created_at) VALUES (?1, ?2, ?3, ?4)",
        params![message_id, ov.short_line, details_json, now()],
    )
    .map_err(err)?;
    Ok(())
}

pub fn load_for_conversation(conn: &Connection, conversation_id: i64) -> Result<HashMap<i64, BronOverzicht>, String> {
    let mut stmt = conn
        .prepare(
            "SELECT ms.message_id, ms.short_line, ms.details_json
             FROM message_sources ms
             JOIN conversation_messages cm ON cm.id = ms.message_id
             WHERE cm.conversation_id = ?1",
        )
        .map_err(err)?;
    let rows = stmt
        .query_map([conversation_id], |r| {
            Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?))
        })
        .map_err(err)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(err)?;
    let mut map = HashMap::new();
    for (msg_id, short_line, json) in rows {
        let items: Vec<Bron> = serde_json::from_str(&json).unwrap_or_default();
        if !short_line.is_empty() {
            map.insert(msg_id, BronOverzicht { short_line, items });
        }
    }
    Ok(map)
}

pub fn latest_for_conversation(conn: &Connection, conversation_id: i64) -> Result<Option<BronOverzicht>, String> {
    let row: Option<(String, String)> = conn
        .query_row(
            "SELECT ms.short_line, ms.details_json
             FROM message_sources ms
             JOIN conversation_messages cm ON cm.id = ms.message_id
             WHERE cm.conversation_id = ?1
             ORDER BY ms.message_id DESC
             LIMIT 1",
            [conversation_id],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .optional()
        .map_err(err)?;
    Ok(row.map(|(short_line, json)| BronOverzicht {
        short_line,
        items: serde_json::from_str(&json).unwrap_or_default(),
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::open_in_memory;

    #[test]
    fn b399_geen_bronregel_bij_groeten_en_uitleg() {
        let conn = open_in_memory().unwrap();
        assert!(bepaal(&conn, "(geen cijfers nodig)", "", "hoi", "Hoi! Waarmee kan ik je helpen?", false).is_none());
        assert!(bepaal(&conn, "(geen cijfers nodig)", "", "wat is SEO?", "SEO helpt je webshop beter gevonden te worden in zoekmachines.", false).is_none());
    }

    #[test]
    fn b399_eigen_inschatting_altijd_gemarkeerd() {
        let conn = open_in_memory().unwrap();
        let ov = bepaal(&conn, "(geen cijfers nodig)", "", "wat is de gemiddelde conversie?", "Grofweg ligt de conversie in e-commerce rond de 2%.", false).unwrap();
        assert!(ov.short_line.contains("Eigen inschatting"), "{}", ov.short_line);
        assert!(ov.items.iter().any(|b| b.soort == "eigen_inschatting"));
    }

    #[test]
    fn b399_administratie_en_eigen_opgave_en_internet() {
        let conn = open_in_memory().unwrap();
        let admin = bepaal(&conn, "- Facturen: 3 openstaand (€450,00)", "", "hoe staan mijn facturen?", "Er staan 3 facturen open voor €450,00.", false).unwrap();
        assert_eq!(admin.short_line, "Bron: Administratie");

        let own = bepaal(&conn, "(geen cijfers nodig)", "", "mijn marge is 40% op €50", "Bij 40% marge op €50 houd je €20 over.", false).unwrap();
        assert_eq!(own.short_line, "Bron: Eigen opgave");

        let net = bepaal(&conn, "(geen cijfers nodig)", "", "zoek nieuws", "Lees meer op https://tweakers.net/nieuws/123.", false).unwrap();
        assert!(net.short_line.contains("Internet (tweakers.net)"), "{}", net.short_line);
    }

    #[test]
    fn b399_herkent_waar_komt_dat_vandaan() {
        assert!(vraagt_bron("Waar komt dat vandaan?"));
        assert!(vraagt_bron("welke bronnen heb je gebruikt?"));
        assert!(vraagt_bron("Where does that come from?"));
        assert!(!vraagt_bron("Waar komt bestelling #1001 vandaan?"));
    }
}
