//! Sessiegeheugen en antwoordcache (Neural FastPath fase 2).
//!
//! Eén klein, wegwerpbaar bestand naast de database (`fastpath-cache.db`), met twee dingen die ARNET altijd opnieuw
//! kan maken. De gesprekken zelf blijven alleen in `arnet.db` staan; dit is geen tweede geheugen (B208).
//!
//! - **Sessieoverzicht** (`fastpath_sessie`, standaard uit): waar een gesprek over ging, wat de gebruiker besloot en
//!   welke bestanden en links het laatst gevonden zijn. Zonder AI gemaakt uit de berichten zelf, en alleen met de
//!   berichten die erbij kwamen. Open werk wordt altijd vers gelezen. Bevestigingen, goedkeuringen en ingevulde
//!   formulieren gaan er nooit in: een oude "ja" mag na een herstart niets starten.
//! - **Antwoordcache** (`fastpath_cache`, standaard uit): alleen uitleg van een begrip en algemene sjablonen, die los
//!   van het gesprek, de eigen gegevens en het moment staan. Twijfel = niet bewaren (zie [`soort`]).
//!
//! Een fout in dit bestand mag een gesprek nooit tegenhouden: de aanroepers gaan dan gewoon de oude weg.

use crate::db::err;
use crate::store::{Paths, Settings};
use rusqlite::{params, Connection, ErrorCode, OptionalExtension};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::sync::{LazyLock, Mutex, MutexGuard};
use std::time::{Duration, Instant};

/// Verandert de vorm of de regels hieronder, dan begint het bestand opnieuw.
const VERSIE: i64 = 1;
const DAG: i64 = 86_400;
/// Langste antwoord dat bewaard wordt (bytes).
const MAX_ANTWOORD: usize = 16_000;
/// Zoveel sessieoverzichten blijven hooguit staan; een ouder gesprek krijgt bij openen een nieuw overzicht.
const MAX_SESSIES: i64 = 200;
/// Fase 5: alleen de laatste gesprekken worden vooraf klaargezet.
const VOORUIT: i64 = 10;
const MAX_VRAGEN: usize = 5;
const MAX_BESLUITEN: usize = 10;

pub const MAX_ANTWOORDEN: u32 = 500;
pub const MAX_MB: u32 = 10;
pub const MAX_DAGEN: u32 = 7;

pub fn geldige_grenzen(s: &Settings) -> bool {
    (10..=5000).contains(&s.fastpath_cache_max) && (1..=100).contains(&s.fastpath_cache_mb) && (1..=30).contains(&s.fastpath_cache_dagen)
}

// --- Cijfers ---

/// Wat FastPath opleverde sinds ARNET startte, voor het scherm. Alleen tellers in het werkgeheugen: geen vraagtekst en
/// geen opslag. `None` = nog niet gemeten.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Cijfers {
    /// Vaste vragen die ARNET zelf beantwoordde (fase 3).
    pub vaste_antwoorden: u64,
    pub cache_raak: u64,
    /// Vragen die uit de cache hadden gekund, maar waar geen geldig antwoord voor was.
    pub cache_mis: u64,
    /// Hoe lang de laatste vraag herkennen en de laatste sessie terughalen duurde, in microseconden.
    pub herkennen_us: Option<u64>,
    pub sessie_us: Option<u64>,
    /// Vooraf klaargezette gesprekken (fase 5), en hoeveel daarvan bij het openen nog klopten.
    pub klaargezet: u64,
    pub klaar_gebruikt: u64,
}

/// Per gegevensmap: de cijfers en welke klaargezette gesprekken nog niet geopend zijn.
static TELLERS: Mutex<BTreeMap<PathBuf, (Cijfers, BTreeSet<i64>)>> = Mutex::new(BTreeMap::new());

fn tellers() -> MutexGuard<'static, BTreeMap<PathBuf, (Cijfers, BTreeSet<i64>)>> {
    TELLERS.lock().unwrap_or_else(|e| e.into_inner())
}

fn tel(paths: &Paths, f: impl FnOnce(&mut Cijfers, &mut BTreeSet<i64>)) {
    let mut t = tellers();
    let (c, klaar) = t.entry(bestand(paths)).or_default();
    f(c, klaar);
}

fn us(t: Instant) -> Option<u64> {
    Some(t.elapsed().as_micros() as u64)
}

pub fn cijfers(paths: &Paths) -> Cijfers {
    tellers().get(&bestand(paths)).map(|t| t.0.clone()).unwrap_or_default()
}

/// Weet de intentrouter zeker dat dit een vaste vraag is? Meet meteen hoe lang het herkennen duurt.
pub fn is_vaste_vraag(paths: &Paths, text: &str) -> bool {
    let t = Instant::now();
    let zeker = crate::intentie::zekerheid(text).1 == crate::intentie::Zekerheid::Zeker;
    tel(paths, |c, _| c.herkennen_us = us(t));
    zeker
}

pub fn tel_vast_antwoord(paths: &Paths) {
    tel(paths, |c, _| c.vaste_antwoorden += 1);
}

// --- Het bestand ---

pub fn bestand(paths: &Paths) -> PathBuf {
    paths.data_dir.join("fastpath-cache.db")
}

fn openen(paths: &Paths) -> rusqlite::Result<Connection> {
    let c = Connection::open(bestand(paths))?;
    c.busy_timeout(Duration::from_millis(250))?;
    // Gewiste gesprekken moeten ook echt uit het bestand weg zijn.
    c.pragma_update(None, "secure_delete", "ON")?;
    c.pragma_update(None, "synchronous", "NORMAL")?;
    let versie: i64 = c.query_row("PRAGMA user_version", [], |r| r.get(0))?;
    if versie != VERSIE {
        c.execute_batch(&format!(
            "BEGIN IMMEDIATE;
             DROP TABLE IF EXISTS antwoord_cache;
             DROP TABLE IF EXISTS sessie_overzicht;
             CREATE TABLE antwoord_cache (
               sleutel      TEXT PRIMARY KEY NOT NULL,
               soort        TEXT NOT NULL,
               antwoord     TEXT NOT NULL,
               model        TEXT NOT NULL,
               bronversie   TEXT NOT NULL,
               gesprek      INTEGER NOT NULL,
               gemaakt_op   INTEGER NOT NULL,
               verloopt_op  INTEGER NOT NULL,
               laatst_nodig INTEGER NOT NULL,
               treffers     INTEGER NOT NULL DEFAULT 0,
               bytes        INTEGER NOT NULL
             );
             CREATE INDEX antwoord_cache_gebruik ON antwoord_cache (laatst_nodig);
             CREATE TABLE sessie_overzicht (
               gesprek         INTEGER PRIMARY KEY,
               gesprek_gemaakt TEXT NOT NULL,
               laatste_bericht INTEGER NOT NULL,
               aantal          INTEGER NOT NULL,
               controle        TEXT NOT NULL,
               kern            TEXT NOT NULL,
               verwijzingen    TEXT NOT NULL DEFAULT '{{}}',
               bijgewerkt_op   INTEGER NOT NULL
             );
             PRAGMA user_version = {VERSIE};
             COMMIT;"
        ))?;
    }
    Ok(c)
}

fn wismarkering(paths: &Paths) -> PathBuf {
    paths.data_dir.join("fastpath-cache.wissen")
}

/// Iets moest weg of bleek beschadigd, maar dat lukte nu niet: het bestand wordt niet meer gelezen en bij de
/// eerstvolgende keer openen gewist.
fn later_wissen(paths: &Paths) -> Result<(), String> {
    std::fs::write(wismarkering(paths), b"").map_err(|e| format!("Kan de snelle opslag niet wissen: {e}"))
}

/// Schade die pas bij het lezen blijkt: volgende keer opnieuw beginnen.
fn let_op_schade<T>(paths: &Paths, r: Result<T, String>) -> Result<T, String> {
    if r.as_ref().is_err_and(|e| e.contains("malformed") || e.contains("not a database")) {
        let _ = later_wissen(paths);
    }
    r
}

/// Openen; een beschadigd bestand gaat weg en begint leeg. Een bezet bestand blijft staan.
fn db(paths: &Paths) -> Result<Connection, String> {
    if wismarkering(paths).exists() {
        wis(paths)?;
    }
    match openen(paths) {
        Err(e) if matches!(e.sqlite_error_code(), Some(ErrorCode::NotADatabase | ErrorCode::DatabaseCorrupt)) => {
            wis(paths)?;
            openen(paths).map_err(err)
        }
        r => r.map_err(err),
    }
}

/// Alleen als het bestand er al is: opruimen hoeft nooit een leeg bestand aan te maken.
fn bestaand(paths: &Paths) -> Result<Option<Connection>, String> {
    if bestand(paths).exists() { db(paths).map(Some) } else { Ok(None) }
}

/// Het hele bestand weg (ook na het terugzetten van een back-up: de nummers van gesprekken kloppen dan niet meer).
pub fn wis(paths: &Paths) -> Result<(), String> {
    for achter in ["", "-journal", "-wal", "-shm"] {
        let mut pad = bestand(paths).into_os_string();
        pad.push(achter);
        match std::fs::remove_file(&pad) {
            Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(format!("Kan de snelle opslag niet wissen: {e}")),
            _ => {}
        }
    }
    // Pas als alles weg is.
    let _ = std::fs::remove_file(wismarkering(paths));
    Ok(())
}

fn nu() -> i64 {
    chrono::Utc::now().timestamp()
}

fn hash(delen: &[&str]) -> String {
    let mut h = Sha256::new();
    for d in delen {
        h.update((d.len() as u64).to_le_bytes());
        h.update(d.as_bytes());
    }
    format!("{:x}", h.finalize())
}

// --- Antwoordcache ---

/// Wat voor vraag is dit, en hoe lang mag een antwoord dan blijven gelden?
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Soort {
    /// Uitleg van een begrip ("wat is brutomarge?").
    Uitleg,
    /// Een algemeen sjabloon, zonder eigen gegevens.
    Sjabloon,
    /// Iets laten doen: de stand komt altijd vers uit Werkstromen.
    Werkstroom,
    /// Geld, verkoop, voorraad, bestellingen: altijd vers uit de database.
    Cijfers,
    /// Over de gebruiker, zijn bedrijf of ARNET zelf.
    Persoonlijk,
    /// Verandert buiten ARNET: prijzen, nieuws, weer, regels.
    Actueel,
    /// Niet zeker herkend.
    Overig,
}

impl Soort {
    pub fn naam(self) -> &'static str {
        match self {
            Soort::Uitleg => "uitleg",
            Soort::Sjabloon => "sjabloon",
            Soort::Werkstroom => "werkstroom",
            Soort::Cijfers => "cijfers",
            Soort::Persoonlijk => "persoonlijk",
            Soort::Actueel => "actueel",
            Soort::Overig => "overig",
        }
    }

    /// Houdbaarheid in dagen; `None` = nooit bewaren.
    pub fn dagen(self, s: &Settings) -> Option<u32> {
        match self {
            Soort::Uitleg => Some(s.fastpath_cache_dagen),
            Soort::Sjabloon => Some(1),
            _ => None,
        }
    }
}

fn gewoon(text: &str) -> String {
    text.to_lowercase().split_whitespace().collect::<Vec<_>>().join(" ").trim_end_matches(['?', '!', '.', ' ']).to_string()
}

static UITLEG: LazyLock<Vec<regex::Regex>> = LazyLock::new(|| {
    [
        r"^wat is het verschil tussen (.+)$",
        r"^(?:wat is|wat zijn|wat betekent|wat betekenen) (?:een |de term |het begrip )?(.+)$",
        r"^(?:leg|kun je|kan je) (?:me |mij )?(?:even |kort |simpel )?(?:uit|uitleggen) (?:wat|hoe) (?:een )?(.+) (?:is|zijn|betekent|werkt|werken)$",
        r"^hoe (?:werkt|werken) (?:een )?(.+)$",
        r"^what is the difference between (.+)$",
        r"^what (?:is|are) (?:a |an )?(.+)$",
        r"^what does (.+) mean$",
        r"^explain what (?:a |an )?(.+) (?:is|are|means)$",
        r"^how does (?:a |an )?(.+) work$",
    ]
    .iter()
    .map(|r| regex::Regex::new(r).expect("vast patroon"))
    .collect()
});
static SJABLOON: LazyLock<regex::Regex> = LazyLock::new(|| {
    regex::Regex::new(r"^(?:geef|schrijf|maak|give|write) (?:me |mij )?(?:een |a |an )?(?:algemeen |algemene |general )?(?:sjabloon|template) (?:voor|van|for|of) (?:een |a |an )?(.+)$").expect("vast patroon")
});

/// Hele woorden; eindigt er een op `*`, dan telt ook een langer woord.
fn bevat(woorden: &[&str], lijst: &[&str]) -> bool {
    woorden.iter().any(|w| lijst.iter().any(|k| k.strip_suffix('*').map_or(*w == *k, |stam| w.starts_with(stam))))
}

const PERSOONLIJK: [&str; 33] = [
    "ik", "mijn", "mij", "me", "m'n", "wij", "we", "ons", "onze", "jij", "je", "jou", "jouw", "jullie", "u", "uw", "i", "my", "our", "us", "you", "your",
    "arnet*", "aria", "hij", "zij", "ze", "hun", "he", "she", "they", "their", "his",
];
/// Geld en cijfers die ook achteraan een samenstelling staan ("hypotheekrente", "benzineprijs", "verzendkosten").
const GELD_IN_WOORD: [&str; 13] = ["rente", "prijs", "prijzen", "kosten", "koers", "tarief", "tarieven", "inflatie", "inflation", "loon", "salaris", "salary", "belasting"];
/// Eigen cijfers, ook in een samenstelling ("jaaromzet", "nettowinst").
const CIJFERS_IN_WOORD: [&str; 3] = ["omzet", "winst", "betaling"];
const CIJFERS: [&str; 22] = [
    "omzet*", "winst*", "verkoop*", "verkocht*", "voorraad*", "bestelling*", "order*", "factu*", "klant*", "mail*", "saldo", "uitgave*", "agenda*", "taak", "taken",
    "revenue*", "sales", "stock*", "invoice*", "customer*", "goedkeuring*", "approval*",
];
const ACTUEEL: [&str; 62] = [
    "vandaag", "morgen", "gisteren", "nu", "nog", "momenteel", "actue*", "huidig*", "laatste", "nieuw*", "recent*", "beste", "best", "goedkoop*", "populair*", "trend*", "weer", "temperatuur",
    "nieuws", "koers*", "prijs*", "prijzen", "kost*", "waard*", "tarief*", "tarieven", "rente*", "btw", "belasting*", "wet", "wetgeving", "regel*", "subsidie*", "status", "stand", "versie*", "datum", "tijd",
    "laat", "openingstijd*", "week", "maand", "jaar", "today", "tomorrow", "yesterday", "now", "current*", "latest", "news", "weather", "price*", "cost*", "worth", "rate", "rates", "tax*", "vat", "law*", "rule*", "version*", "time",
];

/// Het soort vraag. Streng: alleen een korte, losse vraag naar een begrip of een algemeen sjabloon komt in de cache.
pub fn soort(text: &str) -> Soort {
    let t = gewoon(text);
    let woorden = |s: &str| -> Vec<String> { s.split(|c: char| !c.is_alphanumeric() && c != '\'').filter(|w| !w.is_empty()).map(str::to_string).collect() };
    let uitleg = UITLEG.iter().enumerate().find_map(|(i, r)| r.captures(&t).map(|c| (i, c[1].to_string())));
    let sjabloon = SJABLOON.captures(&t).map(|c| c[1].to_string());
    // Beoordeel het onderwerp zelf: in "kun je me uitleggen wat SEO is" gaat "je" en "me" niet over de inhoud.
    let alles = woorden(uitleg.as_ref().map(|u| u.1.as_str()).or(sjabloon.as_deref()).unwrap_or(&t));
    let w: Vec<&str> = alles.iter().map(String::as_str).collect();
    if bevat(&w, &PERSOONLIJK) {
        return Soort::Persoonlijk;
    }
    if bevat(&w, &ACTUEEL) || w.iter().any(|x| GELD_IN_WOORD.iter().any(|g| x.contains(g))) || t.chars().any(|c| c.is_ascii_digit()) || crate::geheugen::about_changing_rules(text) {
        return Soort::Actueel;
    }
    if sjabloon.is_some() && w.len() <= 8 && !t.contains(['\n', ',', ':', ';', '?', '.', '"', '@']) {
        return Soort::Sjabloon;
    }
    if bevat(&w, &CIJFERS) || w.iter().any(|x| CIJFERS_IN_WOORD.iter().any(|g| x.contains(g))) {
        return Soort::Cijfers;
    }
    if let Some((patroon, _)) = uitleg {
        let verschil = patroon == 0 || patroon == 4;
        // "wat is de hoofdstad van …" vraagt een feit, geen begrip; "dat" en "die" wijzen terug.
        let feit = ["de", "het", "the", "er", "dat", "dit", "die", "deze", "that", "this", "it"].contains(w.first().unwrap_or(&""));
        let los = t.chars().all(|c| c.is_alphabetic() || " -'&/".contains(c));
        return if los && !feit && !w.is_empty() && w.len() <= if verschil { 8 } else { 4 } { Soort::Uitleg } else { Soort::Overig };
    }
    if crate::assistent::wants_change(text) || w.first().is_some_and(|x| ["maak", "stuur", "plan", "zet", "start", "make", "send", "create"].contains(x)) {
        return Soort::Werkstroom;
    }
    Soort::Overig
}

/// Alles waar een bewaard antwoord van afhangt, behalve de vraag: verandert er iets, dan geldt het oude antwoord niet
/// meer. Instructies (met naam en team), de instellingen en rechten van de agent, het gekozen model, alle
/// instellingen, en de stand van de eigen en openbare kennis.
pub fn bronversie(conn: &Connection, settings: &Settings, agent_id: &str, instructies: &str, sessiemodel: &str) -> Result<String, String> {
    let kennis: String = conn
        .query_row(
            // Fase C (B553): een herinnering verloopt zonder dat er iets wordt opgeslagen (de dag gaat voorbij). Het aantal
            // verlopen herinneringen (lokale dag) hoort dus bij de bronversie, anders steunt een bewaard antwoord er nog op.
            "SELECT (SELECT COUNT(*) || '/' || TOTAL(id) || '/' || COALESCE(MAX(updated_at), '') || '/' || TOTAL(approved)
                        || '/' || TOTAL(geldig_tot IS NOT NULL AND geldig_tot < ?1) FROM agent_memories)
               || '|' || (SELECT COUNT(*) || '/' || TOTAL(id) || '/' || COALESCE(MAX(updated_at), '') || '/' || TOTAL(active) FROM learn_sources)
               || '|' || (SELECT COALESCE(GROUP_CONCAT(key || '=' || value), '') FROM learn_state)
               || '|' || (SELECT COUNT(*) || '/' || COALESCE(GROUP_CONCAT(release_id || revision || review_status), '') FROM brain_public_cache)",
            [crate::db::today()],
            |r| r.get(0),
        )
        .map_err(err)?;
    let agent = serde_json::to_string(&crate::agentconfig::get(conn, agent_id)?.config).map_err(|e| e.to_string())?;
    let inst = serde_json::to_string(settings).map_err(|e| e.to_string())?;
    Ok(hash(&[&VERSIE.to_string(), env!("CARGO_PKG_VERSION"), instructies, sessiemodel, &agent, &inst, &kennis]))
}

/// De vraag met de taal (de cache is er alleen voor ARIA). De tekst van de vraag zelf wordt niet bewaard, alleen deze vingerafdruk.
fn sleutel(text: &str, taal: &str) -> String {
    hash(&[&gewoon(text), taal])
}

#[derive(Clone, Debug, PartialEq)]
pub struct Treffer {
    pub antwoord: String,
    pub model: String,
    pub gemaakt_op: i64,
}

/// Een antwoord met een bedrag, percentage of jaartal kan verouderen, hoe algemeen de vraag ook was.
fn kan_verouderen(antwoord: &str) -> bool {
    static JAAR: LazyLock<regex::Regex> = LazyLock::new(|| regex::Regex::new(r"\b(?:19|20)\d\d\b").expect("vast patroon"));
    let l = antwoord.to_lowercase();
    l.contains(['€', '$', '£', '%']) || ["euro", "dollar", "procent", "percent"].iter().any(|x| l.contains(x)) || JAAR.is_match(&l)
}

/// Een geldig bewaard antwoord. Verlopen of met een andere bronversie = weg ermee en `None`.
pub fn zoek(paths: &Paths, text: &str, taal: &str, bronversie: &str) -> Result<Option<Treffer>, String> {
    let gevonden = let_op_schade(paths, zoek_op(paths, text, taal, bronversie, nu()))?;
    tel(paths, |c, _| if gevonden.is_some() { c.cache_raak += 1 } else { c.cache_mis += 1 });
    Ok(gevonden)
}

fn zoek_op(paths: &Paths, text: &str, taal: &str, bronversie: &str, nu: i64) -> Result<Option<Treffer>, String> {
    let Some(c) = bestaand(paths)? else { return Ok(None) };
    let k = sleutel(text, taal);
    let rij = c
        .query_row("SELECT antwoord, model, gemaakt_op, verloopt_op, bronversie FROM antwoord_cache WHERE sleutel = ?1", [&k], |r| {
            Ok((Treffer { antwoord: r.get(0)?, model: r.get(1)?, gemaakt_op: r.get(2)? }, r.get::<_, i64>(3)?, r.get::<_, String>(4)?))
        })
        .optional()
        .map_err(err)?;
    let Some((t, verloopt, bron)) = rij else { return Ok(None) };
    // Een klok die is teruggezet, maakt een antwoord niet langer houdbaar.
    if nu >= verloopt || nu < t.gemaakt_op || bron != bronversie {
        c.execute("DELETE FROM antwoord_cache WHERE sleutel = ?1", [&k]).map_err(err)?;
        return Ok(None);
    }
    // Tellen is bijzaak: lukt het niet, dan is het antwoord nog steeds goed.
    let _ = c.execute("UPDATE antwoord_cache SET treffers = treffers + 1, laatst_nodig = ?2 WHERE sleutel = ?1", params![k, nu]);
    Ok(Some(t))
}

pub struct Nieuw<'a> {
    pub text: &'a str,
    pub taal: &'a str,
    pub bronversie: &'a str,
    pub gesprek: i64,
    pub antwoord: &'a str,
    pub model: &'a str,
}

/// Een antwoord bewaren. `false` = dit soort antwoord hoort niet in de cache.
pub fn bewaar(paths: &Paths, settings: &Settings, n: &Nieuw) -> Result<bool, String> {
    let_op_schade(paths, bewaar_op(paths, settings, n, nu()))
}

fn bewaar_op(paths: &Paths, settings: &Settings, n: &Nieuw, nu: i64) -> Result<bool, String> {
    let s = soort(n.text);
    let Some(dagen) = s.dagen(settings) else { return Ok(false) };
    if n.antwoord.trim().chars().count() < 20 || n.antwoord.len() > MAX_ANTWOORD || kan_verouderen(n.antwoord) || crate::geheugen::looks_secret(n.antwoord) {
        return Ok(false);
    }
    let c = db(paths)?;
    c.execute(
        "INSERT OR REPLACE INTO antwoord_cache (sleutel, soort, antwoord, model, bronversie, gesprek, gemaakt_op, verloopt_op, laatst_nodig, bytes)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?7, ?9)",
        params![sleutel(n.text, n.taal), s.naam(), n.antwoord, n.model, n.bronversie, n.gesprek, nu, nu + i64::from(dagen) * DAG, (n.antwoord.len() + 300) as i64],
    )
    .map_err(err)?;
    begrens(&c, settings, crate::resourcemonitor::krap(settings), nu)?;
    Ok(true)
}

/// Verlopen antwoorden weg en daarna de langst niet gebruikte, tot de grens. Bij weinig werkgeheugen is die een kwart.
fn begrens(c: &Connection, settings: &Settings, krap: bool, nu: i64) -> Result<usize, String> {
    let deel = if krap { 4 } else { 1 };
    let (max, bytes) = (i64::from(settings.fastpath_cache_max) / deel, i64::from(settings.fastpath_cache_mb) * 1024 * 1024 / deel);
    let verlopen = c.execute("DELETE FROM antwoord_cache WHERE verloopt_op <= ?1", [nu]).map_err(err)?;
    let teveel = c
        .execute(
            "DELETE FROM antwoord_cache WHERE sleutel IN (
               SELECT sleutel FROM (
                 SELECT sleutel, ROW_NUMBER() OVER w AS plek, SUM(bytes) OVER w AS samen FROM antwoord_cache
                 WINDOW w AS (ORDER BY laatst_nodig DESC, gemaakt_op DESC, sleutel ROWS UNBOUNDED PRECEDING))
               WHERE plek > ?1 OR samen > ?2)",
            params![max, bytes],
        )
        .map_err(err)?;
    Ok(verlopen + teveel)
}

/// Weinig werkgeheugen: terug naar een kwart en de vrije ruimte teruggeven. Tussen vragen houdt ARNET van dit bestand
/// niets in het werkgeheugen. Helemaal legen zou juist averechts werken: een bewaard antwoord voorkomt dat er een
/// AI-model van enkele GB's geladen moet worden.
pub fn krimp(paths: &Paths, settings: &Settings) -> Result<usize, String> {
    let Some(c) = bestaand(paths)? else { return Ok(0) };
    let weg = begrens(&c, settings, true, nu())?;
    if weg > 0 {
        c.execute_batch("VACUUM").map_err(err)?;
    }
    Ok(weg)
}

/// Deze vraag moet opnieuw naar de AI (opnieuw sturen, of "dat was fout").
pub fn vergeet_vraag(paths: &Paths, text: &str) -> Result<(), String> {
    let gericht = || -> Result<(), String> {
        let Some(c) = bestaand(paths)? else { return Ok(()) };
        for taal in crate::assistent::TALEN {
            c.execute("DELETE FROM antwoord_cache WHERE sleutel = ?1", [sleutel(text, taal)]).map_err(err)?;
        }
        Ok(())
    };
    gericht().or_else(|_| later_wissen(paths))
}

/// Een deel van het gesprek is weggehaald: het overzicht opnieuw opbouwen; gevonden bestanden en links blijven.
pub fn teruggezet(paths: &Paths, id: i64) -> Result<(), String> {
    let gericht = || -> Result<(), String> {
        let Some(c) = bestaand(paths)? else { return Ok(()) };
        c.execute("UPDATE sessie_overzicht SET aantal = -1, kern = '{}' WHERE gesprek = ?1", [id]).map_err(err)?;
        Ok(())
    };
    gericht().or_else(|_| later_wissen(paths))
}

/// Berichten die de gebruiker opnieuw wil laten beantwoorden (fase 3): die slaan de intentrouter één keer over.
/// Alleen in het werkgeheugen; na een herstart telt het gewoon als een nieuwe vraag.
static NAAR_AI: Mutex<Vec<(PathBuf, i64, String)>> = Mutex::new(Vec::new());

pub fn vraag_ai(paths: &Paths, gesprek: i64, text: &str) {
    let mut l = NAAR_AI.lock().unwrap_or_else(|e| e.into_inner());
    if l.len() >= 20 {
        l.remove(0);
    }
    l.push((bestand(paths), gesprek, gewoon(text)));
}

/// Wilde de gebruiker dit bericht opnieuw laten beantwoorden? Telt één keer.
pub fn wil_ai(paths: &Paths, gesprek: i64, text: &str) -> bool {
    let zoek = (bestand(paths), gesprek, gewoon(text));
    let mut l = NAAR_AI.lock().unwrap_or_else(|e| e.into_inner());
    let voor = l.len();
    l.retain(|x| *x != zoek);
    l.len() < voor
}

/// Een gesprek is gewist: ook het overzicht en de antwoorden die eruit kwamen. Lukt dat niet, dan het hele bestand weg.
pub fn vergeet_gesprek(paths: &Paths, id: i64) -> Result<(), String> {
    // SQLite kan het nummer opnieuw uitgeven.
    tel(paths, |_, klaar| {
        klaar.remove(&id);
    });
    let gericht = || -> Result<(), String> {
        let Some(c) = bestaand(paths)? else { return Ok(()) };
        c.execute("DELETE FROM sessie_overzicht WHERE gesprek = ?1", [id]).map_err(err)?;
        c.execute("DELETE FROM antwoord_cache WHERE gesprek = ?1", [id]).map_err(err)?;
        Ok(())
    };
    gericht().or_else(|_| wis(paths)).or_else(|_| later_wissen(paths))
}

/// Een schakelaar ging uit: wat erbij hoorde, blijft niet liggen.
pub fn uitgezet(paths: &Paths, oud: &Settings, nieuw: &Settings) -> Result<(), String> {
    if oud.fastpath_cache && !nieuw.fastpath_cache {
        leeg_antwoorden(paths)?;
    }
    if oud.fastpath_sessie && !nieuw.fastpath_sessie {
        if let Some(c) = bestaand(paths)? {
            c.execute("DELETE FROM sessie_overzicht", []).map_err(err)?;
        }
    }
    Ok(())
}

/// Alle bewaarde antwoorden weg; sessieoverzichten blijven staan.
pub fn leeg_antwoorden(paths: &Paths) -> Result<usize, String> {
    let Some(c) = bestaand(paths)? else { return Ok(0) };
    let n = c.execute("DELETE FROM antwoord_cache", []).map_err(err)?;
    c.execute_batch("VACUUM").map_err(err)?;
    Ok(n)
}

/// Voor het scherm: aantal antwoorden, hoe vaak ze hergebruikt zijn, aantal sessies en de grootte van het bestand.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Stand {
    pub antwoorden: i64,
    pub treffers: i64,
    pub sessies: i64,
    pub bytes: u64,
}

pub fn stand(paths: &Paths) -> Stand {
    let Ok(Some(c)) = bestaand(paths) else { return Stand::default() };
    c.query_row("SELECT (SELECT COUNT(*) FROM antwoord_cache), (SELECT COALESCE(SUM(treffers), 0) FROM antwoord_cache), (SELECT COUNT(*) FROM sessie_overzicht)", [], |r| {
        Ok(Stand { antwoorden: r.get(0)?, treffers: r.get(1)?, sessies: r.get(2)?, bytes: std::fs::metadata(bestand(paths)).map(|m| m.len()).unwrap_or(0) })
    })
    .unwrap_or_default()
}

// --- Sessieoverzicht ---

/// Wat uit de berichten zelf komt; groeit mee met het gesprek.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Kern {
    pub eerste_vraag: String,
    pub laatste_vragen: Vec<String>,
    pub laatste_antwoord: String,
    pub besluiten: Vec<Besluit>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Besluit {
    pub bericht: i64,
    pub tekst: String,
}

/// Wat ARIA het laatst vond, voor "open het" en "open link 1". Bewust alleen dit: geen bevestigingen,
/// goedkeuringen, formulieren of opdrachten. Openen zelf controleert de rechten op dat moment opnieuw.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Verwijzingen {
    pub bestanden: Vec<BestandRef>,
    pub links: Vec<LinkRef>,
    /// Het bestand dat het laatst gebruikt is.
    pub gebruikt: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct BestandRef {
    pub name: String,
    pub path: String,
    pub folder: String,
    pub modified: Option<f64>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct LinkRef {
    pub text: String,
    pub url: String,
}

impl Verwijzingen {
    fn geldig(&self) -> bool {
        self.bestanden.len() <= 50 && self.links.len() <= 50 && self.links.iter().all(|l| l.url.starts_with("https://") || l.url.starts_with("http://"))
    }
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct OpenWerk {
    pub id: i64,
    pub titel: String,
    pub agent: String,
    pub stand: String,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Overzicht {
    pub gesprek: i64,
    pub laatste_bericht: i64,
    #[serde(flatten)]
    pub kern: Kern,
    /// Altijd vers gelezen, nooit uit het bewaarde overzicht.
    pub open_werk: Vec<OpenWerk>,
    pub verwijzingen: Verwijzingen,
}

fn kort(s: &str, max: usize) -> String {
    if crate::geheugen::looks_secret(s) {
        return "(niet getoond: lijkt een sleutel of wachtwoord te bevatten)".into();
    }
    let s = s.split_whitespace().collect::<Vec<_>>().join(" ");
    if s.chars().count() <= max { s } else { format!("{}…", s.chars().take(max).collect::<String>()) }
}

/// Nam de gebruiker hier zelf een besluit? Alleen duidelijke zinnen, nooit een vraag.
fn is_besluit(text: &str) -> bool {
    const ZINNEN: [&str; 18] = [
        "we kiezen ", "ik kies ", "we gaan voor ", "ik ga voor ", "we doen het ", "besloten ", "ik besluit ", "afgesproken", "we spreken af", "vanaf nu ", "voortaan ", "het wordt ",
        "we choose ", "i choose ", "we decided", "i decided", "from now on ", "let's go with ",
    ];
    let t = format!("{} ", text.trim().to_lowercase());
    if text.contains('?') || crate::assistent::is_question(text) || t.chars().count() > 400 || [" niet besloten", " nog niet", " not decided", " misschien ", " maybe "].iter().any(|x| t.contains(x)) {
        return false;
    }
    crate::assistent::onthoud_verzoek(text).is_some() || ZINNEN.iter().any(|z| t.starts_with(z) || t.contains(&format!(" {z}")))
}

impl Kern {
    fn voeg_toe(&mut self, id: i64, role: &str, content: &str) {
        if role != "gebruiker" {
            self.laatste_antwoord = kort(content, 240);
            return;
        }
        let vraag = kort(content, 160);
        if self.eerste_vraag.is_empty() {
            self.eerste_vraag = vraag.clone();
        }
        self.laatste_vragen.push(vraag);
        if self.laatste_vragen.len() > MAX_VRAGEN {
            self.laatste_vragen.remove(0);
        }
        if is_besluit(content) {
            self.besluiten.push(Besluit { bericht: id, tekst: kort(content, 240) });
            if self.besluiten.len() > MAX_BESLUITEN {
                self.besluiten.remove(0);
            }
        }
    }
}

/// Vingerafdruk van één bericht: SQLite hergebruikt nummers, dus nummer en aantal zeggen niet genoeg.
fn controle(conn: &Connection, bericht: i64) -> Result<String, String> {
    let m: Option<(String, String)> = conn.query_row("SELECT created_at, content FROM conversation_messages WHERE id = ?1", [bericht], |r| Ok((r.get(0)?, r.get(1)?))).optional().map_err(err)?;
    Ok(m.map(|(t, c)| hash(&[&t, &c])).unwrap_or_default())
}

/// Het overzicht bijwerken met alleen de nieuwe berichten. Klopt het bewaarde deel niet meer (berichten weggehaald,
/// ander gesprek met hetzelfde nummer), dan opnieuw vanaf het begin. Verandert niets aan het gesprek.
/// Geeft de kern, de verwijzingen, het laatste bericht en hoeveel berichten er gelezen zijn.
fn werk_bij(conn: &Connection, c: &Connection, id: i64) -> Result<(Kern, Verwijzingen, i64, usize), String> {
    let gemaakt: String = conn.query_row("SELECT created_at FROM conversations WHERE id = ?1", [id], |r| r.get(0)).optional().map_err(err)?.ok_or("Dit gesprek bestaat niet (meer)")?;
    let oud = c
        .query_row("SELECT laatste_bericht, aantal, kern, verwijzingen, gesprek_gemaakt, controle FROM sessie_overzicht WHERE gesprek = ?1", [id], |r| {
            Ok((r.get::<_, i64>(0)?, r.get::<_, i64>(1)?, r.get::<_, String>(2)?, r.get::<_, String>(3)?, r.get::<_, String>(4)?, r.get::<_, String>(5)?))
        })
        .optional()
        .map_err(err)?
        .filter(|o| o.4 == gemaakt);
    // Zonder meldingen die alleen voor het scherm zijn en zonder schermopdrachten ("toon het weer").
    const TELT: &str = "conversation_id = ?1 AND display_only = 0 AND soort = 'gewoon'";
    let verwijzingen: Verwijzingen = oud.as_ref().and_then(|o| serde_json::from_str(&o.3).ok()).unwrap_or_default();
    let (mut laatste, mut aantal, mut kern) = (0, 0, Kern::default());
    if let Some((l, a, k, _, _, vinger)) = &oud {
        let (nog, max): (i64, i64) = conn
            .query_row(&format!("SELECT COUNT(*), COALESCE(MAX(id), 0) FROM conversation_messages WHERE {TELT} AND id <= ?2"), params![id, l], |r| Ok((r.get(0)?, r.get(1)?)))
            .map_err(err)?;
        if let (true, Ok(k)) = (nog == *a && max == *l && controle(conn, *l)? == *vinger, serde_json::from_str(k)) {
            (laatste, aantal, kern) = (*l, *a, k);
        }
    }
    let mut st = conn.prepare(&format!("SELECT id, role, content FROM conversation_messages WHERE {TELT} AND id > ?2 ORDER BY id")).map_err(err)?;
    let mut rijen = st.query(params![id, laatste]).map_err(err)?;
    let mut gelezen = 0;
    while let Some(r) = rijen.next().map_err(err)? {
        laatste = r.get(0).map_err(err)?;
        kern.voeg_toe(laatste, &r.get::<_, String>(1).map_err(err)?, &r.get::<_, String>(2).map_err(err)?);
        gelezen += 1;
    }
    aantal += gelezen as i64;
    if gelezen > 0 || oud.is_none_or(|o| o.0 != laatste || o.1 != aantal) {
        c.execute(
            "INSERT INTO sessie_overzicht (gesprek, gesprek_gemaakt, laatste_bericht, aantal, kern, verwijzingen, bijgewerkt_op, controle) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
             ON CONFLICT (gesprek) DO UPDATE SET gesprek_gemaakt = ?2, laatste_bericht = ?3, aantal = ?4, kern = ?5, verwijzingen = ?6, bijgewerkt_op = ?7, controle = ?8",
            params![id, gemaakt, laatste, aantal, serde_json::to_string(&kern).map_err(|e| e.to_string())?, serde_json::to_string(&verwijzingen).map_err(|e| e.to_string())?, nu(), controle(conn, laatste)?],
        )
        .map_err(err)?;
        c.execute("DELETE FROM sessie_overzicht WHERE gesprek IN (SELECT gesprek FROM sessie_overzicht ORDER BY bijgewerkt_op DESC, gesprek DESC LIMIT -1 OFFSET ?1)", [MAX_SESSIES])
            .map_err(err)?;
    }
    Ok((kern, verwijzingen, laatste, gelezen))
}

/// Na een antwoord: het overzicht bijwerken. Doet niets als het sessiegeheugen uit staat.
pub fn na_antwoord(conn: &Connection, paths: &Paths, settings: &Settings, id: i64) -> Result<(), String> {
    if settings.fastpath_sessie {
        let_op_schade(paths, werk_bij(conn, &db(paths)?, id))?;
    }
    Ok(())
}

/// Een sessie (opnieuw) openen. `None` = sessiegeheugen staat uit.
pub fn sessie(conn: &Connection, paths: &Paths, settings: &Settings, id: i64) -> Result<Option<Overzicht>, String> {
    if !settings.fastpath_sessie {
        return Ok(None);
    }
    let t = Instant::now();
    let (kern, verwijzingen, laatste_bericht, gelezen) = let_op_schade(paths, werk_bij(conn, &db(paths)?, id))?;
    let mut st = conn
        .prepare(
            "SELECT w.id, w.title, a.name, w.state FROM conversation_work cw JOIN work_items w ON w.id = cw.work_id JOIN agents a ON a.id = w.agent_id
             WHERE cw.conversation_id = ?1 AND w.state NOT IN (?2, ?3, ?4) ORDER BY w.id LIMIT 20",
        )
        .map_err(err)?;
    let open_werk = st
        .query_map(params![id, crate::werk::COMPLETED, crate::werk::FAILED, crate::werk::CANCELLED], |r| Ok(OpenWerk { id: r.get(0)?, titel: r.get(1)?, agent: r.get(2)?, stand: r.get(3)? }))
        .map_err(err)?
        .collect::<Result<_, _>>()
        .map_err(err)?;
    tel(paths, |c, klaar| {
        c.sessie_us = us(t);
        // Klaargezet en sindsdien niets nieuws in het gesprek: het voorwerk was raak.
        if klaar.remove(&id) && gelezen == 0 {
            c.klaar_gebruikt += 1;
        }
    });
    Ok(Some(Overzicht { gesprek: id, laatste_bericht, kern, open_werk, verwijzingen }))
}

/// Fase 5: het overzicht van één recent gesprek vast klaarzetten, als er rust en ruimte is. Zonder AI, zonder netwerk en
/// zonder iets aan het gesprek te veranderen; hetzelfde werk als bij het openen, maar dan eerder. Leest de instellingen zelf
/// opnieuw: een ronde kan lang duren en een schakelaar die intussen uit ging, telt meteen. Geeft het gesprek terug.
pub fn bereid_voor(conn: &Connection, paths: &Paths) -> Result<Option<i64>, String> {
    let settings = crate::store::load_settings(paths)?;
    if !settings.fastpath_voorspelling || !settings.fastpath_sessie || !crate::resourcemonitor::mag_voorbereiden(&settings) {
        return Ok(None);
    }
    let c = db(paths)?;
    let Some(id) = let_op_schade(paths, achterlopend(conn, &c))? else { return Ok(None) };
    let_op_schade(paths, werk_bij(conn, &c, id))?;
    // Net gewist terwijl dit liep? Dan ook het overzicht weg.
    if conn.query_row("SELECT 1 FROM conversations WHERE id = ?1", [id], |_| Ok(())).optional().map_err(err)?.is_none() {
        vergeet_gesprek(paths, id)?;
        return Ok(None);
    }
    tel(paths, |c, klaar| {
        if klaar.insert(id) {
            c.klaargezet += 1;
        }
    });
    Ok(Some(id))
}

/// Het nieuwste van de laatste gesprekken waarvan het overzicht ontbreekt of achterloopt.
fn achterlopend(conn: &Connection, c: &Connection) -> Result<Option<i64>, String> {
    let mut st = conn
        .prepare(
            "SELECT g.id, g.created_at, (SELECT COALESCE(MAX(m.id), 0) FROM conversation_messages m WHERE m.conversation_id = g.id AND m.display_only = 0 AND m.soort = 'gewoon')
             FROM conversations g ORDER BY g.updated_at DESC, g.id DESC LIMIT ?1",
        )
        .map_err(err)?;
    let recent: Vec<(i64, String, i64)> = st.query_map([VOORUIT], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?))).map_err(err)?.collect::<Result<_, _>>().map_err(err)?;
    for (id, gemaakt, laatste) in recent {
        let bij = c
            .query_row("SELECT 1 FROM sessie_overzicht WHERE gesprek = ?1 AND gesprek_gemaakt = ?2 AND laatste_bericht = ?3", params![id, gemaakt, laatste], |_| Ok(()))
            .optional()
            .map_err(err)?;
        if bij.is_none() {
            return Ok(Some(id));
        }
    }
    Ok(None)
}

/// De laatst gevonden bestanden en links bij een sessie bewaren. Onbekende velden worden geweigerd.
pub fn bewaar_verwijzingen(conn: &Connection, paths: &Paths, settings: &Settings, id: i64, v: &Verwijzingen) -> Result<(), String> {
    if !settings.fastpath_sessie {
        return Ok(());
    }
    if !v.geldig() {
        return Err("Te veel of ongeldige verwijzingen".into());
    }
    let c = db(paths)?;
    werk_bij(conn, &c, id)?;
    c.execute("UPDATE sessie_overzicht SET verwijzingen = ?2, bijgewerkt_op = ?3 WHERE gesprek = ?1", params![id, serde_json::to_string(v).map_err(|e| e.to_string())?, nu()]).map_err(err)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ai::Endpoints;
    use crate::assistent;
    use crate::resourcemonitor::tests::NEP_RAM;
    use serde_json::json;
    use std::time::Instant;

    fn map() -> (tempfile::TempDir, Paths) {
        let d = tempfile::tempdir().unwrap();
        let p = Paths { config_dir: d.path().join("c"), data_dir: d.path().join("d") };
        std::fs::create_dir_all(&p.data_dir).unwrap();
        (d, p)
    }

    fn aan() -> Settings {
        Settings { fastpath_cache: true, fastpath_sessie: true, ..Settings::default() }
    }

    #[test]
    fn voorbereiden_is_rustig_lokaal_en_per_stuk() {
        let (_d, p) = map();
        let c = crate::db::open(&p).unwrap();
        // Een gesprek zonder berichten (4) mag de rest niet ophouden.
        for (id, tijd) in [(1, "2026-01-01"), (2, "2026-01-03"), (3, "2026-01-02"), (4, "2026-01-04")] {
            c.execute("INSERT INTO conversations (id, agent_id, title, created_at, updated_at) VALUES (?1, 'aria', 't', 'x', ?2)", params![id, tijd]).unwrap();
            if id != 4 {
                c.execute("INSERT INTO conversation_messages (conversation_id, role, content, created_at) VALUES (?1, 'gebruiker', 'Hoi', 'x')", [id]).unwrap();
            }
        }
        let bewaar = |f: &dyn Fn(&mut Settings)| {
            let mut s = crate::store::load_settings(&p).unwrap();
            f(&mut s);
            crate::store::save_settings(&p, &s).unwrap();
        };
        let ram = |vrij: Option<(u64, u64)>| NEP_RAM.with(|r| r.set(Some(vrij)));
        let stap = || bereid_voor(&c, &p).unwrap();
        ram(Some((16_000, 8_000)));
        bewaar(&|s| s.fastpath_sessie = true);
        assert_eq!(stap(), None, "standaard uit");
        bewaar(&|s| (s.fastpath_sessie, s.fastpath_voorspelling) = (false, true));
        assert_eq!(stap(), None, "zonder sessiegeheugen is er niets klaar te zetten");
        bewaar(&|s| s.fastpath_sessie = true);
        ram(Some((16_000, 3_000)));
        assert_eq!(stap(), None, "beperkt geheugen: geen voorbereiding, ook zonder geheugenbescherming");
        ram(None);
        assert_eq!(stap(), None, "niet te meten = niet doen");
        ram(Some((16_000, 8_000)));
        assert_eq!([stap(), stap(), stap(), stap(), stap()], [Some(4), Some(2), Some(3), Some(1), None], "nieuwste eerst, één per keer");
        c.execute("INSERT INTO conversation_messages (conversation_id, role, content, created_at) VALUES (3, 'gebruiker', 'Nog iets', 'x')", []).unwrap();
        assert_eq!([stap(), stap()], [Some(3), None], "alleen wat achterloopt");
        let (n, tijd): (i64, String) = c.query_row("SELECT (SELECT COUNT(*) FROM conversation_messages), updated_at FROM conversations WHERE id = 3", [], |r| Ok((r.get(0)?, r.get(1)?))).unwrap();
        assert_eq!((n, tijd.as_str()), (4, "2026-01-02"), "het gesprek zelf verandert niet");
        // Cijfers: gesprek 3 is twee keer bijgewerkt maar telt één keer. Alleen een overzicht dat nog klopte, is raak.
        let s = crate::store::load_settings(&p).unwrap();
        assert_eq!((cijfers(&p).klaargezet, cijfers(&p).klaar_gebruikt, cijfers(&p).sessie_us), (4, 0, None));
        sessie(&c, &p, &s, 3).unwrap();
        sessie(&c, &p, &s, 3).unwrap();
        assert_eq!(cijfers(&p).klaar_gebruikt, 1, "nog een keer openen telt niet opnieuw");
        c.execute("INSERT INTO conversation_messages (conversation_id, role, content, created_at) VALUES (2, 'gebruiker', 'Nieuw', 'x')", []).unwrap();
        sessie(&c, &p, &s, 2).unwrap();
        vergeet_gesprek(&p, 1).unwrap();
        sessie(&c, &p, &s, 1).unwrap();
        assert_eq!((cijfers(&p).klaargezet, cijfers(&p).klaar_gebruikt), (4, 1), "achterhaald of gewist is niet raak");
        assert!(cijfers(&p).sessie_us.is_some());
        NEP_RAM.with(|r| r.set(None));
    }

    /// Een nagebootste Ollama met vaste antwoorden; `seen` telt de echte aanroepen.
    fn ai(antwoorden: &[&str]) -> (Settings, crate::youtube::tests::Seen) {
        let r = antwoorden
            .iter()
            .map(|a| ("200 OK", vec![("Content-Type", "application/json".to_string())], json!({ "response": json!({"antwoord": a, "taken": []}).to_string(), "prompt_eval_count": 10, "eval_count": 5 }).to_string()))
            .collect();
        let (url, seen) = crate::youtube::tests::server(r);
        (Settings { ai_provider: "ollama".into(), ai_model: "test".into(), ollama_url: url, ..aan() }, seen)
    }

    fn vraag(c: &Connection, p: &Paths, s: &Settings, id: Option<i64>, t: &str) -> assistent::ConversationView {
        assistent::ask(c, p, s, &Endpoints::default(), id, t).unwrap()
    }

    fn laatste(v: &assistent::ConversationView) -> &assistent::Message {
        v.messages.last().unwrap()
    }

    const SEO: &str = "SEO betekent dat je een website beter vindbaar maakt in zoekmachines.";
    const SEO2: &str = "SEO is het verbeteren van teksten en techniek, zodat zoekmachines een pagina beter begrijpen.";

    #[test]
    fn alleen_losse_uitleg_en_sjablonen_mogen_in_de_cache() {
        for t in ["Wat is SEO?", "wat betekent dropshipping", "Leg uit wat een funnel is", "Kun je me uitleggen wat SEO is?", "Wat is het verschil tussen SEO en SEA?", "hoe werkt een barcode?", "What is dropshipping?", "What does branding mean?"] {
            assert_eq!(soort(t), Soort::Uitleg, "{t}");
        }
        assert_eq!(soort("Geef een sjabloon voor een bedankbrief"), Soort::Sjabloon);
        // Geld, eigen gegevens, het moment, andere mensen, regels, vervolgvragen en losse feiten: nooit.
        for t in [
            "Wat is mijn omzet?", "wat is omzet", "Wat is de voorraad van de rode trui?", "Wat is het weer?", "Wat is de koers van bitcoin?", "Wat is bitcoin waard?", "wat kost een iphone", "Wat is de nieuwste iPhone?",
            "Wat is btw?", "Wat is het btw-tarief?", "Wat is dat?", "Wat is er gebeurd?", "Wat is de hoofdstad van Frankrijk?", "Wat kun je?", "Hoe werkt ARNET?", "Wat is bestelling 1002?", "wat is 12 keer 30",
            "wat zijn onze retourvoorwaarden?", "wat vind je van SEO?", "Maak een factuur", "Stuur een mail", "Keur 1 goed", "ja", "wat is haar mening, en die van Piet?", "wat zijn goedkeuringen", "Geef een sjabloon voor mijn klant Jansen",
            "wat is er vandaag in het nieuws", "wat is SEO en schrijf daarna een tekst over schoenen", "waarom daalt de omzet", "", "wat is een goede spaarrente", "wat is hypotheekrente", "wat is benzineprijs", "wat zijn verzendkosten naar België", "wat is inflatie in Nederland",
            "Wat zijn openstaande betalingen?", "wat is nettowinst",
        ] {
            assert_eq!(soort(t).dagen(&Settings::default()), None, "{t} = {:?}", soort(t));
        }
        assert_eq!([soort("Wat is mijn omzet?"), soort("wat is omzet"), soort("Wat is bitcoin waard?"), soort("Maak een poster")], [Soort::Persoonlijk, Soort::Cijfers, Soort::Actueel, Soort::Werkstroom]);
    }

    /// Fase 3, test A en C: een zeker herkende vraag zonder AI; een open of samengestelde vraag gaat wel naar de AI.
    #[test]
    fn router_antwoordt_zelf_alleen_als_het_zeker_is() {
        let (_d, p) = map();
        let c = crate::db::open_in_memory().unwrap();
        let (s, seen) = ai(&["Dat kan veel oorzaken hebben; kijk eerst naar je bezoekers.", "Open taken lees ik in de gegevens van ARNET.", "Dit antwoord komt van de AI, zoals je vroeg."]);
        let s = Settings { fastpath_cache: false, fastpath_router: true, ..s };
        let v = vraag(&c, &p, &s, None, "Welke taken lopen nog?");
        assert_eq!((laatste(&v).content.as_str(), laatste(&v).model_used.as_deref()), ("Er staan geen open taken.", Some("ARNET zelf (zonder AI)")));
        assert_eq!(v.messages.len(), 2, "vraag en antwoord staan gewoon in het gesprek");
        assert!(cijfers(&p).herkennen_us.is_some());
        let bron = vraag(&c, &p, &s, Some(v.conversation.id), "Waar komt dat vandaan?");
        assert!(laatste(&bron).content.contains("Administratie"), "{}", laatste(&bron).content);
        assert_eq!(seen.lock().unwrap().len(), 0);
        // Test C: een open vraag met een bekend woord.
        let w = vraag(&c, &p, &s, None, "Waarom daalt mijn omzet?");
        assert!(laatste(&w).content.starts_with("Dat kan veel oorzaken"));
        assert_eq!(seen.lock().unwrap().len(), 1);
        // Twijfel: een woord dat het vaste antwoord niet kent.
        vraag(&c, &p, &s, None, "Welke taken heeft Marketing?");
        assert_eq!(seen.lock().unwrap().len(), 2);
        // "Opnieuw genereren" vraagt juist om de AI; daarna geldt de router weer.
        let eerste = v.messages[0].id;
        let tekst = assistent::rewind(&c, &p, v.conversation.id, eerste).unwrap();
        let x = vraag(&c, &p, &s, Some(v.conversation.id), &tekst);
        assert_eq!(seen.lock().unwrap().len(), 3);
        assert_ne!(laatste(&x).model_used.as_deref(), Some("ARNET zelf (zonder AI)"));
        vraag(&c, &p, &s, Some(v.conversation.id), &tekst);
        assert_eq!(seen.lock().unwrap().len(), 3);
        // Alleen wat ARNET echt zelf beantwoordde, telt als vermeden AI-vraag.
        assert_eq!((cijfers(&p).vaste_antwoorden, cijfers(&p).cache_raak, cijfers(&p).cache_mis), (2, 0, 0));
    }

    /// Met de schakelaar uit verandert er niets aan B245: de AI antwoordt.
    #[test]
    fn router_staat_standaard_uit() {
        let (_d, p) = map();
        let c = crate::db::open_in_memory().unwrap();
        let (s, seen) = ai(&["Er staan op dit moment geen taken open in ARNET."]);
        assert!(!s.fastpath_router);
        vraag(&c, &p, &s, None, "Welke taken lopen nog?");
        assert_eq!(seen.lock().unwrap().len(), 1);
    }

    /// Meting fase 3: de route kiezen. Draaien met `--ignored --nocapture`.
    #[test]
    #[ignore]
    fn meet_route_kiezen() {
        let (_d, p) = map();
        let c = crate::db::open_in_memory().unwrap();
        let s = Settings { fastpath_router: true, ollama_url: "http://127.0.0.1:9".into(), ..Settings::default() };
        crate::intentie::zekerheid("warm");
        let t = Instant::now();
        for _ in 0..1000 {
            std::hint::black_box(crate::intentie::zekerheid("Is mijn omzet goed genoeg om iemand aan te nemen?"));
        }
        println!("route kiezen: {:?} per vraag", t.elapsed() / 1000);
        let mut tijden: Vec<_> = (0..50)
            .map(|_| {
                let t = Instant::now();
                vraag(&c, &p, &s, None, "Welke taken lopen nog?");
                t.elapsed()
            })
            .collect();
        tijden.sort();
        println!("hele antwoord zonder AI: midden {:?}, traagste {:?}", tijden[25], tijden[49]);
    }

    /// Test A: dezelfde vraag opnieuw geeft het bewaarde antwoord, zonder dat de AI wordt aangeroepen.
    #[test]
    fn a_herhaalde_vraag_zonder_ai() {
        let (_d, p) = map();
        let c = crate::db::open_in_memory().unwrap();
        let (s, seen) = ai(&[SEO]);
        let een = vraag(&c, &p, &s, None, "Wat is SEO?");
        assert_eq!(laatste(&een).content, SEO);
        assert_eq!(stand(&p).antwoorden, 1);
        let twee = vraag(&c, &p, &s, None, "  wat is  seo ");
        assert_eq!(laatste(&twee).content, SEO);
        assert!(laatste(&twee).model_used.as_deref().unwrap().starts_with("Eerder antwoord van "), "eerlijk zichtbaar");
        // Ook in hetzelfde gesprek; het gesprek zelf blijft volledig bewaard.
        let drie = vraag(&c, &p, &s, Some(een.conversation.id), "Wat is SEO?");
        assert_eq!(drie.messages.len(), 4);
        assert_eq!(seen.lock().unwrap().len(), 1, "één echte aanroep voor drie vragen");
        assert_eq!(stand(&p).treffers, 2);
        assert_eq!((cijfers(&p).cache_raak, cijfers(&p).cache_mis, cijfers(&p).vaste_antwoorden), (2, 1, 0));
    }

    /// B485: kleine modellen stellen bij een uitlegvraag vaak teamwerk voor. ARNET start dat niet en zet er een notitie
    /// onder; de uitleg zelf is dan nog steeds los en hoort in de cache, zonder die notitie.
    #[test]
    fn uitleg_met_een_niet_gestart_teamvoorstel_wordt_toch_bewaard() {
        let (_d, p) = map();
        let c = crate::db::open_in_memory().unwrap();
        let met_taak = json!({ "antwoord": SEO, "taken": [{ "agent": "marketing", "opdracht": "Schrijf een SEO-plan" }] }).to_string();
        let r = vec![("200 OK", vec![("Content-Type", "application/json".to_string())], json!({ "response": met_taak, "prompt_eval_count": 10, "eval_count": 5 }).to_string())];
        let (url, seen) = crate::youtube::tests::server(r);
        let s = Settings { ai_provider: "ollama".into(), ai_model: "test".into(), ollama_url: url, ..aan() };
        let een = vraag(&c, &p, &s, None, "Wat is SEO?");
        assert!(laatste(&een).content.contains("nog niemand van het team"), "{}", laatste(&een).content);
        assert_eq!(stand(&p).antwoorden, 1);
        let twee = vraag(&c, &p, &s, None, "Wat is SEO?");
        assert_eq!(laatste(&twee).content, SEO, "de uitleg, zonder de notitie over een team dat niet aan het werk ging");
        assert!(laatste(&twee).model_used.as_deref().unwrap().starts_with("Eerder antwoord van "));
        assert_eq!(seen.lock().unwrap().len(), 1);
        let werk: i64 = c.query_row("SELECT COUNT(*) FROM work_items", [], |r| r.get(0)).unwrap();
        assert_eq!(werk, 0, "er is niets gestart");
    }

    #[test]
    fn standaard_uit_verandert_er_niets() {
        let (_d, p) = map();
        let c = crate::db::open_in_memory().unwrap();
        let (s, seen) = ai(&[SEO, SEO2]);
        let s = Settings { fastpath_cache: false, fastpath_sessie: false, ..s };
        vraag(&c, &p, &s, None, "Wat is SEO?");
        assert_eq!(laatste(&vraag(&c, &p, &s, None, "Wat is SEO?")).content, SEO2);
        assert_eq!(seen.lock().unwrap().len(), 2);
        assert!(!bestand(&p).exists(), "geen bestand zolang alles uit staat");
        assert_eq!(cijfers(&p), Cijfers::default());
        assert!(sessie(&c, &p, &s, 1).unwrap().is_none());
        let d = Settings::default();
        assert!(!d.fastpath_cache && !d.fastpath_sessie && geldige_grenzen(&d));
        assert!(Settings { fastpath_cache_max: 0, ..d.clone() }.validate().is_err() && Settings { fastpath_cache_dagen: 365, ..d }.validate().is_err());
    }

    #[test]
    fn een_antwoord_met_gesprek_of_eigen_kennis_erbij_wordt_niet_bewaard() {
        let (_d, p) = map();
        let c = crate::db::open_in_memory().unwrap();
        let (s, seen) = ai(&["Hoi, fijn je te spreken.", SEO, SEO2]);
        let v = vraag(&c, &p, &s, None, "hoi");
        vraag(&c, &p, &s, Some(v.conversation.id), "Wat is SEO?");
        assert_eq!(stand(&p).antwoorden, 0, "niet de eerste vraag: het gesprek telde mee");
        let m = crate::geheugen::NewMemory { agent_id: None, kind: "feit".into(), project: String::new(), title: "SEO".into(), content: "Onze SEO doet bureau Voorbeeld".into(), source: "test".into(), checked_at: None, geldig_tot: None };
        crate::geheugen::add(&c, &p, &m).unwrap();
        vraag(&c, &p, &s, None, "Wat is SEO?");
        assert_eq!(seen.lock().unwrap().len(), 3);
        assert_eq!(stand(&p).antwoorden, 0, "eigen kennis telde mee");
    }

    /// Review: kwamen er intussen winkelgegevens bij die bij de vraag horen, dan telt het oude antwoord niet.
    #[test]
    fn nieuwe_winkelgegevens_gaan_voor_de_cache() {
        let (_d, p) = map();
        let c = crate::db::open_in_memory().unwrap();
        let (s, seen) = ai(&["Een plaid is een dun dekentje voor op de bank.", "Wollen plaid Oker staat in je winkel en is bijna op."]);
        vraag(&c, &p, &s, None, "Wat is een wollen plaid?");
        assert_eq!(stand(&p).antwoorden, 1);
        crate::testwinkel::vul_winkel(&c);
        let v = vraag(&c, &p, &s, None, "Wat is een wollen plaid?");
        assert!(!laatste(&v).model_used.as_deref().unwrap_or("").starts_with("Eerder antwoord"), "{}", laatste(&v).content);
        assert!(seen.lock().unwrap().len() <= 2);
    }

    #[test]
    fn antwoord_met_bedrag_percentage_of_jaar_wordt_niet_bewaard() {
        let (_d, p) = map();
        for a in ["Een abonnement kost meestal 10 euro per maand.", "Ongeveer 30% van de winkels gebruikt dit al.", "Sinds 2025 werkt dit anders dan daarvoor."] {
            assert!(!bewaar(&p, &aan(), &Nieuw { text: "wat is branding", taal: "het Nederlands", bronversie: "v", gesprek: 1, antwoord: a, model: "" }).unwrap(), "{a}");
        }
    }

    /// Review: na bewerken en opnieuw sturen krijgen nieuwe berichten dezelfde nummers; het oude besluit moet weg zijn.
    #[test]
    fn bewerkt_bericht_vervangt_het_oude_besluit() {
        let (_d, p) = map();
        let c = crate::db::open_in_memory().unwrap();
        let (s, _) = ai(&["Goed om te weten, fijn.", "Dat staat genoteerd.", "Dat staat genoteerd."]);
        let v = vraag(&c, &p, &s, None, "Hallo daar, ik wil over kleuren praten");
        let id = v.conversation.id;
        let v = vraag(&c, &p, &s, Some(id), "We kiezen blauw als kleur");
        bewaar_verwijzingen(&c, &p, &s, id, &verwijzing()).unwrap();
        let m = v.messages.iter().find(|m| m.content.contains("blauw")).unwrap().id;
        assistent::rewind(&c, &p, id, m).unwrap();
        vraag(&c, &p, &s, Some(id), "We kiezen rood als kleur");
        let o = sessie(&c, &p, &s, id).unwrap().unwrap();
        assert_eq!(o.kern.besluiten.iter().map(|b| b.tekst.as_str()).collect::<Vec<_>>(), ["We kiezen rood als kleur"]);
        assert_eq!(o.verwijzingen, verwijzing());
        // Ook zonder de melding van `rewind` (andere inhoud onder hetzelfde nummer).
        c.execute("UPDATE conversation_messages SET content = 'We kiezen groen als kleur' WHERE content LIKE 'We kiezen rood%'", []).unwrap();
        c.execute("UPDATE conversation_messages SET content = 'Anders' WHERE id = (SELECT MAX(id) FROM conversation_messages)", []).unwrap();
        assert!(sessie(&c, &p, &s, id).unwrap().unwrap().kern.besluiten[0].tekst.contains("groen"));
    }

    #[test]
    fn wat_niet_gewist_kon_worden_wordt_nooit_meer_gelezen() {
        let (_d, p) = map();
        let n = Nieuw { text: "wat is seo", taal: "het Nederlands", bronversie: "v", gesprek: 1, antwoord: SEO, model: "" };
        assert!(bewaar(&p, &aan(), &n).unwrap());
        later_wissen(&p).unwrap();
        assert!(zoek(&p, "wat is seo", "het Nederlands", "v").unwrap().is_none());
        assert!(!wismarkering(&p).exists() && bewaar(&p, &aan(), &n).unwrap());
        assert!(zoek(&p, "wat is seo", "het Nederlands", "v").unwrap().is_some());
        // Bezet door een ander: "opnieuw sturen" mag het oude antwoord niet alsnog teruggeven.
        let ander = Connection::open(bestand(&p)).unwrap();
        ander.execute_batch("BEGIN EXCLUSIVE").unwrap();
        vergeet_vraag(&p, "wat is seo").unwrap();
        ander.execute_batch("COMMIT").unwrap();
        drop(ander);
        assert!(zoek(&p, "wat is seo", "het Nederlands", "v").unwrap().is_none());
    }

    /// Test G: verouderd door tijd, kennis, instellingen of instructies: dan weer naar de AI, en het nieuwe antwoord telt.
    #[test]
    fn g_verouderd_antwoord_wordt_ververst() {
        let (_d, p) = map();
        let c = crate::db::open_in_memory().unwrap();
        let (s, seen) = ai(&[SEO, SEO2]);
        vraag(&c, &p, &s, None, "Wat is SEO?");
        // Nieuwe eigen kennis (over iets anders): de bronversie is anders.
        let m = crate::geheugen::NewMemory { agent_id: None, kind: "feit".into(), project: String::new(), title: "Retour".into(), content: "Retour kan binnen dertig dagen".into(), source: "test".into(), checked_at: None, geldig_tot: None };
        crate::geheugen::add(&c, &p, &m).unwrap();
        assert_eq!(laatste(&vraag(&c, &p, &s, None, "Wat is SEO?")).content, SEO2);
        assert_eq!(laatste(&vraag(&c, &p, &s, None, "Wat is SEO?")).content, SEO2, "het verse antwoord staat er nu in");
        assert_eq!(seen.lock().unwrap().len(), 2);
        let v = |s: &Settings, sys: &str| bronversie(&c, s, "ceo", sys, "").unwrap();
        assert_eq!(v(&s, "a"), v(&s, "a"));
        assert_ne!(v(&s, "a"), v(&s, "b"));
        assert_ne!(v(&s, "a"), v(&Settings { ai_model: "ander".into(), ..s.clone() }, "a"));
        // Tijd: geldig tot en met dag 7, daarna weg. Een teruggezette klok rekt niets op.
        let n = Nieuw { text: "wat is branding", taal: "het Nederlands", bronversie: "v", gesprek: 1, antwoord: SEO, model: "" };
        assert!(bewaar_op(&p, &s, &n, 1000).unwrap());
        let z = |t| zoek_op(&p, "Wat is branding?", "het Nederlands", "v", t).unwrap();
        assert!(z(1000 + 7 * DAG - 1).is_some());
        assert!(z(1000 + 7 * DAG).is_none() && z(1001).is_none(), "verlopen = gewist");
        bewaar_op(&p, &s, &n, 1000).unwrap();
        assert!(z(999).is_none());
        assert!(zoek_op(&p, "wat is branding", "het Engels", "v", 1001).unwrap().is_none());
    }

    /// B553 (review): een herinnering die verloopt (de dag gaat voorbij, er wordt niets opgeslagen) maakt een bewaard
    /// antwoord ongeldig; anders kon de cache nog antwoorden met wat op de verlopen herinnering steunde.
    #[test]
    fn verlopen_herinnering_maakt_het_bewaarde_antwoord_ongeldig() {
        let (_d, p) = map();
        let c = crate::db::open_in_memory().unwrap();
        let (s, seen) = ai(&[SEO, SEO2]);
        let vandaag = crate::db::today();
        let m = crate::geheugen::NewMemory { agent_id: None, kind: "feit".into(), project: String::new(), title: "Kerstactie".into(), content: "De kerstactie loopt tot het eind van de maand".into(), source: "test".into(), checked_at: None, geldig_tot: Some(vandaag) };
        let m = crate::geheugen::add(&c, &p, &m).unwrap();
        assert_eq!(laatste(&vraag(&c, &p, &s, None, "Wat is SEO?")).content, SEO);
        assert_eq!(laatste(&vraag(&c, &p, &s, None, "Wat is SEO?")).content, SEO, "vóór de einddatum: uit de cache");
        assert_eq!(seen.lock().unwrap().len(), 1);
        // De dag gaat voorbij: de einddatum ligt nu in het verleden, zonder dat er iets is bijgewerkt.
        let gisteren = (chrono::Local::now().date_naive() - chrono::Duration::days(1)).format("%Y-%m-%d").to_string();
        c.execute("UPDATE agent_memories SET geldig_tot = ?1 WHERE id = ?2", params![gisteren, m.id]).unwrap();
        assert_eq!(laatste(&vraag(&c, &p, &s, None, "Wat is SEO?")).content, SEO2, "na de einddatum: geen oud antwoord uit de cache");
        assert_eq!(seen.lock().unwrap().len(), 2);
    }

    #[test]
    fn opnieuw_sturen_fout_markeren_en_wissen_halen_het_antwoord_weg() {
        let (_d, p) = map();
        let c = crate::db::open_in_memory().unwrap();
        let (s, _) = ai(&[SEO, SEO2, SEO]);
        let v = vraag(&c, &p, &s, None, "Wat is SEO?");
        assistent::rewind(&c, &p, v.conversation.id, v.messages[0].id).unwrap();
        let v = vraag(&c, &p, &s, Some(v.conversation.id), "Wat is SEO?");
        assert_eq!(laatste(&v).content, SEO2, "opnieuw sturen vraagt een nieuw antwoord");
        assert_eq!(stand(&p).antwoorden, 1);
        vraag(&c, &p, &s, Some(v.conversation.id), "dat was fout: SEO is meer dan dat");
        assert_eq!(stand(&p).antwoorden, 0);
        let v = vraag(&c, &p, &s, None, "Wat is SEO?");
        assert_eq!((stand(&p).antwoorden, stand(&p).sessies), (1, 2));
        assistent::delete(&c, &p, v.conversation.id).unwrap();
        assert_eq!((stand(&p).antwoorden, stand(&p).sessies), (0, 1));
        let ruw = std::fs::read(bestand(&p)).unwrap();
        assert!(!ruw.windows(20).any(|w| w == &SEO.as_bytes()[..20]), "ook echt uit het bestand");
    }

    /// Test D: weinig werkgeheugen laat de cache krimpen, en alleen met de bescherming aan.
    #[test]
    fn d_weinig_geheugen_laat_de_cache_krimpen() {
        let (_d, p) = map();
        let s = Settings { fastpath_cache_max: 40, geheugen_bescherming: true, ..aan() };
        let vul = |s: &Settings, van: i64| {
            for i in van..van + 60 {
                let t = format!("wat is begrip{}", (0..i).map(|_| 'x').collect::<String>());
                let n = Nieuw { text: &t, taal: "het Nederlands", bronversie: "v", gesprek: 1, antwoord: SEO, model: "" };
                assert!(bewaar_op(&p, s, &n, nu() - 1000 + i).unwrap());
            }
        };
        NEP_RAM.with(|r| r.set(Some(Some((16_000, 8_000)))));
        vul(&s, 0);
        assert_eq!(stand(&p).antwoorden, 40, "begrensd op het aantal");
        crate::resourcemonitor::bewaak(&p, &s);
        assert_eq!(stand(&p).antwoorden, 40);
        NEP_RAM.with(|r| r.set(Some(Some((16_000, 500)))));
        crate::resourcemonitor::bewaak(&p, &Settings { geheugen_bescherming: false, ..s.clone() });
        assert_eq!(stand(&p).antwoorden, 40, "bescherming uit: niets doen");
        let voor = stand(&p).bytes;
        crate::resourcemonitor::bewaak(&p, &s);
        assert_eq!(stand(&p).antwoorden, 10);
        assert!(stand(&p).bytes < voor);
        vul(&s, 100);
        assert_eq!(stand(&p).antwoorden, 10, "blijft klein zolang het krap is");
        // Ook de grootte telt, en uitzetten leegt de cache.
        NEP_RAM.with(|r| r.set(Some(Some((16_000, 8_000)))));
        let groot = "woord ".repeat(2600);
        let klein = Settings { fastpath_cache_max: 5000, fastpath_cache_mb: 1, ..s.clone() };
        for i in 0..80 {
            let t = format!("wat is groot{}", "y".repeat(i));
            bewaar(&p, &klein, &Nieuw { text: &t, taal: "het Nederlands", bronversie: "v", gesprek: 1, antwoord: &groot, model: "" }).unwrap();
        }
        assert!(stand(&p).antwoorden <= 1024 * 1024 / 15_900, "{}", stand(&p).antwoorden);
        uitgezet(&p, &s, &Settings { fastpath_cache: false, ..s.clone() }).unwrap();
        assert_eq!(stand(&p).antwoorden, 0);
        NEP_RAM.with(|r| r.set(None));
    }

    fn verwijzing() -> Verwijzingen {
        Verwijzingen {
            bestanden: vec![BestandRef { name: "offerte.pdf".into(), path: "C:/map/offerte.pdf".into(), folder: "Documenten".into(), modified: Some(1.5) }],
            links: vec![LinkRef { text: "Uitleg".into(), url: "https://example.com/a".into() }],
            gebruikt: Some("C:/map/offerte.pdf".into()),
        }
    }

    /// Tests B en J: na sluiten en opnieuw starten (nieuwe verbindingen op echte bestanden) is de sessie er weer, en een
    /// bewaard antwoord ook. Alleen nieuwe berichten worden gelezen.
    #[test]
    fn b_en_j_sessie_en_cache_overleven_een_herstart() {
        let (_d, p) = map();
        let (s, seen) = ai(&[SEO, "Dat is duidelijk, we houden het bij blauw."]);
        let id = {
            let c = crate::db::open(&p).unwrap();
            let v = vraag(&c, &p, &s, None, "Wat is SEO?");
            vraag(&c, &p, &s, Some(v.conversation.id), "We kiezen blauw als kleur voor de website");
            bewaar_verwijzingen(&c, &p, &s, v.conversation.id, &verwijzing()).unwrap();
            v.conversation.id
        };
        let c = crate::db::open(&p).unwrap();
        let o = sessie(&c, &p, &s, id).unwrap().unwrap();
        assert_eq!(o.kern.eerste_vraag, "Wat is SEO?");
        assert_eq!(o.kern.besluiten.iter().map(|b| b.tekst.as_str()).collect::<Vec<_>>(), ["We kiezen blauw als kleur voor de website"]);
        assert_eq!(o.verwijzingen, verwijzing());
        assert_eq!(werk_bij(&c, &db(&p).unwrap(), id).unwrap().3, 0, "niets nieuws: geen berichten gelezen");
        assert_eq!(laatste(&vraag(&c, &p, &s, None, "Wat is SEO?")).content, SEO);
        assert_eq!(seen.lock().unwrap().len(), 2);
        assert_eq!(assistent::view(&c, id).unwrap().messages.len(), 4, "de geschiedenis blijft volledig");
    }

    #[test]
    fn overzicht_groeit_mee_en_herstelt_zichzelf() {
        let (_d, p) = map();
        let c = crate::db::open_in_memory().unwrap();
        let s = aan();
        c.execute("INSERT INTO conversations (id, agent_id, title, created_at, updated_at) VALUES (7, 'aria', 't', 'toen', 'toen')", []).unwrap();
        let bij = |role: &str, t: &str, soort: &str, stil: bool| {
            c.execute("INSERT INTO conversation_messages (conversation_id, role, content, created_at, display_only, soort) VALUES (7, ?1, ?2, 'x', ?3, ?4)", params![role, t, stil, soort]).unwrap();
        };
        for i in 0..8 {
            bij("gebruiker", &format!("vraag {i}"), "gewoon", false);
            bij("assistent", &format!("antwoord {i}"), "gewoon", false);
        }
        bij("gebruiker", "toon het weer", "opdracht", false);
        bij("assistent", "De AI antwoordde niet", "gewoon", true);
        let f = db(&p).unwrap();
        assert_eq!(werk_bij(&c, &f, 7).unwrap().3, 16);
        bij("gebruiker", "onthoud dat de winkel maandag dicht is", "gewoon", false);
        bij("gebruiker", "zullen we voortaan blauw doen?", "gewoon", false);
        bij("gebruiker", "mijn wachtwoord: geheim123", "gewoon", false);
        let (k, _, _, n) = werk_bij(&c, &f, 7).unwrap();
        assert_eq!((n, k.eerste_vraag.as_str(), k.laatste_vragen.len(), k.besluiten.len()), (3, "vraag 0", 5, 1));
        assert!(!serde_json::to_string(&k).unwrap().contains("geheim123"));
        // Berichten weggehaald (terugspoelen): opnieuw opgebouwd, verwijzingen blijven.
        bewaar_verwijzingen(&c, &p, &s, 7, &verwijzing()).unwrap();
        c.execute("DELETE FROM conversation_messages WHERE id > 4", []).unwrap();
        let o = sessie(&c, &p, &s, 7).unwrap().unwrap();
        assert_eq!((o.kern.laatste_vragen.len(), o.kern.besluiten.len(), o.kern.laatste_antwoord.as_str()), (2, 0, "antwoord 1"));
        assert_eq!(o.verwijzingen, verwijzing());
        // Een ander gesprek met hetzelfde nummer (SQLite hergebruikt nummers) erft niets.
        c.execute("UPDATE conversations SET created_at = 'later' WHERE id = 7", []).unwrap();
        assert_eq!(sessie(&c, &p, &s, 7).unwrap().unwrap().verwijzingen, Verwijzingen::default());
        // Geen bevestigingen, formulieren of vreemde adressen.
        assert!(serde_json::from_str::<Verwijzingen>(r#"{"bestanden":[],"links":[],"approvals":[1]}"#).is_err());
        let fout = Verwijzingen { links: vec![LinkRef { text: "x".into(), url: "file:///c:/x".into() }], ..Default::default() };
        assert!(bewaar_verwijzingen(&c, &p, &s, 7, &fout).is_err());
    }

    #[test]
    fn open_werk_komt_vers_uit_de_database() {
        let (_d, p) = map();
        let c = crate::db::open_in_memory().unwrap();
        let s = aan();
        c.execute("INSERT INTO conversations (id, agent_id, title, created_at, updated_at) VALUES (7, 'aria', 't', 'x', 'x')", []).unwrap();
        c.execute("INSERT INTO conversation_messages (id, conversation_id, role, content, created_at) VALUES (1, 7, 'gebruiker', 'hoi', 'x')", []).unwrap();
        let w = crate::werk::create(&c, &p, &crate::werk::NewWork { agent_id: "marketing".into(), title: "Zomeractie".into(), description: "Plan".into(), required_outputs: String::new(), acceptance_criteria: String::new(), priority: 2 }).unwrap();
        c.execute("INSERT INTO conversation_work (conversation_id, message_id, work_id, reported) VALUES (7, 1, ?1, 0)", [w.id]).unwrap();
        assert_eq!(sessie(&c, &p, &s, 7).unwrap().unwrap().open_werk[0].titel, "Zomeractie");
        c.execute("UPDATE work_items SET state = ?1 WHERE id = ?2", params![crate::werk::COMPLETED, w.id]).unwrap();
        assert!(sessie(&c, &p, &s, 7).unwrap().unwrap().open_werk.is_empty());
    }

    #[test]
    fn beschadigd_of_ouder_bestand_begint_opnieuw() {
        let (_d, p) = map();
        let n = Nieuw { text: "wat is seo", taal: "het Nederlands", bronversie: "v", gesprek: 1, antwoord: SEO, model: "" };
        std::fs::write(bestand(&p), b"dit is geen database, maar wel lang genoeg om een kop te lijken ".repeat(20)).unwrap();
        assert!(bewaar(&p, &aan(), &n).unwrap());
        assert_eq!(stand(&p).antwoorden, 1);
        db(&p).unwrap().pragma_update(None, "user_version", 99).unwrap();
        assert_eq!(stand(&p).antwoorden, 0, "een andere versie wordt niet gelezen");
        assert!(bewaar(&p, &aan(), &n).unwrap());
        assert_eq!(assistent::TALEN.len(), 3);
    }

    /// Meting met een volle cache en een lang gesprek, op echte bestanden. Draaien met `--ignored --nocapture`.
    #[test]
    #[ignore = "meting"]
    fn meet_zoeken_en_herstellen() {
        let (_d, p) = map();
        let c = crate::db::open(&p).unwrap();
        let s = aan();
        for i in 0..500 {
            let t = format!("wat is begrip{}", "x".repeat(i));
            bewaar(&p, &s, &Nieuw { text: &t, taal: "het Nederlands", bronversie: "v", gesprek: 1, antwoord: &"uitleg ".repeat(300), model: "" }).unwrap();
        }
        c.execute("INSERT INTO conversations (id, agent_id, title, created_at, updated_at) VALUES (7, 'aria', 't', 'x', 'x')", []).unwrap();
        let tx = c.unchecked_transaction().unwrap();
        for i in 0..2000 {
            tx.execute("INSERT INTO conversation_messages (conversation_id, role, content, created_at) VALUES (7, ?1, ?2, 'x')", params![if i % 2 == 0 { "gebruiker" } else { "assistent" }, "tekst ".repeat(150)]).unwrap();
        }
        tx.commit().unwrap();
        let meet = |naam: &str, f: &dyn Fn()| {
            let mut ms: Vec<f64> = (0..100).map(|_| { let t = Instant::now(); f(); t.elapsed().as_secs_f64() * 1000.0 }).collect();
            ms.sort_by(f64::total_cmp);
            println!("{naam}: P50 {:.1} ms, P95 {:.1} ms, max {:.1} ms", ms[50], ms[95], ms[99]);
        };
        let t = Instant::now();
        sessie(&c, &p, &s, 7).unwrap();
        println!("sessie, eerste keer (2000 berichten): {:.1} ms", t.elapsed().as_secs_f64() * 1000.0);
        meet("sessie herstellen", &|| { sessie(&c, &p, &s, 7).unwrap().unwrap(); });
        meet("sessie herstellen met nieuwe databaseverbinding", &|| { sessie(&crate::db::open(&p).unwrap(), &p, &s, 7).unwrap().unwrap(); });
        meet("hele gesprek laden", &|| { assistent::view(&c, 7).unwrap(); });
        meet("bronversie", &|| { bronversie(&c, &s, "ceo", "instructies", "").unwrap(); });
        meet("cache, treffer", &|| { zoek(&p, "wat is begripxxx", "het Nederlands", "v").unwrap().unwrap(); });
        meet("cache, geen treffer", &|| assert!(zoek(&p, "wat is niets", "het Nederlands", "v").unwrap().is_none()));
        let (s, _) = ai(&[SEO]);
        vraag(&c, &p, &s, None, "Wat is SEO?");
        meet("hele vraag uit de cache (opslaan, feiten en scherm erbij)", &|| assert!(laatste(&vraag(&c, &p, &s, None, "Wat is SEO?")).model_used.as_deref().unwrap().starts_with("Eerder")));
        println!("{:?}", stand(&p));
    }
}
