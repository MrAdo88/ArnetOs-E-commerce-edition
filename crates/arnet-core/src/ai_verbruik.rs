//! AI-verbruik per model in één overzicht (AUIC fase 2, B148).
//!
//! Leest alleen de bestaande boekhouding `ai_usage` (elke AI-aanroep van agents, ARIA en tests). Eerlijk:
//! een model zonder bekende prijs heeft kosten "onbekend" (`None`), nooit €0; lokale modellen (Ollama, ARNET LLM)
//! zijn gratis en tellen als €0 alleen als de boekhouding dat zo vastlegde. Geen gebruik = lege lijst, geen nullen.

use crate::db::today;
use rusqlite::{params, Connection};
use serde::Serialize;

#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct ModelVerbruik {
    pub provider: String,
    pub model: String,
    pub aanroepen: i64,
    pub input_tokens: i64,
    pub output_tokens: i64,
    /// Kosten in duizendsten van een cent; `None` als minstens één aanroep geen bekende prijs had.
    pub kosten_millicents: Option<i64>,
    /// Aantal aanroepen zonder bekende prijs.
    pub onbekende_kosten: i64,
    /// Hoeveel verschillende agents dit model gebruikten.
    pub agents: i64,
    /// Gemiddelde tokens per aanroep (invoer + uitvoer).
    pub gemiddeld_tokens: i64,
}

fn err(e: rusqlite::Error) -> String {
    e.to_string()
}

/// Verbruik per model voor "vandaag" of "maand" (deze kalendermaand), meest gebruikte eerst.
pub fn per_model(conn: &Connection, periode: &str) -> Result<Vec<ModelVerbruik>, String> {
    let day = today();
    let pattern = match periode {
        "vandaag" => day.clone(),
        "maand" => format!("{}%", &day[..7]),
        other => return Err(format!("Onbekende periode: {other} (kies vandaag of maand)")),
    };
    let mut stmt = conn
        .prepare(
            "SELECT provider, model, COUNT(*), COALESCE(SUM(input_tokens), 0), COALESCE(SUM(output_tokens), 0),
                    COALESCE(SUM(cost_millicents), 0), COUNT(*) - COUNT(cost_millicents), COUNT(DISTINCT agent_id)
             FROM ai_usage WHERE day LIKE ?1
             GROUP BY provider, model
             ORDER BY SUM(input_tokens + output_tokens) DESC, provider, model",
        )
        .map_err(err)?;
    let rows = stmt
        .query_map(params![pattern], |r| {
            let aanroepen: i64 = r.get(2)?;
            let input_tokens: i64 = r.get(3)?;
            let output_tokens: i64 = r.get(4)?;
            let kosten: i64 = r.get(5)?;
            let onbekend: i64 = r.get(6)?;
            Ok(ModelVerbruik {
                provider: r.get(0)?,
                model: r.get(1)?,
                aanroepen,
                input_tokens,
                output_tokens,
                kosten_millicents: if onbekend > 0 { None } else { Some(kosten) },
                onbekende_kosten: onbekend,
                agents: r.get(7)?,
                gemiddeld_tokens: if aanroepen > 0 { (input_tokens + output_tokens) / aanroepen } else { 0 },
            })
        })
        .map_err(err)?;
    rows.collect::<Result<_, _>>().map_err(err)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::open_in_memory;

    /// (agent, dag, aanbieder, model, tokens in, tokens uit, kosten)
    type Rij<'a> = (&'a str, &'a str, &'a str, &'a str, i64, i64, Option<i64>);

    fn add(conn: &Connection, (agent, day, provider, model, i, o, cost): Rij) {
        conn.execute(
            "INSERT INTO ai_usage (agent_id, day, created_at, provider, model, input_tokens, output_tokens, cost_millicents, kind) VALUES (?1, ?2, 'x', ?3, ?4, ?5, ?6, ?7, 'taak')",
            params![agent, day, provider, model, i, o, cost],
        )
        .unwrap();
    }

    #[test]
    fn per_model_telt_eerlijk() {
        let conn = open_in_memory().unwrap();
        assert!(per_model(&conn, "maand").unwrap().is_empty(), "geen gebruik = lege lijst, geen nullen");
        let d = today();
        add(&conn, ("marketing", &d, "ollama", "qwen2.5:7b", 1000, 200, Some(0)));
        add(&conn, ("finance", &d, "ollama", "qwen2.5:7b", 500, 100, Some(0)));
        add(&conn, ("ceo", &d, "anthropic", "claude-x", 300, 50, Some(1200)));
        add(&conn, ("ceo", &d, "openrouter", "onbekend-model", 100, 10, None));
        add(&conn, ("ceo", "2000-01-01", "ollama", "oud", 9999, 9999, Some(0)));
        let m = per_model(&conn, "maand").unwrap();
        assert_eq!(m.len(), 3, "andere maanden tellen niet mee");
        assert_eq!(m[0].model, "qwen2.5:7b", "meest gebruikte eerst");
        assert_eq!((m[0].aanroepen, m[0].input_tokens, m[0].output_tokens, m[0].agents, m[0].gemiddeld_tokens), (2, 1500, 300, 2, 900));
        assert_eq!(m[0].kosten_millicents, Some(0), "lokaal: gratis");
        let claude = m.iter().find(|x| x.provider == "anthropic").unwrap();
        assert_eq!(claude.kosten_millicents, Some(1200));
        let onbekend = m.iter().find(|x| x.provider == "openrouter").unwrap();
        assert_eq!((onbekend.kosten_millicents, onbekend.onbekende_kosten), (None, 1), "onbekende prijs is nooit €0");
        assert_eq!(per_model(&conn, "vandaag").unwrap().len(), 3);
        assert!(per_model(&conn, "jaar").is_err());
    }
}
