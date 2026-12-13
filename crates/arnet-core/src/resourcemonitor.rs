//! Resourcemonitor en geheugenbescherming (Neural FastPath fase 1).
//!
//! - **Meten** (altijd, alleen lezen): vrij werkgeheugen, processor, NVIDIA-kaart, geladen Ollama-modellen, eigen
//!   caches, lopende lokale AI-vragen en achtergrondwerk. Hardware zoeken blijft in `studio_engine`.
//! - **Niveau**: uit het vrije werkgeheugen en de drempels van de gebruiker. Slechter worden telt meteen; beter
//!   worden pas met `MARGE_MB` ruimte, zodat het niveau niet blijft wisselen.
//! - **Beschermen** (instelling `geheugen_bescherming`, standaard uit): caches legen en in de noodstand
//!   achtergrondwerk laten wachten dat een model zou moeten laden. Een vraag van de gebruiker wordt nooit
//!   geweigerd en er wordt nooit zelf een model uitgeladen of naar een andere AI gewisseld.
//! - **Videokaart** (instelling `gpu_beveiliging`, standaard uit): is de NVIDIA-kaart uitgevallen of te klein, dan
//!   vraagt ARNET Ollama om alleen de processor te gebruiken (`gpu_lagen`).
//!
//! Zuinig: het werkgeheugen lezen (per ronde van de runtime) is op Windows één systeemaanroep, op Linux één klein
//! bestand en op macOS twee korte hulpprogramma's. `nvidia-smi` start een
//! programma en draait daarom alleen als het scherm of de videokaartbeveiliging erom vraagt, hooguit één keer per
//! `GPU_GELDIG`.

use crate::db::err;
use crate::ollama_beheer::Loaded;
use crate::store::{append_log, Paths, Settings};
use crate::studio_engine::Proef;
use rusqlite::Connection;
use serde::Serialize;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Mutex, MutexGuard};
use std::time::{Duration, Instant};

/// Standaarddrempels in MB vrij werkgeheugen: normaal boven de eerste, daarna voorzichtig, geen voorspelling,
/// caches opruimen, en onder de laatste de noodstand.
pub const DREMPELS_MB: [u32; 4] = [4096, 3072, 2048, 1024];
/// Zoveel ruimte boven een drempel is nodig voordat het niveau weer beter wordt.
pub const MARGE_MB: u64 = 256;
const GPU_GELDIG: Duration = Duration::from_secs(60);
const ACTOR: &str = "Resourcemonitor";

/// Van goed naar slecht (de volgorde telt).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Niveau {
    Normaal,
    Voorzichtig,
    GeenVoorspelling,
    Opruimen,
    Nood,
}

pub fn geldige_drempels(d: &[u32; 4]) -> bool {
    d.windows(2).all(|w| w[0] > w[1]) && d[3] >= 256 && d[0] <= 262_144
}

fn niveau_voor(vrij_mb: u64, d: &[u32; 4]) -> Niveau {
    let onder = |i: usize| vrij_mb < u64::from(d[i]);
    if onder(3) {
        Niveau::Nood
    } else if onder(2) {
        Niveau::Opruimen
    } else if onder(1) {
        Niveau::GeenVoorspelling
    } else if vrij_mb <= u64::from(d[0]) {
        Niveau::Voorzichtig
    } else {
        Niveau::Normaal
    }
}

/// Het nieuwe niveau: verslechtering meteen, herstel pas met marge.
fn volgend_niveau(vorig: Option<Niveau>, vrij_mb: u64, d: &[u32; 4]) -> Niveau {
    let nu = niveau_voor(vrij_mb, d);
    match vorig {
        Some(v) if nu < v => niveau_voor(vrij_mb.saturating_sub(MARGE_MB), d).min(v),
        _ => nu,
    }
}

fn slot<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

// --- Lopende lokale AI-vragen ---

static INFERENTIE: AtomicUsize = AtomicUsize::new(0);

/// Telt als lopende lokale AI-vraag zolang dit bestaat (ook bij een fout of paniek weer netjes eraf).
pub(crate) struct Lopend(());

pub(crate) fn inferentie_start() -> Lopend {
    INFERENTIE.fetch_add(1, Ordering::SeqCst);
    Lopend(())
}

impl Drop for Lopend {
    fn drop(&mut self) {
        INFERENTIE.fetch_sub(1, Ordering::SeqCst);
    }
}

pub fn inferentie_actief() -> usize {
    INFERENTIE.load(Ordering::SeqCst)
}

/// Tijden van het laatste lokale antwoord, zoals Ollama ze zelf meldt. Geen tekst van de vraag of het antwoord.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Tijden {
    pub model: String,
    pub laden_ms: u64,
    pub prompt_tokens: u64,
    pub prompt_ms: u64,
    pub schrijf_tokens: u64,
    pub schrijven_ms: u64,
    /// Door ARNET gemeten, alleen bij een antwoord dat woord voor woord binnenkomt.
    pub eerste_token_ms: Option<u64>,
}

static LAATSTE: Mutex<Option<Tijden>> = Mutex::new(None);

/// `None` als het antwoord geen tijden heeft (een andere dienst achter hetzelfde adres).
fn tijden_uit(model: &str, v: &serde_json::Value, eerste_token_ms: Option<u64>) -> Option<Tijden> {
    let ms = |k: &str| v[k].as_u64().map(|ns| ns / 1_000_000);
    Some(Tijden {
        model: model.into(),
        laden_ms: ms("load_duration").unwrap_or(0),
        prompt_tokens: v["prompt_eval_count"].as_u64().unwrap_or(0),
        prompt_ms: ms("prompt_eval_duration").unwrap_or(0),
        schrijf_tokens: v["eval_count"].as_u64().unwrap_or(0),
        schrijven_ms: ms("eval_duration")?,
        eerste_token_ms,
    })
}

pub(crate) fn onthoud_tijden(model: &str, v: &serde_json::Value, eerste_token_ms: Option<u64>) {
    if let Some(t) = tijden_uit(model, v, eerste_token_ms) {
        crate::fastpath_lokaal::onthoud_laden(model, t.laden_ms);
        *slot(&LAATSTE) = Some(t);
    }
}

/// Voor de meting (`tests/fastpath_meting.rs`).
pub fn laatste_tijden() -> Option<Tijden> {
    slot(&LAATSTE).clone()
}

pub fn vergeet_tijden() {
    *slot(&LAATSTE) = None;
}

// --- Werkgeheugen en processor ---

/// (totaal, vrij) in MB. `None` = niet te meten; dan grijpt de bescherming nooit in.
pub fn werkgeheugen() -> Option<(u64, u64)> {
    #[cfg(test)]
    if let Some(v) = tests::NEP_RAM.with(|r| r.get()) {
        return v;
    }
    crate::studio_engine::ram_total_free_mb()
}

/// Processortijd sinds de start van de computer: (niets te doen, totaal).
#[cfg(windows)]
fn cpu_tellers() -> Option<(u64, u64)> {
    use windows_sys::Win32::{Foundation::FILETIME, System::Threading::GetSystemTimes};
    let leeg = FILETIME { dwLowDateTime: 0, dwHighDateTime: 0 };
    let (mut idle, mut kernel, mut user) = (leeg, leeg, leeg);
    // SAFETY: drie geldige, beschrijfbare FILETIME-waarden.
    if unsafe { GetSystemTimes(&mut idle, &mut kernel, &mut user) } == 0 {
        return None;
    }
    let n = |f: FILETIME| (u64::from(f.dwHighDateTime) << 32) | u64::from(f.dwLowDateTime);
    // Kerneltijd is op Windows inclusief de tijd dat er niets te doen was.
    Some((n(idle), n(kernel) + n(user)))
}

#[cfg(not(windows))]
fn cpu_tellers() -> Option<(u64, u64)> {
    parse_proc_stat(&std::fs::read_to_string("/proc/stat").ok()?)
}

#[cfg(any(not(windows), test))]
fn parse_proc_stat(text: &str) -> Option<(u64, u64)> {
    let regel = text.lines().find(|l| l.starts_with("cpu "))?;
    // user nice system idle iowait irq softirq steal (gasttijd zit al in user).
    let t: Vec<u64> = regel.split_whitespace().skip(1).take(8).map(|x| x.parse().ok()).collect::<Option<_>>()?;
    (t.len() >= 4).then(|| (t[3] + t.get(4).copied().unwrap_or(0), t.iter().sum()))
}

fn cpu_procent(a: (u64, u64), b: (u64, u64)) -> Option<u8> {
    let totaal = b.1.checked_sub(a.1).filter(|t| *t > 0)?;
    let niets = b.0.saturating_sub(a.0).min(totaal);
    Some(((totaal - niets) * 100 / totaal) as u8)
}

/// Gemiddelde belasting over een korte meting.
fn cpu() -> Option<u8> {
    let a = cpu_tellers()?;
    std::thread::sleep(Duration::from_millis(200));
    cpu_procent(a, cpu_tellers()?)
}

// --- Videokaart ---

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct GpuStand {
    /// "gezond", "uitgevallen", "geen" (geen `nvidia-smi`) of "onbekend"
    pub status: String,
    pub naam: Option<String>,
    pub vram_totaal_mb: Option<u64>,
    pub vram_vrij_mb: Option<u64>,
    pub belasting_pct: Option<u8>,
    pub uitleg: String,
}

impl GpuStand {
    fn zonder(status: &str, uitleg: &str) -> Self {
        Self { status: status.into(), naam: None, vram_totaal_mb: None, vram_vrij_mb: None, belasting_pct: None, uitleg: uitleg.into() }
    }
}

fn lees_nvidia(uitvoer: Proef) -> GpuStand {
    let (gelukt, tekst) = match uitvoer {
        Proef::Klaar(gelukt, tekst) => (gelukt, tekst),
        Proef::Ontbreekt => return GpuStand::zonder("geen", "Geen NVIDIA-kaart die ARNET kan meten. Lokale AI werkt dan op de processor of op een kaart die Ollama zelf kiest."),
        Proef::GeenAntwoord => return GpuStand::zonder("onbekend", "De NVIDIA-kaart antwoordde niet op tijd."),
    };
    if tekst.to_lowercase().contains("gpu is lost") {
        return GpuStand::zonder("uitgevallen", "De NVIDIA-kaart is uitgevallen. Start de computer opnieuw om hem te herstellen.");
    }
    // De kaart met het meeste videogeheugen; "[N/A]" wordt onbekend, niet 0.
    let kaart = tekst
        .lines()
        .filter_map(|l| {
            let d: Vec<&str> = l.split(',').map(str::trim).collect();
            (d.len() == 4 && !d[0].is_empty()).then(|| (d[0].to_string(), d[1].parse::<u64>().ok(), d[2].parse::<u64>().ok(), d[3].parse::<u8>().ok()))
        })
        .max_by_key(|k| k.1);
    match kaart.filter(|_| gelukt) {
        Some((naam, totaal, vrij, pct)) => GpuStand { status: "gezond".into(), naam: Some(naam), vram_totaal_mb: totaal, vram_vrij_mb: vrij, belasting_pct: pct, uitleg: "De NVIDIA-kaart antwoordt normaal.".into() },
        None => GpuStand::zonder("onbekend", "De NVIDIA-kaart gaf geen bruikbare meting."),
    }
}

static GPU: Mutex<Option<(Instant, GpuStand)>> = Mutex::new(None);
/// Zo lang wacht een AI-vraag hooguit op de allereerste meting.
const GPU_WACHT: Duration = Duration::from_secs(2);

/// Geen antwoord op tijd (bijvoorbeeld op een drukke computer) zegt niets nieuws: de vorige stand blijft dan gelden.
fn na_meting(vorige: Option<GpuStand>, uitvoer: Proef) -> GpuStand {
    match (vorige, uitvoer) {
        (Some(v), Proef::GeenAntwoord) => v,
        (_, u) => lees_nvidia(u),
    }
}

/// Meet opnieuw. Het slot is tijdens de meting vrij, zodat een vraag nooit op het scherm hoeft te wachten.
fn gpu_meten() -> GpuStand {
    let uitvoer = crate::studio_engine::probe_output("nvidia-smi", &["--query-gpu=name,memory.total,memory.free,utilization.gpu", "--format=csv,noheader,nounits"], Duration::from_secs(8));
    let mut bewaard = slot(&GPU);
    let g = na_meting(bewaard.take().map(|(_, g)| g), uitvoer);
    *bewaard = Some((Instant::now(), g.clone()));
    g
}

/// Meet op de achtergrond, hooguit één tegelijk.
fn gpu_verversen() {
    static BEZIG: AtomicBool = AtomicBool::new(false);
    struct Vrij;
    impl Drop for Vrij {
        fn drop(&mut self) {
            BEZIG.store(false, Ordering::SeqCst);
        }
    }
    if !BEZIG.swap(true, Ordering::SeqCst) {
        // Geen draad vrij (juist bij geheugendruk)? Dan komt `Vrij` ook vrij en probeert een volgende vraag het weer.
        let vrij = Vrij;
        let _ = std::thread::Builder::new().spawn(move || {
            let _vrij = vrij;
            gpu_meten();
        });
    }
}

fn gpu_bewaard() -> Option<(bool, GpuStand)> {
    slot(&GPU).as_ref().map(|(t, g)| (t.elapsed() < GPU_GELDIG, g.clone()))
}

fn gpu() -> GpuStand {
    match gpu_bewaard() {
        Some((true, g)) => g,
        _ => gpu_meten(),
    }
}

/// Voor een AI-vraag: de laatst bekende stand telt meteen en wordt zo nodig op de achtergrond ververst. Is er nog
/// geen stand (de runtime meet normaal vooraf, zie `bewaak`), dan wacht de vraag hooguit `GPU_WACHT`.
fn gpu_voor_vraag() -> GpuStand {
    #[cfg(test)]
    if let Some(g) = tests::NEP_GPU.with(|g| g.borrow().clone()) {
        return g;
    }
    let eind = Instant::now() + GPU_WACHT;
    loop {
        match gpu_bewaard() {
            Some((vers, g)) => {
                if !vers {
                    gpu_verversen();
                }
                return g;
            }
            None if Instant::now() < eind => {
                gpu_verversen();
                std::thread::sleep(Duration::from_millis(25));
            }
            None => return lees_nvidia(Proef::GeenAntwoord),
        }
    }
}

/// Een NVIDIA-kaart die is uitgevallen, geen bruikbare meting geeft of te klein is voor een taalmodel.
/// Grens: staat `nvidia-smi` nog op een computer met alleen een kaart van een ander merk, dan is de stand "onbekend"
/// en kiest de beveiliging ook daar voor de processor. Het scherm laat dat zien; de schakelaar uitzetten herstelt het.
fn gpu_onveilig(g: &GpuStand) -> bool {
    match g.status.as_str() {
        "uitgevallen" | "onbekend" => true,
        "gezond" => g.vram_totaal_mb.is_none_or(|v| v < crate::ollama_beheer::MIN_VRAM_MB),
        _ => false,
    }
}

/// Aantal modellagen op de videokaart dat ARNET aan Ollama meegeeft (`num_gpu`). `Some(0)` = alleen de processor;
/// `None` = Ollama kiest zelf, zoals altijd. Alleen met de instelling `gpu_beveiliging` en met Ollama op deze computer.
pub fn gpu_lagen(settings: &Settings) -> Option<u32> {
    (settings.gpu_beveiliging && ollama_op_deze_pc(&settings.ollama_url) && gpu_onveilig(&gpu_voor_vraag())).then_some(0)
}

// --- Bewaken en beschermen ---

/// Wat de monitor onthoudt tussen twee metingen.
struct Stand {
    niveau: Option<Niveau>,
    /// Het niveau waarop de bescherming het laatst reageerde; leeg zolang die uit staat, zodat aanzetten tijdens
    /// geheugendruk alsnog telt als overgang.
    beschermd: Option<Niveau>,
}

static STAND: Mutex<Stand> = Mutex::new(Stand { niveau: None, beschermd: None });

impl Stand {
    /// Nieuw niveau, of de eigen caches leeg moeten, en de regel voor het logboek (alleen bij een overgang).
    fn verwerk(&mut self, vrij_mb: u64, settings: &Settings) -> (Niveau, bool, Option<&'static str>) {
        let nu = volgend_niveau(self.niveau, vrij_mb, &settings.geheugen_drempels_mb);
        self.niveau = Some(nu);
        if !settings.geheugen_bescherming {
            self.beschermd = None;
            return (nu, false, None);
        }
        let was = self.beschermd.replace(nu).unwrap_or(Niveau::Normaal);
        let regel = match nu {
            Niveau::Nood if was < Niveau::Nood => Some("Bijna geen werkgeheugen vrij"),
            Niveau::Opruimen if was < Niveau::Opruimen => Some("Weinig werkgeheugen vrij"),
            n if n < Niveau::Opruimen && was >= Niveau::Opruimen => Some("Weer genoeg werkgeheugen"),
            _ => None,
        };
        (nu, nu >= Niveau::Opruimen, regel)
    }
}

/// Meet het werkgeheugen en werk het niveau bij. Grijpt alleen in als de bescherming aan staat.
pub fn bewaak(paths: &Paths, settings: &Settings) -> Option<Niveau> {
    if settings.gpu_beveiliging && gpu_bewaard().is_none() {
        gpu_verversen();
    }
    let (_, vrij) = werkgeheugen()?;
    let (nu, legen, regel) = slot(&STAND).verwerk(vrij, settings);
    if legen {
        crate::aria_web::caches_legen();
        let _ = crate::fastpath::krimp(paths, settings);
    }
    if let Some(r) = regel {
        let _ = append_log(paths, ACTOR, r, &format!("{vrij} MB vrij"));
    }
    Some(nu)
}

/// Is er nu weinig werkgeheugen én staat de bescherming aan? Dan houden caches zich klein.
pub(crate) fn krap(settings: &Settings) -> bool {
    settings.geheugen_bescherming && werkgeheugen().is_some_and(|(_, vrij)| niveau_voor(vrij, &settings.geheugen_drempels_mb) >= Niveau::Opruimen)
}

/// Fase 5: alleen iets vooraf klaarzetten met ruim geheugen en zonder lopende lokale AI-vraag. Niet te meten = niet doen.
/// Geldt ook zonder geheugenbescherming: voorbereiden is nooit nodig.
pub(crate) fn mag_voorbereiden(settings: &Settings) -> bool {
    inferentie_vrij() && werkgeheugen().is_some_and(|(_, vrij)| niveau_voor(vrij, &settings.geheugen_drempels_mb) < Niveau::GeenVoorspelling)
}

/// Tests draaien naast elkaar; een vraag in een andere test telt daar niet mee.
fn inferentie_vrij() -> bool {
    cfg!(test) || inferentie_actief() == 0
}

fn ollama_op_deze_pc(url: &str) -> bool {
    let host = url.split("://").nth(1).unwrap_or(url).split('/').next().unwrap_or("").to_ascii_lowercase();
    host == "localhost" || host.starts_with("localhost:") || host.starts_with("127.") || host.starts_with("[::1]")
}

/// Moet nieuw achtergrondwerk wachten? Alleen in de noodstand, en alleen als het een lokaal model zou moeten laden
/// of een lopende vraag zou hinderen. Is het model al geladen, dan kost doorgaan geen extra geheugen; anders zou
/// ARNET door zijn eigen model in de noodstand raken en stil blijven staan.
pub fn achtergrond_wacht(conn: &Connection, paths: &Paths, settings: &Settings) -> bool {
    let nood = bewaak(paths, settings) == Some(Niveau::Nood);
    if !settings.geheugen_bescherming || !nood || settings.ai_provider != "ollama" || !ollama_op_deze_pc(&settings.ollama_url) {
        return false;
    }
    let zoekmodel = crate::leren::embed_model(conn).unwrap_or_default();
    moet_wachten(inferentie_actief(), &zoekmodel, || crate::ollama_beheer::geladen(&settings.ollama_url))
}

/// Antwoordt Ollama niet, dan is onbekend of er een model bij moet: in de noodstand wacht het werk dan.
/// Het kleine zoekmodel (`zoekmodel`) telt niet mee: daarmee kan een agent niet werken.
fn moet_wachten(actief: usize, zoekmodel: &str, geladen: impl FnOnce() -> Result<Vec<Loaded>, String>) -> bool {
    let kaal = |n: &str| n.trim().trim_end_matches(":latest").to_string();
    let zoek = [kaal(zoekmodel), crate::leren::DEFAULT_EMBED_MODEL.to_string()];
    actief > 0 || geladen().map_or(true, |m| m.iter().all(|l| zoek.contains(&kaal(&l.name))))
}

// --- Overzicht voor AI Connect ---

#[derive(Clone, Debug, Serialize)]
pub struct Overzicht {
    pub ram_totaal_mb: Option<u64>,
    pub ram_vrij_mb: Option<u64>,
    pub cpu_pct: Option<u8>,
    pub gpu: GpuStand,
    /// Geladen modellen; `None` = Ollama antwoordt niet.
    pub modellen: Option<Vec<Loaded>>,
    pub cache_bytes: u64,
    /// Antwoordcache en sessieoverzichten op de schijf (fase 2).
    pub opslag: crate::fastpath::Stand,
    /// Wat FastPath opleverde sinds ARNET startte.
    pub cijfers: crate::fastpath::Cijfers,
    pub inferentie_actief: usize,
    pub achtergrond_bezig: i64,
    pub achtergrond_wachtrij: i64,
    /// `None` = werkgeheugen niet te meten.
    pub niveau: Option<Niveau>,
    pub melding: String,
    pub bescherming: bool,
    /// Gebruikt ARNET nu door de videokaartbeveiliging alleen de processor?
    pub alleen_processor: bool,
    pub drempels_mb: [u32; 4],
    pub laatste_antwoord: Option<Tijden>,
}

fn melding(niveau: Option<Niveau>, bescherming: bool, model_geladen: bool) -> String {
    let tip = if model_geladen { " Een geladen AI-model gebruikt veel geheugen; je kunt het hierboven uit het geheugen halen." } else { " Sluit programma's die je niet gebruikt." };
    match (niveau, bescherming) {
        (None, _) => "Het vrije werkgeheugen is op deze computer niet te meten. ARNET grijpt dan niet in.".into(),
        (Some(Niveau::Normaal), _) => "Er is genoeg werkgeheugen vrij.".into(),
        (Some(Niveau::Voorzichtig), _) => "Het werkgeheugen raakt voller. ARNET werkt gewoon door.".into(),
        (Some(Niveau::GeenVoorspelling), _) => "Er is beperkt werkgeheugen vrij. ARNET werkt gewoon door.".into(),
        (Some(Niveau::Opruimen), true) => format!("Er is weinig werkgeheugen vrij. ARNET heeft zijn eigen caches geleegd.{tip}"),
        (Some(Niveau::Nood), true) => format!("Er is bijna geen werkgeheugen vrij. Achtergrondwerk waarvoor een AI-model geladen moet worden, wacht tot er weer ruimte is. Jouw vragen gaan door.{tip}"),
        (Some(Niveau::Opruimen), false) => format!("Er is weinig werkgeheugen vrij.{tip}"),
        (Some(Niveau::Nood), false) => format!("Er is bijna geen werkgeheugen vrij; antwoorden kunnen erg traag worden.{tip}"),
    }
}

pub fn overzicht(conn: &Connection, paths: &Paths, settings: &Settings) -> Result<Overzicht, String> {
    let niveau = bewaak(paths, settings);
    let ram = werkgeheugen();
    let gpu = gpu();
    let aantal = |state: &str| conn.query_row("SELECT COUNT(*) FROM work_items WHERE state = ?1", [state], |r| r.get::<_, i64>(0)).map_err(err);
    let modellen = crate::ollama_beheer::geladen(&settings.ollama_url).ok();
    let model_hier = ollama_op_deze_pc(&settings.ollama_url) && modellen.as_ref().is_some_and(|m| !m.is_empty());
    Ok(Overzicht {
        ram_totaal_mb: ram.map(|r| r.0),
        ram_vrij_mb: ram.map(|r| r.1),
        cpu_pct: cpu(),
        alleen_processor: settings.gpu_beveiliging && ollama_op_deze_pc(&settings.ollama_url) && gpu_onveilig(&gpu),
        gpu,
        modellen,
        cache_bytes: crate::aria_web::cache_bytes(),
        opslag: crate::fastpath::stand(paths),
        cijfers: crate::fastpath::cijfers(paths),
        inferentie_actief: inferentie_actief(),
        achtergrond_bezig: aantal(crate::werk::RUNNING)?,
        achtergrond_wachtrij: aantal(crate::werk::QUEUED)?,
        niveau,
        melding: melding(niveau, settings.geheugen_bescherming, model_hier),
        bescherming: settings.geheugen_bescherming,
        drempels_mb: settings.geheugen_drempels_mb,
        laatste_antwoord: slot(&LAATSTE).clone(),
    })
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use Niveau::*;

    type Ram = Option<(u64, u64)>;
    thread_local! {
        /// Nagebootst werkgeheugen voor deze testdraad; `Some(None)` = niet te meten.
        pub(crate) static NEP_RAM: std::cell::Cell<Option<Ram>> = const { std::cell::Cell::new(None) };
        pub(crate) static NEP_GPU: std::cell::RefCell<Option<GpuStand>> = const { std::cell::RefCell::new(None) };
    }

    fn aan() -> Settings {
        Settings { geheugen_bescherming: true, ..Settings::default() }
    }

    #[test]
    fn niveaus_volgen_de_drempels() {
        let n = |mb| niveau_voor(mb, &DREMPELS_MB);
        assert_eq!([n(8000), n(4097), n(4096), n(3072), n(3071), n(2048), n(2047), n(1024), n(1023), n(0)], [Normaal, Normaal, Voorzichtig, Voorzichtig, GeenVoorspelling, GeenVoorspelling, Opruimen, Opruimen, Nood, Nood]);
        assert_eq!(niveau_voor(1500, &[1200, 900, 600, 300]), Normaal, "de gebruiker kan de drempels aanpassen");
    }

    #[test]
    fn herstel_pas_met_marge_verslechtering_meteen() {
        let v = |oud, mb| volgend_niveau(Some(oud), mb, &DREMPELS_MB);
        assert_eq!(v(Normaal, 500), Nood);
        assert_eq!(v(Nood, 1100), Nood, "net boven de drempel is nog geen herstel");
        assert_eq!(v(Nood, 1024 + MARGE_MB), Opruimen);
        assert_eq!(v(Nood, 9000), Normaal, "ruim geheugen herstelt in één keer");
        assert_eq!(v(Opruimen, 2100), Opruimen);
    }

    #[test]
    fn bescherming_meldt_alleen_overgangen_en_doet_niets_als_hij_uit_staat() {
        let mut s = Stand { niveau: None, beschermd: None };
        assert_eq!(s.verwerk(500, &Settings::default()), (Nood, false, None), "uit: alleen meten");
        assert_eq!(s.verwerk(500, &aan()), (Nood, true, Some("Bijna geen werkgeheugen vrij")), "aanzetten tijdens druk telt");
        assert_eq!(s.verwerk(500, &aan()), (Nood, true, None), "geen nieuwe regel per ronde");
        assert_eq!(s.verwerk(8000, &aan()), (Normaal, false, Some("Weer genoeg werkgeheugen")));
        assert_eq!(s.verwerk(8000, &aan()), (Normaal, false, None));
    }

    #[test]
    fn ongeldige_drempels_worden_geweigerd() {
        assert!(geldige_drempels(&DREMPELS_MB));
        for d in [[4096, 4096, 2048, 1024], [1024, 2048, 3072, 4096], [4096, 3072, 2048, 100], [300_000, 3072, 2048, 1024]] {
            assert!(Settings { geheugen_drempels_mb: d, ..Settings::default() }.validate().is_err(), "{d:?}");
        }
        // Instellingen van vóór deze versie blijven leesbaar, met de bescherming uit.
        let oud: Settings = serde_json::from_str("{}").unwrap();
        assert!(!oud.geheugen_bescherming && oud.geheugen_drempels_mb == DREMPELS_MB);
    }

    #[test]
    fn videokaart_gezond_uitgevallen_geen_of_onbekend() {
        let g = lees_nvidia(Proef::Klaar(true, "NVIDIA GeForce MX250, 2048, 1900, 3\nNVIDIA RTX 4070, 12282, 11000, 41\n".into()));
        assert_eq!((g.status.as_str(), g.naam.as_deref(), g.vram_totaal_mb, g.vram_vrij_mb, g.belasting_pct), ("gezond", Some("NVIDIA RTX 4070"), Some(12282), Some(11000), Some(41)));
        let g = lees_nvidia(Proef::Klaar(true, "NVIDIA GeForce MX250, 2048, 1900, [N/A]".into()));
        assert_eq!((g.status.as_str(), g.belasting_pct), ("gezond", None), "onbekend is geen 0");
        // Echte uitvoer van de testlaptop (7-12-2026), met foutcode 15.
        let g = lees_nvidia(Proef::Klaar(false, "Unable to determine the device handle for GPU 0000:02:00.0: GPU is lost.  Reboot the system to recover this GPU\n".into()));
        assert_eq!((g.status.as_str(), g.vram_vrij_mb), ("uitgevallen", None));
        assert_eq!(lees_nvidia(Proef::Klaar(false, "NVIDIA-SMI has failed".into())).status, "onbekend");
        assert_eq!(lees_nvidia(crate::studio_engine::probe_output("nvidia-smi-bestaat-niet", &[], Duration::from_secs(8))).status, "geen");
    }

    /// Een kaart die niet op tijd antwoordt is geen ontbrekende kaart: de beveiliging mag dan niet wegvallen.
    #[test]
    fn geen_antwoord_op_tijd_houdt_de_beveiliging_in_stand() {
        assert!(gpu_onveilig(&na_meting(None, Proef::GeenAntwoord)), "nog niets bekend: veilig kiezen");
        let uit = GpuStand::zonder("uitgevallen", "");
        assert_eq!(na_meting(Some(uit.clone()), Proef::GeenAntwoord), uit);
        let goed = GpuStand { vram_totaal_mb: Some(8192), ..GpuStand::zonder("gezond", "") };
        assert!(!gpu_onveilig(&na_meting(Some(goed.clone()), Proef::GeenAntwoord)), "een drukke computer zet een goede kaart niet uit");
        assert_eq!(na_meting(Some(goed), Proef::Klaar(false, "GPU is lost".into())).status, "uitgevallen");
    }

    #[test]
    fn een_hangend_programma_wordt_op_tijd_losgelaten() {
        let (prog, args): (&str, &[&str]) = if cfg!(windows) { ("ping", &["-n", "30", "127.0.0.1"]) } else { ("sleep", &["30"]) };
        let t = Instant::now();
        assert_eq!(crate::studio_engine::probe_output(prog, args, Duration::from_millis(200)), Proef::GeenAntwoord);
        assert!(t.elapsed() < Duration::from_secs(15), "{:?}", t.elapsed());
    }

    #[test]
    fn te_kleine_of_uitgevallen_kaart_geeft_alleen_de_processor() {
        let kaart = |mb| GpuStand { vram_totaal_mb: mb, ..GpuStand::zonder("gezond", "") };
        let s = Settings { gpu_beveiliging: true, ..Settings::default() };
        let met = |g: GpuStand, s: &Settings| {
            NEP_GPU.with(|n| *n.borrow_mut() = Some(g));
            gpu_lagen(s)
        };
        assert_eq!(met(GpuStand::zonder("uitgevallen", ""), &s), Some(0));
        assert_eq!(met(GpuStand::zonder("onbekend", ""), &s), Some(0));
        assert_eq!(met(kaart(Some(2048)), &s), Some(0));
        assert_eq!(met(kaart(Some(8192)), &s), None, "een ruime, gezonde kaart blijft in gebruik");
        assert_eq!(met(GpuStand::zonder("geen", ""), &s), None, "zonder NVIDIA kiest Ollama zelf (processor, AMD, Apple)");
        assert_eq!(met(kaart(Some(2048)), &Settings::default()), None, "standaard uit");
        assert_eq!(met(kaart(Some(2048)), &Settings { ollama_url: "http://192.168.1.5:11434".into(), ..s.clone() }), None);
    }

    /// De grens komt echt in de aanvraag aan Ollama; met de schakelaar uit is de aanvraag zoals vroeger.
    #[test]
    fn num_gpu_gaat_mee_naar_ollama() {
        let antwoord = || ("200 OK", vec![], r#"{"response":"ok","done":true,"eval_duration":1000000}"#.to_string());
        let (url, seen) = crate::youtube::tests::server(vec![antwoord(), antwoord()]);
        NEP_GPU.with(|n| *n.borrow_mut() = Some(GpuStand::zonder("uitgevallen", "")));
        let s = Settings { ollama_url: url, gpu_beveiliging: true, ..Settings::default() };
        let req = crate::ai::Request { model: "m", prompt: "x", ..Default::default() };
        crate::ai::complete(&s, &Default::default(), &req).unwrap();
        crate::ai::complete(&Settings { gpu_beveiliging: false, ..s }, &Default::default(), &req).unwrap();
        let seen = seen.lock().unwrap();
        assert!(seen[0].2.contains("\"num_gpu\":0"), "{}", seen[0].2);
        assert!(!seen[1].2.contains("num_gpu"), "{}", seen[1].2);
    }

    #[test]
    fn processorbelasting_uit_tellers() {
        assert_eq!(cpu_procent((100, 1000), (150, 1200)), Some(75));
        assert_eq!(cpu_procent((100, 1000), (100, 1000)), None, "geen tijd verstreken is onbekend");
        assert_eq!(parse_proc_stat("cpu  10 0 20 60 10 0 0 0 5 0\ncpu0 1 1 1 1\n"), Some((70, 100)));
    }

    #[test]
    fn achtergrond_wacht_niet_op_een_model_dat_al_geladen_is() {
        let geladen = |n: &str| Loaded { name: n.into(), size_mb: 4700, vram_mb: 0, expires_at: String::new() };
        let model = || Ok(vec![geladen("nomic-embed-text:latest"), geladen("x")]);
        assert!(!moet_wachten(0, "", model));
        assert!(moet_wachten(1, "", model), "een lopende vraag gaat voor");
        assert!(moet_wachten(0, "", || Ok(vec![])));
        assert!(moet_wachten(0, "", || Err("geen antwoord".into())));
        assert!(moet_wachten(0, "", || Ok(vec![geladen("nomic-embed-text:latest")])), "alleen het zoekmodel is niet genoeg");
        assert!(moet_wachten(0, "bge-m3", || Ok(vec![geladen("bge-m3:latest")])));
    }

    #[test]
    fn alleen_bij_lokale_ai_en_met_de_schakelaar_aan() {
        let conn = crate::db::open_in_memory().unwrap();
        let d = tempfile::tempdir().unwrap();
        let p = Paths { config_dir: d.path().join("c"), data_dir: d.path().join("d") };
        let basis = Settings { ollama_url: "http://127.0.0.1:9".into(), ..aan() };
        NEP_RAM.with(|r| r.set(Some(Some((16_000, 300)))));
        assert!(achtergrond_wacht(&conn, &p, &basis));
        assert!(!achtergrond_wacht(&conn, &p, &Settings { geheugen_bescherming: false, ..basis.clone() }));
        assert!(!achtergrond_wacht(&conn, &p, &Settings { ai_provider: "openai".into(), ..basis.clone() }));
        assert!(!achtergrond_wacht(&conn, &p, &Settings { ollama_url: "http://192.168.1.5:11434".into(), ..basis.clone() }), "een model op een andere computer kost hier geen geheugen");
        NEP_RAM.with(|r| r.set(Some(None)));
        assert!(!achtergrond_wacht(&conn, &p, &basis), "niet te meten = niet ingrijpen");
        NEP_RAM.with(|r| r.set(Some(Some((16_000, 9_000)))));
        assert!(!achtergrond_wacht(&conn, &p, &basis));
    }

    #[test]
    fn tijden_van_ollama_zonder_tekst() {
        let v = serde_json::json!({ "response": "geheim", "load_duration": 12_000_000_000u64, "prompt_eval_count": 2000, "prompt_eval_duration": 60_000_000_000u64, "eval_count": 60, "eval_duration": 33_000_000_000u64 });
        let t = tijden_uit("m", &v, Some(72_500)).unwrap();
        assert_eq!((t.laden_ms, t.prompt_tokens, t.prompt_ms, t.schrijf_tokens, t.schrijven_ms, t.eerste_token_ms), (12_000, 2000, 60_000, 60, 33_000, Some(72_500)));
        assert!(!serde_json::to_string(&t).unwrap().contains("geheim"));
        assert!(tijden_uit("m", &serde_json::json!({ "response": "x" }), None).is_none());
    }

    #[test]
    fn overzicht_werkt_op_deze_computer() {
        let d = tempfile::tempdir().unwrap();
        let p = Paths { config_dir: d.path().join("c"), data_dir: d.path().join("d") };
        let conn = crate::db::open_in_memory().unwrap();
        let o = overzicht(&conn, &p, &Settings { ollama_url: "http://127.0.0.1:9".into(), ..Settings::default() }).unwrap();
        if cfg!(any(windows, target_os = "linux")) {
            let (totaal, vrij) = (o.ram_totaal_mb.unwrap(), o.ram_vrij_mb.unwrap());
            assert!(totaal > 500 && vrij <= totaal, "{vrij}/{totaal}");
            assert!(o.cpu_pct.unwrap() <= 100 && o.niveau.is_some());
        }
        assert!(o.modellen.is_none(), "Ollama uit is onbekend, geen lege lijst");
        assert_eq!((o.achtergrond_bezig, o.achtergrond_wachtrij, o.bescherming), (0, 0, false));
        println!("{}", serde_json::to_string_pretty(&o).unwrap());
    }
}
