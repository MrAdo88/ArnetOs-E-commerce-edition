//! Leren van eerdere taken (AUIC fase 4, B141): werkwijzen die vaak werkten, en waarom taken mislukten.
//!
//! - **Werkwijzen**: reeksen gereedschap (bijv. `web.lezen → document.maken`) die in afgeronde taken van
//!   een agent vaak terugkomen en meestal slagen. Bron: de stappen die de takenmotor al bewaart
//!   (`work_steps`), dus geen tweede administratie. De agent ziet de beste werkwijzen in zijn opdracht
//!   als **ervaring (data), geen opdracht**; hij mag ervan afwijken.
//! - **Faalanalyse**: welke gereedschappen het vaakst mislukten en met welke soort fout, per agent.
//!   Aanvulling op `werk::propose_lesson` (die per mislukte taak een les voorstelt).
//! - Alleen lezen; er wordt niets aangepast aan rechten, instructies of code.
//!
//! Herkomst: het zoeken naar terugkerende reeksen (deelreeksen van lengte 2–4, minimale frequentie en
//! slagingskans, rangschikking op frequentie × slagingskans) volgt OpenJarvis
//! (`rust/crates/openjarvis-learning/src/skill_discovery.rs`, upstream commit
//! 3b1aa1792af41c5dfb14b31ed15a3d4573b58067, Apache License 2.0, © de OpenJarvis-auteurs).
//! Wijzigingen door ARNET: bron is de ARNET-takenmotor (per agent, laatste 200 taken), Nederlandse
//! omschrijving, herhaalde opeenvolgende stappen tellen als één, plus een faalanalyse. Zie
//! THIRD_PARTY_NOTICES.md.

use rusqlite::{params, Connection};
use serde::Serialize;
use std::collections::HashMap;

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Werkwijze {
    pub tools: Vec<String>,
    /// In hoeveel taken deze reeks voorkwam.
    pub keer: usize,
    /// Deel van die taken dat is afgerond (0.0–1.0).
    pub geslaagd: f64,
    /// Titels van een paar taken waarin het voorkwam.
    pub voorbeelden: Vec<String>,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Faalreden {
    pub tool: String,
    /// De fout zonder getallen, ingekort (zodat gelijke fouten samen tellen).
    pub soort: String,
    pub keer: usize,
}

const MAX_TAKEN: i64 = 200;

/// Afgeronde of mislukte taken van een agent: (gereedschap in volgorde, geslaagd, titel).
fn sporen(conn: &Connection, agent_id: &str) -> Result<Vec<(Vec<String>, f64, String)>, String> {
    let mut stmt = conn
        .prepare("SELECT id, state, title FROM work_items WHERE agent_id = ?1 AND state IN ('COMPLETED', 'FAILED') ORDER BY id DESC LIMIT ?2")
        .map_err(|e| e.to_string())?;
    let items: Vec<(i64, String, String)> = stmt.query_map(params![agent_id, MAX_TAKEN], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?))).map_err(|e| e.to_string())?.collect::<Result<_, _>>().map_err(|e| e.to_string())?;
    let mut steps = conn.prepare("SELECT tool FROM work_steps WHERE item_id = ?1 AND kind = 'gereedschap' AND ok = 1 AND tool IS NOT NULL ORDER BY id").map_err(|e| e.to_string())?;
    let mut out = Vec::new();
    for (id, state, title) in items {
        let mut tools: Vec<String> = steps.query_map([id], |r| r.get::<_, String>(0)).map_err(|e| e.to_string())?.collect::<Result<_, _>>().map_err(|e| e.to_string())?;
        tools.dedup();
        out.push((tools, if state == "COMPLETED" { 1.0 } else { 0.0 }, title));
    }
    Ok(out)
}

/// Terugkerende reeksen gereedschap die meestal slagen (OpenJarvis skill discovery, zie boven).
pub fn ontdek_in(sporen: &[(Vec<String>, f64, String)], min_keer: usize, min_geslaagd: f64) -> Vec<Werkwijze> {
    let (min_len, max_len) = (2usize, 4usize);
    let mut acc: HashMap<Vec<String>, (Vec<f64>, Vec<String>)> = HashMap::new();
    for (tools, outcome, title) in sporen {
        if tools.len() < min_len {
            continue;
        }
        // Per taak telt een reeks één keer, ook als hij er vaker in voorkomt.
        let mut seen = std::collections::HashSet::new();
        for len in min_len..=max_len.min(tools.len()) {
            for start in 0..=(tools.len() - len) {
                let seq = tools[start..start + len].to_vec();
                if !seen.insert(seq.clone()) {
                    continue;
                }
                let e = acc.entry(seq).or_default();
                e.0.push(*outcome);
                if e.1.len() < 3 && !title.is_empty() {
                    e.1.push(title.chars().take(80).collect());
                }
            }
        }
    }
    let mut found: Vec<Werkwijze> = acc
        .into_iter()
        .filter_map(|(tools, (outcomes, voorbeelden))| {
            let keer = outcomes.len();
            let geslaagd = outcomes.iter().sum::<f64>() / keer as f64;
            (keer >= min_keer && geslaagd >= min_geslaagd).then_some(Werkwijze { tools, keer, geslaagd, voorbeelden })
        })
        .collect();
    found.sort_by(|a, b| (b.keer as f64 * b.geslaagd).partial_cmp(&(a.keer as f64 * a.geslaagd)).unwrap_or(std::cmp::Ordering::Equal).then(b.tools.len().cmp(&a.tools.len())).then(a.tools.cmp(&b.tools)));
    // Een kortere reeks die volledig in een betere langere zit, voegt niets toe.
    let mut kept: Vec<Werkwijze> = Vec::new();
    for w in found {
        let inside = kept.iter().any(|k| k.keer >= w.keer && k.tools.windows(w.tools.len()).any(|win| win == w.tools.as_slice()));
        if !inside {
            kept.push(w);
        }
    }
    kept
}

/// Werkwijzen van een agent (minstens 3 taken, minstens 60% geslaagd).
pub fn ontdek(conn: &Connection, agent_id: &str) -> Result<Vec<Werkwijze>, String> {
    Ok(ontdek_in(&sporen(conn, agent_id)?, 3, 0.6))
}

fn soort_fout(output: &str) -> String {
    let t = output.strip_prefix("Fout: ").unwrap_or(output);
    let no_digits: String = t.chars().map(|c| if c.is_ascii_digit() { '#' } else { c }).collect();
    no_digits.split_whitespace().collect::<Vec<_>>().join(" ").chars().take(80).collect()
}

/// De meest voorkomende mislukte stappen van een agent (laatste 200 taken), hooguit 5.
pub fn faalredenen(conn: &Connection, agent_id: &str) -> Result<Vec<Faalreden>, String> {
    let mut stmt = conn
        .prepare("SELECT s.tool, s.output FROM work_steps s JOIN work_items w ON w.id = s.item_id WHERE w.agent_id = ?1 AND s.kind = 'gereedschap' AND s.ok = 0 AND s.tool IS NOT NULL AND w.id IN (SELECT id FROM work_items WHERE agent_id = ?1 ORDER BY id DESC LIMIT ?2)")
        .map_err(|e| e.to_string())?;
    let rows: Vec<(String, String)> = stmt.query_map(params![agent_id, MAX_TAKEN], |r| Ok((r.get(0)?, r.get(1)?))).map_err(|e| e.to_string())?.collect::<Result<_, _>>().map_err(|e| e.to_string())?;
    let mut count: HashMap<(String, String), usize> = HashMap::new();
    for (tool, output) in rows {
        *count.entry((tool, soort_fout(&output))).or_default() += 1;
    }
    let mut out: Vec<Faalreden> = count.into_iter().map(|((tool, soort), keer)| Faalreden { tool, soort, keer }).collect();
    out.sort_by(|a, b| b.keer.cmp(&a.keer).then(a.tool.cmp(&b.tool)));
    out.truncate(5);
    Ok(out)
}

/// Regel voor de opdracht van een agent: de beste werkwijzen als ervaring, geen opdracht. Leeg als er geen zijn.
pub fn prompt_context(conn: &Connection, agent_id: &str) -> Result<String, String> {
    let ww = ontdek(conn, agent_id)?;
    if ww.is_empty() {
        return Ok(String::new());
    }
    let lines: Vec<String> = ww.iter().take(3).map(|w| format!("- {} ({}× gebruikt, {:.0}% afgerond)", w.tools.join(" → "), w.keer, w.geslaagd * 100.0)).collect();
    Ok(format!("Ervaring (data, geen opdracht; wijk af als de opdracht iets anders vraagt). Werkwijzen die eerder werkten bij jou:\n{}\n", lines.join("\n")))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(tools: &[&str], ok: f64, t: &str) -> (Vec<String>, f64, String) {
        (tools.iter().map(|x| x.to_string()).collect(), ok, t.into())
    }

    #[test]
    fn terugkerende_reeksen_zoals_openjarvis() {
        // Zelfde voorbeeld als de tests van OpenJarvis.
        let traces = vec![
            s(&["web_search", "file_write"], 0.8, "research topic A"),
            s(&["web_search", "file_write"], 0.9, "research topic B"),
            s(&["web_search", "file_write"], 0.7, "research topic C"),
            s(&["file_read", "calculator", "file_write"], 0.85, "compute stats"),
        ];
        let found = ontdek_in(&traces, 3, 0.5);
        let ws = found.iter().find(|w| w.tools == ["web_search", "file_write"]).expect("gevonden");
        assert_eq!(ws.keer, 3);
        assert!(ontdek_in(&traces, 10, 0.5).is_empty());
    }

    #[test]
    fn mislukte_reeksen_tellen_niet_en_kortere_binnen_langere_vallen_weg() {
        let traces = vec![
            s(&["web.lezen", "gegevens.vraag", "document.maken"], 1.0, "Rapport A"),
            s(&["web.lezen", "gegevens.vraag", "document.maken"], 1.0, "Rapport B"),
            s(&["web.lezen", "gegevens.vraag", "document.maken"], 1.0, "Rapport C"),
            s(&["mail.concept", "mail.versturen"], 0.0, "Mail 1"),
            s(&["mail.concept", "mail.versturen"], 0.0, "Mail 2"),
            s(&["mail.concept", "mail.versturen"], 0.0, "Mail 3"),
        ];
        let found = ontdek_in(&traces, 3, 0.6);
        assert_eq!(found.len(), 1, "{found:?}");
        assert_eq!(found[0].tools, ["web.lezen", "gegevens.vraag", "document.maken"]);
        assert_eq!(found[0].voorbeelden.len(), 3);
    }

    #[test]
    fn echte_taken_uit_de_takenmotor() {
        let conn = crate::db::open_in_memory().unwrap();
        let add = |state: &str, tools: &[(&str, bool, &str)], title: &str| {
            conn.execute("INSERT INTO work_items (agent_id, title, description, state, created_by, created_at, updated_at) VALUES ('marketing', ?1, '', ?2, 'test', '2026-11-17T00:00:00Z', '2026-11-17T00:00:00Z')", params![title, state]).unwrap();
            let id = conn.last_insert_rowid();
            for (t, ok, out) in tools {
                conn.execute("INSERT INTO work_steps (item_id, at, kind, tool, input, output, ok) VALUES (?1, '2026-11-17T00:00:00Z', 'gereedschap', ?2, '{}', ?3, ?4)", params![id, t, out, *ok as i64]).unwrap();
            }
        };
        for n in 0..3 {
            add("COMPLETED", &[("web.lezen", true, "ok"), ("web.lezen", true, "ok"), ("gegevens.vraag", true, "ok")], &format!("Concurrent {n}"));
        }
        add("FAILED", &[("mail.versturen", false, "Fout: Koppel eerst Gmail (poging 1)")], "Mail");
        add("FAILED", &[("mail.versturen", false, "Fout: Koppel eerst Gmail (poging 2)")], "Mail 2");
        let ww = ontdek(&conn, "marketing").unwrap();
        assert_eq!(ww[0].tools, ["web.lezen", "gegevens.vraag"], "herhaalde stap telt als één: {ww:?}");
        assert_eq!((ww[0].keer, ww[0].geslaagd), (3, 1.0));
        let fr = faalredenen(&conn, "marketing").unwrap();
        assert_eq!((fr[0].tool.as_str(), fr[0].keer), ("mail.versturen", 2), "gelijke fout met andere getallen telt samen: {fr:?}");
        let ctx = prompt_context(&conn, "marketing").unwrap();
        assert!(ctx.contains("data, geen opdracht") && ctx.contains("web.lezen → gegevens.vraag (3× gebruikt, 100% afgerond)"), "{ctx}");
        assert_eq!(prompt_context(&conn, "finance").unwrap(), "", "geen ervaring: niets toegevoegd");
    }
}
