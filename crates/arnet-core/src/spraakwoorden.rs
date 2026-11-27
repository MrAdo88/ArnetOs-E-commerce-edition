//! Eigen woorden voor de spraakherkenning (B371, spraakplan fase 3): bedrijfsnaam, een eigen woordenlijst,
//! productnamen (best verkopend eerst) en namen uit Relaties. Whisper krijgt ze als korte hint mee, Parakeet
//! als "hotwords" (zie spraak_sherpa.rs), en daarna zet een voorzichtige nacorrectie een verkeerd verstane
//! naam terug naar de juiste schrijfwijze, alleen bij hoge gelijkenis.
//!
//! De eigen woordenlijst staat in `spraakwoorden.json` in de configmap: alleen woorden, geen sleutels.

use crate::store::{append_log, read_json, write_json, Paths};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::path::Path;

/// Meeste woorden in de eigen lijst.
pub const MAX_WORDS: usize = 200;
/// Meeste woorden voor één herkenning (hint, hotwords, nacorrectie).
pub const MAX_HINT_WORDS: usize = 50;
/// Langste Whisper-hint in tekens (ruim onder de 224 tokens die whisper.cpp als prompt meeneemt).
pub const MAX_HINT_CHARS: usize = 400;
/// Minimale gelijkenis (0–1) voor de nacorrectie, na klankgelijk maken.
const THRESHOLD: f64 = 0.8;
/// Kortere namen (in letters) worden nooit door de nacorrectie ingevuld.
const MIN_LETTERS: usize = 5;

#[derive(Default, Serialize, Deserialize)]
struct Stored {
    woorden: Vec<String>,
}

fn file(paths: &Paths) -> std::path::PathBuf {
    paths.config_dir.join("spraakwoorden.json")
}

/// De eigen woordenlijst van de gebruiker.
pub fn list(paths: &Paths) -> Result<Vec<String>, String> {
    Ok(read_json::<Stored>(&file(paths))?.woorden)
}

/// Een woord of naam netjes maken en controleren (2–60 tekens, geen stuurtekens, minstens één letter).
pub fn clean_word(word: &str) -> Result<String, String> {
    let w = word.split_whitespace().collect::<Vec<_>>().join(" ");
    if w.chars().count() < 2 || w.chars().count() > 60 {
        return Err("Een woord moet 2 tot 60 tekens lang zijn".into());
    }
    if w.chars().any(char::is_control) || !w.chars().any(char::is_alphabetic) {
        return Err("Gebruik gewone letters, cijfers en leestekens".into());
    }
    Ok(w)
}

/// Woord toevoegen (dubbel = niets veranderd). Geeft de nieuwe lijst terug.
pub fn add(paths: &Paths, word: &str) -> Result<Vec<String>, String> {
    let w = clean_word(word)?;
    let mut s: Stored = read_json(&file(paths))?;
    if s.woorden.iter().any(|x| x.to_lowercase() == w.to_lowercase()) {
        return Ok(s.woorden);
    }
    if s.woorden.len() >= MAX_WORDS {
        return Err(format!("De woordenlijst is vol (maximaal {MAX_WORDS} woorden)"));
    }
    s.woorden.push(w.clone());
    write_json(&file(paths), &s)?;
    append_log(paths, "gebruiker", "Woord toegevoegd aan de spraakwoordenlijst", &w)?;
    Ok(s.woorden)
}

/// Woord verwijderen. Geeft de nieuwe lijst terug.
pub fn remove(paths: &Paths, word: &str) -> Result<Vec<String>, String> {
    let mut s: Stored = read_json(&file(paths))?;
    let before = s.woorden.len();
    s.woorden.retain(|x| x.to_lowercase() != word.trim().to_lowercase());
    if s.woorden.len() != before {
        write_json(&file(paths), &s)?;
        append_log(paths, "gebruiker", "Woord verwijderd uit de spraakwoordenlijst", word.trim())?;
    }
    Ok(s.woorden)
}

/// Wat Voice Studio laat zien: de eigen lijst, welke woorden ARNET nu meegeeft, en of Parakeet ze kan gebruiken.
#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct VoiceWords {
    pub own: Vec<String>,
    /// Woorden die bij de volgende vraag meegaan (max. 50, belangrijkste eerst).
    pub used: Vec<String>,
    /// De hint zoals Whisper hem krijgt.
    pub hint: String,
    pub parakeet_installed: bool,
    /// Parakeet kan eigen woorden gebruiken (tokenbestand aanwezig).
    pub parakeet_ready: bool,
    pub tokenizer_size: u64,
}

pub fn overview(paths: &Paths, company: &str) -> Result<VoiceWords, String> {
    let used = collect(paths, company);
    Ok(VoiceWords {
        own: list(paths)?,
        hint: whisper_hint(&used),
        used,
        parakeet_installed: crate::spraak_sherpa::parakeet_installed(paths),
        parakeet_ready: crate::spraak_sherpa::parakeet_words_ready(paths),
        tokenizer_size: crate::spraak_sherpa::TOKENIZER_SIZE,
    })
}

/// Productnaam inkorten tot de naam zelf: zonder variant ("– wit – maat M"), hooguit vijf woorden.
pub fn short_name(title: &str) -> Option<String> {
    let mut t = title;
    for cut in [" - ", " – ", " — ", " | ", "(", "/", ","] {
        if let Some(i) = t.find(cut) {
            t = &t[..i];
        }
    }
    let words: Vec<&str> = t.split_whitespace().take(5).collect();
    let name = words.join(" ");
    (name.chars().filter(|c| c.is_alphabetic()).count() >= 2 && name.chars().count() <= 40).then_some(name)
}

/// De woorden voor één herkenning, belangrijkste eerst (max. 50): bedrijfsnaam, eigen woordenlijst, de 20
/// best verkopende producten, 15 relaties, 5 leveranciers, dan de overige producten.
pub fn collect(paths: &Paths, company: &str) -> Vec<String> {
    let own = list(paths).unwrap_or_default();
    let (mut products, mut relations, mut suppliers) = (Vec::new(), Vec::new(), Vec::new());
    if let Ok(conn) = crate::db::open(paths) {
        let q = |sql: &str| -> Vec<String> {
            conn.prepare(sql)
                .and_then(|mut st| st.query_map([], |r| r.get::<_, String>(0)).map(|rows| rows.flatten().collect()))
                .unwrap_or_default()
        };
        products = q("SELECT p.title FROM shopify_products p
                      WHERE lower(p.status) <> 'archived'
                      ORDER BY (SELECT COALESCE(SUM(l.quantity), 0) FROM shopify_order_lines l WHERE l.product_id = p.id) DESC, p.title
                      LIMIT 200");
        relations = q("SELECT name FROM relations WHERE archived = 0 ORDER BY id DESC LIMIT 100");
        suppliers = q("SELECT supplier FROM suppliers GROUP BY supplier ORDER BY COUNT(*) DESC, supplier LIMIT 20");
    }
    let products: Vec<String> = products.iter().filter_map(|t| short_name(t)).collect();
    let relations: Vec<String> = relations.iter().filter_map(|t| short_name(t)).collect();
    let suppliers: Vec<String> = suppliers.iter().filter_map(|t| short_name(t)).collect();
    let order = std::iter::once(company.trim().to_string())
        .chain(own)
        .chain(products.iter().take(20).cloned())
        .chain(relations.iter().take(15).cloned())
        .chain(suppliers.iter().take(5).cloned())
        .chain(products.iter().skip(20).cloned());
    let mut seen = HashSet::new();
    order.filter(|w| !w.is_empty() && seen.insert(w.to_lowercase())).take(MAX_HINT_WORDS).collect()
}

/// Korte hint voor Whisper ("Woorden: A, B, C."), tot ±400 tekens; leeg zonder woorden.
pub fn whisper_hint(words: &[String]) -> String {
    let mut chosen = Vec::new();
    let mut len = "Woorden: .".len();
    for w in words {
        if len + w.len() + 2 > MAX_HINT_CHARS {
            break;
        }
        len += w.len() + 2;
        chosen.push(w.as_str());
    }
    if chosen.is_empty() { String::new() } else { format!("Woorden: {}.", chosen.join(", ")) }
}

// ---------------------------------------------------------------------------------------------------
// Nacorrectie. Python-kopie: tools/spraaktest/nacorrectie.py (zelfde testgevallen).
// ---------------------------------------------------------------------------------------------------

/// Kleine letters zonder accenten, alleen a–z en 0–9.
fn letters(s: &str) -> String {
    s.to_lowercase()
        .chars()
        .filter_map(|c| {
            let base = match c {
                'à' | 'á' | 'â' | 'ä' | 'ã' | 'å' => 'a',
                'è' | 'é' | 'ê' | 'ë' => 'e',
                'ì' | 'í' | 'î' | 'ï' => 'i',
                'ò' | 'ó' | 'ô' | 'ö' | 'õ' => 'o',
                'ù' | 'ú' | 'û' | 'ü' => 'u',
                'ç' => 'c',
                'ñ' => 'n',
                c => c,
            };
            (base.is_ascii_alphanumeric()).then_some(base)
        })
        .collect()
}

/// Grof klankgelijk: Nederlandse spellingvarianten gelijktrekken en dubbele letters enkel maken.
fn sound(s: &str) -> String {
    let mut t = letters(s);
    for (a, b) in [("ij", "ei"), ("au", "ou"), ("dt", "t"), ("ch", "g"), ("ck", "k"), ("ph", "f"), ("th", "t"), ("c", "k"), ("y", "i"), ("z", "s")] {
        t = t.replace(a, b);
    }
    let mut out = String::new();
    for c in t.chars() {
        if !out.ends_with(c) {
            out.push(c);
        }
    }
    out
}

fn distance(a: &str, b: &str) -> usize {
    let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    let mut prev: Vec<usize> = (0..=b.len()).collect();
    for (i, ca) in a.iter().enumerate() {
        let mut cur = vec![i + 1; b.len() + 1];
        for (j, cb) in b.iter().enumerate() {
            cur[j + 1] = (prev[j + 1] + 1).min(cur[j] + 1).min(prev[j] + usize::from(ca != cb));
        }
        prev = cur;
    }
    prev[b.len()]
}

fn similarity(a: &str, b: &str) -> f64 {
    let n = a.chars().count().max(b.chars().count());
    if a.is_empty() || b.is_empty() { 0.0 } else { 1.0 - distance(a, b) as f64 / n as f64 }
}

/// (leestekens ervoor, kern, leestekens erna).
fn edges(token: &str) -> (&str, &str, &str) {
    let start = token.char_indices().find(|(_, c)| c.is_alphanumeric()).map_or(token.len(), |(i, _)| i);
    let end = token.char_indices().rev().find(|(_, c)| c.is_alphanumeric()).map_or(start, |(i, c)| i + c.len_utf8());
    (&token[..start], &token[start..end.max(start)], &token[end.max(start)..])
}

/// Een verkeerd verstane eigen naam terugzetten ("loe mora lampen" → "Lumora lampen"), alleen bij hoge
/// gelijkenis (≥ 0,8 na klankgelijk maken), voor namen van minstens 5 letters, met een meervoud of
/// verkleinwoord dat blijft staan. Wat al goed staat, blijft ongemoeid.
pub fn correct(text: &str, words: &[String]) -> String {
    let tokens: Vec<&str> = text.split_whitespace().collect();
    if tokens.is_empty() {
        return text.to_string();
    }
    // (gelijkenis, voorrang, start, eind, vervanging; None = staat al goed)
    let mut cands: Vec<(f64, usize, usize, usize, Option<String>)> = Vec::new();
    for phrase in words {
        let pw: Vec<&str> = phrase.split_whitespace().collect();
        if pw.is_empty() || letters(phrase).len() < MIN_LETTERS {
            continue;
        }
        let key = sound(phrase);
        let last_word = letters(pw[pw.len() - 1]);
        for n in pw.len().saturating_sub(1).max(1)..=pw.len() + 1 {
            for start in 0..tokens.len().saturating_sub(n - 1) {
                let piece = &tokens[start..start + n];
                let core: Vec<&str> = piece.iter().map(|t| edges(t).1).collect();
                if core.iter().any(|c| c.is_empty()) {
                    continue;
                }
                let last = letters(core[n - 1]);
                let prefix: String = last_word.chars().take(last_word.chars().count().saturating_sub(1).max(1)).collect();
                let extra = last.len().saturating_sub(last_word.len());
                let tail = if last.len() > last_word.len() && last.starts_with(&prefix) && extra <= 3 {
                    let lc = core[n - 1];
                    lc.char_indices().rev().nth(extra - 1).map_or("", |(i, _)| &lc[i..])
                } else {
                    ""
                };
                let spoken = core.join(" ");
                if spoken.to_lowercase() == phrase.to_lowercase() || (!tail.is_empty() && spoken.to_lowercase() == format!("{phrase}{tail}").to_lowercase()) {
                    cands.push((1.0, n, start, start + n, None));
                    continue;
                }
                let joined: String = core.concat();
                let compare = &joined[..joined.len() - tail.len()];
                let g = if letters(compare) == letters(phrase) { 1.0 } else { similarity(&sound(compare), &key) };
                let ratio = letters(compare).len() as f64 / letters(phrase).len().max(1) as f64;
                if g >= THRESHOLD && (0.75..=1.34).contains(&ratio) {
                    let before = edges(piece[0]).0;
                    let after = edges(piece[n - 1]).2;
                    cands.push((g, 99, start, start + n, Some(format!("{before}{phrase}{tail}{after}"))));
                }
            }
        }
    }
    cands.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(&b.1)).then(a.2.cmp(&b.2)));
    let mut used = vec![false; tokens.len()];
    let mut replace: HashMap<usize, (usize, String)> = HashMap::new();
    for (_, _, a, b, new) in cands {
        if used[a..b].iter().any(|u| *u) {
            continue;
        }
        used[a..b].iter_mut().for_each(|u| *u = true);
        if let Some(new) = new {
            replace.insert(a, (b, new));
        }
    }
    let mut out = Vec::new();
    let mut i = 0;
    while i < tokens.len() {
        if let Some((b, new)) = replace.remove(&i) {
            out.push(new);
            i = b;
        } else {
            out.push(tokens[i].to_string());
            i += 1;
        }
    }
    out.join(" ")
}

// ---------------------------------------------------------------------------------------------------
// Hotwords voor Parakeet: eigen woorden als tokens van het model (BPE uit tokenizer.json).
// ---------------------------------------------------------------------------------------------------

/// De BPE-regels van Parakeet TDT v3, om eigen woorden in modeltokens om te zetten.
pub struct Bpe {
    rank: HashMap<(String, String), usize>,
    vocab: HashSet<String>,
}

impl Bpe {
    /// Uit `tokenizer.json` (nvidia/parakeet-tdt-0.6b-v3) en `tokens.txt` van het model.
    pub fn load(tokenizer_json: &Path, tokens_txt: &Path) -> Result<Self, String> {
        let v: serde_json::Value = serde_json::from_slice(&std::fs::read(tokenizer_json).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
        let merges = v["model"]["merges"].as_array().ok_or("tokenizer.json heeft geen BPE-regels")?;
        let mut rank = HashMap::with_capacity(merges.len());
        for (i, m) in merges.iter().enumerate() {
            let pair = match m {
                serde_json::Value::Array(a) if a.len() == 2 => (a[0].as_str().unwrap_or_default().to_string(), a[1].as_str().unwrap_or_default().to_string()),
                serde_json::Value::String(s) => match s.split_once(' ') {
                    Some((a, b)) => (a.to_string(), b.to_string()),
                    None => continue,
                },
                _ => continue,
            };
            rank.entry(pair).or_insert(i);
        }
        let tokens = std::fs::read_to_string(tokens_txt).map_err(|e| e.to_string())?;
        let vocab = tokens.lines().filter_map(|l| l.rsplit_once(' ').map(|(t, _)| t.to_string())).collect();
        Ok(Bpe { rank, vocab })
    }

    /// Eén woord als tokens ("Lumora" → "▁L um ora"); `None` als een stuk niet in het model bestaat.
    pub fn word(&self, w: &str) -> Option<Vec<String>> {
        let mut sym: Vec<String> = std::iter::once("▁".to_string()).chain(w.chars().map(String::from)).collect();
        // "▁" en de eerste letter horen samen als het model dat kent; dat regelt de eerste BPE-regel zelf.
        while sym.len() > 1 {
            let best = (0..sym.len() - 1).filter_map(|i| self.rank.get(&(sym[i].clone(), sym[i + 1].clone())).map(|r| (*r, i))).min();
            let Some((_, i)) = best else { break };
            let merged = format!("{}{}", sym[i], sym[i + 1]);
            sym.splice(i..i + 2, [merged]);
        }
        sym.iter().all(|s| self.vocab.contains(s)).then_some(sym)
    }

    /// Een woordenreeks als één regel voor het hotwords-bestand van sherpa-onnx.
    pub fn phrase(&self, p: &str) -> Option<String> {
        let mut out = Vec::new();
        for w in p.split_whitespace() {
            out.extend(self.word(w)?);
        }
        (!out.is_empty()).then(|| out.join(" "))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn paths() -> (tempfile::TempDir, Paths) {
        let d = tempfile::tempdir().unwrap();
        let p = Paths { config_dir: d.path().join("c"), data_dir: d.path().join("d") };
        (d, p)
    }

    #[test]
    fn woordenlijst_toevoegen_en_verwijderen_met_controle() {
        let (_d, p) = paths();
        assert!(list(&p).unwrap().is_empty());
        assert_eq!(add(&p, "  Lumora   lamp ").unwrap(), vec!["Lumora lamp"]);
        assert_eq!(add(&p, "lumora LAMP").unwrap().len(), 1, "dubbel telt niet");
        assert!(add(&p, "x").is_err());
        assert!(add(&p, "123").is_err());
        assert!(add(&p, "a\u{7}b").is_err());
        add(&p, "Zeebries kaars").unwrap();
        assert_eq!(remove(&p, "lumora lamp").unwrap(), vec!["Zeebries kaars"]);
        // Alleen woorden in het bestand, en elke wijziging in het logboek.
        let raw = std::fs::read_to_string(p.config_dir.join("spraakwoorden.json")).unwrap();
        assert!(raw.contains("Zeebries kaars") && !raw.contains("Lumora"));
        for _ in 0..MAX_WORDS {
            let _ = add(&p, &format!("woord{}", list(&p).unwrap().len()));
        }
        assert!(add(&p, "Nog een woord").unwrap_err().contains("vol"));
    }

    #[test]
    fn woorden_uit_winkel_en_relaties_belangrijkste_eerst() {
        let (_d, p) = paths();
        let conn = crate::db::open(&p).unwrap();
        conn.execute_batch(
            "INSERT INTO shopify_products (id, title, status) VALUES ('1', 'Zeebries kaars – vanille', 'ACTIVE'), ('2', 'Lumora lamp', 'ACTIVE'), ('3', 'Oud ding', 'ARCHIVED');
             INSERT INTO shopify_order_lines (order_id, product_id, title, quantity, total_cents) VALUES ('a', '2', 'Lumora lamp', 9, 100), ('b', '1', 'Zeebries kaars', 2, 100);",
        )
        .unwrap();
        conn.execute("INSERT INTO relations (kind, name, created_at) VALUES ('klant', 'Femke Haagsma', '2026-11-27T10:00:00Z')", []).unwrap();
        add(&p, "Kroonvelt").unwrap();
        let w = collect(&p, "Kasteel Wonen");
        assert_eq!(w, vec!["Kasteel Wonen", "Kroonvelt", "Lumora lamp", "Zeebries kaars", "Femke Haagsma"]);
        let hint = whisper_hint(&w);
        assert_eq!(hint, "Woorden: Kasteel Wonen, Kroonvelt, Lumora lamp, Zeebries kaars, Femke Haagsma.");
        // Begrensd: nooit langer dan MAX_HINT_CHARS, en zonder woorden geen hint.
        let many: Vec<String> = (0..100).map(|i| format!("Productnaam nummer {i}")).collect();
        assert!(whisper_hint(&many).len() <= MAX_HINT_CHARS);
        assert_eq!(whisper_hint(&[]), "");
        assert_eq!(short_name("Linnen blouse - wit - maat M").as_deref(), Some("Linnen blouse"));
        assert_eq!(short_name("12345"), None);
    }

    #[test]
    fn nacorrectie_volgt_de_gedeelde_testgevallen() {
        let cases = include_str!("../../../tools/spraaktest/nacorrectie-gevallen.tsv");
        let mut n = 0;
        for line in cases.lines().filter(|l| !l.starts_with('#') && !l.trim().is_empty()) {
            let parts: Vec<&str> = line.split('\t').collect();
            let words: Vec<String> = parts[1].split(';').map(String::from).collect();
            assert_eq!(correct(parts[0], &words), parts[2], "{}", parts[0]);
            n += 1;
        }
        assert!(n >= 10);
    }
}
