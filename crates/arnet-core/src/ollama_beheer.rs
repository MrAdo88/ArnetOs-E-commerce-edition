//! Ollama-beheer (B72, AI Connect fase 4): gratis AI op de eigen computer zonder terminal.
//!
//! - Draait Ollama, welke versie, welke modellen staan erop, welke zijn nu geladen (en hoeveel geheugen).
//! - Hardware (werkgeheugen, videokaart, vrije schijf) uit `studio_engine::detect`, en welke modellen
//!   daarbij passen. Groottes zijn "ongeveer": de echte grootte meldt Ollama tijdens het downloaden.
//! - Downloaden met voortgang, verwijderen, geheugen vrijmaken en een snelheidstest (woorden per seconde).
//! - Ollama zelf installeren gebeurt via de officiële site (ollama.com/download): de gebruiker klikt.
//!   Downloaden van een model start alleen na een klik, met de grootte erbij.
//!
//! Lokaal is gratis in de zin van "geen AI-rekening"; het kost wel schijfruimte, stroom en geheugen.

use crate::store::{append_log, Paths};
use serde::Serialize;
use serde_json::{json, Value};
use std::io::{BufRead, BufReader};
use std::time::Duration;

pub const DOWNLOAD_URL: &str = "https://ollama.com/download";

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Model {
    pub name: String,
    pub size_mb: u64,
    pub modified: String,
    /// bijv. "7.6B"
    pub parameters: String,
    /// bijv. "Q4_K_M"
    pub quantization: String,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Loaded {
    pub name: String,
    pub size_mb: u64,
    /// Deel ervan in het videogeheugen.
    pub vram_mb: u64,
    pub expires_at: String,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Status {
    pub running: bool,
    pub version: Option<String>,
    pub models: Vec<Model>,
    pub loaded: Vec<Loaded>,
    pub message: String,
}

fn base(url: &str) -> &str {
    url.trim_end_matches('/')
}

fn err(e: ureq::Error) -> String {
    match e {
        ureq::Error::Status(404, _) => "Ollama kent dit model niet (controleer de naam op ollama.com/library)".into(),
        ureq::Error::Status(code, r) => {
            let v: Value = r.into_json().unwrap_or(Value::Null);
            format!("Ollama gaf foutcode {code}{}", v["error"].as_str().map(|e| format!(": {e}")).unwrap_or_default())
        }
        ureq::Error::Transport(_) => "Ollama is niet bereikbaar (nog niet geïnstalleerd of niet gestart)".into(),
    }
}

fn mb(v: &Value) -> u64 {
    v.as_u64().unwrap_or(0) / (1024 * 1024)
}

fn parse_loaded(v: &Value) -> Vec<Loaded> {
    v["models"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|m| Loaded { name: m["name"].as_str().unwrap_or("").into(), size_mb: mb(&m["size"]), vram_mb: mb(&m["size_vram"]), expires_at: m["expires_at"].as_str().unwrap_or("").into() })
        .collect()
}

/// Alleen de geladen modellen: zonder de trage modellenlijst van `status`.
pub fn geladen(url: &str) -> Result<Vec<Loaded>, String> {
    let v: Value = crate::http::agent(Duration::from_secs(5)).get(&format!("{}/api/ps", base(url))).call().map_err(err)?.into_json().map_err(|_| "Er antwoordt iets, maar het is geen Ollama".to_string())?;
    Ok(parse_loaded(&v))
}

pub fn status(url: &str) -> Status {
    status_voor_keuze(url, false)
}

/// Zoals `status`; met `bewaard` mag de trage modellenlijst hooguit een minuut oud zijn (FastPath fase 4). Of Ollama
/// draait en welk model geladen is, wordt altijd vers gevraagd.
pub(crate) fn status_voor_keuze(url: &str, bewaard: bool) -> Status {
    // `/api/version` zegt of Ollama draait en is altijd snel; de lijst met modellen (`/api/tags`) leest
    // alle modelbestanden en duurt met veel modellen op een drukke computer soms 5–10 seconden.
    let get_within = |path: &str, secs: u64| -> Result<Value, String> { crate::http::agent(Duration::from_secs(secs)).get(&format!("{}{path}", base(url))).call().map_err(err)?.into_json().map_err(|_| "Er antwoordt iets, maar het is geen Ollama".to_string()) };
    let get = |path: &str| get_within(path, if path == "/api/tags" { 9 } else { 5 });
    let version = match get("/api/version") {
        Ok(v) => v["version"].as_str().map(str::to_string),
        Err(e) => return Status { running: false, version: None, models: vec![], loaded: vec![], message: e },
    };
    let ophalen = || -> Vec<Model> {
        get("/api/tags").map(|v| {
            v["models"]
                .as_array()
                .into_iter()
                .flatten()
                .map(|m| Model {
                    name: m["name"].as_str().unwrap_or("").into(),
                    size_mb: mb(&m["size"]),
                    modified: m["modified_at"].as_str().unwrap_or("").into(),
                    parameters: m["details"]["parameter_size"].as_str().unwrap_or("").into(),
                    quantization: m["details"]["quantization_level"].as_str().unwrap_or("").into(),
                })
                .collect()
        })
        .unwrap_or_default()
    };
    let models = match bewaard.then(|| crate::fastpath_lokaal::lijst(url)).flatten() {
        Some(m) => m,
        None => {
            let m = ophalen();
            if bewaard {
                crate::fastpath_lokaal::onthoud_lijst(url, &m);
            }
            m
        }
    };
    let loaded = get("/api/ps").map(|v| parse_loaded(&v)).unwrap_or_default();
    let message = if models.is_empty() { "Ollama draait, maar er is nog geen model gedownload".to_string() } else { format!("Ollama draait met {} model(len)", models.len()) };
    Status { running: true, version, models, loaded, message }
}

// --- Aanbevelingen ---

/// (naam, uitleg, ongeveer MB op schijf, nodig geheugen in MB, geschikt als aanrader voor agents).
/// Downloadgrootte uit de officiële Ollama-bibliotheek (ollama.com/library, 20-11-2026); het geheugen is een
/// schatting van ARNET (grootte + ruimte voor het gesprek). Modellen die eerst "hardop nadenken" (DeepSeek-R1,
/// Qwen3, Phi-4) staan in de lijst maar worden niet als aanrader voor agents gekozen: hun antwoorden zijn trager
/// en minder betrouwbaar in de vaste vorm (JSON) die agents gebruiken (B221).
pub const CATALOG: [(&str, &str, u64, u64, bool); 22] = [
    ("qwen2.5:3b", "Qwen · klein, goed in Nederlands en gestructureerde antwoorden", 1900, 3500, true),
    ("qwen2.5:7b", "Qwen · aanrader voor agents: goede kwaliteit, werkt met opdrachten en JSON", 4700, 7000, true),
    ("qwen2.5:14b", "Qwen · beter redeneren en schrijven; vraagt een sterke computer", 9000, 12000, true),
    ("qwen3:1.7b", "Qwen3 · nieuw en heel klein; denkt eerst na (trager), minder geschikt voor agents", 1400, 2800, false),
    ("qwen3:4b", "Qwen3 · klein; denkt eerst na (trager), minder geschikt voor agents", 2500, 4300, false),
    ("qwen3:8b", "Qwen3 · middelgroot; denkt eerst na (trager), minder geschikt voor agents", 5200, 7700, false),
    ("qwen3:14b", "Qwen3 · groot; denkt eerst na, vraagt een sterke computer", 9300, 12500, false),
    ("qwen3:32b", "Qwen3 · heel groot; alleen voor een zeer sterke computer", 20000, 25000, false),
    ("llama3.2:1b", "Llama (Meta) · allerkleinst; voor een lichte computer", 1300, 2700, true),
    ("llama3.2:3b", "Llama (Meta) · klein en snel; korte teksten en samenvattingen", 2000, 3500, true),
    ("llama3.1:8b", "Llama (Meta) · algemeen sterk middelgroot model", 4900, 7500, true),
    ("gemma3:1b", "Gemma (Google) · allerkleinst; alleen tekst", 806, 2000, true),
    ("gemma3:4b", "Gemma (Google) · klein; leest ook afbeeldingen", 3400, 5000, true),
    ("gemma3:12b", "Gemma (Google) · groter; leest ook afbeeldingen, vraagt een sterke computer", 8200, 11000, true),
    ("gemma3:27b", "Gemma (Google) · heel groot; alleen voor een zeer sterke computer", 17000, 21000, true),
    ("mistral:7b", "Mistral · Europees model, vlot en algemeen", 4400, 6500, true),
    ("deepseek-r1:1.5b", "DeepSeek-R1 · denkt stap voor stap (trager); heel klein", 1100, 2500, false),
    ("deepseek-r1:7b", "DeepSeek-R1 · denkt stap voor stap (trager); goed in rekenen en redeneren", 4700, 7000, false),
    ("deepseek-r1:8b", "DeepSeek-R1 · denkt stap voor stap (trager); middelgroot", 5200, 7700, false),
    ("deepseek-r1:14b", "DeepSeek-R1 · denkt stap voor stap; vraagt een sterke computer", 9000, 12000, false),
    ("deepseek-r1:32b", "DeepSeek-R1 · heel groot; alleen voor een zeer sterke computer", 20000, 25000, false),
    ("phi4:14b", "Phi-4 (Microsoft) · sterk in rekenen en redeneren; korte context", 9100, 12300, false),
];

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Recommendation {
    pub name: String,
    pub description: String,
    pub approx_mb: u64,
    pub needs_mb: u64,
    /// "aanrader", "past", "zwaar" of "te_groot"
    pub fit: String,
    pub installed: bool,
}

/// Vanaf zoveel videogeheugen telt een aparte kaart mee voor taalmodellen (ook voor `resourcemonitor::gpu_lagen`).
pub const MIN_VRAM_MB: u64 = 4_000;

/// Geheugen dat een model kan gebruiken: videogeheugen als dat er is (Apple: gedeeld werkgeheugen),
/// anders het werkgeheugen min wat het systeem zelf nodig heeft.
pub fn usable_mb(hw: &crate::studio_engine::Hardware) -> Option<u64> {
    let vram = hw.gpus.iter().filter(|g| g.vendor == "nvidia" || g.vendor == "amd").filter_map(|g| g.vram_mb).max();
    match (hw.unified_memory, vram, hw.ram_mb) {
        (true, _, Some(ram)) => Some(ram * 3 / 4),
        (_, Some(v), Some(ram)) if v >= MIN_VRAM_MB => Some(v.max(ram / 2)),
        (_, _, Some(ram)) => Some(ram.saturating_sub(3_000)),
        (_, Some(v), None) => Some(v),
        _ => None,
    }
}

/// Grootste model (nodig geheugen) dat ARNET aanraadt op een computer zonder bruikbare videokaart.
const PROCESSOR_ONLY_MAX_MB: u64 = 7_000;

/// Rekent een videokaart (of het gedeelde geheugen van Apple Silicon) mee? Zelfde grens als `usable_mb`.
fn accelerated(hw: &crate::studio_engine::Hardware) -> bool {
    hw.unified_memory || hw.gpus.iter().filter(|g| g.vendor == "nvidia" || g.vendor == "amd").filter_map(|g| g.vram_mb).any(|v| v >= MIN_VRAM_MB)
}

/// B253 (klantsimulatie ARIA-009): eerlijk zeggen wat je van de snelheid mag verwachten, vóór je een lokaal
/// model kiest. Zonder bruikbare videokaart rekent de processor; in de klanttest duurde een antwoord dan
/// ruim drie minuten. `None` = er is een videokaart (of Apple-chip) die meerekent.
pub fn speed_note(hw: &crate::studio_engine::Hardware) -> Option<String> {
    if accelerated(hw) {
        return None;
    }
    Some(
        "Let op: deze computer heeft geen videokaart die kan meerekenen. Een lokale AI rekent dan op de processor en is traag: \
reken op één tot enkele minuten per antwoord, en gesprekken met de stem voelen daardoor stroef. Meet het na het installeren \
met de Snelheidstest. Wil je snelle antwoorden, kies dan bij Instellingen → AI een AI-dienst met je eigen sleutel (betaald per gebruik)."
            .into(),
    )
}

pub fn recommend(hw: &crate::studio_engine::Hardware, installed: &[String]) -> Vec<Recommendation> {
    let usable = usable_mb(hw);
    let disk = hw.free_disk_mb;
    let mut out: Vec<Recommendation> = CATALOG
        .iter()
        .map(|(name, description, approx, needs, _)| {
            let disk_ok = disk.map(|d| d >= approx + 2_000).unwrap_or(true);
            let fit = match usable {
                _ if !disk_ok => "te_groot",
                None => "past",
                Some(u) if u >= *needs => "past",
                Some(u) if u + 2_000 >= *needs => "zwaar",
                _ => "te_groot",
            };
            Recommendation { name: name.to_string(), description: description.to_string(), approx_mb: *approx, needs_mb: *needs, fit: fit.into(), installed: installed.iter().any(|i| i == name) }
        })
        .collect();
    // De grootste die nog ruim past is de aanrader. Zonder videokaart (alleen de processor) is een groot
    // model wel te laden maar onwerkbaar traag: dan is de aanrader hooguit een middelgroot model. Grotere
    // modellen blijven kiesbaar ("past"), ze worden alleen niet aangeraden.
    let agent_ok = |name: &str| CATALOG.iter().any(|c| c.0 == name && c.4);
    let limit = if accelerated(hw) { u64::MAX } else { PROCESSOR_ONLY_MAX_MB };
    if let Some(best) = out.iter_mut().filter(|r| r.fit == "past" && agent_ok(&r.name) && r.needs_mb <= limit).max_by_key(|r| r.needs_mb) {
        best.fit = "aanrader".into();
    }
    out
}

// --- Downloaden, verwijderen, testen ---

/// Modelnaam zoals Ollama die kent (bijv. "qwen2.5:7b" of "naam/model:tag").
pub fn check_name(name: &str) -> Result<String, String> {
    let n = name.trim();
    if n.is_empty() || n.len() > 100 || !n.chars().all(|c| c.is_ascii_alphanumeric() || "._-:/".contains(c)) || n.starts_with('/') || n.contains("..") {
        return Err("Geef een modelnaam zoals qwen2.5:7b (zie ollama.com/library)".into());
    }
    Ok(n.to_string())
}

/// Downloaden met voortgang: `progress(status, gedaan, totaal)` per regel van Ollama.
pub fn pull(paths: &Paths, url: &str, name: &str, progress: &mut dyn FnMut(&str, u64, u64)) -> Result<(), String> {
    let name = check_name(name)?;
    append_log(paths, "gebruiker", "AI-model downloaden", &format!("{name} (Ollama, lokaal)"))?;
    let agent = crate::http::agent_with(|b| b.timeout_connect(Duration::from_secs(10)).timeout_read(Duration::from_secs(600)));
    let r = agent.post(&format!("{}/api/pull", base(url))).send_json(json!({ "model": name, "stream": true })).map_err(err)?;
    for line in BufReader::new(r.into_reader()).lines() {
        let line = line.map_err(|e| format!("Download onderbroken: {e}"))?;
        let Ok(v) = serde_json::from_str::<Value>(&line) else { continue };
        if let Some(e) = v["error"].as_str() {
            append_log(paths, "gebruiker", "AI-model downloaden mislukt", &format!("{name}: {e}"))?;
            return Err(format!("Ollama: {e}"));
        }
        let status = v["status"].as_str().unwrap_or("");
        progress(status, v["completed"].as_u64().unwrap_or(0), v["total"].as_u64().unwrap_or(0));
        if status == "success" {
            crate::fastpath_lokaal::vergeet_lijst();
            append_log(paths, "gebruiker", "AI-model gedownload", &name)?;
            return Ok(());
        }
    }
    Err("De download stopte voordat Ollama 'klaar' meldde; probeer opnieuw (Ollama gaat verder waar hij was)".into())
}

// --- Eigen modellen toevoegen: Dunky (B346) en The Mule (B421) ---

/// Een ARNET-model dat niet uit de Ollama-bibliotheek komt maar als los bestand (GGUF) wordt aangeleverd.
/// Ollama kan geen losse adapters meer laden ("LoRA adapters are no longer supported", gezien met Ollama
/// 0.40), dus het hele samengevoegde model gaat erin. Alleen een bestand met precies dit controlegetal wordt
/// toegevoegd: dat is het bestand dat gemeten is (zie `tools/dunky/trainingsverslag-v0.7.json` en
/// `tools/mule/trainingsverslag-v0.4.json`).
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct EigenModel {
    /// Naam in Ollama, bijv. "dunky:v0.7".
    pub naam: &'static str,
    /// Verwachte bestandsnaam (alleen ter uitleg; de inhoud telt).
    pub bestand: &'static str,
    pub sha256: &'static str,
    pub bytes: u64,
    pub uitleg: &'static str,
    /// Waar het bestand te downloaden is (de proefrelease, B346).
    pub download: &'static str,
    /// Het Modelfile met gespreksformaat (TEMPLATE) en instructie (SYSTEM) van dit model.
    #[serde(skip)]
    pub modelfile: &'static str,
}

/// Dunky v0.7 (B326, B336): proefversie, niet uitgebracht. In onze proefmeting sterk in gereedschap kiezen en
/// regels volgen; productteksten altijd nalezen (taaloordeel B336: geen tekst kon zo online).
pub const DUNKY: EigenModel = EigenModel {
    naam: "dunky:v0.7",
    bestand: "dunky-v0.7-q8_0.gguf",
    sha256: "44da71b17d8b6c74d518f2ce7811ef218572c8309190c24a75a5b1d6302084e0",
    bytes: 1_646_572_736,
    uitleg: "Dunky v0.7 (proefversie): ARNET's eigen bijgetrainde kleine model op basis van Qwen2.5-1.5B (Apache-2.0). Alleen getraind op korte vaste meetopdrachten; in gesprekken met ARIA nog niet bruikbaar. Alleen om te proberen, en altijd nalezen.",
    download: "https://github.com/MrAdo88/ArnetOs-E-commerce-edition/releases/tag/dunky-v0.7",
    // Zelfde gespreksformaat en instructie als bij de meting (B300).
    modelfile: include_str!("../../../tools/dunky/Modelfile.dunky-v0.1"),
};

/// The Mule v0.4 (B506, vervolg B441/B460): ARNET's eigen bijgetrainde 7B-model voor ARIA en vakgebieden
/// op basis van Qwen2.5-7B-Instruct (Apache-2.0) en 368 eigen voorbeelden in `tools/mule/maak_v04_data.py`
/// (compacte B403-prompt + vak4 verlopen regels en korte NL-teksten, zonder Claude/OpenAI-uitvoer). Nog niet
/// openbaar uitgebracht (wacht op release-besluit); lokaal toe te voegen met SHA-256-controle via `mule_toevoegen`.
pub const MULE: EigenModel = EigenModel {
    naam: "mule:v0.4",
    bestand: "mule-v0.4-q4_k_m.gguf",
    sha256: "85f3686d57ed9f649ccb0b3717bc6864c91086841f73f4de6ad3f75c3e9c6c56",
    bytes: 4_683_073_632,
    uitleg: "The Mule v0.4 (proefversie, B506): ARNET's eigen bijgetrainde 7B-model voor ARIA en vakgebieden op basis van Qwen2.5-7B-Instruct (Apache-2.0) en eigen voorbeelden uit de repo (zonder Claude/OpenAI-uitvoer). Lokaal gemeten op 177/190 vakgebiedstaken (0,911) en 28/28 gewone ARIA-vragen; nog niet openbaar uitgebracht.",
    download: "",
    // Exact hetzelfde gespreksformaat en instructie als qwen2.5:7b en de v0.4-meting.
    modelfile: include_str!("../../../tools/mule/Modelfile.mule"),
};

/// TEMPLATE en SYSTEM uit een Modelfile halen (de rest, zoals FROM, regelt `eigen_model_toevoegen`).
/// PARAMETER-regels worden niet overgenomen; de eigen Modelfiles (Dunky en The Mule) hebben er geen.
pub fn modelfile_delen(modelfile: &str) -> Result<(String, String), String> {
    let template = modelfile
        .split_once("TEMPLATE \"\"\"")
        .and_then(|(_, rest)| rest.split_once("\"\"\""))
        .map(|(t, _)| t.to_string())
        .ok_or("Het Modelfile heeft geen TEMPLATE")?;
    let system = modelfile
        .lines()
        .find_map(|l| l.strip_prefix("SYSTEM "))
        .map(|s| s.trim().trim_matches('"').to_string())
        .ok_or("Het Modelfile heeft geen SYSTEM")?;
    Ok((template, system))
}

fn sha256_bestand(pad: &std::path::Path) -> Result<String, String> {
    use sha2::{Digest, Sha256};
    use std::io::Read;
    let mut f = std::fs::File::open(pad).map_err(|e| format!("Bestand openen: {e}"))?;
    let mut hasher = Sha256::new();
    let mut buf = vec![0u8; 1 << 20];
    loop {
        let n = f.read(&mut buf).map_err(|e| format!("Bestand lezen: {e}"))?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Ok(hasher.finalize().iter().map(|b| format!("{b:02x}")).collect())
}

/// Foutmelding bij het toevoegen van een eigen model: een 404 betekent hier niet "onbekende modelnaam" maar dat
/// deze Ollama het niet kan (te oud).
fn eigen_err(e: ureq::Error, bytes: u64) -> String {
    let ruimte_gb = bytes.div_ceil(1_000_000_000).max(2);
    match e {
        ureq::Error::Status(404 | 405, _) => "Deze Ollama kan geen eigen modelbestand toevoegen (te oud?). Werk Ollama bij via ollama.com/download en probeer opnieuw.".into(),
        ureq::Error::Status(code, r) => {
            let v: Value = r.into_json().unwrap_or(Value::Null);
            let detail = v["error"].as_str().map(|e| format!(" ({e})")).unwrap_or_default();
            format!("Ollama kon het model niet toevoegen, foutcode {code}{detail}. Is er genoeg vrije schijfruimte (± {ruimte_gb} GB) en is Ollama bijgewerkt?")
        }
        other => err(other),
    }
}

/// Een eigen model aan Ollama toevoegen vanuit een bestand op deze computer (B346): eerst grootte en
/// controlegetal (een ander of beschadigd bestand wordt geweigerd, zonder iets naar Ollama te sturen), dan het
/// bestand aan Ollama geven (`/api/blobs`, alleen als Ollama het nog niet heeft) en het model maken
/// (`/api/create`) met het gespreksformaat uit het Modelfile. Het bestand gaat alleen naar de ingestelde Ollama
/// (`url`), niet naar ARNET of een AI-dienst. `voortgang` krijgt de stap. Start, weigering, fout en succes staan
/// in het logboek.
pub fn eigen_model_toevoegen(paths: &Paths, url: &str, model: &EigenModel, pad: &std::path::Path, voortgang: &mut dyn FnMut(&str)) -> Result<String, String> {
    let naam = check_name(model.naam)?;
    let grootte = std::fs::metadata(pad).map_err(|_| format!("Bestand niet gevonden: {}", pad.display()))?.len();
    if grootte != model.bytes {
        return Err(format!("Dit is niet het juiste bestand: verwacht {} ({} bytes), gekregen {grootte} bytes", model.bestand, model.bytes));
    }
    append_log(paths, "gebruiker", "Eigen AI-model toevoegen", &format!("{naam} uit {} (lokaal bestand)", model.bestand))?;
    voortgang("controleren");
    let sha = sha256_bestand(pad)?;
    if sha != model.sha256 {
        append_log(paths, "gebruiker", "Eigen AI-model geweigerd", &format!("{naam}: controlegetal klopt niet ({}…)", &sha[..12]))?;
        return Err(format!("Het controlegetal klopt niet: dit is niet {} of het bestand is beschadigd. Download het opnieuw.", model.bestand));
    }
    let uitkomst = (|| -> Result<(), String> {
        let (template, system) = modelfile_delen(model.modelfile)?;
        let digest = format!("sha256:{sha}");
        let blob = format!("{}/api/blobs/{digest}", base(url));
        let heeft = match crate::http::agent(Duration::from_secs(30)).request("HEAD", &blob).call() {
            Ok(_) => true,
            Err(ureq::Error::Status(404, _)) => false,
            Err(e) => return Err(eigen_err(e, model.bytes)),
        };
        if !heeft {
            voortgang("aan Ollama geven");
            let f = std::fs::File::open(pad).map_err(|e| format!("Bestand openen: {e}"))?;
            // Content-Length zelf zetten: zo stuurt ureq het bestand in één stuk (niet "chunked"), en streamt het
            // vanaf schijf zonder het in het geheugen te laden.
            crate::http::agent_with(|b| b.timeout_connect(Duration::from_secs(10)).timeout_write(Duration::from_secs(1800)).timeout_read(Duration::from_secs(600)))
                .post(&blob)
                .set("Content-Length", &grootte.to_string())
                .send(f)
                .map_err(|e| eigen_err(e, model.bytes))?;
        }
        voortgang("model maken");
        let r = crate::http::agent(Duration::from_secs(600))
            .post(&format!("{}/api/create", base(url)))
            .send_json(json!({ "model": naam, "files": { model.bestand: digest }, "template": template, "system": system, "stream": false }))
            .map_err(|e| eigen_err(e, model.bytes))?;
        let v: Value = r.into_json().map_err(|e| format!("Antwoord van Ollama onleesbaar: {e}"))?;
        if let Some(e) = v["error"].as_str() {
            return Err(format!("Ollama kon het model niet toevoegen: {e}"));
        }
        Ok(())
    })();
    match uitkomst {
        Ok(()) => {
            crate::fastpath_lokaal::vergeet_lijst();
            append_log(paths, "gebruiker", "Eigen AI-model toegevoegd", &format!("{naam} uit {} (controlegetal klopt)", model.bestand))?;
            Ok(naam)
        }
        Err(e) => {
            append_log(paths, "gebruiker", "Eigen AI-model toevoegen mislukt", &format!("{naam}: {e}"))?;
            Err(e)
        }
    }
}

/// Dunky toevoegen vanuit een gekozen bestand (B346). Geen rol (B360): in een ARIA-proef verzon Dunky acties, dus
/// ARNET kiest het nooit zelf; wie het wil proberen, kiest het zelf bij een agent.
pub fn dunky_toevoegen(paths: &Paths, pad: &std::path::Path, voortgang: &mut dyn FnMut(&str)) -> Result<String, String> {
    let url = crate::store::load_settings(paths)?.ollama_url;
    eigen_model_toevoegen(paths, &url, &DUNKY, pad, voortgang)
}

/// The Mule v0.3 toevoegen vanuit een gekozen lokaal GGUF-bestand met SHA-256-controle (B441, vervolg B421).
/// Één brein (B208): een gewoon Ollama-model, geen tweede router of geheugen.
pub fn mule_toevoegen(paths: &Paths, pad: &std::path::Path, voortgang: &mut dyn FnMut(&str)) -> Result<String, String> {
    let url = crate::store::load_settings(paths)?.ollama_url;
    eigen_model_toevoegen(paths, &url, &MULE, pad, voortgang)
}

pub fn delete(paths: &Paths, url: &str, name: &str) -> Result<(), String> {
    let name = check_name(name)?;
    crate::http::agent(Duration::from_secs(30)).delete(&format!("{}/api/delete", base(url))).send_json(json!({ "model": name })).map_err(err)?;
    crate::fastpath_lokaal::vergeet_lijst();
    append_log(paths, "gebruiker", "AI-model verwijderd", &name)
}

/// Geheugen vrijmaken: het model direct uit het geheugen halen.
pub fn unload(url: &str, name: &str) -> Result<(), String> {
    let name = check_name(name)?;
    crate::http::agent(Duration::from_secs(30)).post(&format!("{}/api/generate", base(url))).send_json(json!({ "model": name, "keep_alive": 0 })).map_err(err)?;
    crate::fastpath_lokaal::vergeet_vensters(url);
    Ok(())
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Benchmark {
    pub model: String,
    /// Woorden (tokens) per seconde tijdens het schrijven.
    pub tokens_per_second: f64,
    /// Seconden om het model te laden (0 als het al geladen was).
    pub load_seconds: f64,
    pub total_seconds: f64,
    pub answer: String,
}

pub fn benchmark(paths: &Paths, url: &str, name: &str) -> Result<Benchmark, String> {
    let name = check_name(name)?;
    let _beurt = crate::fastpath_lokaal::beurt();
    let mut body = json!({ "model": name, "prompt": "Noem in één zin drie voordelen van een kleine webwinkel.", "stream": false, "options": { "num_predict": 64 } });
    // Meten zoals ARNET het model echt gebruikt (videokaartbeveiliging).
    if let Some(n) = crate::store::load_settings(paths).ok().and_then(|s| crate::resourcemonitor::gpu_lagen(&s)) {
        body["options"]["num_gpu"] = json!(n);
    }
    let v: Value = crate::http::agent(Duration::from_secs(600)).post(&format!("{}/api/generate", base(url))).send_json(body).map_err(err)?.into_json().map_err(|_| "Ollama gaf een onverwacht antwoord".to_string())?;
    let ns = |k: &str| v[k].as_f64().unwrap_or(0.0) / 1e9;
    let eval = ns("eval_duration");
    let b = Benchmark {
        model: name.clone(),
        tokens_per_second: if eval > 0.0 { (v["eval_count"].as_f64().unwrap_or(0.0) / eval * 10.0).round() / 10.0 } else { 0.0 },
        load_seconds: (ns("load_duration") * 10.0).round() / 10.0,
        total_seconds: (ns("total_duration") * 10.0).round() / 10.0,
        answer: v["response"].as_str().unwrap_or("").trim().to_string(),
    };
    append_log(paths, "gebruiker", "Snelheidstest AI-model", &format!("{name}: {} woorden/s", b.tokens_per_second))?;
    Ok(b)
}

// --- Kostenmodus (AI Connect fase 5) ---

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct PaidUse {
    pub agent: String,
    pub provider: String,
    /// "hoofdmodel" of "reservemodel"
    pub role: String,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Billing {
    /// "gratis" (alleen lokaal), "betaald" (standaard een betaalde aanbieder) of "gemengd"
    pub mode: String,
    pub default_provider: String,
    /// Agents die (ook) een betaalde aanbieder gebruiken.
    pub paid: Vec<PaidUse>,
    pub explanation: String,
}

/// Lokaal = gratis: Ollama, of een eigen adres op deze computer (bijv. LM Studio).
pub fn is_local(provider: &str, settings: &crate::store::Settings) -> bool {
    match provider {
        "ollama" => true,
        "compatibel" => {
            let u = settings.ai_compat_url.to_lowercase();
            u.starts_with("http://localhost") || u.starts_with("http://127.0.0.1")
        }
        _ => false,
    }
}

/// Welke kosten-situatie geldt nu? Er is geen automatische terugval naar betaald: een agent gebruikt
/// alleen de aanbieders die de gebruiker zelf instelde (hoofd- en reservemodel).
pub fn billing(conn: &rusqlite::Connection, settings: &crate::store::Settings) -> Result<Billing, String> {
    let resolve = |p: &str| if p == "standaard" { settings.ai_provider.clone() } else { p.to_string() };
    let mut paid = Vec::new();
    for a in crate::agents::list(conn)? {
        let cfg = crate::agentconfig::get(conn, &a.id)?.config;
        for (role, choice) in std::iter::once(("hoofdmodel", Some(&cfg.model.primary))).chain(std::iter::once(("reservemodel", cfg.model.fallback.as_ref()))) {
            if let Some(c) = choice {
                let p = resolve(&c.provider);
                if !is_local(&p, settings) {
                    paid.push(PaidUse { agent: a.name.clone(), provider: p, role: role.into() });
                }
            }
        }
    }
    let default_local = is_local(&settings.ai_provider, settings);
    let mode = if paid.is_empty() { "gratis" } else if default_local { "gemengd" } else { "betaald" };
    let explanation = match mode {
        "gratis" => "Alle agents gebruiken AI op deze computer: geen AI-rekening. ARNET schakelt nooit vanzelf over op een betaalde aanbieder.".to_string(),
        "gemengd" => format!("Standaard gratis op deze computer, maar {} agent-instelling(en) gebruiken een betaalde aanbieder (kosten per gebruik; bewaak ze met een budget per agent).", paid.len()),
        _ => "De standaard-AI is een betaalde aanbieder: elk gebruik kost geld bij die aanbieder. Stel per agent een budget in.".to_string(),
    };
    Ok(Billing { mode: mode.into(), default_provider: settings.ai_provider.clone(), paid, explanation })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::studio_engine::{Gpu, Hardware};
    use crate::youtube::tests::server;

    fn ok(v: Value) -> (&'static str, Vec<(&'static str, String)>, String) {
        ("200 OK", vec![("Content-Type", "application/json".to_string())], v.to_string())
    }

    fn paths() -> (tempfile::TempDir, Paths) {
        let d = tempfile::tempdir().unwrap();
        let p = Paths { config_dir: d.path().join("c"), data_dir: d.path().join("d") };
        (d, p)
    }

    #[test]
    fn status_met_modellen_en_geladen() {
        let (url, _) = server(vec![
            ok(json!({"version": "0.12.3"})),
            ok(json!({"models": [{"name": "qwen2.5:7b", "size": 4_683_087_332u64, "modified_at": "2026-10-30T10:00:00Z", "details": {"parameter_size": "7.6B", "quantization_level": "Q4_K_M"}}]})),
            ok(json!({"models": [{"name": "qwen2.5:7b", "size": 6_000_000_000u64, "size_vram": 5_000_000_000u64, "expires_at": "2026-10-31T10:05:00Z"}]})),
        ]);
        let s = status(&url);
        assert!(s.running && s.version.as_deref() == Some("0.12.3"));
        assert_eq!((s.models[0].size_mb, s.models[0].parameters.as_str()), (4466, "7.6B"));
        assert_eq!(s.loaded[0].vram_mb, 4768);
        let off = status("http://127.0.0.1:9");
        assert!(!off.running && off.message.contains("niet bereikbaar"));
    }

    #[test]
    fn aanbevelingen_passen_bij_de_hardware() {
        let laptop = Hardware { ram_mb: Some(8_000), free_disk_mb: Some(100_000), ..Hardware::default() };
        let r = recommend(&laptop, &["llama3.2:3b".into()]);
        let fit = |n: &str| r.iter().find(|x| x.name == n).unwrap().fit.clone();
        assert_eq!(fit("qwen2.5:14b"), "te_groot");
        assert_eq!(fit("llama3.2:3b"), "past");
        assert_eq!(fit("gemma3:4b"), "aanrader", "8 GB: het grootste model dat nog ruim past");
        assert_eq!(fit("qwen2.5:7b"), "zwaar");
        assert!(r.iter().find(|x| x.name == "llama3.2:3b").unwrap().installed);
        let gamer = Hardware { ram_mb: Some(32_000), free_disk_mb: Some(500_000), gpus: vec![Gpu { name: "RTX".into(), vendor: "nvidia".into(), vram_mb: Some(12_000) }], ..Hardware::default() };
        assert_eq!(recommend(&gamer, &[]).iter().find(|x| x.fit == "aanrader").unwrap().name, "qwen2.5:14b");
        // B253 (klanttest ARIA-009): met een videokaart geen waarschuwing, zonder wel (ook met veel geheugen).
        assert!(speed_note(&gamer).is_none());
        let apple = Hardware { ram_mb: Some(16_000), unified_memory: true, ..Hardware::default() };
        assert!(speed_note(&apple).is_none());
        let traag = Hardware { ram_mb: Some(64_000), gpus: vec![Gpu { name: "Intel UHD".into(), vendor: "intel".into(), vram_mb: None }], ..Hardware::default() };
        let note = speed_note(&traag).unwrap();
        assert!(note.contains("minuten per antwoord") && note.contains("Snelheidstest") && note.contains("betaald per gebruik"), "{note}");
        // Klanttest ARIA-004: 16 GB zonder videokaart kreeg het 14b-model aangeraden (onwerkbaar traag op de processor).
        let kantoor = Hardware { ram_mb: Some(16_000), free_disk_mb: Some(22_000), ..Hardware::default() };
        let r16 = recommend(&kantoor, &[]);
        assert_eq!(r16.iter().find(|x| x.fit == "aanrader").unwrap().name, "qwen2.5:7b");
        assert_eq!(r16.iter().find(|x| x.name == "qwen2.5:14b").unwrap().fit, "past", "groter blijft kiesbaar, alleen niet aangeraden");
        let mac = Hardware { ram_mb: Some(16_000), free_disk_mb: Some(200_000), unified_memory: true, ..Hardware::default() };
        assert_eq!(usable_mb(&mac), Some(12_000));
        // Weinig schijfruimte: te groot, hoeveel geheugen er ook is.
        let vol = Hardware { ram_mb: Some(64_000), free_disk_mb: Some(3_000), ..Hardware::default() };
        assert_eq!(recommend(&vol, &[]).iter().find(|x| x.name == "qwen2.5:7b").unwrap().fit, "te_groot");
        // Onbekende hardware: niets afraden, wel eerlijk "past" zonder aanrader op basis van gokken.
        assert!(recommend(&Hardware::default(), &[]).iter().all(|x| x.fit == "past" || x.fit == "aanrader"));
        // B221: DeepSeek, Qwen3 en Phi-4 staan in de lijst, maar worden nooit de aanrader voor agents.
        let big = Hardware { ram_mb: Some(128_000), free_disk_mb: Some(900_000), unified_memory: true, ..Hardware::default() };
        let r = recommend(&big, &[]);
        assert!(r.iter().any(|x| x.name == "deepseek-r1:7b") && r.iter().any(|x| x.name == "qwen3:8b") && r.iter().any(|x| x.name == "phi4:14b"));
        assert_eq!(r.iter().find(|x| x.fit == "aanrader").unwrap().name, "gemma3:27b");
        assert!(CATALOG.iter().all(|c| c.2 < c.3), "nodig geheugen is altijd meer dan de download");
    }

    #[test]
    fn downloaden_met_voortgang_en_fouten() {
        let (_d, p) = paths();
        let stream = ["{\"status\":\"pulling manifest\"}", "{\"status\":\"pulling abc\",\"total\":100,\"completed\":40}", "{\"status\":\"pulling abc\",\"total\":100,\"completed\":100}", "{\"status\":\"success\"}"].join("\n");
        let (url, seen) = server(vec![("200 OK", vec![("Content-Type", "application/x-ndjson".to_string())], stream), ("200 OK", vec![], "{\"error\":\"pull model manifest: file does not exist\"}".into())]);
        let mut steps = Vec::new();
        pull(&p, &url, "qwen2.5:7b", &mut |s, c, t| steps.push((s.to_string(), c, t))).unwrap();
        assert_eq!(steps[1], ("pulling abc".to_string(), 40, 100));
        assert!(seen.lock().unwrap()[0].2.contains("\"model\":\"qwen2.5:7b\""));
        assert!(pull(&p, &url, "bestaat-niet", &mut |_, _, _| {}).unwrap_err().contains("does not exist"));
        for bad in ["", "../etc", "a b", "/x", "x;rm"] {
            assert!(check_name(bad).is_err(), "{bad}");
        }
        assert!(crate::store::read_log(&p, 10).unwrap().iter().any(|l| l.action == "AI-model gedownload"));
    }

    #[test]
    fn eigen_model_alleen_met_het_juiste_controlegetal() {
        use sha2::{Digest, Sha256};
        let (d, p) = paths();
        let inhoud = b"nep-gguf voor de test";
        let pad = d.path().join("dunky-test.gguf");
        std::fs::write(&pad, inhoud).unwrap();
        let sha: &'static str = Box::leak(format!("{:x}", Sha256::digest(inhoud)).into_boxed_str());
        let model = EigenModel { naam: "dunky:test", bestand: "dunky-test.gguf", sha256: sha, bytes: inhoud.len() as u64, uitleg: "", download: "", modelfile: DUNKY.modelfile };
        // Verkeerde grootte of verkeerd controlegetal: geweigerd, en er gaat niets naar Ollama (geen server nodig).
        let anders = EigenModel { bytes: 3, ..model };
        assert!(eigen_model_toevoegen(&p, "http://127.0.0.1:9", &anders, &pad, &mut |_| {}).unwrap_err().contains("niet het juiste bestand"));
        let vals = EigenModel { sha256: "00", ..model };
        assert!(eigen_model_toevoegen(&p, "http://127.0.0.1:9", &vals, &pad, &mut |_| {}).unwrap_err().contains("controlegetal klopt niet"));
        assert!(crate::store::read_log(&p, 10).unwrap().iter().any(|l| l.action == "Eigen AI-model geweigerd"));
        // Juist bestand: Ollama kent het nog niet (404), dus eerst het bestand geven, dan het model maken.
        let (url, seen) = server(vec![("404 Not Found", vec![], String::new()), ok(json!({})), ok(json!({"status": "success"}))]);
        let mut stappen = Vec::new();
        assert_eq!(eigen_model_toevoegen(&p, &url, &model, &pad, &mut |s| stappen.push(s.to_string())).unwrap(), "dunky:test");
        assert_eq!(stappen, ["controleren", "aan Ollama geven", "model maken"]);
        let reqs = seen.lock().unwrap();
        assert_eq!((reqs[0].0.as_str(), reqs[0].1.as_str()), ("HEAD", format!("/api/blobs/sha256:{sha}").as_str()));
        assert!(reqs[1].0 == "POST" && reqs[1].2.contains("nep-gguf voor de test"), "het bestand zelf gaat naar Ollama");
        let create = &reqs[2].2;
        assert!(reqs[2].1 == "/api/create" && create.contains("\"model\":\"dunky:test\"") && create.contains(&format!("\"dunky-test.gguf\":\"sha256:{sha}\"")));
        assert!(create.contains("<|im_start|>") && create.contains("You are Qwen"), "gespreksformaat en instructie uit het Modelfile");
        drop(reqs);
        assert!(crate::store::read_log(&p, 10).unwrap().iter().any(|l| l.action == "Eigen AI-model toegevoegd"));
        // Heeft Ollama het bestand al: niet opnieuw sturen.
        let (url, seen) = server(vec![ok(json!({})), ok(json!({"status": "success"}))]);
        eigen_model_toevoegen(&p, &url, &model, &pad, &mut |_| {}).unwrap();
        assert_eq!(seen.lock().unwrap().iter().map(|r| r.1.clone()).collect::<Vec<_>>(), [format!("/api/blobs/sha256:{sha}"), "/api/create".to_string()]);
        // Het echte Dunky-Modelfile is leesbaar, en DUNKY wijst naar het gemeten bestand.
        let (template, system) = modelfile_delen(DUNKY.modelfile).unwrap();
        assert!(template.contains("<|im_start|>assistant") && system.starts_with("You are Qwen"));
        assert_eq!(DUNKY.sha256.len(), 64);
        // Het echte Mule v0.4-Modelfile (B506) is leesbaar en MULE wijst exact naar gguf_q4_k_m_sha256.
        let (mule_tpl, mule_sys) = modelfile_delen(MULE.modelfile).unwrap();
        assert!(mule_tpl.contains("<|im_start|>assistant") && mule_sys.starts_with("You are Qwen"));
        assert_eq!(MULE.sha256.len(), 64);
        assert_eq!(MULE.bytes, 4_683_073_632);
        let verslag: Value = serde_json::from_str(include_str!("../../../tools/mule/trainingsverslag-v0.4.json")).unwrap();
        assert_eq!(verslag["gguf_q4_k_m_sha256"].as_str(), Some(MULE.sha256), "MULE.sha256 moet exact gelijk zijn aan gguf_q4_k_m_sha256");
        // Directe aanroep op mule_toevoegen weigert een bestand met verkeerde grootte voordat Ollama wordt aangeroepen.
        assert!(mule_toevoegen(&p, &pad, &mut |_| {}).unwrap_err().contains("niet het juiste bestand"));
        // De demo-backend kent hetzelfde bestand (CLAUDE.md: mock.ts volgt de kern).
        // Fase 3: mock.ts is opgesplitst; de demo-backend staat nu in lib/mock/ (gedeeld, catalogus, backend).
        let mock = concat!(
            include_str!("../../../apps/command-center/src/lib/mock.ts"),
            include_str!("../../../apps/command-center/src/lib/mock/gedeeld.ts"),
            include_str!("../../../apps/command-center/src/lib/mock/catalogus.ts"),
            include_str!("../../../apps/command-center/src/lib/mock/backend.ts"),
        );
        assert!(mock.contains(DUNKY.sha256) && mock.contains(&format!("naam: \"{}\"", DUNKY.naam)) && mock.contains("bytes: 1_646_572_736") && DUNKY.bytes == 1_646_572_736 && mock.contains(DUNKY.uitleg) && mock.contains(DUNKY.download));
        assert!(modelfile_delen("FROM x").is_err());
    }

    #[test]
    fn eigen_model_fouten_in_gewone_taal_en_rollen_blijven_staan() {
        use sha2::{Digest, Sha256};
        let (d, p) = paths();
        let inhoud = b"nep-gguf voor de rol";
        let pad = d.path().join("dunky-test.gguf");
        std::fs::write(&pad, inhoud).unwrap();
        let sha: &'static str = Box::leak(format!("{:x}", Sha256::digest(inhoud)).into_boxed_str());
        let model = EigenModel { naam: "dunky:test", bestand: "dunky-test.gguf", sha256: sha, bytes: inhoud.len() as u64, uitleg: "", download: "", modelfile: DUNKY.modelfile };
        let leeg = || -> (&'static str, Vec<(&'static str, String)>, String) { ("404 Not Found", vec![], String::new()) };
        // Oude Ollama zonder /api/create met bestanden: geen "onbekende modelnaam", maar "werk Ollama bij".
        let (url, _) = server(vec![ok(json!({})), ("404 Not Found", vec![], "{\"error\":\"not found\"}".into())]);
        assert!(eigen_model_toevoegen(&p, &url, &model, &pad, &mut |_| {}).unwrap_err().contains("Werk Ollama bij"));
        // Ollama weigert (bijv. schijf vol), ook als het antwoord 200 is met een foutmelding erin.
        let (url, _) = server(vec![leeg(), ("500 Internal Server Error", vec![], "{\"error\":\"no space left on device\"}".into())]);
        let e = eigen_model_toevoegen(&p, &url, &model, &pad, &mut |_| {}).unwrap_err();
        assert!(e.contains("foutcode 500") && e.contains("no space left") && e.contains("schijfruimte"), "{e}");
        let (url, _) = server(vec![ok(json!({})), ok(json!({"error": "unsupported architecture"}))]);
        assert!(eigen_model_toevoegen(&p, &url, &model, &pad, &mut |_| {}).unwrap_err().contains("unsupported architecture"));
        let log = crate::store::read_log(&p, 50).unwrap();
        assert!(log.iter().filter(|l| l.action == "Eigen AI-model toevoegen mislukt").count() == 3 && log.iter().any(|l| l.action == "Eigen AI-model toevoegen"));
        // Toevoegen raakt de rollen niet (B360).
        let mut s = crate::store::load_settings(&p).unwrap();
        let (url, _) = server(vec![ok(json!({})), ok(json!({"status": "success"}))]);
        s.ollama_url = url;
        s.ai_rol_klein = "qwen2.5:1.5b".into();
        crate::store::save_settings(&p, &s).unwrap();
        assert_eq!(eigen_model_toevoegen(&p, &crate::store::load_settings(&p).unwrap().ollama_url, &model, &pad, &mut |_| {}).unwrap(), "dunky:test");
        assert_eq!(crate::store::load_settings(&p).unwrap().ai_rol_klein, "qwen2.5:1.5b");
    }

    #[test]
    fn verwijderen_vrijmaken_en_snelheidstest() {
        let (_d, p) = paths();
        let (url, seen) = server(vec![
            ok(json!({})),
            ok(json!({"done": true})),
            ok(json!({"response": " Lage kosten. ", "eval_count": 50, "eval_duration": 2_000_000_000u64, "load_duration": 1_500_000_000u64, "total_duration": 4_000_000_000u64})),
        ]);
        delete(&p, &url, "llama3.2:3b").unwrap();
        unload(&url, "llama3.2:3b").unwrap();
        let b = benchmark(&p, &url, "llama3.2:3b").unwrap();
        assert_eq!((b.tokens_per_second, b.load_seconds, b.answer.as_str()), (25.0, 1.5, "Lage kosten."));
        let reqs = seen.lock().unwrap();
        assert!(reqs[0].0 == "DELETE" && reqs[1].2.contains("\"keep_alive\":0"));
    }

    #[test]
    fn kostenmodus_gratis_gemengd_betaald() {
        let conn = crate::db::open_in_memory().unwrap();
        let mut s = crate::store::Settings::default();
        assert_eq!(billing(&conn, &s).unwrap().mode, "gratis", "standaard: Ollama, gratis");
        s.ai_provider = "compatibel".into();
        s.ai_compat_url = "http://localhost:1234/v1".into();
        assert_eq!(billing(&conn, &s).unwrap().mode, "gratis", "LM Studio op deze computer is ook gratis");
        s.ai_provider = "ollama".into();
        let d = tempfile::tempdir().unwrap();
        let p = Paths { config_dir: d.path().join("c"), data_dir: d.path().join("d") };
        let mut cfg = crate::agentconfig::get(&conn, "marketing").unwrap().config;
        cfg.model.fallback = Some(crate::agentconfig::ModelChoice { provider: "anthropic".into(), model: String::new() });
        crate::agentconfig::save(&conn, &p, "marketing", &cfg, "gebruiker", "reserve").unwrap();
        let b = billing(&conn, &s).unwrap();
        assert_eq!((b.mode.as_str(), b.paid.len()), ("gemengd", 1));
        assert_eq!((b.paid[0].agent.as_str(), b.paid[0].provider.as_str(), b.paid[0].role.as_str()), ("Marketing", "anthropic", "reservemodel"));
        s.ai_provider = "openai".into();
        assert_eq!(billing(&conn, &s).unwrap().mode, "betaald");
    }
}
