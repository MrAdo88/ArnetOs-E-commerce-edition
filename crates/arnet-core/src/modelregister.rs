//! Modelregister (B208, masterprompt hoofdstuk 25): welke AI-aanbieders kan ARNET **nu echt** gebruiken?
//!
//! Probleem dat dit oplost: een agent kon een AI toegewezen krijgen (bijvoorbeeld Gemini) terwijl de
//! gebruiker die AI nooit had gekoppeld. De taak mislukte dan pas tijdens het uitvoeren.
//!
//! Regels:
//! - Eén register voor de hele kern (app en `arnet-agentd` delen de database): tabel
//!   `ai_provider_status` (schema V61). Geen tweede beheer van aanbieders: sleutels blijven in
//!   `secrets.rs`, aanroepen in `ai.rs`, de keuze per agent in `agentconfig.rs`.
//! - **Voorcontrole** (`preflight`) draait centraal vóór elke AI-aanroep van een agent
//!   (`agentconfig::run_metered_format`), niet per agent apart. Die controle kost niets en doet in het
//!   gewone geval geen enkel netwerkverzoek: ze kijkt of de sleutel er is en wat er het laatst bekend was.
//! - Een AI die niet gekoppeld is, waarvan de sleutel is geweigerd of waarvan het tegoed op is, wordt
//!   **niet** aangeroepen en ook niet telkens opnieuw geprobeerd.
//! - Er wordt hier **nooit** vanzelf naar een betaalde AI gewisseld: de bestaande regel
//!   ("Betaalde AI mag het overnemen", B78) en de budgetten blijven de baas.
//! - **Automatisch toewijzen (fase 2):** is geen enkele keuze van een agent bruikbaar, dan zoekt
//!   `takeover` voor die ene taak een gekoppelde AI die wél werkt (`replacement`). Gratis (Ollama op de
//!   eigen computer) mag altijd, en ook de AI die de gebruiker zelf bij Instellingen koos (B215). Een
//!   andere betaalde AI alleen als de gebruiker bij die agent "Betaalde AI mag het overnemen" heeft
//!   aangezet. Loopt er een geldbudget met een prijs per model, dan neemt geen betaalde AI het over. De opgeslagen
//!   keuze van de agent verandert daarbij **niet**: werkt die weer, dan wordt die weer gebruikt.
//!   Opgeslagen keuzes omzetten doet alleen de gebruiker (`agentbeheer::repair_assignments`).
//! - `verify` test een verbinding gratis (alleen de lijst met modellen ophalen, geen tekst laten schrijven).

use rusqlite::{params, Connection, OptionalExtension};
use serde::Serialize;

use crate::agentconfig::{self, AgentConfig, ModelChoice};
use crate::ai::{self, Endpoints};
use crate::store::{self, Settings};

/// De toestanden uit de masterprompt (25.2). Alleen `Available` mag een taak uitvoeren.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Status {
    Available,
    Unverified,
    Unconfigured,
    Offline,
    AuthFailed,
    QuotaExceeded,
    BudgetBlocked,
    CapabilityMismatch,
    Disabled,
}

impl Status {
    pub fn as_str(self) -> &'static str {
        match self {
            Status::Available => "AVAILABLE",
            Status::Unverified => "UNVERIFIED",
            Status::Unconfigured => "UNCONFIGURED",
            Status::Offline => "OFFLINE",
            Status::AuthFailed => "AUTH_FAILED",
            Status::QuotaExceeded => "QUOTA_EXCEEDED",
            Status::BudgetBlocked => "BUDGET_BLOCKED",
            Status::CapabilityMismatch => "CAPABILITY_MISMATCH",
            Status::Disabled => "DISABLED",
        }
    }

    fn parse(s: &str) -> Status {
        match s {
            "AVAILABLE" => Status::Available,
            "UNCONFIGURED" => Status::Unconfigured,
            "OFFLINE" => Status::Offline,
            "AUTH_FAILED" => Status::AuthFailed,
            "QUOTA_EXCEEDED" => Status::QuotaExceeded,
            "BUDGET_BLOCKED" => Status::BudgetBlocked,
            "CAPABILITY_MISMATCH" => Status::CapabilityMismatch,
            "DISABLED" => Status::Disabled,
            _ => Status::Unverified,
        }
    }
}

/// Zo lang telt een geweigerde sleutel als "nog steeds geweigerd" zonder het opnieuw te proberen.
/// Daarna mag één nieuwe poging; een nieuwe sleutel opslaan wist de toestand meteen (`forget`).
const AUTH_BLOCK_MINUTES: i64 = 10;
/// "Te veel verzoeken of tegoed op": kort wachten, want een snelheidslimiet herstelt vanzelf.
const QUOTA_BLOCK_MINUTES: i64 = 2;
/// Zo lang vertrouwt de voorcontrole een opgehaalde lijst met modellen.
const MODEL_LIST_MINUTES: i64 = 60;

/// Wat het register van één aanbieder weet.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Entry {
    pub provider: String,
    pub label: String,
    pub status: Status,
    /// Uitleg in gewone taal (zonder sleutels).
    pub message: String,
    /// Modellen waar het account toegang toe heeft, zoals de aanbieder ze zelf meldde.
    pub models: Vec<String>,
    /// Leeg = nog nooit gecontroleerd.
    pub checked_at: String,
}

/// Aanbieders die een agent kan krijgen, zonder "standaard" (verwijst naar Instellingen) en zonder
/// ARNET LLM (eigen, gecontroleerde lokale route: `agentconfig::generate_native_task`).
pub const PROVIDERS: [&str; 10] = ["ollama", "openai", "anthropic", "gemini", "mistral", "openrouter", "groq", "deepseek", "xai", "compatibel"];

pub fn label(provider: &str) -> String {
    match provider {
        "ollama" => "Ollama".into(),
        "openai" => "OpenAI".into(),
        "anthropic" => "Claude".into(),
        p => ai::compatible(p).map(|(_, l, ..)| l.to_string()).unwrap_or_else(|| p.to_string()),
    }
}

/// Naam van de sleutel in de keyring; `None` = deze aanbieder heeft geen sleutel nodig.
fn secret_name(provider: &str) -> Option<&'static str> {
    match provider {
        "openai" => Some("openai_api_key"),
        "anthropic" => Some("anthropic_api_key"),
        "compatibel" => None,
        p => ai::compatible(p).map(|(_, _, _, s)| s),
    }
}

#[cfg(test)]
std::thread_local! {
    /// Alleen tests: welke sleutels "in de keyring staan". `None` = onbekend (zie `key_present`).
    pub(crate) static TEST_KEYS: std::cell::RefCell<Option<Vec<&'static str>>> = const { std::cell::RefCell::new(None) };
}

/// In tests wordt de echte keyring nooit geraakt: zonder `Keys::set` is het antwoord "onbekend", op elk
/// systeem. Anders hangt een test af van de computer waar hij draait: op Windows en macOS werkt de
/// keyring en zegt die "geen sleutel", op een Linux-bouwmachine is er geen keyring (0.24.16 faalde
/// daardoor op Windows en macOS met vier bestaande tests die een nagebootste OpenAI gebruiken).
#[cfg(test)]
fn key_present(name: &str) -> Result<bool, String> {
    match TEST_KEYS.with(|k| k.borrow().clone()) {
        Some(keys) => Ok(keys.contains(&name)),
        None => Err("test zonder ingestelde sleutels".into()),
    }
}

#[cfg(not(test))]
fn key_present(name: &str) -> Result<bool, String> {
    crate::secrets::get(name).map(|k| k.is_some())
}

/// Ontbreekt de koppeling? Geeft dan de uitleg. Kan de keyring niet gelezen worden, dan weten we het
/// niet en blokkeren we niet: de echte aanroep meldt dan zelf wat er mis is.
fn unconfigured(settings: &Settings, provider: &str) -> Option<String> {
    let l = label(provider);
    if provider == "compatibel" {
        return settings.ai_compat_url.trim().is_empty().then(|| "Eigen AI-adres is niet ingevuld en wordt daarom niet gebruikt (Instellingen → AI)".to_string());
    }
    match key_present(secret_name(provider)?) {
        Ok(false) => Some(format!("Geen {l} API-sleutel ingesteld: {l} is niet gekoppeld en wordt daarom niet gebruikt (Instellingen → AI)")),
        _ => None,
    }
}

fn err(e: rusqlite::Error) -> String {
    format!("Database: {e}")
}

struct Row {
    status: Status,
    message: String,
    models: Vec<String>,
    checked_at: String,
}

/// Het adres waar de toestand bij hoort. Ollama en een eigen AI-adres kan de gebruiker wijzigen: wat
/// over het oude adres bekend was, zegt niets over het nieuwe.
fn endpoint<'a>(settings: &'a Settings, provider: &str) -> &'a str {
    match provider {
        "ollama" => settings.ollama_url.trim(),
        "compatibel" => settings.ai_compat_url.trim(),
        _ => "",
    }
}

fn stored(conn: &Connection, settings: &Settings, provider: &str) -> Result<Option<Row>, String> {
    conn.query_row("SELECT status, message, models, checked_at FROM ai_provider_status WHERE provider = ?1 AND endpoint = ?2", [provider, endpoint(settings, provider)], |r| {
        Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?, r.get::<_, String>(3)?))
    })
    .optional()
    .map_err(err)
    .map(|row| row.map(|(s, message, models, checked_at)| Row { status: Status::parse(&s), message, models: serde_json::from_str(&models).unwrap_or_default(), checked_at }))
}

/// Toestand vastleggen. `models: None` laat een eerder opgehaalde lijst staan. Eén atomaire
/// opdracht, dus veilig als de app en de agent-runtime tegelijk schrijven.
pub fn record(conn: &Connection, settings: &Settings, provider: &str, status: Status, message: &str, models: Option<&[String]>) -> Result<(), String> {
    let json = models.map(|m| serde_json::to_string(m).unwrap_or_else(|_| "[]".into()));
    conn.execute(
        "INSERT INTO ai_provider_status (provider, status, message, models, checked_at, endpoint) VALUES (?1, ?2, ?3, COALESCE(?4, '[]'), ?5, ?6) \
         ON CONFLICT(provider) DO UPDATE SET status = ?2, message = ?3, \
         models = CASE WHEN ?4 IS NOT NULL THEN ?4 WHEN endpoint = ?6 THEN models ELSE '[]' END, checked_at = ?5, endpoint = ?6",
        params![provider, status.as_str(), message, json, store::now(), endpoint(settings, provider)],
    )
    .map_err(err)?;
    Ok(())
}

/// Uitkomst van een live Ollama-controle (scherm) in het register zetten, zodat daar geen oude
/// "niet bereikbaar" blijft staan. Een door de gebruiker uitgezette Ollama blijft uit. Een lege
/// modellijst (bijv. omdat die te traag laadde) overschrijft de eerder opgehaalde lijst niet.
pub fn record_ollama_check(conn: &Connection, settings: &Settings, ok: bool, message: &str, models: &[String]) -> Result<(), String> {
    if stored(conn, settings, "ollama")?.is_some_and(|r| r.status == Status::Disabled) {
        return Ok(());
    }
    let status = if ok { Status::Available } else { Status::Offline };
    record(conn, settings, "ollama", status, message, (!models.is_empty()).then_some(models))
}

/// Vergeten wat er bekend was (na het opslaan of verwijderen van een sleutel): de volgende taak of
/// verbindingstest bepaalt de toestand opnieuw.
pub fn forget(conn: &Connection, provider: &str) -> Result<(), String> {
    conn.execute("DELETE FROM ai_provider_status WHERE provider = ?1", [provider]).map_err(err)?;
    Ok(())
}

/// Bij welke aanbieder hoort deze sleutel? (Voor `forget` na het wijzigen van een sleutel.)
pub fn provider_for_secret(secret: &str) -> Option<&'static str> {
    PROVIDERS.iter().copied().find(|p| secret_name(p) == Some(secret) || (*p == "compatibel" && secret == "compatibel_api_key"))
}

/// Een foutmelding van `ai.rs` of `ollama_beheer.rs` indelen. `None` = zegt niets over de koppeling
/// (bijvoorbeeld een model dat een leeg antwoord gaf).
pub fn classify(error: &str) -> Option<Status> {
    if error.contains("weigert de API-sleutel") {
        Some(Status::AuthFailed)
    } else if error.contains("te veel verzoeken of tegoed op") {
        Some(Status::QuotaExceeded)
    } else if error.contains("API-sleutel ingesteld") || error.contains("Vul eerst") {
        Some(Status::Unconfigured)
    } else if error.contains("niet bereikbaar") {
        Some(Status::Offline)
    } else {
        None
    }
}

/// Leren van een echte aanroep: een fout die iets over de koppeling zegt wordt onthouden, en een
/// gelukte aanroep wist een eerdere storing. Schrijft alleen als er iets verandert.
pub fn learn(conn: &Connection, settings: &Settings, provider: &str, outcome: Result<(), &str>) {
    if !PROVIDERS.contains(&provider) {
        return;
    }
    let _ = match outcome {
        Err(e) => match classify(e) {
            Some(status) => record(conn, settings, provider, status, e, None),
            None => Ok(()),
        },
        Ok(()) => match stored(conn, settings, provider) {
            Ok(Some(row)) if row.status == Status::Available => Ok(()),
            _ => record(conn, settings, provider, Status::Available, "Laatste aanroep gelukt", None),
        },
    };
}

fn fresh(checked_at: &str, minutes: i64) -> bool {
    checked_at >= store::minutes_ago(minutes).as_str()
}

/// Staat `model` in de lijst van de aanbieder? Ruim vergelijken: aanbieders geven ook namen met een
/// datum of versie erachter (`claude-sonnet-5-5-20260901`) of met `:latest`.
fn listed(models: &[String], model: &str) -> bool {
    let m = model.trim().trim_start_matches("models/");
    models.iter().any(|id| {
        let id = id.trim_start_matches("models/");
        id == m || id.strip_prefix(m).is_some_and(|rest| rest.starts_with('-') || rest.starts_with(':')) || m.strip_prefix(id).is_some_and(|rest| rest.starts_with('-') || rest.starts_with(':'))
    })
}

/// Kan dit model wel tekst schrijven voor een agent? (Fase 4, verplichte test 6.) ARNET-agents
/// gebruiken geen "tool calling" van de AI-dienst: ze sturen gereedschap aan met tekst en JSON die de
/// kern zelf controleert. Wat een model daarvoor moet kunnen is dus: tekst schrijven. Een model dat
/// alleen zoekt (embedding), spraak maakt of verstaat, of beelden maakt, kan dat niet en krijgt nooit
/// een agenttaak. Alleen namen die daar onmiskenbaar op wijzen; bij twijfel mag het model.
pub fn unfit(model: &str) -> Option<String> {
    let m = model.to_lowercase();
    let kind = if crate::modelkeuze::is_embedding(&m) || m.contains("rerank") {
        "is een zoekmodel (embedding)"
    } else if m.contains("whisper") || m.contains("transcribe") || m.starts_with("tts") || m.contains("-tts") {
        "is een spraakmodel"
    } else if m.contains("dall-e") || m.contains("imagen") || m.contains("gpt-image") || m.contains("stable-diffusion") || m.starts_with("flux") {
        "maakt alleen beelden"
    } else if m.contains("moderation") {
        "controleert alleen tekst"
    } else {
        return None;
    };
    Some(format!("Het model \"{model}\" {kind} en kan geen taken voor een agent uitvoeren. Kies een taalmodel bij Agents → Instellingen → Intelligentie"))
}

/// Mag deze aanbieder met dit model nu een taak krijgen? `None` = ja; anders de reden.
fn blocked(conn: &Connection, settings: &Settings, provider: &str, model: &str) -> Option<String> {
    if !PROVIDERS.contains(&provider) {
        return None;
    }
    // B230: "alleen gratis AI op deze computer": een andere dienst krijgt de taak niet en neemt ook niet over.
    if settings.ai_local_only && provider != "ollama" {
        return Some(ai::local_only_refusal(provider));
    }
    if let Some(reason) = unfit(model) {
        return Some(reason);
    }
    if let Some(reason) = unconfigured(settings, provider) {
        let _ = record(conn, settings, provider, Status::Unconfigured, &reason, None);
        return Some(reason);
    }
    let row = stored(conn, settings, provider).ok().flatten()?;
    let l = label(provider);
    match row.status {
        Status::Disabled => Some(format!("{l} is door jou uitgezet en wordt niet gebruikt")),
        Status::AuthFailed if fresh(&row.checked_at, AUTH_BLOCK_MINUTES) => Some(format!("{l} weigert de API-sleutel (kort geleden gecontroleerd): niet opnieuw geprobeerd. Vul een geldige sleutel in bij Instellingen → AI")),
        Status::QuotaExceeded if fresh(&row.checked_at, QUOTA_BLOCK_MINUTES) => Some(format!("{l}: te veel verzoeken of tegoed op (kort geleden): niet opnieuw geprobeerd. Wacht even of vul je tegoed aan")),
        // Ollama draait op de eigen computer: opnieuw kijken is gratis en snel. Nog steeds uit = niet sturen.
        Status::Offline if provider == "ollama" => {
            let st = crate::ollama_beheer::status(&settings.ollama_url);
            if st.running {
                let _ = record(conn, settings, provider, Status::Available, "Ollama draait weer", None);
                None
            } else {
                let _ = record(conn, settings, provider, Status::Offline, &st.message, None);
                Some(st.message)
            }
        }
        // Een lijst van de aanbieder zelf, kort geleden opgehaald: een model dat er niet in staat is
        // niet beschikbaar voor dit account.
        Status::Available if unknown_model(&row, provider, model) => {
            Some(format!("{l} kent het model \"{model}\" niet voor jouw account. Kies een model uit de lijst bij Agents → Instellingen → Intelligentie"))
        }
        _ => None,
    }
}

/// Voorcontrole voor één taak: per keuze van de agent (lokaal eerst, hoofd-AI, reservemodel; zelfde
/// volgorde als `agentconfig::choices`) `None` als die gebruikt mag worden, anders de reden.
pub fn preflight(conn: &Connection, settings: &Settings, cfg: &AgentConfig) -> Vec<Option<String>> {
    agentconfig::choices(&cfg.model)
        .map(|choice| {
            let (provider, model) = agentconfig::resolve(settings, choice);
            blocked(conn, settings, provider, model)
        })
        .collect()
}

/// Begin van de melding als er helemaal geen AI gekoppeld is. ARIA herkent hieraan dat de
/// gebruiker nog moet beginnen met instellen en legt dan uit hoe, in plaats van een foutregel te tonen.
pub const NO_AI: &str = "Er is nog geen AI gekoppeld";

/// Als geen enkele keuze bruikbaar is: zeggen wat er wél gekoppeld is, zodat de gebruiker weet wat te doen.
/// Ollama telt alleen mee als het echt is gezien: zonder sleutel is niet te weten of het geïnstalleerd is.
pub fn hint(conn: &Connection, settings: &Settings) -> String {
    let usable: Vec<String> = overview(conn, settings).into_iter().filter(|e| e.status == Status::Available || (e.status == Status::Unverified && e.provider != "ollama")).map(|e| e.label).collect();
    if usable.is_empty() {
        format!("{NO_AI}: koppel er een bij Instellingen → AI (Ollama op je eigen computer is gratis).")
    } else {
        format!("Wel gekoppeld: {}. Kies die bij Agents → Instellingen → Intelligentie.", usable.join(", "))
    }
}

/// Een AI die het werk kan overnemen (fase 2).
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Replacement {
    /// Wat er bij de agent wordt ingevuld ("standaard" = de AI uit Instellingen).
    pub choice: ModelChoice,
    /// De echte aanbieder en het model daarachter.
    pub provider: String,
    pub model: String,
    pub label: String,
    /// Kost geld (alles behalve Ollama op de eigen computer).
    pub paid: bool,
    /// Is dit de AI die de gebruiker zelf bij Instellingen koos?
    pub is_default: bool,
}

/// Een blijvend probleem met een toewijzing: de dienst is niet gekoppeld, door de gebruiker uitgezet,
/// of kent het model niet. Een tijdelijke storing (tegoed even op, Ollama even uit) telt hier niet:
/// daarvoor wordt een opgeslagen keuze niet omgezet. Doet geen netwerkverzoek.
pub fn durable_problem(conn: &Connection, settings: &Settings, provider: &str, model: &str) -> Option<String> {
    if !PROVIDERS.contains(&provider) {
        return None;
    }
    if let Some(reason) = unconfigured(settings, provider) {
        return Some(reason);
    }
    if let Some(reason) = unfit(model) {
        return Some(reason);
    }
    let row = stored(conn, settings, provider).ok().flatten()?;
    match row.status {
        Status::Disabled => Some(format!("{} is door jou uitgezet", label(provider))),
        Status::Available if unknown_model(&row, provider, model) => Some(format!("{} kent het model \"{model}\" niet voor jouw account", label(provider))),
        _ => None,
    }
}

/// Zegt een verse lijst van de aanbieder zelf dat dit model er niet is?
fn unknown_model(row: &Row, provider: &str, model: &str) -> bool {
    provider != "ollama" && !model.is_empty() && model != "auto" && !row.models.is_empty() && row.models.len() < 100 && fresh(&row.checked_at, MODEL_LIST_MINUTES) && !listed(&row.models, model)
}

/// Kan deze aanbieder met dit model nu meteen een taak aan? Strenger dan `blocked`: er moet ook een
/// model bekend zijn, en Ollama moet echt draaien met een model erop (gratis en snel om te kijken).
fn ready(conn: &Connection, settings: &Settings, provider: &str, model: &str) -> bool {
    if !PROVIDERS.contains(&provider) || blocked(conn, settings, provider, model).is_some() {
        return false;
    }
    if provider != "ollama" {
        return !model.is_empty();
    }
    let st = crate::ollama_beheer::status(&settings.ollama_url);
    let names: Vec<String> = st.models.iter().map(|m| m.name.clone()).filter(|n| !crate::modelkeuze::is_embedding(n)).collect();
    let _ = record(conn, settings, provider, if st.running { Status::Available } else { Status::Offline }, &st.message, Some(&names));
    // B360: "auto" kiest geen eigen proefmodel (Dunky); alleen dat op de computer = niet klaar voor "auto".
    st.running && if model.is_empty() || model == "auto" { names.iter().any(|n| !crate::modelkeuze::eigen_proefmodel(n)) } else { listed(&names, model) }
}

/// B247 (Harness 2.0): gemeten reactietijd (mediaan ms) en gemiddelde kosten per aanroep uit `ai_usage`.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ModelMetrics {
    pub provider: String,
    pub model: String,
    pub calls: usize,
    pub p50_ms: i64,
    pub avg_cost_millicents: Option<i64>,
}

/// Gemeten reactietijd en kosten van de laatste 50 aanroepen voor `(provider, model)` met bekende duur.
pub fn model_metrics(conn: &Connection, provider: &str, model: &str) -> Result<Option<ModelMetrics>, String> {
    let mut stmt = conn
        .prepare("SELECT duration_ms, cost_millicents FROM ai_usage WHERE provider = ?1 AND model = ?2 AND duration_ms IS NOT NULL ORDER BY id DESC LIMIT 50")
        .map_err(err)?;
    let rows: Vec<(i64, Option<i64>)> = stmt
        .query_map(params![provider, model], |r| Ok((r.get(0)?, r.get(1)?)))
        .map_err(err)?
        .collect::<Result<_, _>>()
        .map_err(err)?;
    if rows.is_empty() {
        return Ok(None);
    }
    let mut ms: Vec<i64> = rows.iter().map(|r| r.0.max(0)).collect();
    ms.sort_unstable();
    let rank = (50 * ms.len()).div_ceil(100).max(1);
    let p50_ms = ms[rank - 1];
    let avg_cost_millicents = if agentconfig::free_provider(provider) {
        Some(0)
    } else if rows.iter().all(|r| r.1.is_some()) {
        let sum: i128 = rows.iter().filter_map(|r| r.1).map(i128::from).sum();
        Some((sum / rows.len() as i128) as i64)
    } else {
        None
    };
    Ok(Some(ModelMetrics { provider: provider.into(), model: model.into(), calls: rows.len(), p50_ms, avg_cost_millicents }))
}

/// Gemeten mediaan-reactietijd per lokaal Ollama-model (voor `modelkeuze::kies_met_statistiek`).
pub fn ollama_latencies(conn: &Connection) -> Result<std::collections::BTreeMap<String, i64>, String> {
    let mut stmt = conn
        .prepare("SELECT DISTINCT model FROM ai_usage WHERE provider = 'ollama' AND duration_ms IS NOT NULL")
        .map_err(err)?;
    let models: Vec<String> = stmt.query_map([], |r| r.get(0)).map_err(err)?.collect::<Result<_, _>>().map_err(err)?;
    let mut out = std::collections::BTreeMap::new();
    for m in models {
        if let Some(metrics) = model_metrics(conn, "ollama", &m)? {
            out.insert(m, metrics.p50_ms);
        }
    }
    Ok(out)
}

/// B247 (Harness 2.0): rangschik alternatieven op echt gemeten gemiddelde kosten (laagst eerst),
/// daarna gemeten mediaan-reactietijd (snelst eerst), met behoud van de vaste volgorde bij gelijke stand.
pub fn rank_by_metrics(conn: &Connection, candidates: Vec<Replacement>) -> Vec<Replacement> {
    let mut ranked: Vec<(usize, i64, i64, Replacement)> = candidates
        .into_iter()
        .enumerate()
        .map(|(idx, r)| {
            let metrics = model_metrics(conn, &r.provider, &r.model).ok().flatten();
            let cost_key = metrics.as_ref().and_then(|x| x.avg_cost_millicents).unwrap_or(i64::MAX);
            let lat_key = metrics.as_ref().map(|x| x.p50_ms).unwrap_or(i64::MAX);
            (idx, cost_key, lat_key, r)
        })
        .collect();
    ranked.sort_by(|a, b| a.1.cmp(&b.1).then(a.2.cmp(&b.2)).then(a.0.cmp(&b.0)));
    ranked.into_iter().map(|(_, _, _, r)| r).collect()
}

/// De beste gekoppelde AI die nu werkt, in vaste volgorde:
/// 1. de AI die de gebruiker zelf bij Instellingen koos;
/// 2. Ollama op de eigen computer (gratis; kiest per taak zelf een passend model);
/// 3. een andere gekoppelde dienst waarvoor ARNET een standaardmodel kent, gerangschikt op gemeten
///    gemiddelde kosten (goedkoopst eerst) en daarna gemeten mediaan-reactietijd (snelst eerst, B247).
///
/// `allow` beslist per kandidaat of die mag (de geldregel van de aanroeper) en wordt gevraagd
/// vóórdat er iets wordt gecontroleerd. ARNET kiest nooit zelf een model bij een betaalde dienst
/// waar de gebruiker er geen koos: het is niet aan ARNET om te bepalen welk model jij betaalt.
pub fn replacement(conn: &Connection, settings: &Settings, allow: impl Fn(&Replacement) -> bool) -> Option<Replacement> {
    let make = |choice: ModelChoice, is_default: bool| {
        let (provider, model) = agentconfig::resolve(settings, &choice);
        let model = if model.is_empty() { ai::default_model(provider).unwrap_or_default() } else { model };
        Replacement { provider: provider.to_string(), model: model.to_string(), label: label(provider), paid: !agentconfig::free_provider(provider), is_default, choice }
    };
    let own = |provider: &str, model: &str| ModelChoice { provider: provider.into(), model: model.into() };
    let mut candidates = vec![make(own("standaard", ""), true)];
    if settings.ai_provider != "ollama" {
        candidates.push(make(own("ollama", "auto"), false));
    }
    let other_paid: Vec<Replacement> = PROVIDERS
        .iter()
        .filter(|p| **p != "ollama" && **p != settings.ai_provider)
        .filter_map(|p| ai::default_model(p).map(|m| make(own(p, m), false)))
        .collect();
    candidates.extend(rank_by_metrics(conn, other_paid));
    candidates.into_iter().find(|c| allow(c) && ready(conn, settings, &c.provider, &c.model))
}

/// De laatste overname voor een agent: welke AI nu echt voor hem werkt, en waarom (B226).
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Takeover {
    /// De AI die de agent zelf heeft (en die niet werkte).
    pub from_label: String,
    /// De AI die het werk deed.
    pub to_label: String,
    pub reason: String,
    pub at: String,
}

/// Vastleggen dat `to_label` een taak van deze agent heeft overgenomen. Eén regel per agent.
pub fn note_takeover(conn: &Connection, agent_id: &str, from_label: &str, to_label: &str, reason: &str) {
    let _ = conn.execute(
        "INSERT INTO ai_takeovers (agent_id, from_label, to_label, reason, at) VALUES (?1, ?2, ?3, ?4, ?5) \
         ON CONFLICT(agent_id) DO UPDATE SET from_label = ?2, to_label = ?3, reason = ?4, at = ?5",
        params![agent_id, from_label, to_label, reason.chars().take(300).collect::<String>(), store::now()],
    );
}

/// De eigen keuze van de agent werkt weer: er is geen overname meer.
pub fn clear_takeover(conn: &Connection, agent_id: &str) {
    let _ = conn.execute("DELETE FROM ai_takeovers WHERE agent_id = ?1", [agent_id]);
}

/// B230 (Harness 2.0): welk model een agent het laatst gebruikte en waarom. Blijft bewaard na een
/// herstart, zodat ARIA en het scherm kunnen uitleggen waarom dit model werd gekozen.
#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct ModelChoiceNote {
    pub provider: String,
    pub model: String,
    pub reason: String,
    pub at: String,
}

pub fn note_choice(conn: &Connection, agent_id: &str, provider: &str, model: &str, reason: &str) {
    let _ = conn.execute(
        "INSERT INTO ai_model_choices (agent_id, provider, model, reason, at) VALUES (?1, ?2, ?3, ?4, ?5) \
         ON CONFLICT(agent_id) DO UPDATE SET provider = ?2, model = ?3, reason = ?4, at = ?5",
        params![agent_id, provider, model, reason.chars().take(300).collect::<String>(), store::now()],
    );
}

pub fn last_choice(conn: &Connection, agent_id: &str) -> Result<Option<ModelChoiceNote>, String> {
    conn.query_row("SELECT provider, model, reason, at FROM ai_model_choices WHERE agent_id = ?1", [agent_id], |r| {
        Ok(ModelChoiceNote { provider: r.get(0)?, model: r.get(1)?, reason: r.get(2)?, at: r.get(3)? })
    })
    .optional()
    .map_err(err)
}

pub fn last_takeover(conn: &Connection, agent_id: &str) -> Result<Option<Takeover>, String> {
    conn.query_row("SELECT from_label, to_label, reason, at FROM ai_takeovers WHERE agent_id = ?1", [agent_id], |r| {
        Ok(Takeover { from_label: r.get(0)?, to_label: r.get(1)?, reason: r.get(2)?, at: r.get(3)? })
    })
    .optional()
    .map_err(err)
}

/// Voor één taak: is geen enkele eigen keuze van de agent bruikbaar, geef dan dezelfde instellingen
/// met een AI die wél werkt, plus de naam daarvan. `None` = de agent kan (nog) met zijn eigen keuze
/// werken, of er is niets dat mag overnemen. Slaat niets op: de keuze van de gebruiker blijft staan.
///
/// Geld (keuze van de founder, B215): de AI uit Instellingen mag altijd overnemen, ook als die betaald
/// is; een andere betaalde dienst alleen met het vinkje van de gebruiker bij deze agent. Nooit een
/// betaalde AI als er een geldbudget loopt (`money_capped`): de ingevulde prijs hoort bij een ander model.
pub fn takeover(conn: &Connection, settings: &Settings, cfg: &AgentConfig, money_capped: bool) -> Option<(AgentConfig, String)> {
    let blocked = preflight(conn, settings, cfg);
    if blocked.is_empty() || blocked.iter().any(Option::is_none) {
        return None;
    }
    // B215: de AI die de gebruiker zelf bij Instellingen koos mag ook zonder vinkje overnemen; elke
    // andere betaalde dienst alleen met het vinkje bij deze agent.
    let r = replacement(conn, settings, |c| !c.paid || (!money_capped && (c.is_default || cfg.model.allow_paid_fallback)))?;
    let mut alt = cfg.clone();
    alt.model.primary = r.choice;
    alt.model.local_first = None;
    alt.model.fallback = None;
    Some((alt, r.label))
}

/// Overzicht van alle aanbieders voor het scherm, zonder netwerkverzoek.
pub fn overview(conn: &Connection, settings: &Settings) -> Vec<Entry> {
    PROVIDERS
        .iter()
        .map(|p| {
            let row = stored(conn, settings, p).ok().flatten();
            let (models, checked_at) = row.as_ref().map(|r| (r.models.clone(), r.checked_at.clone())).unwrap_or_default();
            let (status, message) = match (unconfigured(settings, p), row) {
                (Some(reason), _) => (Status::Unconfigured, reason),
                (None, Some(r)) if r.status != Status::Unconfigured => (r.status, r.message),
                // Ollama zonder eerdere controle: onbekend of het draait.
                (None, _) => (Status::Unverified, "Gekoppeld, maar nog niet gecontroleerd".into()),
            };
            Entry { provider: p.to_string(), label: label(p), status, message, models: if status == Status::Unconfigured { Vec::new() } else { models }, checked_at }
        })
        .collect()
}

/// De verbinding echt testen en het resultaat vastleggen. Gratis: alleen de lijst met modellen
/// (cloud) of de status van Ollama; er wordt geen tekst geschreven.
pub fn verify(conn: &Connection, settings: &Settings, endpoints: &Endpoints, provider: &str) -> Result<Entry, String> {
    if !PROVIDERS.contains(&provider) {
        return Err(format!("Onbekende AI-aanbieder: {provider}"));
    }
    if let Some(reason) = unconfigured(settings, provider) {
        record(conn, settings, provider, Status::Unconfigured, &reason, Some(&[]))?;
    } else if provider == "ollama" {
        let st = crate::ollama_beheer::status(&settings.ollama_url);
        let models: Vec<String> = st.models.iter().map(|m| m.name.clone()).collect();
        let status = if st.running { Status::Available } else { Status::Offline };
        record(conn, settings, provider, status, &st.message, Some(&models))?;
    } else {
        match ai::check(settings, endpoints, provider) {
            Ok((message, models)) => record(conn, settings, provider, Status::Available, &message, Some(&models))?,
            Err(e) => record(conn, settings, provider, classify(&e).unwrap_or(Status::Unverified), &e, Some(&[]))?,
        }
    }
    overview(conn, settings).into_iter().find(|e| e.provider == provider).ok_or_else(|| "Aanbieder niet gevonden".into())
}

/// Alles wat gekoppeld is opnieuw controleren (fase 4): bij het opstarten en na het koppelen of
/// ontkoppelen van een AI. Gratis (alleen de lijst met modellen). Wat niet gekoppeld is, wordt niet
/// benaderd. Een dienst die korter dan `max_age_minutes` geleden is gecontroleerd, wordt overgeslagen.
pub fn refresh(conn: &Connection, settings: &Settings, endpoints: &Endpoints, max_age_minutes: i64) -> Vec<Entry> {
    for e in overview(conn, settings) {
        if e.status == Status::Unconfigured || e.status == Status::Disabled || (!e.checked_at.is_empty() && fresh(&e.checked_at, max_age_minutes)) {
            continue;
        }
        let _ = verify(conn, settings, endpoints, &e.provider);
    }
    overview(conn, settings)
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use crate::agentconfig::{generate, get, save, ModelChoice, USER};
    use crate::db::open_in_memory;
    use crate::store::Paths;
    use crate::youtube::tests::server;
    use serde_json::json;

    /// Voor de duur van een test: precies deze sleutels "staan in de keyring".
    pub(crate) struct Keys;
    impl Keys {
        pub(crate) fn set(keys: &[&'static str]) -> Keys {
            TEST_KEYS.with(|k| *k.borrow_mut() = Some(keys.to_vec()));
            Keys
        }
    }
    impl Drop for Keys {
        fn drop(&mut self) {
            TEST_KEYS.with(|k| *k.borrow_mut() = None);
        }
    }

    fn setup() -> (tempfile::TempDir, Paths, Connection) {
        let d = tempfile::tempdir().unwrap();
        let p = Paths { config_dir: d.path().join("c"), data_dir: d.path().join("d") };
        (d, p, open_in_memory().unwrap())
    }

    fn json_server(answers: Vec<(&'static str, serde_json::Value)>) -> (String, crate::youtube::tests::Seen) {
        server(answers.into_iter().map(|(status, body)| (status, vec![], body.to_string())).collect())
    }

    fn choice(provider: &str, model: &str) -> ModelChoice {
        ModelChoice { provider: provider.into(), model: model.into() }
    }

    /// Marketing-agent met Gemini als hoofd-AI en (naar keuze) een reservemodel.
    fn marketing(conn: &Connection, p: &Paths, fallback: Option<ModelChoice>, allow_paid: bool) {
        let mut cfg = get(conn, "marketing").unwrap().config;
        cfg.model.primary = choice("gemini", "gemini-2.5-flash");
        cfg.model.fallback = fallback;
        cfg.model.allow_paid_fallback = allow_paid;
        cfg.model.max_retries = 2;
        save(conn, p, "marketing", &cfg, USER, "").unwrap();
    }

    #[test]
    fn t01_gemini_zonder_koppeling_wordt_nooit_aangeroepen() {
        let (_d, p, conn) = setup();
        let _keys = Keys::set(&[]);
        marketing(&conn, &p, None, false);
        // Er luistert een server op het Gemini-adres: die mag geen enkel verzoek krijgen.
        let (url, seen) = json_server(vec![("200 OK", json!({"choices": [{"message": {"content": "mag niet"}}]}))]);
        let s = Settings { ollama_url: "http://127.0.0.1:9".into(), ..Settings::default() };
        let e = generate(&conn, &s, &Endpoints { compatible: Some(url), ..Endpoints::default() }, "marketing", "x", "y").unwrap_err();
        assert!(e.contains("Google Gemini is niet gekoppeld"), "{e}");
        assert!(e.contains("nog geen AI gekoppeld"), "de melding zegt eerlijk dat er niets gekoppeld is: {e}");
        assert_eq!(seen.lock().unwrap().len(), 0);
        let gemini = overview(&conn, &Settings::default()).into_iter().find(|x| x.provider == "gemini").unwrap();
        assert_eq!(gemini.status, Status::Unconfigured);
        assert_eq!(serde_json::to_value(gemini.status).unwrap(), json!("UNCONFIGURED"));
    }

    #[test]
    fn t02_beschikbaar_reservemodel_neemt_het_over_met_toestemming() {
        // "Eigen AI-adres" staat hier voor een gekoppelde betaalde AI (de testomgeving heeft geen keyring
        // voor een echte OpenAI-sleutel); voor de regels is het dezelfde soort: niet gratis.
        let (_d, p, conn) = setup();
        let _keys = Keys::set(&[]);
        marketing(&conn, &p, Some(choice("compatibel", "gpt-4o-mini")), true);
        let (url, seen) = json_server(vec![("200 OK", json!({"model": "gpt-4o-mini", "choices": [{"message": {"content": "Uit de gekoppelde AI"}}], "usage": {"prompt_tokens": 3, "completion_tokens": 4}}))]);
        let s = Settings { ai_compat_url: url.clone(), ..Settings::default() };
        let text = generate(&conn, &s, &Endpoints { compatible: Some(url), ..Endpoints::default() }, "marketing", "x", "y").unwrap();
        assert_eq!(text, "Uit de gekoppelde AI");
        let seen = seen.lock().unwrap();
        assert_eq!(seen.len(), 1, "alleen de gekoppelde AI is aangeroepen, Gemini niet");
        assert!(seen[0].2.contains("\"model\":\"gpt-4o-mini\""));
        // B230: de reden van de keuze staat in de database (blijft na een herstart)
        let note = last_choice(&conn, "marketing").unwrap().unwrap();
        assert_eq!((note.provider.as_str(), note.model.as_str()), ("compatibel", "gpt-4o-mini"));
        assert!(note.reason.contains("Reservemodel"), "{}", note.reason);
    }

    #[test]
    fn t12_betaald_reservemodel_niet_zonder_toestemming() {
        let (_d, p, conn) = setup();
        let _keys = Keys::set(&[]);
        marketing(&conn, &p, Some(choice("compatibel", "gpt-4o-mini")), false);
        let (url, seen) = json_server(vec![("200 OK", json!({"choices": [{"message": {"content": "mag niet"}}]}))]);
        let s = Settings { ai_compat_url: url.clone(), ..Settings::default() };
        let e = generate(&conn, &s, &Endpoints { compatible: Some(url), ..Endpoints::default() }, "marketing", "x", "y").unwrap_err();
        assert!(e.contains("niet automatisch gebruikt") && e.contains("Google Gemini is niet gekoppeld"), "{e}");
        assert_eq!(seen.lock().unwrap().len(), 0);
    }

    #[test]
    fn t03_ongeldige_sleutel_wordt_uitgesloten_en_niet_eindeloos_geprobeerd() {
        let (_d, p, conn) = setup();
        let _keys = Keys::set(&[]);
        let mut cfg = get(&conn, "marketing").unwrap().config;
        cfg.model.primary = choice("compatibel", "gpt-4o-mini");
        cfg.model.max_retries = 3;
        save(&conn, &p, "marketing", &cfg, USER, "").unwrap();
        // Eén antwoord: de sleutel wordt geweigerd. Elk volgend verzoek zou de test laten hangen of falen.
        let (url, seen) = json_server(vec![("401 Unauthorized", json!({"error": "bad key"}))]);
        // Ollama wijst naar een dode poort: draait er op deze computer toevallig een echte Ollama, dan zou die
        // het werk overnemen en slaagt de aanroep onverwacht (klanttest TEST-001: de test faalde op een
        // computer met Ollama). De test mag niet afhangen van wat er op de computer geïnstalleerd is.
        let s = Settings { ai_compat_url: url.clone(), ollama_url: "http://127.0.0.1:9".into(), ..Settings::default() };
        let ep = Endpoints { compatible: Some(url), ..Endpoints::default() };
        assert!(generate(&conn, &s, &ep, "marketing", "x", "y").unwrap_err().contains("weigert de API-sleutel"));
        assert_eq!(overview(&conn, &s).into_iter().find(|x| x.provider == "compatibel").unwrap().status, Status::AuthFailed);
        // Test 14: de volgende taken raken de dienst niet meer aan.
        for _ in 0..3 {
            let e = generate(&conn, &s, &ep, "marketing", "x", "y").unwrap_err();
            assert!(e.contains("niet opnieuw geprobeerd"), "{e}");
        }
        assert_eq!(seen.lock().unwrap().len(), 1);
        // Na een nieuwe sleutel (forget) mag het weer.
        forget(&conn, provider_for_secret("compatibel_api_key").unwrap()).unwrap();
        assert!(preflight(&conn, &s, &get(&conn, "marketing").unwrap().config).iter().all(Option::is_none));
    }

    #[test]
    fn t03b_verbinding_testen_legt_geweigerde_sleutel_en_modellen_vast() {
        let (_d, _p, conn) = setup();
        let _keys = Keys::set(&[]);
        let (url, _) = json_server(vec![("401 Unauthorized", json!({})), ("200 OK", json!({"data": [{"id": "gpt-4o-mini"}, {"id": "gpt-4o"}]}))]);
        let s = Settings { ai_compat_url: url.clone(), ..Settings::default() };
        let ep = Endpoints { compatible: Some(url), ..Endpoints::default() };
        assert_eq!(verify(&conn, &s, &ep, "compatibel").unwrap().status, Status::AuthFailed);
        let ok = verify(&conn, &s, &ep, "compatibel").unwrap();
        assert_eq!((ok.status, ok.models.len()), (Status::Available, 2));
        // Een model dat het account niet heeft, wordt uitgesloten; een model uit de lijst niet.
        assert!(blocked(&conn, &s, "compatibel", "gpt-9-ultra").unwrap().contains("kent het model"));
        assert!(blocked(&conn, &s, "compatibel", "gpt-4o").is_none());
        assert_eq!(verify(&conn, &s, &ep, "gemini").unwrap().status, Status::Unconfigured);
    }

    #[test]
    fn t05_ollama_die_uit_staat_krijgt_geen_taak() {
        let (_d, p, conn) = setup();
        let _keys = Keys::set(&[]);
        let mut cfg = get(&conn, "marketing").unwrap().config;
        cfg.model.primary = choice("ollama", "llama3.2");
        cfg.model.max_retries = 0;
        save(&conn, &p, "marketing", &cfg, USER, "").unwrap();
        // Niets luistert op dit adres.
        let s = Settings { ai_provider: "ollama".into(), ollama_url: "http://127.0.0.1:9".into(), ..Settings::default() };
        assert_eq!(verify(&conn, &s, &Endpoints::default(), "ollama").unwrap().status, Status::Offline);
        let e = generate(&conn, &s, &Endpoints::default(), "marketing", "x", "y").unwrap_err();
        assert!(e.contains("niet bereikbaar"), "{e}");
        // Ollama start: de voorcontrole ziet dat (versie, modellen, geladen) en de taak gaat door.
        let (url, seen) = json_server(vec![
            ("200 OK", json!({"version": "0.9.0"})),
            ("200 OK", json!({"models": [{"name": "llama3.2"}]})),
            ("200 OK", json!({"models": []})),
            ("200 OK", json!({"response": "Lokaal antwoord"})),
        ]);
        let s = Settings { ollama_url: url, ..s };
        record(&conn, &s, "ollama", Status::Offline, "Ollama is niet bereikbaar", None).unwrap();
        assert_eq!(generate(&conn, &s, &Endpoints::default(), "marketing", "x", "y").unwrap(), "Lokaal antwoord");
        assert_eq!(seen.lock().unwrap().len(), 4);
        assert_eq!(overview(&conn, &s).into_iter().find(|x| x.provider == "ollama").unwrap().status, Status::Available);
    }

    #[test]
    fn live_ollama_controle_werkt_het_register_bij() {
        let (_d, _p, conn) = setup();
        let s = Settings { ollama_url: "http://localhost:11434".into(), ..Settings::default() };
        let ollama = |conn: &Connection| overview(conn, &s).into_iter().find(|x| x.provider == "ollama").unwrap();
        // Bij het opstarten nog niet bereikbaar; daarna slaagt de controle op het scherm.
        record(&conn, &s, "ollama", Status::Offline, "Ollama is niet bereikbaar", None).unwrap();
        record_ollama_check(&conn, &s, true, "Ollama draait met 1 model(len)", &["qwen3:4b".to_string()]).unwrap();
        let e = ollama(&conn);
        assert_eq!((e.status, e.models.clone()), (Status::Available, vec!["qwen3:4b".to_string()]));
        // Modellijst te traag (leeg): de eerder opgehaalde lijst blijft staan.
        record_ollama_check(&conn, &s, true, "Ollama draait, maar de lijst laadt traag", &[]).unwrap();
        assert_eq!(ollama(&conn).models, ["qwen3:4b"]);
        // Door de gebruiker uitgezet: een geslaagde controle zet Ollama niet stiekem weer aan.
        record(&conn, &s, "ollama", Status::Disabled, "Uitgezet", None).unwrap();
        record_ollama_check(&conn, &s, true, "Ollama draait", &[]).unwrap();
        assert_eq!(ollama(&conn).status, Status::Disabled);
    }

    #[test]
    fn t07_t08_koppelen_en_ontkoppelen_werkt_meteen_door() {
        let (_d, p, conn) = setup();
        marketing(&conn, &p, None, false);
        let cfg = get(&conn, "marketing").unwrap().config;
        let s = Settings::default();
        {
            let _keys = Keys::set(&[]);
            assert!(preflight(&conn, &s, &cfg)[0].is_some());
        }
        {
            // Sleutel toegevoegd: de eerstvolgende taak mag Gemini gebruiken, zonder iets in te stellen.
            let _keys = Keys::set(&["gemini_api_key"]);
            assert!(preflight(&conn, &s, &cfg)[0].is_none());
            assert_eq!(overview(&conn, &s).into_iter().find(|x| x.provider == "gemini").unwrap().status, Status::Unverified);
        }
        // Sleutel verwijderd: meteen weer uitgesloten.
        let _keys = Keys::set(&[]);
        assert!(preflight(&conn, &s, &cfg)[0].is_some());
    }

    #[test]
    fn t13_tegoed_op_wordt_kort_niet_opnieuw_geprobeerd() {
        let (_d, _p, conn) = setup();
        let _keys = Keys::set(&["openai_api_key"]);
        let s = Settings::default();
        assert!(blocked(&conn, &s, "openai", "gpt-4o-mini").is_none());
        learn(&conn, &s, "openai", Err("OpenAI: te veel verzoeken of tegoed op"));
        assert!(blocked(&conn, &s, "openai", "gpt-4o-mini").unwrap().contains("niet opnieuw geprobeerd"));
        // Na de wachttijd mag één nieuwe poging; lukt die, dan is de storing voorbij.
        conn.execute("UPDATE ai_provider_status SET checked_at = ?1 WHERE provider = 'openai'", [store::minutes_ago(QUOTA_BLOCK_MINUTES + 1)]).unwrap();
        assert!(blocked(&conn, &s, "openai", "gpt-4o-mini").is_none());
        learn(&conn, &s, "openai", Ok(()));
        assert_eq!(overview(&conn, &s).into_iter().find(|x| x.provider == "openai").unwrap().status, Status::Available);
    }

    /// Ollama dat draait met één model: status (versie, modellen, geladen), dan de taak (modellen, antwoord).
    fn ollama_server() -> (String, crate::youtube::tests::Seen) {
        json_server(vec![
            ("200 OK", json!({"version": "0.9.0"})),
            ("200 OK", json!({"models": [{"name": "llama3.2"}]})),
            ("200 OK", json!({"models": []})),
            ("200 OK", json!({"models": [{"name": "llama3.2"}]})),
            ("200 OK", json!({"response": "Lokaal antwoord"})),
        ])
    }

    const DEAD: &str = "http://127.0.0.1:9";

    #[test]
    fn t02b_t11_gratis_ollama_neemt_vanzelf_over_en_de_eigen_keuze_blijft() {
        let (_d, p, conn) = setup();
        let _keys = Keys::set(&[]);
        // De agent heeft een eigen AI-adres gekregen dat (nog) niet is ingevuld: niet gekoppeld.
        let mut cfg = get(&conn, "marketing").unwrap().config;
        cfg.model.primary = choice("compatibel", "gpt-4o-mini");
        save(&conn, &p, "marketing", &cfg, USER, "").unwrap();
        let (ollama, seen) = ollama_server();
        let s = Settings { ollama_url: ollama, ..Settings::default() };
        assert_eq!(generate(&conn, &s, &Endpoints::default(), "marketing", "x", "y").unwrap(), "Lokaal antwoord");
        assert_eq!(seen.lock().unwrap().len(), 5);
        // B226: de app kan eerlijk tonen welke AI het werk deed, en waarom.
        let t = last_takeover(&conn, "marketing").unwrap().unwrap();
        assert!(t.to_label == "Ollama" && t.reason.contains("niet ingevuld"), "{t:?}");
        let line = crate::agentbeheer::overview(&conn).unwrap().into_iter().find(|l| l.id == "marketing").unwrap();
        assert_eq!(line.takeover.as_ref().map(|t| t.to_label.as_str()), Some("Ollama"));
        // B230: ook de modelkeuze met reden staat in de database
        let note = last_choice(&conn, "marketing").unwrap().unwrap();
        assert!(note.provider == "ollama" && note.reason.starts_with("Overgenomen door Ollama"), "{note:?}");
        // Test 11: de keuze van de gebruiker is niet gewijzigd...
        assert_eq!(get(&conn, "marketing").unwrap().config.model.primary, choice("compatibel", "gpt-4o-mini"));
        // ...en zodra die AI gekoppeld is, wordt die weer gebruikt (Ollama krijgt geen verzoek meer).
        let (url, cloud) = json_server(vec![("200 OK", json!({"choices": [{"message": {"content": "Uit de eigen keuze"}}]}))]);
        let s = Settings { ai_compat_url: url.clone(), ollama_url: DEAD.into(), ..Settings::default() };
        assert_eq!(generate(&conn, &s, &Endpoints { compatible: Some(url), ..Endpoints::default() }, "marketing", "x", "y").unwrap(), "Uit de eigen keuze");
        assert_eq!(cloud.lock().unwrap().len(), 1);
        assert!(last_takeover(&conn, "marketing").unwrap().is_none(), "de eigen keuze werkt weer: geen overname meer");
        let note = last_choice(&conn, "marketing").unwrap().unwrap();
        assert!(note.provider == "compatibel" && note.reason.contains("eigen keuze van de agent"), "{note:?}");
    }

    #[test]
    fn b230_alleen_gratis_ai_op_deze_computer() {
        let (_d, p, conn) = setup();
        let _keys = Keys::set(&[]);
        // De agent heeft een gekoppelde betaalde AI; die zou normaal gewoon antwoorden.
        let mut cfg = get(&conn, "marketing").unwrap().config;
        cfg.model.primary = choice("compatibel", "gpt-4o-mini");
        save(&conn, &p, "marketing", &cfg, USER, "").unwrap();
        let (url, cloud) = json_server(vec![("200 OK", json!({"choices": [{"message": {"content": "betaald"}}]}))]);
        let (ollama, local) = ollama_server();
        let s = Settings { ai_compat_url: url.clone(), ollama_url: ollama, ai_local_only: true, ..Settings::default() };
        let ep = Endpoints { compatible: Some(url), ..Endpoints::default() };
        // Met de stand aan: de betaalde AI krijgt geen enkel verzoek; gratis Ollama doet het werk.
        assert_eq!(generate(&conn, &s, &ep, "marketing", "x", "y").unwrap(), "Lokaal antwoord");
        assert_eq!(cloud.lock().unwrap().len(), 0, "geen verzoek naar de betaalde AI");
        assert!(!local.lock().unwrap().is_empty());
        let note = last_choice(&conn, "marketing").unwrap().unwrap();
        assert!(note.provider == "ollama" && note.reason.contains("Alleen gratis AI"), "{note:?}");
        // De laatste poort: ook een directe aanroep naar een andere dienst wordt geweigerd, zonder verzoek.
        let req = ai::Request { provider: "compatibel", model: "gpt-4o-mini", system: "x", prompt: "y", ..ai::Request::default() };
        assert!(ai::complete(&s, &ep, &req).unwrap_err().starts_with("Alleen gratis AI op deze computer"));
        assert_eq!(cloud.lock().unwrap().len(), 0);
    }

    #[test]
    fn t12b_de_ai_uit_instellingen_neemt_over_maar_nooit_bij_een_geldbudget() {
        let (_d, p, conn) = setup();
        let _keys = Keys::set(&[]);
        let (url, seen) = json_server(vec![("200 OK", json!({"choices": [{"message": {"content": "Betaald antwoord"}}]}))]);
        // Bij Instellingen staat een gekoppelde betaalde AI; Ollama draait niet. Marketing heeft Gemini
        // zonder koppeling en géén vinkje "Betaalde AI mag het overnemen".
        let s = Settings { ai_provider: "compatibel".into(), ai_model: "gpt-4o-mini".into(), ai_compat_url: url.clone(), ollama_url: DEAD.into(), ..Settings::default() };
        let ep = Endpoints { compatible: Some(url), ..Endpoints::default() };
        marketing(&conn, &p, None, false);
        // Met een geldbudget: de ingevulde prijs hoort bij een ander model, dus geen betaalde overname.
        let mut cfg = get(&conn, "marketing").unwrap().config;
        cfg.budget.cents_per_day = Some(100);
        save(&conn, &p, "marketing", &cfg, USER, "").unwrap();
        assert!(takeover(&conn, &s, &cfg, true).is_none());
        let e = generate(&conn, &s, &ep, "marketing", "x", "y").unwrap_err();
        assert!(e.contains("Google Gemini is niet gekoppeld"), "{e}");
        assert_eq!(seen.lock().unwrap().len(), 0);
        // Zonder geldbudget (B215): de AI die de gebruiker zelf bij Instellingen koos neemt het over.
        cfg.budget.cents_per_day = None;
        save(&conn, &p, "marketing", &cfg, USER, "").unwrap();
        assert_eq!(generate(&conn, &s, &ep, "marketing", "x", "y").unwrap(), "Betaald antwoord");
        assert_eq!(seen.lock().unwrap().len(), 1);
        assert_eq!(get(&conn, "marketing").unwrap().config.model.primary.provider, "gemini", "de eigen keuze blijft staan");
    }

    #[test]
    fn t12c_een_andere_betaalde_dienst_neemt_alleen_over_met_het_vinkje() {
        let (_d, p, conn) = setup();
        // Claude is gekoppeld maar is niet de AI uit Instellingen (dat is OpenAI zonder model).
        let _keys = Keys::set(&["anthropic_api_key"]);
        let s = Settings { ai_provider: "openai".into(), ollama_url: DEAD.into(), ..Settings::default() };
        marketing(&conn, &p, None, false);
        let mut cfg = get(&conn, "marketing").unwrap().config;
        assert!(takeover(&conn, &s, &cfg, false).is_none(), "zonder vinkje geen andere betaalde dienst");
        cfg.model.allow_paid_fallback = true;
        let (alt, label) = takeover(&conn, &s, &cfg, false).unwrap();
        assert_eq!((alt.model.primary.provider.as_str(), label.as_str()), ("anthropic", "Claude"));
        assert!(takeover(&conn, &s, &cfg, true).is_none(), "ook met vinkje niet bij een geldbudget");
    }

    #[test]
    fn t13b_tegoed_op_schakelt_door_naar_gratis_ollama() {
        let (_d, p, conn) = setup();
        let _keys = Keys::set(&[]);
        let mut cfg = get(&conn, "marketing").unwrap().config;
        cfg.model.primary = choice("compatibel", "gpt-4o-mini");
        cfg.model.max_retries = 0;
        save(&conn, &p, "marketing", &cfg, USER, "").unwrap();
        let (url, cloud) = json_server(vec![("429 Too Many Requests", json!({"error": "quota"}))]);
        let (ollama, _) = ollama_server();
        let s = Settings { ai_compat_url: url.clone(), ollama_url: ollama, ..Settings::default() };
        assert_eq!(generate(&conn, &s, &Endpoints { compatible: Some(url), ..Endpoints::default() }, "marketing", "x", "y").unwrap(), "Lokaal antwoord");
        assert_eq!(cloud.lock().unwrap().len(), 1, "de dienst met tegoed op is één keer geprobeerd");
        assert_eq!(overview(&conn, &s).into_iter().find(|x| x.provider == "compatibel").unwrap().status, Status::QuotaExceeded);
    }

    #[test]
    fn vervanger_kiest_nooit_zelf_een_model_bij_een_betaalde_dienst() {
        let (_d, _p, conn) = setup();
        // OpenAI is gekoppeld, maar de gebruiker koos er geen model: ARNET kiest er dan ook geen.
        let _keys = Keys::set(&["openai_api_key", "anthropic_api_key"]);
        let s = Settings { ai_provider: "openai".into(), ollama_url: DEAD.into(), ..Settings::default() };
        assert!(replacement(&conn, &s, |c| !c.paid).is_none());
        // Claude heeft een vast standaardmodel en mag dus wel, als betaald is toegestaan.
        let r = replacement(&conn, &s, |_| true).unwrap();
        assert_eq!((r.provider.as_str(), r.paid, r.is_default), ("anthropic", true, false));
    }

    #[test]
    fn t04_verlopen_toegang_wordt_na_de_wachttijd_opnieuw_gecontroleerd() {
        // De AI-diensten in ARNET werken met sleutels, niet met een OAuth-inlog. Het gelijke geval: een
        // sleutel die is geweigerd (verlopen of ingetrokken) wordt na de wachttijd één keer opnieuw
        // geprobeerd; wordt hij weer geweigerd, dan is de dienst opnieuw uitgesloten.
        let (_d, p, conn) = setup();
        let _keys = Keys::set(&[]);
        let mut cfg = get(&conn, "marketing").unwrap().config;
        cfg.model.primary = choice("compatibel", "gpt-4o-mini");
        cfg.model.max_retries = 0;
        save(&conn, &p, "marketing", &cfg, USER, "").unwrap();
        let (url, seen) = json_server(vec![
            ("401 Unauthorized", json!({})),
            ("401 Unauthorized", json!({})),
            ("200 OK", json!({"choices": [{"message": {"content": "Weer toegang"}}]})),
        ]);
        let s = Settings { ai_compat_url: url.clone(), ollama_url: DEAD.into(), ..Settings::default() };
        let ep = Endpoints { compatible: Some(url), ..Endpoints::default() };
        let expire = |minutes: i64| conn.execute("UPDATE ai_provider_status SET checked_at = ?1 WHERE provider = 'compatibel'", [store::minutes_ago(minutes)]).unwrap();
        assert!(generate(&conn, &s, &ep, "marketing", "x", "y").unwrap_err().contains("weigert de API-sleutel"));
        assert!(generate(&conn, &s, &ep, "marketing", "x", "y").unwrap_err().contains("niet opnieuw geprobeerd"));
        assert_eq!(seen.lock().unwrap().len(), 1);
        // Wachttijd voorbij: één nieuwe poging, weer geweigerd, dus weer uitgesloten.
        expire(AUTH_BLOCK_MINUTES + 1);
        assert!(generate(&conn, &s, &ep, "marketing", "x", "y").unwrap_err().contains("weigert de API-sleutel"));
        assert!(generate(&conn, &s, &ep, "marketing", "x", "y").unwrap_err().contains("niet opnieuw geprobeerd"));
        assert_eq!(seen.lock().unwrap().len(), 2);
        // Toegang hersteld bij de dienst: na de wachttijd werkt het vanzelf weer.
        expire(AUTH_BLOCK_MINUTES + 1);
        assert_eq!(generate(&conn, &s, &ep, "marketing", "x", "y").unwrap(), "Weer toegang");
        assert_eq!(overview(&conn, &s).into_iter().find(|x| x.provider == "compatibel").unwrap().status, Status::Available);
    }

    #[test]
    fn t06_model_dat_geen_tekst_kan_schrijven_krijgt_geen_agenttaak() {
        let (_d, p, conn) = setup();
        let _keys = Keys::set(&[]);
        for (model, word) in [("text-embedding-3-small", "zoekmodel"), ("nomic-embed-text", "zoekmodel"), ("whisper-1", "spraakmodel"), ("tts-1", "spraakmodel"), ("dall-e-3", "beelden")] {
            assert!(unfit(model).unwrap().contains(word), "{model}");
        }
        for model in ["gpt-4o-mini", "claude-opus-5-5", "gemini-2.5-flash", "llama3.2", "auto", "", "mistral-large-latest", "qwen2.5-coder:7b"] {
            assert!(unfit(model).is_none(), "{model}");
        }
        // De dienst zelf is gekoppeld en zou antwoorden, maar met dit model krijgt hij geen verzoek.
        let mut cfg = get(&conn, "marketing").unwrap().config;
        cfg.model.primary = choice("compatibel", "text-embedding-3-small");
        save(&conn, &p, "marketing", &cfg, USER, "").unwrap();
        let (url, seen) = json_server(vec![("200 OK", json!({"choices": [{"message": {"content": "mag niet"}}]}))]);
        let s = Settings { ai_compat_url: url.clone(), ollama_url: DEAD.into(), ..Settings::default() };
        let e = generate(&conn, &s, &Endpoints { compatible: Some(url), ..Endpoints::default() }, "marketing", "x", "y").unwrap_err();
        assert!(e.contains("zoekmodel") && e.contains("Kies een taalmodel"), "{e}");
        assert_eq!(seen.lock().unwrap().len(), 0);
        // Het staat ook in het voorstel om om te zetten (blijvend probleem), en het model zelf wordt nooit de vervanger.
        assert!(durable_problem(&conn, &s, "compatibel", "text-embedding-3-small").is_some());
        let s2 = Settings { ai_provider: "compatibel".into(), ai_model: "text-embedding-3-small".into(), ..s };
        assert!(replacement(&conn, &s2, |_| true).is_none());
    }

    #[test]
    fn t15_verbinding_valt_weg_tijdens_een_taak_zonder_schade() {
        let (_d, p, conn) = setup();
        let _keys = Keys::set(&[]);
        let mut cfg = get(&conn, "marketing").unwrap().config;
        cfg.model.primary = choice("compatibel", "gpt-4o-mini");
        cfg.model.max_retries = 0;
        save(&conn, &p, "marketing", &cfg, USER, "").unwrap();
        let count = |sql: &str| conn.query_row(sql, [], |r| r.get::<_, i64>(0)).unwrap();
        let usage_before = agentconfig::usage(&conn, "marketing").unwrap();
        // De dienst is gekoppeld, maar de verbinding valt weg (niets luistert op het adres).
        let gone = Settings { ai_compat_url: format!("{DEAD}/v1"), ollama_url: DEAD.into(), ..Settings::default() };
        let e = generate(&conn, &gone, &Endpoints { compatible: Some(format!("{DEAD}/v1")), ..Endpoints::default() }, "marketing", "x", "y").unwrap_err();
        assert!(e.contains("niet bereikbaar"), "{e}");
        // Niets beschadigd: geen verbruik geteld, geen budget vastgehouden, instellingen ongewijzigd.
        assert_eq!(agentconfig::usage(&conn, "marketing").unwrap(), usage_before);
        assert_eq!(count("SELECT COUNT(*) FROM agent_configs WHERE agent_id = 'marketing'"), 1);
        assert_eq!(get(&conn, "marketing").unwrap().config.model.primary, choice("compatibel", "gpt-4o-mini"));
        assert!(agentconfig::finops_outstanding(&conn).unwrap().is_empty());
        // Een weggevallen internetverbinding sluit de dienst niet uit: dezelfde taak lukt zodra het weer kan.
        let (url, seen) = json_server(vec![("200 OK", json!({"choices": [{"message": {"content": "Verbinding terug"}}]}))]);
        let back = Settings { ai_compat_url: url.clone(), ..gone };
        assert_eq!(generate(&conn, &back, &Endpoints { compatible: Some(url), ..Endpoints::default() }, "marketing", "x", "y").unwrap(), "Verbinding terug");
        assert_eq!(seen.lock().unwrap().len(), 1);
    }

    #[test]
    fn opnieuw_controleren_raakt_alleen_gekoppelde_diensten_en_niet_te_vaak() {
        let (_d, _p, conn) = setup();
        let _keys = Keys::set(&[]);
        // Alleen het eigen AI-adres is gekoppeld; Ollama staat uit. Eén antwoord: elke extra aanroep zou falen.
        let (url, seen) = json_server(vec![("200 OK", json!({"data": [{"id": "gpt-4o-mini"}]}))]);
        let s = Settings { ai_compat_url: url.clone(), ollama_url: DEAD.into(), ..Settings::default() };
        let ep = Endpoints { compatible: Some(url), ..Endpoints::default() };
        let all = refresh(&conn, &s, &ep, 30);
        let status = |list: &[Entry], p: &str| list.iter().find(|e| e.provider == p).unwrap().status;
        assert_eq!((status(&all, "compatibel"), status(&all, "ollama"), status(&all, "gemini")), (Status::Available, Status::Offline, Status::Unconfigured));
        // Kort daarna nog eens: niets wordt opnieuw benaderd.
        refresh(&conn, &s, &ep, 30);
        assert_eq!(seen.lock().unwrap().len(), 1);
    }

    #[test]
    fn indelen_van_foutmeldingen_en_modelnamen() {
        assert_eq!(classify("Claude weigert de API-sleutel"), Some(Status::AuthFailed));
        assert_eq!(classify("Geen OpenAI API-sleutel ingesteld"), Some(Status::Unconfigured));
        assert_eq!(classify("Ollama is niet bereikbaar (nog niet geïnstalleerd of niet gestart)"), Some(Status::Offline));
        assert_eq!(classify("OpenAI gaf foutcode 500"), None);
        let list = vec!["claude-sonnet-5-5-20260901".to_string(), "models/gemini-2.5-flash".to_string()];
        assert!(listed(&list, "claude-sonnet-5-5") && listed(&list, "gemini-2.5-flash") && !listed(&list, "gpt-9"));
        assert_eq!(provider_for_secret("gemini_api_key"), Some("gemini"));
        assert_eq!(provider_for_secret("smtp_password"), None);
    }

    #[test]
    fn b247_replacement_weegt_gemeten_kosten_en_latency_mee() {
        let (_d, _p, conn) = setup();
        let _keys = Keys::set(&["openai_api_key", "anthropic_api_key", "groq_api_key"]);
        let s = Settings { ai_provider: "ollama".into(), ollama_url: DEAD.into(), ..Settings::default() };
        let mk = |provider: &str, model: &str| Replacement {
            choice: ModelChoice { provider: provider.into(), model: model.into() },
            provider: provider.into(),
            model: model.into(),
            label: label(provider),
            paid: !agentconfig::free_provider(provider),
            is_default: false,
        };
        for (prov, model, ms, cost) in [
            ("openai", "gpt-4o-mini", 300i64, 900i64),
            ("anthropic", "claude-opus-5-5", 250, 1200),
            ("groq", "llama-3.3-70b", 400, 150),
            ("ollama", "phi3:1.5b", 210, 0),
        ] {
            conn.execute(
                "INSERT INTO ai_usage (agent_id, day, created_at, provider, model, input_tokens, output_tokens, cost_millicents, kind, duration_ms)
                 VALUES ('ceo', '2026-11-22', '2026-11-22T10:00:00Z', ?1, ?2, 100, 50, ?3, 'taak', ?4)",
                params![prov, model, cost, ms],
            )
            .unwrap();
        }
        // Ollama-latency kaart leest echte mediaan voor auto-modelkeuze.
        assert_eq!(ollama_latencies(&conn).unwrap().get("phi3:1.5b"), Some(&210));
        // Goedkoopste gemeten betaalde kandidaat (Groq, 150 m¢) wint eerst.
        let list = vec![mk("openai", "gpt-4o-mini"), mk("anthropic", "claude-opus-5-5"), mk("groq", "llama-3.3-70b")];
        let ranked = rank_by_metrics(&conn, list.clone());
        assert_eq!(ranked[0].provider, "groq", "goedkoopste gemeten betaalde aanbieder eerst");
        // Bij gelijke kosten wint de snelste gemeten aanbieder (Anthropic, 250 ms vs Groq 400 ms).
        conn.execute("UPDATE ai_usage SET cost_millicents = 150 WHERE provider = 'anthropic'", []).unwrap();
        let faster = rank_by_metrics(&conn, list);
        assert_eq!(faster[0].provider, "anthropic", "bij gelijke kosten wint lagere mediaan-reactietijd");
        // Zonder toestemming voor betaald: replacement kiest nooit een betaalde aanbieder.
        assert!(replacement(&conn, &s, |c| !c.paid).is_none());
    }
}
