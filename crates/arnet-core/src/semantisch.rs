//! Semantisch lokaal geheugen (Fase 0, ARNET Brain 3.0): hybride zoeken in `arnet.db`.
//!
//! Combineert twee technieken volledig lokaal en offline (Windows, macOS en Linux, zonder losse database):
//! 1. **SQLite FTS5 (BM25):** razendsnel exact en voorvoegsel-zoeken op woorden.
//! 2. **Dichte vector-index (`memory_vectors`, SCHEMA_V68):** meertalige subwoord- en karakter-n-gram
//!    projectie (256 dimensies, werkt voor Nederlands, Engels én Arabisch) die samenstellingen,
//!    vervoegingen en lichte spelfouten herkent (bijv. "verzendkosten" ↔ "verzenden", "facturen" ↔
//!    "facturatie", "الشحن" ↔ "شحن").
//! 3. **Reciprocal Rank Fusion (RRF):** voegt beide ranglijsten eerlijk samen.
//!
//! Optioneel: als een gebruiker lokaal een Ollama-embeddingmodel draait (bijv. `nomic-embed-text` of
//! `bge-m3`), kan `embed_ollama` echte neurale embeddings ophalen via `http::agent`.

use crate::db::err;
use crate::geheugen::Memory;
use crate::store::now;
use rusqlite::{params, Connection, OptionalExtension};
use std::collections::{HashMap, HashSet};
use std::time::Duration;

pub const LOCAL_MODEL: &str = "arnet-ngram-512";
pub const DIMS: usize = 512;
const MIN_COSINE: f32 = 0.16;
const MIN_NEURAL_COSINE: f32 = 0.28;
const RRF_K: f32 = 60.0;

/// Aanbevolen lokale Ollama-modellen voor semantische RAG (naam, Nederlandse uitleg, grootte in MB).
pub const EMBED_MODELS: [(&str, &str, u64); 3] = [
    ("nomic-embed-text", "Compact en snel (±270 MB, 768 dimensies)", 270),
    ("bge-m3", "Meertalig topmodel NL/EN/AR (±1,2 GB, 1024 dimensies)", 1200),
    ("mxbai-embed-large", "Extra nauwkeurig voor lange documenten (±670 MB, 1024 dimensies)", 670),
];

/// Volgorde bij automatisch herkennen van een al geïnstalleerd lokaal Ollama-embeddingmodel.
const DETECT_CANDIDATES: [&str; 5] = [
    "bge-m3",
    "nomic-embed-text",
    "mxbai-embed-large",
    "snowflake-arctic-embed",
    "all-minilm",
];

fn fnv1a_64(bytes: &[u8], seed: u64) -> u64 {
    let mut h: u64 = 0xcbf29ce484222325 ^ seed;
    for &b in bytes {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3);
    }
    h
}

fn add_feature(vec: &mut [f32; DIMS], token: &str, weight: f32) {
    let h1 = fnv1a_64(token.as_bytes(), 0x517cc1b727220a95);
    let h2 = fnv1a_64(token.as_bytes(), 0x9e3779b97f4a7c15);
    let idx = (h1 as usize) % DIMS;
    let sign = if (h2 & 1) == 0 { 1.0 } else { -1.0 };
    vec[idx] += sign * weight;
}

/// Normaliseert tekst naar losse Unicode-woorden (Latijns + Arabisch + cijfers).
fn tokenize(text: &str) -> Vec<String> {
    text.to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| !w.is_empty() && w.chars().count() >= 2)
        .map(str::to_string)
        .collect()
}

/// Maakt een genormaliseerde 512-dimensionale vector (L2 = 1) voor meertalige tekst (NL/EN/AR).
pub fn embed_local(text: &str) -> Vec<f32> {
    let mut v = [0.0f32; DIMS];
    let words = tokenize(text);
    for w in &words {
        // Volledig woord weegt het zwaarst.
        add_feature(&mut v, &format!("w:{w}"), 2.5);
        // Arabische voorvoegsels ("ال", "لل", "وال", "بال") normaliseren zodat "الشحن" ↔ "شحن" matchen.
        let stemmed = w
            .strip_prefix("وال")
            .or_else(|| w.strip_prefix("بال"))
            .or_else(|| w.strip_prefix("لل"))
            .or_else(|| w.strip_prefix("ال"))
            .filter(|s| s.chars().count() >= 2)
            .unwrap_or(w.as_str());
        if stemmed != w {
            add_feature(&mut v, &format!("w:{stemmed}"), 2.5);
        }
        let chars: Vec<char> = stemmed.chars().collect();
        // Voorvoegsels (stam/samenstelling, bijv. verzendkosten ↔ verzenden, facturatie ↔ factuur).
        for plen in [4usize, 5, 6] {
            if chars.len() >= plen {
                let p: String = chars[..plen].iter().collect();
                add_feature(&mut v, &format!("p:{p}"), 1.4);
            }
        }
        // Karakter 3-grams en 4-grams voor samenstellingen, typefouten en Arabisch.
        let padded: Vec<char> = std::iter::once('#').chain(chars.iter().copied()).chain(std::iter::once('#')).collect();
        for n in [3usize, 4] {
            if padded.len() >= n {
                for win in padded.windows(n) {
                    let g: String = win.iter().collect();
                    add_feature(&mut v, &format!("g{n}:{g}"), if n == 3 { 0.85 } else { 1.0 });
                }
            }
        }
    }
    normalize(&mut v);
    v.to_vec()
}

fn normalize(v: &mut [f32]) {
    let norm = v.iter().map(|x| x * x).sum::<f32>().sqrt();
    if norm > 1e-8 {
        for x in v.iter_mut() {
            *x /= norm;
        }
    }
}

pub fn cosine(a: &[f32], b: &[f32]) -> f32 {
    if a.len() != b.len() || a.is_empty() {
        return 0.0;
    }
    a.iter().zip(b.iter()).map(|(x, y)| x * y).sum()
}

pub fn encode_vec(v: &[f32]) -> Vec<u8> {
    let mut out = Vec::with_capacity(v.len() * 4);
    for &x in v {
        out.extend_from_slice(&x.to_le_bytes());
    }
    out
}

pub fn decode_vec(bytes: &[u8]) -> Vec<f32> {
    bytes.chunks_exact(4).map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]])).collect()
}

fn embed_ollama_batch_timeout(base_url: &str, model: &str, texts: &[String], timeout: Duration) -> Result<Vec<Vec<f32>>, String> {
    if texts.is_empty() {
        return Ok(Vec::new());
    }
    let url = format!("{}/api/embed", base_url.trim_end_matches('/'));
    let body = serde_json::json!({ "model": model, "input": texts });
    let resp = crate::http::agent(timeout)
        .post(&url)
        .send_json(body)
        .map_err(|e| format!("Ollama-embedding mislukt: {e}"))?;
    let val: serde_json::Value = resp.into_json().map_err(|e| format!("Ongeldig Ollama-antwoord: {e}"))?;
    let mut out: Vec<Vec<f32>> = if let Some(list) = val.get("embeddings").and_then(|e| e.as_array()) {
        list.iter()
            .map(|row| row.as_array().map(|a| a.iter().filter_map(|x| x.as_f64().map(|f| f as f32)).collect()).unwrap_or_default())
            .collect()
    } else if texts.len() == 1 {
        if let Some(single) = val.get("embedding").and_then(|e| e.as_array()) {
            vec![single.iter().filter_map(|x| x.as_f64().map(|f| f as f32)).collect()]
        } else {
            return Err("Ollama gaf geen embedding-vector terug".into());
        }
    } else {
        return Err("Ollama gaf geen embedding-vectoren terug".into());
    };
    if out.len() != texts.len() || out.iter().any(Vec::is_empty) {
        return Err("Ollama gaf onvolledige embedding-vectoren terug".into());
    }
    for v in &mut out {
        normalize(v);
    }
    Ok(out)
}

/// Haalt genormaliseerde neurale vectoren op in één batch bij een lokale Ollama-server (`/api/embed`).
pub fn embed_ollama_batch(base_url: &str, model: &str, texts: &[String]) -> Result<Vec<Vec<f32>>, String> {
    embed_ollama_batch_timeout(base_url, model, texts, Duration::from_secs(60))
}

/// Optioneel: echte neurale embedding ophalen bij een lokale Ollama-server (`/api/embed`).
pub fn embed_ollama(base_url: &str, model: &str, text: &str) -> Result<Vec<f32>, String> {
    embed_ollama_batch_timeout(base_url, model, &[text.to_string()], Duration::from_secs(15))?
        .into_iter()
        .next()
        .ok_or_else(|| "Ollama gaf geen embedding-vector terug".into())
}

fn ollama_installed_names(base_url: &str) -> Vec<String> {
    if base_url.trim().is_empty() {
        return Vec::new();
    }
    let url = format!("{}/api/tags", base_url.trim_end_matches('/'));
    let Ok(resp) = crate::http::agent(Duration::from_secs(5)).get(&url).call() else {
        return Vec::new();
    };
    let Ok(val) = resp.into_json::<serde_json::Value>() else {
        return Vec::new();
    };
    val.get("models")
        .and_then(|m| m.as_array())
        .map(|arr| arr.iter().filter_map(|m| m.get("name").and_then(|n| n.as_str()).map(str::to_string)).collect())
        .unwrap_or_default()
}

fn model_matches(installed: &str, target: &str) -> bool {
    let i = installed.trim().to_lowercase();
    let t = target.trim().to_lowercase();
    i == t || i == format!("{t}:latest") || i.strip_suffix(":latest") == Some(t.as_str())
}

/// Controleert snel of een specifiek embedding-model al in Ollama aanwezig is (zonder te downloaden).
pub fn is_ollama_model_installed(base_url: &str, model: &str) -> bool {
    let m = model.trim();
    if m.is_empty() {
        return false;
    }
    ollama_installed_names(base_url).iter().any(|name| model_matches(name, m))
}

/// Herkent of er al een lokaal Ollama-embeddingmodel (zoals `bge-m3` of `nomic-embed-text`) aanwezig is.
pub fn detect_ollama_embed_model(base_url: &str) -> Option<String> {
    let installed = ollama_installed_names(base_url);
    for cand in DETECT_CANDIDATES {
        if installed.iter().any(|name| model_matches(name, cand)) {
            return Some(cand.to_string());
        }
    }
    None
}

/// Het gedeelde actieve neurale embedding-model uit `learn_state` (B208: één brein).
pub fn active_embed_model(conn: &Connection) -> Result<String, String> {
    Ok(conn
        .query_row("SELECT value FROM learn_state WHERE key = 'embed_model'", [], |r| r.get::<_, String>(0))
        .optional()
        .map_err(err)?
        .unwrap_or_default())
}

/// Zet gebruikersinvoer veilig om in een FTS5-zoekopdracht (zonder FTS5-syntaxisfouten).
pub fn fts_query(raw: &str) -> Option<String> {
    let terms: Vec<String> = tokenize(raw)
        .into_iter()
        .filter(|w| w.chars().count() >= 2)
        .take(16)
        .map(|w| format!("\"{}\"*", w.replace('"', "")))
        .collect();
    if terms.is_empty() { None } else { Some(terms.join(" OR ")) }
}

fn memory_text(m: &Memory) -> String {
    format!("{} {} {} {}", m.title, m.content, m.project, m.kind)
}

/// Synchroniseert één herinnering naar zowel `memory_fts` als `memory_vectors` (offline model).
/// Verwijdert verouderde neurale vectoren van deze herinnering zodat herindexeren ze vers aanmaakt.
pub fn sync_memory(conn: &Connection, m: &Memory) -> Result<(), String> {
    let combined = memory_text(m);
    let vec = embed_local(&combined);
    conn.execute("DELETE FROM memory_fts WHERE memory_id = ?1", [m.id]).map_err(err)?;
    conn.execute(
        "INSERT INTO memory_fts (memory_id, title, content, project, kind) VALUES (?1, ?2, ?3, ?4, ?5)",
        params![m.id, m.title, m.content, m.project, m.kind],
    )
    .map_err(err)?;
    conn.execute("DELETE FROM memory_vectors WHERE memory_id = ?1 AND model != ?2", params![m.id, LOCAL_MODEL])
        .map_err(err)?;
    conn.execute(
        "INSERT OR REPLACE INTO memory_vectors (memory_id, model, dims, vector, updated_at) VALUES (?1, ?2, ?3, ?4, ?5)",
        params![m.id, LOCAL_MODEL, vec.len() as i64, encode_vec(&vec), now()],
    )
    .map_err(err)?;
    Ok(())
}

/// Verwijdert een herinnering uit beide zoekindexen.
pub fn remove_memory(conn: &Connection, id: i64) -> Result<(), String> {
    conn.execute("DELETE FROM memory_fts WHERE memory_id = ?1", [id]).map_err(err)?;
    conn.execute("DELETE FROM memory_vectors WHERE memory_id = ?1", [id]).map_err(err)?;
    Ok(())
}

/// Verwijdert alle niet-bestaande indexregels (bijv. na bulkwis).
pub fn prune_orphans(conn: &Connection) -> Result<(), String> {
    conn.execute("DELETE FROM memory_fts WHERE memory_id NOT IN (SELECT id FROM agent_memories)", []).map_err(err)?;
    conn.execute("DELETE FROM memory_vectors WHERE memory_id NOT IN (SELECT id FROM agent_memories)", []).map_err(err)?;
    Ok(())
}

/// Indexeert automatisch bestaande herinneringen die na een database-upgrade nog geen offline vector hebben.
pub fn ensure_indexed(conn: &Connection) -> Result<usize, String> {
    let mut stmt = conn
        .prepare(
            "SELECT m.id, m.agent_id, m.kind, m.project, m.title, m.content, m.source, m.approved, m.created_by, m.created_at, m.updated_at, m.checked_at \
             FROM agent_memories m \
             LEFT JOIN memory_vectors v ON v.memory_id = m.id AND v.model = ?1 \
             WHERE v.memory_id IS NULL",
        )
        .map_err(err)?;
    let missing: Vec<Memory> = stmt
        .query_map([LOCAL_MODEL], |r| {
            Ok(Memory {
                id: r.get(0)?,
                agent_id: r.get(1)?,
                kind: r.get(2)?,
                project: r.get(3)?,
                title: r.get(4)?,
                content: r.get(5)?,
                source: r.get(6)?,
                approved: r.get(7)?,
                created_by: r.get(8)?,
                created_at: r.get(9)?,
                updated_at: r.get(10)?,
                checked_at: r.get(11)?,
                geldig_tot: None,
                verlopen: false,
                gebruik: None,
                gebruik_sinds: None,
            })
        })
        .map_err(err)?
        .collect::<Result<_, _>>()
        .map_err(err)?;
    let count = missing.len();
    for m in &missing {
        sync_memory(conn, m)?;
    }
    Ok(count)
}

/// Voorziet agent-herinneringen die nog geen neurale vector voor `model` hebben in porties via Ollama.
/// Behoudt de offline `arnet-ngram-512` vector intact als terugval.
pub fn embed_memories_ollama(conn: &Connection, ollama_url: &str, model: &str, limit: usize) -> Result<usize, String> {
    let model = model.trim();
    if model.is_empty() || limit == 0 {
        return Ok(0);
    }
    let mut stmt = conn
        .prepare(
            "SELECT m.id, m.title, m.content, m.project, m.kind \
             FROM agent_memories m \
             LEFT JOIN memory_vectors v ON v.memory_id = m.id AND v.model = ?1 \
             WHERE v.memory_id IS NULL \
             ORDER BY m.id LIMIT ?2",
        )
        .map_err(err)?;
    let rows: Vec<(i64, String)> = stmt
        .query_map(params![model, limit as i64], |r| {
            let id: i64 = r.get(0)?;
            let title: String = r.get(1)?;
            let content: String = r.get(2)?;
            let project: String = r.get(3)?;
            let kind: String = r.get(4)?;
            Ok((id, format!("{title} {content} {project} {kind}")))
        })
        .map_err(err)?
        .collect::<Result<_, _>>()
        .map_err(err)?;
    let mut done = 0usize;
    for batch in rows.chunks(16) {
        let texts: Vec<String> = batch.iter().map(|(_, t)| t.clone()).collect();
        let vecs = embed_ollama_batch(ollama_url, model, &texts)?;
        let ts = now();
        for ((id, _), v) in batch.iter().zip(vecs) {
            conn.execute(
                "INSERT OR REPLACE INTO memory_vectors (memory_id, model, dims, vector, updated_at) VALUES (?1, ?2, ?3, ?4, ?5)",
                params![id, model, v.len() as i64, encode_vec(&v), ts],
            )
            .map_err(err)?;
            done += 1;
        }
    }
    Ok(done)
}

/// Totaal aantal herinneringen en hoeveel daarvan een neurale vector voor `model` hebben.
pub fn memory_embed_stats(conn: &Connection, model: &str) -> Result<(i64, i64), String> {
    let total: i64 = conn.query_row("SELECT COUNT(*) FROM agent_memories", [], |r| r.get(0)).map_err(err)?;
    let embedded: i64 = if model.trim().is_empty() {
        0
    } else {
        conn.query_row("SELECT COUNT(*) FROM memory_vectors WHERE model = ?1", [model.trim()], |r| r.get(0))
            .map_err(err)?
    };
    Ok((total, embedded))
}

fn rank_vectors(conn: &Connection, model: &str, allowed: &HashSet<i64>, qvec: &[f32], min_cosine: f32) -> Result<HashMap<i64, (usize, f32)>, String> {
    let mut hits: Vec<(i64, f32)> = Vec::new();
    let mut stmt = conn.prepare("SELECT memory_id, vector FROM memory_vectors WHERE model = ?1").map_err(err)?;
    let rows = stmt
        .query_map([model], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, Vec<u8>>(1)?)))
        .map_err(err)?;
    for row in rows {
        let (id, blob) = row.map_err(err)?;
        if !allowed.contains(&id) {
            continue;
        }
        let sim = cosine(qvec, &decode_vec(&blob));
        if sim >= min_cosine {
            hits.push((id, sim));
        }
    }
    hits.sort_by(|a, b| b.1.total_cmp(&a.1).then(b.0.cmp(&a.0)));
    let mut out: HashMap<i64, (usize, f32)> = HashMap::new();
    for (idx, (id, sim)) in hits.iter().enumerate() {
        out.insert(*id, (idx + 1, *sim));
    }
    Ok(out)
}

/// Hybride zoeken (SQLite FTS5 BM25 + offline vector cosinus + RRF) binnen `allowed_ids`.
pub fn search_hybrid(conn: &Connection, allowed_ids: &[i64], query: &str, limit: usize) -> Result<Vec<(i64, f32)>, String> {
    search_hybrid_with_ollama(conn, allowed_ids, query, limit, None, None)
}

/// Hybride zoeken met optionele neurale Ollama-vectoren: voegt FTS5 BM25, lokale n-gramvectoren én
/// neurale Ollama-embeddings samen via gewogen Reciprocal Rank Fusion (RRF). Als Ollama niet draait
/// of niet is ingeschakeld, valt dit stil en direct terug op FTS5 + lokale vectoren.
pub fn search_hybrid_with_ollama(
    conn: &Connection,
    allowed_ids: &[i64],
    query: &str,
    limit: usize,
    ollama_url: Option<&str>,
    neural_model: Option<&str>,
) -> Result<Vec<(i64, f32)>, String> {
    if allowed_ids.is_empty() || limit == 0 || query.trim().is_empty() {
        return Ok(Vec::new());
    }
    ensure_indexed(conn)?;
    let allowed: HashSet<i64> = allowed_ids.iter().copied().collect();

    // 1. FTS5 BM25-ranglijst (exacte + prefix-treffers).
    let mut fts_rank: HashMap<i64, usize> = HashMap::new();
    if let Some(q) = fts_query(query) {
        if let Ok(mut stmt) = conn.prepare("SELECT memory_id FROM memory_fts WHERE memory_fts MATCH ?1 ORDER BY bm25(memory_fts) LIMIT 100") {
            if let Ok(rows) = stmt.query_map([q], |r| r.get::<_, i64>(0)) {
                let mut rank = 1usize;
                for id in rows.flatten() {
                    if allowed.contains(&id) && !fts_rank.contains_key(&id) {
                        fts_rank.insert(id, rank);
                        rank += 1;
                    }
                }
            }
        }
    }

    // 2. Offline vector-cosinus ranglijst (samenstellingen, vervoegingen, spelfouten, NL/EN/AR).
    let qvec = embed_local(query);
    let vec_rank = rank_vectors(conn, LOCAL_MODEL, &allowed, &qvec, MIN_COSINE)?;

    // 3. Optionele neurale Ollama-ranglijst (synoniemen, concepten, taalonafhankelijke betekenis).
    let neural_rank: HashMap<i64, (usize, f32)> = match (
        ollama_url.map(str::trim).filter(|s| !s.is_empty()),
        neural_model.map(str::trim).filter(|s| !s.is_empty()),
    ) {
        (Some(url), Some(model)) => {
            let has_neural: i64 = conn
                .query_row("SELECT COUNT(*) FROM memory_vectors WHERE model = ?1", [model], |r| r.get(0))
                .unwrap_or(0);
            if has_neural > 0 {
                match embed_ollama_batch_timeout(url, model, &[query.to_string()], Duration::from_secs(10)) {
                    Ok(mut vecs) => match vecs.pop() {
                        Some(nq) => rank_vectors(conn, model, &allowed, &nq, MIN_NEURAL_COSINE)?,
                        None => HashMap::new(),
                    },
                    Err(_) => HashMap::new(),
                }
            } else {
                HashMap::new()
            }
        }
        _ => HashMap::new(),
    };

    // 4. Gewogen Reciprocal Rank Fusion (RRF) + cosinus-bonus.
    let mut candidates: HashSet<i64> = HashSet::new();
    candidates.extend(fts_rank.keys().copied());
    candidates.extend(vec_rank.keys().copied());
    candidates.extend(neural_rank.keys().copied());

    let mut fused: Vec<(i64, f32)> = candidates
        .into_iter()
        .map(|id| {
            let mut score = 0.0f32;
            if let Some(&r) = fts_rank.get(&id) {
                score += 1.0 / (RRF_K + r as f32);
            }
            if let Some(&(r, sim)) = vec_rank.get(&id) {
                score += 0.85 / (RRF_K + r as f32) + sim * 0.02;
            }
            if let Some(&(r, sim)) = neural_rank.get(&id) {
                score += 1.6 / (RRF_K + r as f32) + sim * 0.04;
            }
            (id, score)
        })
        .collect();
    fused.sort_by(|a, b| b.1.total_cmp(&a.1).then(b.0.cmp(&a.0)));
    fused.truncate(limit);
    Ok(fused)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::open_in_memory;
    use crate::geheugen::{add, search, NewMemory};
    use crate::store::Paths;

    fn setup() -> (tempfile::TempDir, Paths, Connection) {
        let d = tempfile::tempdir().unwrap();
        let p = Paths { config_dir: d.path().join("c"), data_dir: d.path().join("d") };
        (d, p, open_in_memory().unwrap())
    }

    #[test]
    fn hybride_zoeken_vindt_samenstellingen_vervoegingen_en_arabisch() {
        let (_d, p, conn) = setup();
        let mk = |title: &str, content: &str| NewMemory {
            agent_id: None,
            kind: "feit".into(),
            project: String::new(),
            title: title.into(),
            content: content.into(),
            source: "test".into(),
            checked_at: None,
            geldig_tot: None,
        };
        add(&conn, &p, &mk("Verzendkosten NL", "Verzenden binnen Nederland is gratis vanaf 50 euro")).unwrap();
        add(&conn, &p, &mk("Factuurregels", "Elke factuur krijgt een betaaltermijn van 14 dagen")).unwrap();
        add(&conn, &p, &mk("سياسة الشحن", "الشحن مجاني للطلبات فوق خمسين يورو")).unwrap();

        // Samenstelling / vervoeging: "facturatie" vindt "Factuurregels" (exact woord "facturatie" staat er niet in!).
        let r1 = search(&conn, "marketing", "Hoe werkt onze facturatie?", 3).unwrap();
        assert_eq!(r1.first().map(|m| m.title.as_str()), Some("Factuurregels"), "{r1:?}");

        // Samenstelling: "verzendtarief" vindt "Verzendkosten NL".
        let r2 = search(&conn, "marketing", "Wat is het verzendtarief?", 3).unwrap();
        assert_eq!(r2.first().map(|m| m.title.as_str()), Some("Verzendkosten NL"), "{r2:?}");

        // Arabisch: vindt de Arabische verzendregel.
        let r3 = search(&conn, "marketing", "كم تكلفة شحن الطلبات؟", 3).unwrap();
        assert_eq!(r3.first().map(|m| m.title.as_str()), Some("سياسة الشحن"), "{r3:?}");
    }

    #[test]
    fn fts_query_blokkeert_gevaarlijke_tekens() {
        let q = fts_query("verkoop: (100%) \"test\" -- AND NOT *").unwrap();
        assert!(!q.contains('(') && !q.contains(')'));
        assert!(fts_query("   !@# ").is_none());
    }

    #[test]
    fn embed_ollama_leest_vector_van_nagebootste_server() {
        use std::io::{Read, Write};
        use std::net::{Shutdown, TcpListener};
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = l.local_addr().unwrap();
        let h = std::thread::spawn(move || {
            let (mut s, _) = l.accept().unwrap();
            let _ = s.set_read_timeout(Some(Duration::from_millis(200)));
            let mut buf = [0u8; 4096];
            let mut req = Vec::new();
            while let Ok(n) = s.read(&mut buf) {
                if n == 0 {
                    break;
                }
                req.extend_from_slice(&buf[..n]);
                if req.windows(4).any(|w| w == b"\r\n\r\n") && req.contains(&b'}') {
                    break;
                }
            }
            let body = r#"{"embeddings":[[3.0,4.0]]}"#;
            let _ = write!(s, "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len());
            let _ = s.flush();
            let _ = s.shutdown(Shutdown::Write);
        });
        let v = embed_ollama(&format!("http://{addr}"), "nomic-embed-text", "hallo").unwrap();
        h.join().unwrap();
        assert_eq!(v.len(), 2);
        assert!((v[0] - 0.6).abs() < 1e-4 && (v[1] - 0.8).abs() < 1e-4);
    }

    #[test]
    fn detect_en_neurale_rag_vinden_synoniemen_met_offline_behoud() {
        use std::io::{BufRead, BufReader, Read, Write};
        use std::net::TcpListener;
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let base = format!("http://{}", l.local_addr().unwrap());
        std::thread::spawn(move || {
            for mut s in l.incoming().flatten() {
                let mut reader = BufReader::new(s.try_clone().unwrap());
                let mut head = String::new();
                let mut content_len: usize = 0;
                loop {
                    let mut line = String::new();
                    if reader.read_line(&mut line).unwrap_or(0) == 0 || line == "\r\n" {
                        break;
                    }
                    if let Some(v) = line.to_lowercase().strip_prefix("content-length:") {
                        content_len = v.trim().parse().unwrap_or(0);
                    }
                    head.push_str(&line);
                }
                let mut body_bytes = vec![0u8; content_len];
                if content_len > 0 {
                    let _ = reader.read_exact(&mut body_bytes);
                }
                let body_str = String::from_utf8_lossy(&body_bytes);
                let resp_body = if head.starts_with("GET /api/tags") {
                    r#"{"models":[{"name":"qwen2.5:7b"},{"name":"nomic-embed-text:latest"}]}"#.to_string()
                } else if head.starts_with("POST /api/embed") {
                    let req: serde_json::Value = serde_json::from_str(&body_str).unwrap_or_default();
                    let inputs: Vec<String> = req["input"]
                        .as_array()
                        .map(|a| a.iter().filter_map(|x| x.as_str().map(str::to_string)).collect())
                        .unwrap_or_default();
                    let embs: Vec<Vec<f32>> = inputs
                        .iter()
                        .map(|txt| {
                            let low = txt.to_lowercase();
                            if low.contains("retour") || low.contains("geld terug") || low.contains("terugsturen") {
                                vec![0.98, 0.02, 0.0]
                            } else if low.contains("boekhoud") || low.contains("btw") {
                                vec![0.02, 0.98, 0.0]
                            } else {
                                vec![0.0, 0.0, 1.0]
                            }
                        })
                        .collect();
                    serde_json::json!({ "embeddings": embs }).to_string()
                } else {
                    "{}".to_string()
                };
                let _ = write!(
                    s,
                    "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{resp_body}",
                    resp_body.len()
                );
            }
        });

        assert_eq!(detect_ollama_embed_model(&base).as_deref(), Some("nomic-embed-text"));
        assert!(is_ollama_model_installed(&base, "nomic-embed-text"));
        assert!(!is_ollama_model_installed(&base, "bge-m3"));

        let (_d, p, conn) = setup();
        let mk = |title: &str, content: &str| NewMemory {
            agent_id: None,
            kind: "feit".into(),
            project: String::new(),
            title: title.into(),
            content: content.into(),
            source: "test".into(),
            checked_at: None,
            geldig_tot: None,
        };
        let m1 = add(&conn, &p, &mk("Terugstuurregels", "Klanten krijgen binnen 30 dagen hun geld terug")).unwrap();
        let m2 = add(&conn, &p, &mk("BTW kwartaal", "Aangifte indienen voor de laatste dag van de maand")).unwrap();

        let indexed = embed_memories_ollama(&conn, &base, "nomic-embed-text", 50).unwrap();
        assert_eq!(indexed, 2);
        assert_eq!(memory_embed_stats(&conn, "nomic-embed-text").unwrap(), (2, 2));
        // Offline vectoren (arnet-ngram-512) zijn NIET overschreven.
        let offline_cnt: i64 = conn
            .query_row("SELECT COUNT(*) FROM memory_vectors WHERE model = ?1", [LOCAL_MODEL], |r| r.get(0))
            .unwrap();
        assert_eq!(offline_cnt, 2);

        // Pure synoniem-vraag ("retourbeleid" komt letterlijk nergens voor in m1): neurale RAG vindt m1 bovenaan!
        let hits = search_hybrid_with_ollama(&conn, &[m1.id, m2.id], "Wat is het retourbeleid?", 2, Some(&base), Some("nomic-embed-text")).unwrap();
        assert_eq!(hits.first().map(|(id, _)| *id), Some(m1.id), "neuraal model moet synoniem vinden: {hits:?}");

        // Offline terugval: als Ollama niet bereikbaar is, geeft search_hybrid_with_ollama geen fout en vindt exacte treffers.
        let closed = TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap();
        let fallback = search_hybrid_with_ollama(
            &conn,
            &[m1.id, m2.id],
            "kwartaal aangifte BTW",
            2,
            Some(&format!("http://{closed}")),
            Some("nomic-embed-text"),
        )
        .unwrap();
        assert_eq!(fallback.first().map(|(id, _)| *id), Some(m2.id), "offline terugval moet werken: {fallback:?}");
    }

    #[test]
    #[ignore]
    fn echt_ollama_nomic_embed_vindt_synoniemen() {
        let base = "http://127.0.0.1:11434";
        let model = detect_ollama_embed_model(base).expect("Geen lokaal Ollama-embeddingmodel gevonden");
        let (_d, p, conn) = setup();
        let mk = |title: &str, content: &str| NewMemory {
            agent_id: None,
            kind: "feit".into(),
            project: String::new(),
            title: title.into(),
            content: content.into(),
            source: "live-test".into(),
            checked_at: None,
            geldig_tot: None,
        };
        let m1 = add(&conn, &p, &mk("Terugstuurregels", "Klanten krijgen binnen 30 dagen hun geld terug bij retourneren")).unwrap();
        let m2 = add(&conn, &p, &mk("Kantooradres", "Het magazijn staat op de Industrielaan 12 in Utrecht")).unwrap();
        let n = embed_memories_ollama(&conn, base, &model, 50).unwrap();
        assert_eq!(n, 2);
        let hits = search_hybrid_with_ollama(&conn, &[m1.id, m2.id], "refund policy money back", 2, Some(base), Some(&model)).unwrap();
        assert_eq!(hits.first().map(|(id, _)| *id), Some(m1.id), "live Ollama ({model}) moet Engels synoniem op NL herinnering vinden: {hits:?}");
    }
}
