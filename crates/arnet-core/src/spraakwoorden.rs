//! Eigen woorden voor de spraakherkenning (B371, spraakplan fase 3): bedrijfsnaam, een eigen woordenlijst,
//! productnamen (best verkopend eerst) en namen uit Relaties. Whisper krijgt ze als korte hint mee (alleen bij
//! opnames van minstens 3 s en als er echt eigen woorden of producten zijn), Parakeet als "hotwords" (zie
//! spraak_sherpa.rs), en daarna zet een voorzichtige nacorrectie een verkeerd verstane naam terug naar de
//! juiste schrijfwijze, alleen bij hoge gelijkenis en nooit met andere getallen.
//!
//! De eigen woordenlijst en twee keuzes staan in `spraakwoorden.json` in de configmap: alleen woorden en
//! aan/uit, geen sleutels.

use crate::store::{append_log, read_json, write_json, Paths};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::sync::{Arc, Mutex};

/// Meeste woorden in de eigen lijst.
pub const MAX_WORDS: usize = 200;
/// Meeste woorden voor één herkenning (hint, hotwords, nacorrectie).
pub const MAX_HINT_WORDS: usize = 50;
/// Langste Whisper-hint in tekens (ruim onder de 224 tokens die whisper.cpp als prompt meeneemt; Nederlandse
/// woorden kosten vaak meer dan één token per 4 tekens).
pub const MAX_HINT_CHARS: usize = 280;
/// Kortere opnames krijgen geen Whisper-hint: daar zitten "ja", "nee", "doe maar" (gemeten: de hint maakte die
/// slechter, docs/SPRAAK-METING.md fase 3).
pub const MIN_HINT_SECONDS: f32 = 3.0;
/// Minimale gelijkenis (0–1) voor de nacorrectie, na klankgelijk maken; namen van één woord strenger.
const THRESHOLD: f64 = 0.8;
const THRESHOLD_ONE_WORD: f64 = 0.9;
/// Kortere namen (in letters) worden nooit door de nacorrectie ingevuld; namen van één woord pas vanaf 7.
const MIN_LETTERS: usize = 5;
const MIN_LETTERS_ONE_WORD: usize = 7;
/// Achtervoegsels die na een naam mogen blijven staan ("Lumora lampen", "mokje", "Lumora's").
const SUFFIXES: [&str; 5] = ["en", "s", "je", "tje", "jes"];

/// Veelvoorkomende Nederlandse en Engelse woorden: een naam van één woord vervangt nooit zo'n woord
/// ("jassen" wordt geen "Jansen").
const COMMON: &[&str] = &[
    "aan", "aantal", "af", "al", "alle", "alles", "als", "andere", "anders", "bedankt", "beetje", "begin", "bel", "bellen", "ben", "bericht", "besteld", "bestellen",
    "bestelling", "bestellingen", "betaald", "betalen", "bij", "binnen", "blauw", "bloeit", "bloem", "boven", "breng", "brengen", "buiten", "controle", "daar", "dag",
    "dagen", "dan", "dank", "dat", "de", "deze", "die", "dingen", "doe", "doen", "door", "dus", "een", "eerst", "eigen", "en", "er", "even", "factuur", "facturen",
    "geef", "geen", "gekocht", "geld", "graag", "groot", "grote", "had", "hadden", "heb", "hebben", "heeft", "hem", "het", "hier", "hoe", "hoeveel", "hoeft", "hun",
    "ik", "in", "is", "ja", "jassen", "jas", "je", "jij", "kan", "kijk", "klant", "klanten", "klein", "kleine", "klopt", "komen", "komt", "kopen", "korting", "kost",
    "kosten", "laat", "laten", "later", "leveren", "levering", "lezen", "maak", "maand", "maar", "maken", "manier", "me", "meer", "mee", "met", "mijn", "minder",
    "misschien", "moet", "moeten", "morgen", "na", "naar", "naam", "nee", "niet", "niets", "nieuw", "nieuwe", "nog", "nou", "nu", "of", "offerte", "om", "omzet",
    "ook", "op", "over", "pieter", "plan", "prijs", "prijzen", "product", "producten", "rekening", "retour", "retouren", "snel", "stop", "stuur", "sturen", "stuks",
    "tot", "twee", "uit", "uur", "van", "vandaag", "veel", "verkocht", "verkoop", "verkopen", "verstuurd", "voor", "voorraad", "vragen", "vraag", "wanneer", "want",
    "was", "wat", "we", "week", "wel", "welke", "werk", "wie", "wij", "wil", "winkel", "word", "worden", "zal", "zaterdag", "ze", "zet", "zetten", "zien", "zijn",
    "zo", "zoek", "zonder", "zou", "about", "after", "again", "all", "and", "are", "back", "because", "but", "can", "come", "could", "day", "for", "from", "get",
    "good", "have", "here", "how", "just", "know", "like", "make", "more", "new", "not", "now", "only", "order", "other", "our", "out", "over", "people", "please",
    "price", "should", "some", "stock", "take", "than", "thank", "thanks", "that", "the", "their", "them", "then", "there", "these", "they", "thing", "think", "this",
    "time", "very", "want", "was", "well", "were", "what", "when", "which", "will", "with", "would", "yes", "you", "your",
];

#[derive(Serialize, Deserialize)]
#[serde(default)]
struct Stored {
    woorden: Vec<String>,
    /// De woordenlijst als hint aan Whisper meegeven (standaard aan; zie MIN_HINT_SECONDS).
    whisper_hint: bool,
    /// Namen van klanten en leveranciers meenemen (standaard aan).
    relaties: bool,
}

impl Default for Stored {
    fn default() -> Self {
        Stored { woorden: Vec::new(), whisper_hint: true, relaties: true }
    }
}

fn file(paths: &Paths) -> std::path::PathBuf {
    paths.config_dir.join("spraakwoorden.json")
}

/// De eigen woordenlijst van de gebruiker.
pub fn list(paths: &Paths) -> Result<Vec<String>, String> {
    Ok(read_json::<Stored>(&file(paths))?.woorden)
}

/// Zonder stuurtekens en dubbele spaties.
fn tidy(s: &str) -> String {
    s.chars().map(|c| if c.is_control() { ' ' } else { c }).collect::<String>().split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Een woord of naam netjes maken en controleren (2–60 tekens, geen stuurtekens, minstens één letter).
pub fn clean_word(word: &str) -> Result<String, String> {
    if word.chars().any(|c| c.is_control() && !c.is_whitespace()) {
        return Err("Gebruik gewone letters, cijfers en leestekens".into());
    }
    let w = tidy(word);
    if w.chars().count() < 2 || w.chars().count() > 60 {
        return Err("Een woord moet 2 tot 60 tekens lang zijn".into());
    }
    if !w.chars().any(char::is_alphabetic) {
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

/// De twee keuzes in Voice Studio: hint voor Whisper en namen uit Relaties.
pub fn set_options(paths: &Paths, whisper_hint: bool, relaties: bool) -> Result<(), String> {
    let mut s: Stored = read_json(&file(paths))?;
    if (s.whisper_hint, s.relaties) == (whisper_hint, relaties) {
        return Ok(());
    }
    s.whisper_hint = whisper_hint;
    s.relaties = relaties;
    write_json(&file(paths), &s)?;
    let aan = |b: bool| if b { "aan" } else { "uit" };
    append_log(paths, "gebruiker", "Keuzes spraakwoordenlijst gewijzigd", &format!("hint voor Whisper {}, namen uit Relaties {}", aan(whisper_hint), aan(relaties)))
}

/// Wat Voice Studio laat zien: de eigen lijst, welke woorden ARNET nu meegeeft, en of Parakeet ze kan gebruiken.
#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct VoiceWords {
    pub own: Vec<String>,
    /// Woorden die bij de volgende vraag meegaan (max. 50, belangrijkste eerst).
    pub used: Vec<String>,
    /// De hint zoals Whisper hem krijgt bij een opname van minstens 3 s; leeg = geen hint.
    pub hint: String,
    pub whisper_hint: bool,
    pub relaties: bool,
    pub parakeet_installed: bool,
    /// Parakeet kan eigen woorden gebruiken (tokenbestand aanwezig en gecontroleerd).
    pub parakeet_ready: bool,
    pub tokenizer_size: u64,
}

pub fn overview(paths: &Paths, company: &str) -> Result<VoiceWords, String> {
    let s: Stored = read_json(&file(paths))?;
    let c = collect(paths, company);
    Ok(VoiceWords {
        own: s.woorden,
        hint: hint_for(&c, MIN_HINT_SECONDS, s.whisper_hint),
        used: c.words,
        whisper_hint: s.whisper_hint,
        relaties: s.relaties,
        parakeet_installed: crate::spraak_sherpa::parakeet_installed(paths),
        parakeet_ready: crate::spraak_sherpa::parakeet_words_ready(paths),
        tokenizer_size: crate::spraak_sherpa::TOKENIZER_SIZE,
    })
}

/// Productnaam inkorten tot de naam zelf: zonder variant ("– wit – maat M"), zonder stuurtekens, hooguit vijf
/// woorden en 40 tekens, minstens twee letters.
pub fn short_name(title: &str) -> Option<String> {
    let title = tidy(title);
    let mut t = title.as_str();
    for cut in [" - ", " – ", " — ", " | ", "(", "/", ","] {
        if let Some(i) = t.find(cut) {
            t = &t[..i];
        }
    }
    let words: Vec<&str> = t.split_whitespace().take(5).collect();
    let name = words.join(" ");
    (name.chars().filter(|c| c.is_alphabetic()).count() >= 2 && name.chars().count() <= 40).then_some(name)
}

/// De woorden voor één herkenning.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Collected {
    /// Belangrijkste eerst, max. 50.
    pub words: Vec<String>,
    /// Er zijn eigen woorden of producten (niet alleen de bedrijfsnaam of relaties): pas dan een Whisper-hint.
    pub has_own_or_products: bool,
}

/// De woorden voor één herkenning, belangrijkste eerst (max. 50): bedrijfsnaam, eigen woordenlijst, de 20
/// best verkopende producten, 15 relaties en 5 leveranciers (als die keuze aan staat), dan de overige producten.
pub fn collect(paths: &Paths, company: &str) -> Collected {
    let s: Stored = read_json(&file(paths)).unwrap_or_default();
    let (mut products, mut relations, mut suppliers) = (Vec::new(), Vec::new(), Vec::new());
    if let Ok(conn) = crate::db::open(paths) {
        let q = |sql: &str| -> Vec<String> {
            conn.prepare(sql)
                .and_then(|mut st| st.query_map([], |r| r.get::<_, String>(0)).map(|rows| rows.flatten().collect()))
                .unwrap_or_default()
        };
        products = q("SELECT p.title FROM shopify_products p
                      LEFT JOIN (SELECT product_id, SUM(quantity) AS sold FROM shopify_order_lines GROUP BY product_id) l ON l.product_id = p.id
                      WHERE lower(p.status) <> 'archived'
                      ORDER BY COALESCE(l.sold, 0) DESC, p.title
                      LIMIT 200");
        if s.relaties {
            relations = q("SELECT name FROM relations WHERE archived = 0 ORDER BY id DESC LIMIT 100");
            suppliers = q("SELECT supplier FROM suppliers GROUP BY supplier ORDER BY COUNT(*) DESC, supplier LIMIT 20");
        }
    }
    let own: Vec<String> = s.woorden.iter().map(|w| tidy(w)).filter(|w| !w.is_empty()).collect();
    let products: Vec<String> = products.iter().filter_map(|t| short_name(t)).collect();
    let relations: Vec<String> = relations.iter().filter_map(|t| short_name(t)).collect();
    let suppliers: Vec<String> = suppliers.iter().filter_map(|t| short_name(t)).collect();
    let has_own_or_products = !own.is_empty() || !products.is_empty();
    let order = std::iter::once(tidy(company))
        .chain(own)
        .chain(products.iter().take(20).cloned())
        .chain(relations.iter().take(15).cloned())
        .chain(suppliers.iter().take(5).cloned())
        .chain(products.iter().skip(20).cloned());
    let mut seen = HashSet::new();
    let words = order.filter(|w| !w.is_empty() && seen.insert(w.to_lowercase())).take(MAX_HINT_WORDS).collect();
    Collected { words, has_own_or_products }
}

/// De Whisper-hint voor een opname van `secs` seconden: alleen als de keuze aan staat, de opname minstens 3 s
/// duurt en er eigen woorden of producten zijn; anders leeg.
pub fn hint_for(c: &Collected, secs: f32, enabled: bool) -> String {
    if !enabled || secs < MIN_HINT_SECONDS || !c.has_own_or_products {
        return String::new();
    }
    whisper_hint(&c.words)
}

/// De Whisper-hint zoals de kern hem voor deze opname meegeeft (instellingen uit `spraakwoorden.json`).
pub fn whisper_prompt(paths: &Paths, c: &Collected, secs: f32) -> String {
    let enabled = read_json::<Stored>(&file(paths)).map(|s| s.whisper_hint).unwrap_or(true);
    hint_for(c, secs, enabled)
}

/// Korte hint voor Whisper ("Woorden: C, B, A."), tot ±280 tekens; leeg zonder woorden. De belangrijkste
/// woorden worden gekozen en achteraan gezet: whisper.cpp kort een te lange hint van voren in.
pub fn whisper_hint(words: &[String]) -> String {
    let mut chosen = Vec::new();
    let mut len = "Woorden: .".chars().count();
    for w in words {
        let n = w.chars().count() + 2;
        if len + n > MAX_HINT_CHARS {
            break;
        }
        len += n;
        chosen.push(w.as_str());
    }
    chosen.reverse();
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

fn digits(s: &str) -> String {
    s.chars().filter(char::is_ascii_digit).collect()
}

/// Grof klankgelijk: Nederlandse spellingvarianten gelijktrekken en dubbele letters (geen cijfers) enkel maken.
fn sound(s: &str) -> String {
    let mut t = letters(s);
    for (a, b) in [("ij", "ei"), ("au", "ou"), ("dt", "t"), ("ch", "g"), ("ck", "k"), ("ph", "f"), ("th", "t"), ("c", "k"), ("y", "i"), ("z", "s")] {
        t = t.replace(a, b);
    }
    let mut out = String::new();
    for c in t.chars() {
        // Cijfers niet samenvoegen: "2000" blijft 2000.
        if !out.ends_with(c) || c.is_ascii_digit() {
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

/// Het achtervoegsel na een naam ("lampen" na "lamp" → "en", "Lumora's" na "Lumora" → "'s"), alleen als
/// het een toegestaan meervoud of verkleinwoord is; anders `None`.
fn suffix<'a>(core: &'a str, base: &str) -> Option<&'a str> {
    let base = letters(base);
    let mut seen = 0;
    for (i, c) in core.char_indices() {
        if seen == base.chars().count() {
            let tail = &core[i..];
            let tl = letters(tail);
            return (letters(&core[..i]) == base && SUFFIXES.contains(&tl.as_str())).then_some(tail);
        }
        if c.is_alphanumeric() {
            seen += 1;
        }
    }
    None
}

/// Een verkeerd verstane eigen naam terugzetten ("loe mora lampen" → "Lumora lampen"). Alleen bij hoge
/// gelijkenis na klankgelijk maken (≥ 0,8; namen van één woord ≥ 0,9 en ≥ 7 letters en nooit over een gewoon
/// woord), met precies dezelfde cijfers, en met alleen een meervoud of verkleinwoord dat blijft staan. Wat al
/// goed staat, blijft ongemoeid; zonder vervanging blijft de tekst precies zoals hij was.
pub fn correct(text: &str, words: &[String]) -> String {
    let tokens: Vec<&str> = text.split_whitespace().collect();
    if tokens.is_empty() {
        return text.to_string();
    }
    // (gelijkenis, voorrang, start, eind, vervanging; None = staat al goed)
    let mut cands: Vec<(f64, usize, usize, usize, Option<String>)> = Vec::new();
    for phrase in words {
        let pw: Vec<&str> = phrase.split_whitespace().collect();
        let one = pw.len() == 1;
        let phrase_letters = letters(phrase);
        if pw.is_empty() || phrase_letters.len() < if one { MIN_LETTERS_ONE_WORD } else { MIN_LETTERS } {
            continue;
        }
        let key = sound(phrase);
        let last_word = pw[pw.len() - 1];
        for n in pw.len().saturating_sub(1).max(1)..=pw.len() + 1 {
            for start in 0..tokens.len().saturating_sub(n - 1) {
                let piece = &tokens[start..start + n];
                let core: Vec<&str> = piece.iter().map(|t| edges(t).1).collect();
                if core.iter().any(|c| c.is_empty()) {
                    continue;
                }
                let tail = suffix(core[n - 1], last_word).unwrap_or("");
                // Een ander achtervoegsel dan meervoud/verkleinwoord ("mokken"): niet aankomen.
                let (lc, lw) = (letters(core[n - 1]), letters(last_word));
                if tail.is_empty() && lc.len() > lw.len() && lc.starts_with(&lw) {
                    continue;
                }
                let spoken = core.join(" ");
                if spoken.to_lowercase() == phrase.to_lowercase() || (!tail.is_empty() && spoken.to_lowercase() == format!("{phrase}{tail}").to_lowercase()) {
                    cands.push((1.0, n, start, start + n, None));
                    continue;
                }
                let joined: String = core.concat();
                let compare = &joined[..joined.len() - tail.len()];
                // Nooit andere getallen ("set van 4" wordt geen "Set van 3").
                if digits(compare) != digits(phrase) {
                    continue;
                }
                let exact_letters = letters(compare) == phrase_letters;
                let g = if exact_letters { 1.0 } else { similarity(&sound(compare), &key) };
                if !exact_letters && one && (g < THRESHOLD_ONE_WORD || core.iter().any(|c| COMMON.contains(&letters(c).as_str()))) {
                    continue;
                }
                let ratio = letters(compare).len() as f64 / phrase_letters.len().max(1) as f64;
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
    if replace.is_empty() {
        return text.to_string();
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

/// De laatst geladen BPE-regels, per bestand (pad, grootte, wijzigingstijd); laden kost ±0,1 s.
type BpeKey = (std::path::PathBuf, u64, Option<std::time::SystemTime>);
static BPE_CACHE: Mutex<Option<(BpeKey, Arc<Bpe>)>> = Mutex::new(None);

impl Bpe {
    /// Zoals `load`, maar onthoudt het resultaat zolang het bestand niet verandert.
    pub fn cached(tokenizer_json: &Path, tokens_txt: &Path) -> Result<Arc<Bpe>, String> {
        let meta = std::fs::metadata(tokenizer_json).map_err(|e| e.to_string())?;
        let key: BpeKey = (tokenizer_json.to_path_buf(), meta.len(), meta.modified().ok());
        let mut cache = BPE_CACHE.lock().map_err(|_| "BPE-cache onbruikbaar".to_string())?;
        if let Some((k, b)) = cache.as_ref() {
            if *k == key {
                return Ok(b.clone());
            }
        }
        let b = Arc::new(Bpe::load(tokenizer_json, tokens_txt)?);
        *cache = Some((key, b.clone()));
        Ok(b)
    }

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

    /// Een woordenreeks als één regel voor het hotwords-bestand van sherpa-onnx. Woorden die met ':' of '#'
    /// beginnen slaat het over (die betekenen in dat bestand iets anders).
    pub fn phrase(&self, p: &str) -> Option<String> {
        if p.split_whitespace().any(|w| w.starts_with(':') || w.starts_with('#')) {
            return None;
        }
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
        conn.execute("INSERT INTO suppliers (product_id, supplier, updated_at) VALUES ('1', 'Groothandel Verbeek', '2026-11-27T10:00:00Z')", []).unwrap();
        add(&p, "Kroonvelt").unwrap();
        let c = collect(&p, "Kasteel Wonen");
        assert_eq!(c.words, vec!["Kasteel Wonen", "Kroonvelt", "Lumora lamp", "Zeebries kaars", "Femke Haagsma", "Groothandel Verbeek"]);
        assert!(c.has_own_or_products);
        // Belangrijkste achteraan; begrensd op MAX_HINT_CHARS tekens; zonder woorden geen hint.
        let hint = whisper_hint(&c.words);
        assert_eq!(hint, "Woorden: Groothandel Verbeek, Femke Haagsma, Zeebries kaars, Lumora lamp, Kroonvelt, Kasteel Wonen.");
        let many: Vec<String> = (0..100).map(|i| format!("Productnaam nummer {i}")).collect();
        let long = whisper_hint(&many);
        assert!(long.chars().count() <= MAX_HINT_CHARS && long.ends_with("Productnaam nummer 0."));
        assert_eq!(whisper_hint(&[]), "");
        // Namen uit Relaties uit te zetten.
        set_options(&p, true, false).unwrap();
        assert_eq!(collect(&p, "Kasteel Wonen").words, vec!["Kasteel Wonen", "Kroonvelt", "Lumora lamp", "Zeebries kaars"]);
        assert_eq!(short_name("Linnen blouse - wit - maat M").as_deref(), Some("Linnen blouse"));
        assert_eq!(short_name("Mok\u{7}\nblauw").as_deref(), Some("Mok blauw"));
        assert_eq!(short_name("12345"), None);
    }

    #[test]
    fn whisper_hint_alleen_bij_eigen_woorden_lange_opnames_en_als_hij_aan_staat() {
        let (_d, p) = paths();
        // Alleen een bedrijfsnaam: geen hint.
        let c = collect(&p, "Kasteel Wonen");
        assert!(!c.has_own_or_products);
        assert_eq!(whisper_prompt(&p, &c, 10.0), "");
        add(&p, "Lumora lamp").unwrap();
        let c = collect(&p, "Kasteel Wonen");
        assert_eq!(whisper_prompt(&p, &c, 10.0), "Woorden: Lumora lamp, Kasteel Wonen.");
        // Korte opname (ja, nee, doe maar): geen hint.
        assert_eq!(whisper_prompt(&p, &c, 2.9), "");
        // Keuze uit: geen hint, maar de woorden blijven voor Parakeet en de nacorrectie.
        set_options(&p, false, true).unwrap();
        assert_eq!(whisper_prompt(&p, &c, 10.0), "");
        assert_eq!(collect(&p, "Kasteel Wonen").words.len(), 2);
        let o = overview(&p, "Kasteel Wonen").unwrap();
        assert!(!o.whisper_hint && o.relaties && o.hint.is_empty());
    }

    #[test]
    fn nacorrectie_laat_tekst_zonder_vervanging_precies_staan() {
        let t = "Hoe ging\nde verkoop?";
        assert_eq!(correct(t, &["Lumora lamp".to_string()]), t);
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
