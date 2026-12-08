//! Slimme modelkeuze voor lokale AI (AUIC fase 2, B138): bij Ollama-model "auto" kiest ARNET per taak
//! het geïnstalleerde model dat past bij hoe moeilijk de taak is.
//!
//! - Alleen tussen modellen die al op de computer staan (Ollama): **altijd lokaal en gratis**, nooit
//!   een betaalde of cloud-aanroep. De gewone budget-, rechten- en noodstopregels blijven gelden.
//! - Eenvoudige taak → het kleinste model (sneller, minder geheugen); code → een code-model als dat er
//!   is; rekenen, redeneren of lange taken → het grootste model. Twijfel → een model dat al geladen is
//!   (geen extra geheugen en geen wachttijd voor laden).
//! - Inbeddingsmodellen (embeddings) doen niet mee.
//!
//! Herkomst: de moeilijkheidsinschatting (signalen, gewichten, niveaus, tokenbudgetten) is overgezet uit
//! OpenJarvis (`src/openjarvis/learning/routing/complexity.py` en de regels van `router.py`, upstream
//! commit 3b1aa1792af41c5dfb14b31ed15a3d4573b58067, Apache License 2.0, © de OpenJarvis-auteurs).
//! Wijzigingen door ARNET: omgezet naar Rust, Nederlandse signaalwoorden toegevoegd, keuze alleen tussen
//! lokale Ollama-modellen, voorkeur voor een al geladen model. Zie THIRD_PARTY_NOTICES.md.

use regex::Regex;
use serde::Serialize;
use std::sync::LazyLock;

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Moeilijkheid {
    /// 0.0 (heel eenvoudig) tot 1.0 (heel moeilijk).
    pub score: f64,
    /// "triviaal", "eenvoudig", "gemiddeld", "moeilijk" of "zeer_moeilijk".
    pub niveau: &'static str,
    /// Aanbevolen maximale antwoordlengte (tokens).
    pub max_tokens: u32,
    pub code: bool,
    pub rekenen: bool,
    pub redeneren: bool,
}

fn re(p: &str) -> Regex {
    Regex::new(p).expect("vast patroon")
}

static CODE: LazyLock<Regex> = LazyLock::new(|| re(r"(?i)```|`[^`]+`|\bdef\s|\bclass\s|\bimport\s|\bfunction\s|\bconst\s|\bvar\s|\blet\s|\bif\s*\(|->|=>|\{\s*\}|\bfor\s+\w+\s+in\s|#include|System\.out|\bfn\s+\w+\s*\("));
static REKENEN: LazyLock<Regex> = LazyLock::new(|| re(r"(?i)\bsolve\b|\bintegral\b|\bequation\b|\bproof\b|\bderivative\b|\bmatrix\b|\btheorem\b|\bcalculate\b|\bcompute\b|\bsigma\b|\bsum\b|\blimit\b|\bprobability\b|\bbereken\w*|\bvergelijking\b|\bbewijs\b|\bkans\b|\bprocent\w*|\bmarge\b|\bbtw\b|\bkostprijs\b|\brendement\b|\broas\b|\bcpc\b|\bcpm\b|\bctr\b|\bconversie\w*"));
static REDENEREN: LazyLock<Regex> = LazyLock::new(|| re(r"(?i)\bexplain\b|\banalyze\b|\bcompare\b|\bwhy\b|\bstep[- ]by[- ]step\b|\breason\b|\bthink\b|\bpros\s+and\s+cons\b|\btrade-?\s*offs?\b|\bevaluate\b|\bleg\s+uit\b|\buitleg\b|\banalyseer\b|\bvergelijk\b|\bwaarom\b|\bstap\s+voor\s+stap\b|\bvoor-?\s+en\s+nadelen\b|\bbeoordeel\b|\bafweg\w*"));
static MEERSTAPS: LazyLock<Regex> = LazyLock::new(|| re(r"(?i)\bstep\s*\d|\bstap\s*\d|\b(?:and\s+also|additionally|furthermore|daarnaast|bovendien|en\s+ook)\b|\b\d+\.\s"));
static CREATIEF: LazyLock<Regex> = LazyLock::new(|| re(r"(?i)\bcreate\b|\bdesign\b|\bdraft\b|\bcompose\b|\bontwerp\w*|\bschrijf\b|\bmaak\s+een\b|\bbedenk\b"));
static VOLGORDE: LazyLock<[(Regex, Regex); 4]> = LazyLock::new(|| {
    [(re(r"(?i)\bthen\b"), re(r"(?i)\bthen\b")), (re(r"(?i)\bfirst\b"), re(r"(?i)\bnext\b")), (re(r"(?i)\beerst\b"), re(r"(?i)\b(?:daarna|dan|vervolgens)\b")), (re(r"(?i)\bdaarna\b"), re(r"(?i)\bdaarna\b"))]
});
/// Woordparen in volgorde, per regel (OpenJarvis `_CREATIVE_PAIRS`; gevonden met de meting van B143).
static CREATIEF_PAREN: LazyLock<[(Regex, Regex); 2]> = LazyLock::new(|| {
    [(re(r"(?i)\bwrite\b"), re(r"(?i)\b(?:essay|story|article|report|poem)\b")), (re(r"(?i)\bgenerate\b"), re(r"(?i)\b(?:code|script|program)\b"))]
});
static NUMMERS: LazyLock<Regex> = LazyLock::new(|| re(r"(?m)^\s*\d+[.)]\s"));
static OPSOMMING: LazyLock<Regex> = LazyLock::new(|| re(r"(?m)^\s*[-*]\s"));
static DENKMODEL: LazyLock<Regex> = LazyLock::new(|| re(r"(?i)qwen3\.5|qwq|deepseek-r1|o1-|o3-|o4-"));

fn in_volgorde(text: &str, a: &Regex, b: &Regex) -> bool {
    a.find(text).is_some_and(|m| b.find_at(text, m.end()).is_some())
}

/// Hoe moeilijk is deze taak? (Zelfde gewichten als OpenJarvis: lengte 20%, domein 25%, redeneren 25%,
/// aantal deelvragen 15%, creatief 15%.)
pub fn moeilijkheid(text: &str) -> Moeilijkheid {
    let len = text.chars().count();
    let lengte: f64 = match len {
        0..20 => 0.0,
        20..100 => 0.3,
        100..300 => 0.6,
        300..800 => 0.8,
        _ => 1.0,
    };
    let code = CODE.is_match(text);
    let rekenen = REKENEN.is_match(text);
    let domein = match (code, rekenen) {
        (true, true) => 1.0,
        (false, true) => 0.8,
        (true, false) => 0.7,
        _ => 0.0,
    };
    let redeneren = REDENEREN.is_match(text);
    let meerstaps = MEERSTAPS.is_match(text) || VOLGORDE.iter().any(|(a, b)| in_volgorde(text, a, b));
    let reden = match (redeneren, meerstaps) {
        (true, true) => 1.0,
        (false, true) => 0.8,
        (true, false) => 0.6,
        _ => 0.0,
    };
    let delen = text.matches('?').count() + NUMMERS.find_iter(text).count() + OPSOMMING.find_iter(text).count();
    let meer = match delen {
        0..=1 => 0.0,
        2..=3 => 0.5,
        _ => 1.0,
    };
    let creatief = if CREATIEF.is_match(text) || text.split('\n').any(|r| CREATIEF_PAREN.iter().any(|(a, b)| in_volgorde(r, a, b))) { 0.7 } else { 0.0 };
    let score = (0.20 * lengte + 0.25 * domein + 0.25 * reden + 0.15 * meer + 0.15 * creatief).clamp(0.0, 1.0);
    let (niveau, max_tokens) = if score < 0.15 {
        ("triviaal", 1024)
    } else if score < 0.30 {
        ("eenvoudig", 2048)
    } else if score < 0.55 {
        ("gemiddeld", 4096)
    } else if score < 0.80 {
        ("moeilijk", 8192)
    } else {
        ("zeer_moeilijk", 16384)
    };
    Moeilijkheid { score: (score * 1000.0).round() / 1000.0, niveau, max_tokens, code, rekenen, redeneren: redeneren || meerstaps }
}

/// Denkmodellen (met interne gedachtegang) hebben ruimere antwoordlengte nodig.
pub fn is_denkmodel(model: &str) -> bool {
    DENKMODEL.is_match(model)
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Kandidaat {
    pub name: String,
    /// Miljarden parameters (0 als onbekend).
    pub size_b: f64,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Keuze {
    pub model: String,
    pub reden: String,
    pub moeilijkheid: Moeilijkheid,
    /// "klein", "midden" of "groot" (zie `Rol`).
    pub rol: &'static str,
}

/// B360: ARNET's eigen proefmodellen (Dunky) zijn alleen getraind op de korte vaste meetopdrachten, niet op de
/// gesprekken en taken van de app. Modelkeuze "auto" kiest ze nooit zelf, ook niet via een rol.
pub fn eigen_proefmodel(model: &str) -> bool {
    model.trim().to_lowercase().starts_with("dunky")
}

/// De drie rollen van de ARNET-modelfamilie. Een rol is een **plek** in de router, geen model: de
/// gebruiker vult er een open model in dat al op de computer staat. ARNET's eigen proefmodel Dunky (B346) hoort hier
/// (nog) niet: het is alleen getraind op vaste meetopdrachten en verzon in een ARIA-proef acties (B360).
#[derive(Clone, Copy, Debug, Serialize, PartialEq, Eq)]
pub enum Rol {
    /// ARNET Dunky: herkennen, doorsturen, eenvoudige taken.
    Klein,
    /// ARNET The Mule: gereedschap gebruiken, werk in meerdere stappen.
    Midden,
    /// ARNET Dark Horse: plannen, rekenen, redeneren.
    Groot,
}

impl Rol {
    pub fn id(self) -> &'static str {
        match self {
            Rol::Klein => "klein",
            Rol::Midden => "midden",
            Rol::Groot => "groot",
        }
    }

    pub fn naam(self) -> &'static str {
        match self {
            Rol::Klein => "Dunky",
            Rol::Midden => "The Mule",
            Rol::Groot => "Dark Horse",
        }
    }
}

/// Welke rol past bij deze taak? Zelfde grenzen als de bestaande keuze klein/groot in `kies`.
pub fn rol(m: &Moeilijkheid) -> Rol {
    if m.score <= 0.20 {
        Rol::Klein
    } else if m.rekenen || m.redeneren || m.score >= 0.55 {
        Rol::Groot
    } else {
        Rol::Midden
    }
}

/// Het lokale (Ollama-)model dat de gebruiker per rol heeft gekozen bij Instellingen. Leeg = ARNET kiest
/// zelf uit wat er op de computer staat (het gedrag van vóór de rollen).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Rollen {
    pub klein: String,
    pub midden: String,
    pub groot: String,
}

impl Rollen {
    pub fn model(&self, r: Rol) -> &str {
        match r {
            Rol::Klein => self.klein.trim(),
            Rol::Midden => self.midden.trim(),
            Rol::Groot => self.groot.trim(),
        }
    }
}

/// Een modelnaam voor een rol: leeg mag, anders zonder spaties en hooguit 100 tekens (zoals elk model).
pub fn geldige_rolnaam(model: &str) -> bool {
    model.len() <= 100 && !model.chars().any(char::is_whitespace)
}

/// "7.6B" → 7.6, "500M" → 0.5, onbekend → 0.
pub fn parameters(s: &str) -> f64 {
    let t = s.trim().to_uppercase();
    let (num, mult) = if let Some(n) = t.strip_suffix('B') { (n, 1.0) } else if let Some(n) = t.strip_suffix('M') { (n, 0.001) } else { (t.as_str(), 1.0) };
    num.trim().parse::<f64>().map(|v| v * mult).unwrap_or(0.0)
}

pub(crate) fn is_embedding(name: &str) -> bool {
    let n = name.to_lowercase();
    n.contains("embed") || n.contains("bge-") || n.contains("minilm")
}

/// B402 (ARIA-feedback): ondersteunde cloud-aanbieders voor slimme modelkeuze per vraag (`model == "auto"`).
/// Wisselt NOOIT van aanbieder: blijft altijd binnen de door de gebruiker gekozen aanbieder.
pub fn cloud_provider_auto(provider: &str) -> bool {
    matches!(provider, "openai" | "anthropic" | "gemini" | "mistral" | "openrouter" | "groq" | "deepseek" | "xai")
}

fn cloud_tier(model: &str) -> Rol {
    let n = model.to_lowercase();
    // Denk- en topmodellen (zoals o3-mini / o4-mini / opus / reasoner) eerst, zodat "o3-mini" niet als licht model telt.
    if ["opus", "o1-", "o3-", "o4-", "reasoner", "large", "gpt-5", "2.5-pro", "codestral", "70b", "deepseek-r1"].iter().any(|k| n.contains(k))
        || n == "o1"
        || n == "o3"
    {
        return Rol::Groot;
    }
    if ["mini", "nano", "haiku", "flash-lite", "flash", "small", "8b", "instant", "fast", "lite"].iter().any(|k| n.contains(k)) {
        return Rol::Klein;
    }
    Rol::Midden
}

fn cloud_default(provider: &str, r: Rol) -> Option<&'static str> {
    Some(match (provider, r) {
        ("openai", Rol::Klein) => "gpt-4o-mini",
        ("openai", Rol::Midden) => "gpt-4o",
        ("openai", Rol::Groot) => "o3-mini",
        ("anthropic", Rol::Klein) => "claude-haiku-4-5",
        ("anthropic", Rol::Midden) => "claude-sonnet-4-5",
        ("anthropic", Rol::Groot) => "claude-opus-5-5",
        ("gemini", Rol::Klein) => "gemini-2.5-flash",
        ("gemini", Rol::Midden | Rol::Groot) => "gemini-2.5-pro",
        ("mistral", Rol::Klein) => "mistral-small-latest",
        ("mistral", Rol::Midden) => "mistral-medium-latest",
        ("mistral", Rol::Groot) => "mistral-large-latest",
        ("deepseek", Rol::Klein | Rol::Midden) => "deepseek-chat",
        ("deepseek", Rol::Groot) => "deepseek-reasoner",
        ("groq", Rol::Klein) => "llama-3.1-8b-instant",
        ("groq", Rol::Midden | Rol::Groot) => "llama-3.3-70b-versatile",
        ("xai", Rol::Klein) => "grok-3-mini",
        ("xai", Rol::Midden | Rol::Groot) => "grok-3",
        _ => return None,
    })
}

/// B402 (ARIA-feedback): kiest bij een cloud-aanbieder met model `"auto"` per vraag een licht, middel of
/// sterk model **binnen diezelfde aanbieder**. Als `beschikbare_modellen` (uit het modelregister) gevuld is,
/// wordt uitsluitend daaruit gekozen (nooit ongeschikte embedding/audio/beeldmodellen).
pub fn kies_cloud(provider: &str, text: &str, beschikbare_modellen: &[String]) -> Option<Keuze> {
    if !cloud_provider_auto(provider) {
        return None;
    }
    let m = moeilijkheid(text);
    let gewenst = if m.code { Rol::Groot } else { rol(&m) };
    let bruikbaar: Vec<&String> = beschikbare_modellen
        .iter()
        .filter(|name| !name.trim().is_empty() && !is_embedding(name) && crate::modelregister::unfit(name).is_none())
        .collect();

    let chosen = if !bruikbaar.is_empty() {
        let pick_tier = |target: Rol| bruikbaar.iter().find(|n| cloud_tier(n) == target).map(|s| (*s).clone());
        match gewenst {
            Rol::Klein => pick_tier(Rol::Klein).or_else(|| pick_tier(Rol::Midden)).or_else(|| pick_tier(Rol::Groot)),
            Rol::Midden => pick_tier(Rol::Midden).or_else(|| pick_tier(Rol::Klein)).or_else(|| pick_tier(Rol::Groot)),
            Rol::Groot => pick_tier(Rol::Groot).or_else(|| pick_tier(Rol::Midden)).or_else(|| pick_tier(Rol::Klein)),
        }
        .or_else(|| Some(bruikbaar[0].clone()))?
    } else {
        cloud_default(provider, gewenst)?.to_string()
    };

    let reden = match gewenst {
        Rol::Klein => format!("Korte of eenvoudige vraag ({}) → licht cloudmodel", m.niveau),
        Rol::Midden => format!("Gewone vraag ({}) → gebalanceerd cloudmodel", m.niveau),
        Rol::Groot => {
            let waarom = if m.code {
                "code"
            } else if m.rekenen {
                "rekenwerk"
            } else {
                "redeneren of analyse"
            };
            format!("Vraag met {waarom} ({}) → sterk cloudmodel", m.niveau)
        }
    };
    Some(Keuze { model: chosen, reden, moeilijkheid: m, rol: gewenst.id() })
}

/// Kies een lokaal model voor deze taak. `geladen` = modellen die Ollama nu in het geheugen heeft.
pub fn kies(text: &str, kandidaten: &[Kandidaat], geladen: &[String]) -> Option<Keuze> {
    kies_met_rollen_en_statistiek(text, kandidaten, geladen, &Rollen::default(), &std::collections::BTreeMap::new())
}

fn fastest_in<'a>(pool: &[&'a Kandidaat], p50_ms: &std::collections::BTreeMap<String, i64>) -> Option<(&'a Kandidaat, i64)> {
    pool.iter()
        .filter_map(|k| p50_ms.get(&k.name).map(|ms| (*k, *ms)))
        .min_by(|a, b| a.1.cmp(&b.1).then(a.0.name.cmp(&b.0.name)))
}

/// B298 (Harness 2.0): zoals `kies`, maar weegt ook de echt gemeten mediaan-reactietijd (`p50_ms` uit
/// `ai_usage`) mee. Alleen voor lokale Ollama-modellen (altijd gratis); nooit een betaalde wissel.
pub fn kies_met_statistiek(
    text: &str,
    kandidaten: &[Kandidaat],
    geladen: &[String],
    p50_ms: &std::collections::BTreeMap<String, i64>,
) -> Option<Keuze> {
    kies_met_rollen_en_statistiek(text, kandidaten, geladen, &Rollen::default(), p50_ms)
}

/// Zoals `kies`, maar een model dat de gebruiker voor de rol van deze taak heeft ingesteld gaat voor,
/// **als het op deze computer staat**. Staat het er niet, dan kiest ARNET uit wat er wel staat en zegt
/// dat erbij. De keuze blijft altijd binnen `kandidaten` (lokaal en gratis): een rol kan nooit naar een
/// betaalde of online AI leiden.
pub fn kies_met_rollen(text: &str, kandidaten: &[Kandidaat], geladen: &[String], rollen: &Rollen) -> Option<Keuze> {
    kies_met_rollen_en_statistiek(text, kandidaten, geladen, rollen, &std::collections::BTreeMap::new())
}

/// Combineert ingestelde rollen (B286/B294) met echt gemeten mediaan-reactietijden (`p50_ms`, B298).
pub fn kies_met_rollen_en_statistiek(
    text: &str,
    kandidaten: &[Kandidaat],
    geladen: &[String],
    rollen: &Rollen,
    p50_ms: &std::collections::BTreeMap<String, i64>,
) -> Option<Keuze> {
    // B360: eigen proefmodellen (Dunky) kiest "auto" nooit, ook niet als rol (zie `eigen_proefmodel`).
    let mut models: Vec<&Kandidaat> = kandidaten.iter().filter(|k| !k.name.is_empty() && !is_embedding(&k.name) && !eigen_proefmodel(&k.name)).collect();
    let zonder_proef = |m: &String| if eigen_proefmodel(m) { String::new() } else { m.clone() };
    let rollen = &Rollen { klein: zonder_proef(&rollen.klein), midden: zonder_proef(&rollen.midden), groot: zonder_proef(&rollen.groot) };
    if models.is_empty() {
        return None;
    }
    models.sort_by(|a, b| a.size_b.partial_cmp(&b.size_b).unwrap_or(std::cmp::Ordering::Equal).then(a.name.cmp(&b.name)));
    let m = moeilijkheid(text);
    let known: Vec<&&Kandidaat> = models.iter().filter(|k| k.size_b > 0.0).collect();
    let smallest = known.first().copied().copied().unwrap_or(models[0]);
    let largest = known.last().copied().copied().unwrap_or(models[models.len() - 1]);
    // ARNET-modellen fase 5: heeft ARNET deze opdracht gemerkt als een vraag over regels die veranderen
    // (de aanwijzing uit `geheugen` staat er dan in), dan gaat hij naar het grootste model. Gemeten op
    // 24-11-2026: zonder nagekeken regel verzon een model van 0,5B of 1,5B in 6 van 6 gevallen een antwoord,
    // een model van 3B in 2 van 6. De vaste nacontrole blijft daarnaast gelden.
    let regels = text.contains(crate::geheugen::RULE_GUIDE);
    let (pick, reden): (&Kandidaat, String) = if regels {
        (largest, "vraag over regels die veranderen: het grootste model (kleine modellen verzinnen hier vaker een antwoord)".into())
    } else if let Some(c) = m.code.then(|| models.iter().find(|k| k.name.to_lowercase().contains("code"))).flatten() {
        (c, "code in de taak: een code-model".into())
    } else if m.score <= 0.20 {
        let small_pool: Vec<&Kandidaat> = models
            .iter()
            .copied()
            .filter(|k| smallest.size_b == 0.0 || k.size_b == 0.0 || k.size_b <= smallest.size_b * 1.5)
            .collect();
        if let Some((fast, ms)) = fastest_in(&small_pool, p50_ms) {
            (fast, format!("eenvoudige taak: snelste gemeten kleine model (mediaan {ms} ms)"))
        } else {
            (smallest, "eenvoudige taak: het kleinste model (sneller, minder geheugen)".into())
        }
    } else if m.rekenen || m.score >= 0.55 || m.redeneren {
        let top_pool: Vec<&Kandidaat> = models
            .iter()
            .copied()
            .filter(|k| largest.size_b > 0.0 && (k.size_b - largest.size_b).abs() < 0.01)
            .collect();
        if top_pool.len() > 1 {
            if let Some((fast, ms)) = fastest_in(&top_pool, p50_ms) {
                (fast, format!("rekenen, redeneren of een moeilijke taak: snelste grootste model (mediaan {ms} ms)"))
            } else {
                (largest, "rekenen, redeneren of een moeilijke taak: het grootste model".into())
            }
        } else {
            (largest, "rekenen, redeneren of een moeilijke taak: het grootste model".into())
        }
    } else {
        let loaded_pool: Vec<&Kandidaat> = models.iter().copied().filter(|k| geladen.iter().any(|g| g == &k.name)).collect();
        if let Some((fast, ms)) = fastest_in(&loaded_pool, p50_ms) {
            (fast, format!("gemiddelde taak: snelste geladen model (mediaan {ms} ms)"))
        } else if let Some(l) = loaded_pool.first().copied() {
            (l, "gemiddelde taak: een model dat al geladen is (geen extra geheugen of wachttijd)".into())
        } else if models.iter().filter(|k| p50_ms.contains_key(&k.name)).count() >= 2 {
            let (fast, ms) = fastest_in(&models, p50_ms).unwrap();
            (fast, format!("gemiddelde taak: snelste gemeten model (mediaan {ms} ms)"))
        } else {
            (largest, "gemiddelde taak: het grootste model".into())
        }
    };
    let r = if regels { Rol::Groot } else { rol(&m) };
    let wens = rollen.model(r);
    let (model, reden) = match models.iter().find(|k| !wens.is_empty() && k.name == wens) {
        Some(k) => (k.name.clone(), format!("rol {} ({}): het model dat jij daarvoor hebt ingesteld{}", r.id(), r.naam(), if regels { " (vraag over regels die veranderen)" } else { "" })),
        None if wens.is_empty() => (pick.name.clone(), reden),
        None => (pick.name.clone(), format!("rol {} ({}): het ingestelde model {wens} staat niet op deze computer; daarom {reden}", r.id(), r.naam())),
    };
    Some(Keuze { model, reden: format!("{reden} (moeilijkheid {:.2}, {})", m.score, m.niveau), moeilijkheid: m, rol: r.id() })
}

/// FastPath fase 4: is een model dat al geladen is naar verwachting sneller klaar dan `keuze`, met laden en later weer
/// terugladen meegeteld? Alleen met echte metingen van alle drie de tijden, en nooit naar een kleiner model. Een model
/// dat de gebruiker voor een rol koos, een code-model en een vraag over regels die veranderen blijven zoals ze zijn.
pub fn liever_geladen(
    text: &str, keuze: Keuze, kandidaten: &[Kandidaat], geladen: &[String], rollen: &Rollen,
    p50_ms: &std::collections::BTreeMap<String, i64>, laden_ms: &std::collections::BTreeMap<String, u64>,
) -> Keuze {
    let zelf_gekozen = [&rollen.klein, &rollen.midden, &rollen.groot].iter().any(|r| **r == keuze.model);
    if geladen.contains(&keuze.model) || zelf_gekozen || keuze.moeilijkheid.code || text.contains(crate::geheugen::RULE_GUIDE) {
        return keuze;
    }
    let grootte = |naam: &str| kandidaten.iter().find(|k| k.name == naam).map_or(0.0, |k| k.size_b);
    let tijd = |naam: &str| Some((*p50_ms.get(naam)?, i64::try_from(*laden_ms.get(naam)?).ok()?));
    let Some((antwoord, laden)) = tijd(&keuze.model) else { return keuze };
    let beter = geladen
        .iter()
        .filter(|g| !is_embedding(g) && !eigen_proefmodel(g) && grootte(&keuze.model) > 0.0 && grootte(g) >= grootte(&keuze.model))
        .filter_map(|g| tijd(g).map(|(a, terug)| (a, terug, g)))
        .filter(|(a, terug, _)| *a <= antwoord.saturating_add(laden).saturating_add(*terug))
        .min_by_key(|(a, _, _)| *a);
    match beter {
        Some((_, _, g)) => Keuze { reden: format!("{g} is al geladen; wisselen naar {} en terug kost naar verwachting meer tijd", keuze.model), model: g.clone(), ..keuze },
        None => keuze,
    }
}

/// De laatste keuze per agent (alleen in het geheugen van dit programma; niets geheims).
#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct LaatsteKeuze {
    pub agent: String,
    pub model: String,
    pub reden: String,
    /// UTC-tijd.
    pub time: String,
}

type Keuzes = std::collections::BTreeMap<String, LaatsteKeuze>;

#[cfg(not(test))]
static LAATSTE: LazyLock<std::sync::Mutex<Keuzes>> = LazyLock::new(Default::default);

#[cfg(not(test))]
fn met_keuzes<R>(f: impl FnOnce(&mut Keuzes) -> R) -> Option<R> {
    LAATSTE.lock().ok().map(|mut m| f(&mut m))
}

// In tests: per test (thread) een eigen lijst. Met één gedeelde lijst overschreven tests die tegelijk dezelfde
// agent gebruiken elkaars keuze, en faalde soms een test die niets fout deed.
#[cfg(test)]
thread_local! {
    static LAATSTE: std::cell::RefCell<Keuzes> = const { std::cell::RefCell::new(Keuzes::new()) };
}

#[cfg(test)]
fn met_keuzes<R>(f: impl FnOnce(&mut Keuzes) -> R) -> Option<R> {
    Some(LAATSTE.with(|m| f(&mut m.borrow_mut())))
}

/// Onthoud welke keuze "auto" voor deze agent maakte (voor ARIA: "welk model gebruik je?").
pub fn onthoud(agent: &str, keuze: &Keuze) {
    met_keuzes(|m| {
        m.insert(agent.to_string(), LaatsteKeuze { agent: agent.to_string(), model: keuze.model.clone(), reden: keuze.reden.clone(), time: crate::store::now() })
    });
}

/// De laatste keuzes van "auto", per agent.
pub fn laatste() -> Vec<LaatsteKeuze> {
    met_keuzes(|m| m.values().cloned().collect()).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn k(n: &str, b: f64) -> Kandidaat {
        Kandidaat { name: n.into(), size_b: b }
    }

    #[test]
    fn moeilijkheid_zoals_openjarvis_en_in_het_nederlands() {
        // Zelfde drempels als OpenJarvis.
        assert_eq!(moeilijkheid("hi").niveau, "triviaal");
        let code = moeilijkheid("Fix this: ```def add(a, b): return a - b```");
        assert!(code.code && code.score > 0.15, "{code:?}");
        let en = moeilijkheid("Explain step by step why the derivative of x^2 is 2x, then compare it with the integral. First prove it, next calculate an example.");
        assert!(en.rekenen && en.redeneren && en.score >= 0.55, "{en:?}");
        let nl = moeilijkheid("Leg stap voor stap uit waarom onze marge daalt en bereken de kostprijs. Vergelijk daarna de voor- en nadelen van twee leveranciers.");
        assert!(nl.rekenen && nl.redeneren && nl.score >= 0.30, "{nl:?}");
        assert!(moeilijkheid("Bedankt!").score < 0.15);
        assert_eq!(moeilijkheid("x".repeat(900).as_str()).max_tokens, 2048, "alleen lang = eenvoudig (20% gewicht)");
        assert!(is_denkmodel("deepseek-r1:7b") && !is_denkmodel("qwen2.5:7b"));
        assert_eq!((parameters("7.6B"), parameters("500M"), parameters("?")), (7.6, 0.5, 0.0));
    }

    #[test]
    fn laadtijd_telt_mee_maar_alleen_met_metingen_en_nooit_naar_kleiner() {
        let models = vec![k("klein", 1.5), k("groot", 7.6)];
        let geen = Rollen { klein: String::new(), midden: String::new(), groot: String::new() };
        let p50 = |kl: i64, gr: i64| std::collections::BTreeMap::from([("klein".to_string(), kl), ("groot".to_string(), gr)]);
        let laden = std::collections::BTreeMap::from([("klein".to_string(), 10_000u64), ("groot".to_string(), 30_000u64)]);
        let kies = |tekst: &str, geladen: &str, rollen: &Rollen, p: &std::collections::BTreeMap<String, i64>, l: &std::collections::BTreeMap<String, u64>| {
            let g = vec![geladen.to_string()];
            let eerst = kies_met_rollen_en_statistiek(tekst, &models, &g, rollen, p).unwrap();
            liever_geladen(tekst, eerst, &models, &g, rollen, p, l).model
        };
        assert_eq!(kies("hoi", "groot", &geen, &p50(5_000, 40_000), &laden), "groot", "40 s is minder dan 5 + 10 + 30 s");
        assert_eq!(kies("hoi", "groot", &geen, &p50(5_000, 60_000), &laden), "klein", "wisselen is sneller");
        assert_eq!(kies("hoi", "groot", &geen, &p50(5_000, 40_000), &Default::default()), "klein", "zonder gemeten laadtijd niets veranderen");
        let zelf = Rollen { klein: "klein".into(), ..geen.clone() };
        assert_eq!(kies("hoi", "groot", &zelf, &p50(5_000, 40_000), &laden), "klein", "de eigen keuze van de gebruiker gaat voor");
        let zwaar = "Leg stap voor stap uit waarom de marge daalt en bereken de kostprijs per product.";
        assert_eq!(kies(zwaar, "klein", &geen, &p50(5_000, 40_000), &laden), "groot", "nooit naar een kleiner model");
    }

    #[test]
    fn kies_klein_voor_eenvoudig_groot_voor_moeilijk_code_voor_code() {
        let models = vec![k("qwen2.5:7b", 7.6), k("llama3.2:1b", 1.2), k("qwen2.5-coder:7b", 7.6), k("nomic-embed-text", 0.1)];
        assert_eq!(kies("Hoi!", &models, &[]).unwrap().model, "llama3.2:1b");
        let hard = kies("Leg stap voor stap uit waarom de omzet daalt en bereken de marge per product.", &models, &[]).unwrap();
        assert!(hard.model.starts_with("qwen2.5") && !hard.model.contains("embed"), "{hard:?}");
        assert_eq!(kies("Waarom faalt `fn main() { }` hier?", &models, &[]).unwrap().model, "qwen2.5-coder:7b");
        // Gemiddeld: liever een model dat al geladen is.
        let mid = kies("Maak een korte productbeschrijving voor een blauwe winterjas met capuchon voor onze webshop.", &models, &["llama3.2:1b".into()]).unwrap();
        assert!(mid.reden.contains("al geladen") || mid.reden.contains("kleinste"), "{mid:?}");
        assert!(kies("hoi", &[k("nomic-embed-text", 0.1)], &[]).is_none(), "geen bruikbaar model");
        assert!(kies("hoi", &[], &[]).is_none());
        let keuze = kies("Hoi!", &models, &[]).unwrap();
        onthoud("test-agent-modelkeuze", &keuze);
        let l = laatste().into_iter().find(|x| x.agent == "test-agent-modelkeuze").unwrap();
        assert_eq!(l.model, "llama3.2:1b");
        assert!(l.reden.contains("kleinste"));
    }

    /// Een andere test die tegelijk dezelfde agent gebruikt, overschrijft de laatste keuze van deze test niet
    /// meer (die botsing liet soms een goede test falen in de volledige ronde).
    #[test]
    fn laatste_keuze_botst_niet_met_een_andere_test() {
        let models = vec![k("qwen2.5:7b", 7.6), k("llama3.2:1b", 1.2)];
        onthoud("klantenservice", &kies("Hoi!", &models, &[]).unwrap());
        let ander = kies("Leg stap voor stap uit waarom de omzet daalt en bereken de marge per product.", &models, &[]).unwrap();
        assert_ne!(ander.model, "llama3.2:1b");
        std::thread::spawn(move || onthoud("klantenservice", &ander)).join().unwrap();
        assert_eq!(laatste().into_iter().find(|l| l.agent == "klantenservice").unwrap().model, "llama3.2:1b");
    }

    #[test]
    fn b247_kies_met_statistiek_kiest_snelste_gemeten_model() {
        let models = vec![k("phi3:1.5b", 1.5), k("llama3.2:1.2b", 1.2), k("qwen2.5:7b", 7.6)];
        let mut p50 = std::collections::BTreeMap::new();
        p50.insert("llama3.2:1.2b".into(), 950);
        p50.insert("phi3:1.5b".into(), 280);
        p50.insert("qwen2.5:7b".into(), 1400);
        let easy = kies_met_statistiek("Hoi!", &models, &[], &p50).unwrap();
        assert_eq!(easy.model, "phi3:1.5b", "kiest snelste gemeten kleine model");
        assert!(easy.reden.contains("280 ms"), "{}", easy.reden);
        let mid = kies_met_statistiek(
            "Maak een korte productbeschrijving voor een blauwe winterjas met capuchon voor onze webshop.",
            &models,
            &["qwen2.5:7b".into(), "phi3:1.5b".into()],
            &p50,
        )
        .unwrap();
        assert_eq!(mid.model, "phi3:1.5b", "kiest snelste geladen model bij gemiddelde taak");
        assert!(mid.reden.contains("280 ms"), "{}", mid.reden);
    }

    #[test]
    fn rollen_klein_midden_groot_alleen_uit_modellen_op_deze_computer() {
        let models = vec![k("qwen2.5:7b", 7.6), k("qwen2.5:1.5b", 1.5), k("qwen2.5:3b", 3.1), k("nomic-embed-text", 0.1)];
        let eenvoudig = "Hoi!";
        // Meerdere deelvragen in een wat langere tekst, zonder rekenen of redeneren: een gemiddelde taak.
        let gemiddeld = "Welke kleur heeft de jas? Welke maat is er? Is er een capuchon? Wat is de prijs? Zet dit kort onder elkaar voor de productpagina van onze webshop.";
        let moeilijk = "Leg stap voor stap uit waarom de omzet daalt en bereken de marge per product.";
        assert_eq!(rol(&moeilijkheid(eenvoudig)), Rol::Klein);
        assert_eq!(rol(&moeilijkheid(gemiddeld)), Rol::Midden);
        assert_eq!(rol(&moeilijkheid(moeilijk)), Rol::Groot);
        // Niets ingesteld: precies de keuze van vóór de rollen, met de rol erbij.
        let leeg = Rollen::default();
        for t in [eenvoudig, gemiddeld, moeilijk] {
            let oud = kies(t, &models, &[]).unwrap();
            let nieuw = kies_met_rollen(t, &models, &[], &leeg).unwrap();
            assert_eq!(oud, nieuw);
        }
        assert_eq!(kies(eenvoudig, &models, &[]).unwrap().rol, "klein");
        // Ingesteld en aanwezig: dat model, per rol.
        let rollen = Rollen { klein: "qwen2.5:1.5b".into(), midden: " qwen2.5:3b ".into(), groot: "qwen2.5:7b".into() };
        let m = kies_met_rollen(gemiddeld, &models, &["qwen2.5:7b".into()], &rollen).unwrap();
        assert_eq!((m.model.as_str(), m.rol), ("qwen2.5:3b", "midden"));
        assert!(m.reden.contains("The Mule") && m.reden.contains("ingesteld"), "{m:?}");
        assert_eq!(kies_met_rollen(eenvoudig, &models, &[], &rollen).unwrap().model, "qwen2.5:1.5b");
        assert_eq!(kies_met_rollen(moeilijk, &models, &[], &rollen).unwrap().model, "qwen2.5:7b");
        // Ingesteld maar niet op deze computer (ook niet een betaald model of een zoekmodel): nooit dat
        // model, altijd een model uit de lijst, en de reden zegt het eerlijk.
        for wens in ["gpt-5", "claude-opus", "nomic-embed-text", "qwen2.5:14b"] {
            let r = Rollen { klein: wens.into(), midden: wens.into(), groot: wens.into() };
            for t in [eenvoudig, gemiddeld, moeilijk] {
                let c = kies_met_rollen(t, &models, &[], &r).unwrap();
                assert!(models.iter().any(|x| x.name == c.model) && c.model != wens && !is_embedding(&c.model), "{c:?}");
                assert!(c.reden.contains("staat niet op deze computer"), "{c:?}");
                assert_eq!(c.model, kies(t, &models, &[]).unwrap().model);
            }
        }
        // Geen enkel bruikbaar model: geen keuze (de aanroeper geeft een eerlijke fout), ook met rollen.
        assert!(kies_met_rollen(eenvoudig, &[], &[], &rollen).is_none());
        assert!(geldige_rolnaam("") && geldige_rolnaam("qwen2.5:7b") && !geldige_rolnaam("qwen 7b") && !geldige_rolnaam(&"x".repeat(101)));
    }

    #[test]
    fn eigen_proefmodel_wordt_nooit_vanzelf_gekozen() {
        // B360: Dunky verzon in een ARIA-proef acties. Als kleinste model (zonder rol) niet gekozen...
        let models = [k("dunky:v0.7", 1.5), k("qwen2.5:3b", 3.1)];
        let leeg = Rollen { klein: String::new(), midden: String::new(), groot: String::new() };
        assert_eq!(kies_met_rollen("Hoi", &models, &[], &leeg).unwrap().model, "qwen2.5:3b");
        // ...en ook niet als het in een rol staat (dan valt de rol weg, met de gewone keuze).
        let rol = Rollen { klein: "dunky:v0.7".into(), midden: "dunky:v0.7".into(), groot: "dunky:v0.7".into() };
        for t in ["Hoi", "Leg stap voor stap uit waarom de marge daalt en bereken de kostprijs per product."] {
            assert_eq!(kies_met_rollen(t, &models, &[], &rol).unwrap().model, "qwen2.5:3b", "{t}");
        }
        // Alleen Dunky: geen keuze (de aanroeper zegt eerlijk waarom).
        assert!(kies_met_rollen("Hoi", &[k("dunky:v0.7", 1.5)], &[], &leeg).is_none());
        assert!(eigen_proefmodel("Dunky:v0.8") && !eigen_proefmodel("qwen2.5:1.5b"));
    }

    #[test]
    fn vraag_over_regels_die_veranderen_gaat_naar_het_grootste_model() {
        let models = vec![k("qwen2.5:7b", 7.6), k("qwen2.5:1.5b", 1.5), k("qwen2.5-coder:7b", 7.6), k("nomic-embed-text", 0.1)];
        let vraag = "Wat zegt het beleid van bol?";
        // Zonder de aanwijzing van ARNET is dit een eenvoudige vraag: het kleinste model.
        let los = kies(vraag, &models, &[]).unwrap();
        assert_eq!((los.model.as_str(), los.rol), ("qwen2.5:1.5b", "klein"));
        // Met de aanwijzing (zoals `geheugen::context` die toevoegt): het grootste model, rol groot.
        let gemerkt = format!("{}\n{vraag}", crate::geheugen::no_rule_notice());
        let c = kies(&gemerkt, &models, &["qwen2.5:1.5b".into()]).unwrap();
        assert_eq!(c.rol, "groot");
        assert!(c.model.contains("7b") && c.reden.contains("regels die veranderen"), "{c:?}");
        // Het model dat de gebruiker voor de rol groot heeft ingesteld gaat voor, als het er staat.
        let rollen = Rollen { klein: "qwen2.5:1.5b".into(), midden: String::new(), groot: "qwen2.5:7b".into() };
        let c = kies_met_rollen(&gemerkt, &models, &[], &rollen).unwrap();
        assert_eq!(c.model, "qwen2.5:7b");
        assert!(c.reden.contains("ingesteld") && c.reden.contains("regels die veranderen"), "{c:?}");
        // Het woord btw alleen is niet genoeg: het gaat om de aanwijzing die ARNET zelf toevoegt, zodat de
        // instructies van een agent ("volg het retourbeleid") niet elke taak naar het grootste model sturen.
        assert_eq!(kies("Volg het retourbeleid. Hoi!", &models, &[]).unwrap().rol, "klein");
        // Eén model op de computer: dat model, ook voor een regelvraag (er is niets groters).
        assert_eq!(kies(&gemerkt, &[k("qwen2.5:1.5b", 1.5)], &[]).unwrap().model, "qwen2.5:1.5b");
    }

    #[test]
    fn creatieve_woordparen_zoals_openjarvis() {
        // "write ... story" en "generate ... code" tellen als creatief, alleen in die volgorde en op één regel.
        assert_eq!(moeilijkheid("Write a story about the weather").score, 0.165);
        assert_eq!(moeilijkheid("Generate some code for me please").score, 0.165);
        assert_eq!(moeilijkheid("A story to write about the weather").score, 0.06);
        assert_eq!(moeilijkheid("Write it down\nthe story about the weather").score, 0.06);
    }

    #[test]
    fn b402_cloud_auto_kiest_licht_voor_groet_en_sterk_voor_roas_en_code() {
        let openai_models: Vec<String> = ["text-embedding-3-small", "gpt-4o-mini", "gpt-4o", "o3-mini"]
            .into_iter()
            .map(String::from)
            .collect();
        let groet = kies_cloud("openai", "hoi", &openai_models).unwrap();
        assert_eq!(groet.model, "gpt-4o-mini");
        assert_eq!(groet.rol, "klein");

        let roas = kies_cloud("openai", "Bereken mijn ROAS en vergelijk de marge van mijn campagnes", &openai_models).unwrap();
        assert_eq!(roas.model, "o3-mini");
        assert_eq!(roas.rol, "groot");

        let code = kies_cloud("anthropic", "Leg uit waarom `fn guard() {}` faalt", &["claude-haiku-4-5".into(), "claude-sonnet-4-5".into(), "claude-opus-5-5".into()]).unwrap();
        assert_eq!(code.model, "claude-opus-5-5");
        assert_eq!(code.rol, "groot");

        // Zonder opgehaalde lijst gebruikt het bekende standaardmodellen voor diezelfde aanbieder.
        assert_eq!(kies_cloud("anthropic", "hoi", &[]).unwrap().model, "claude-haiku-4-5");
        assert!(kies_cloud("ollama", "hoi", &[]).is_none(), "ollama blijft via de lokale router");
    }

    /// Meting en vergelijking met OpenJarvis (B143). Handmatig, in release-stand:
    /// `ARNET_BENCH=../../tools/bench cargo test --release --lib meting_ -- --ignored --nocapture`
    #[test]
    #[ignore]
    fn meting_vergelijking_met_openjarvis() {
        use std::time::Instant;
        let dir = std::path::PathBuf::from(std::env::var("ARNET_BENCH").expect("ARNET_BENCH=<map met vragen-en.txt>"));
        let vragen: Vec<String> = std::fs::read_to_string(dir.join("vragen-en.txt")).unwrap().lines().map(str::to_string).collect();
        // 1. Moeilijkheid: zelfde vragen als het OpenJarvis-script, 20 keer.
        let start = Instant::now();
        let mut uit = Vec::new();
        for _ in 0..20 {
            uit = vragen.iter().map(|v| moeilijkheid(v)).collect::<Vec<_>>();
        }
        let t = start.elapsed();
        std::fs::write(dir.join("uitkomst-arnet.tsv"), uit.iter().map(|m| format!("{:.3}\t{}\n", m.score, m.niveau)).collect::<String>()).unwrap();
        println!("ARNET (Rust): {} vragen x 20 = {} keer in {:.1} ms -> {:.2} µs per vraag", vragen.len(), vragen.len() * 20, t.as_secs_f64() * 1000.0, t.as_secs_f64() / (vragen.len() * 20) as f64 * 1e6);
        // 2. Scanner op een grote uitkomst van gereedschap (±100 kB), 50 keer.
        let big = "Productinfo en prijzen voor de winkel. ".repeat(2_600);
        let start = Instant::now();
        for _ in 0..50 {
            assert!(crate::injectie::scan(&big).schoon);
        }
        println!("Scanner: {} kB tekst in {:.2} ms per keer", big.len() / 1024, start.elapsed().as_secs_f64() * 1000.0 / 50.0);
        // 3. Werkwijzen zoeken in 200 taken met elk 6 stappen, 50 keer.
        let tools = ["web.lezen", "gegevens.vraag", "document.maken", "mail.concept", "team.bord_lezen", "agenda.lezen"];
        let sporen: Vec<(Vec<String>, f64, String)> = (0..200).map(|i| ((0..6).map(|j| tools[(i + j * 7) % tools.len()].to_string()).collect(), if i % 4 == 0 { 0.0 } else { 1.0 }, format!("Taak {i}"))).collect();
        let start = Instant::now();
        for _ in 0..50 {
            let _ = crate::werkwijzen::ontdek_in(&sporen, 3, 0.6);
        }
        println!("Werkwijzen: 200 taken in {:.2} ms per keer", start.elapsed().as_secs_f64() * 1000.0 / 50.0);
    }
}
