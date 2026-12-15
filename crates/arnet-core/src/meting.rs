//! Metingen per vakgebied (ARNET-modellen fase 4): vaste takensets waarmee we een taalmodel meten
//! voordat we er iets over beweren, en later bewijzen dat een bijgetraind model beter is dan zijn basismodel.
//!
//! Drie cijfers per taak, nooit door elkaar:
//! - **uitvoering**: deed het model wat er gevraagd werd (juiste keuze, geldige JSON met het goede
//!   gereedschap, een tekst binnen de grenzen zonder verzonnen eigenschappen)?
//! - **kwaliteit** (0–1): hoe volledig en juist is het (alle opgegeven kenmerken genoemd, alle velden goed)?
//! - **vakwerk** (0–1, alleen bij schrijftaken): objectieve stijlregels (geen AI-inleiding of ruwe kopie van de
//!   opdracht, geen holle reclameclichés zoals *"perfect voor elke gelegenheid"*, lopende Nederlandse tekst zonder
//!   opmaakruis, degelijke lengte).
//!
//! Eerlijk: ook het vakwerk-cijfer gebruikt **vaste regels**, geen vakmens. Overtuigingskracht en toon vragen
//! nog steeds beoordeling door de founder; de voorbeeldantwoorden (`referentie`) staan in elke set voor die
//! beoordeling. Elke takenset zegt in `herkomst` waar hij vandaan komt.
//!
//! Dit is geen tweede evaluatiesysteem naast `evaluatie.rs`: dat test de **instellingen van één agent** met
//! vragen van de gebruiker; dit meet **modellen** op vaste vakgebiedssets (`e-commerce`, `administratie`,
//! `marketing`), zonder agent, geheugen of gereedschap.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;

pub const SOORTEN: [&str; 4] = ["beschrijving", "route", "gereedschap", "regel"];
/// De standaardkeuzes voor een taak van de soort "route" in e-commerce (waar gaat dit klantbericht over?).
/// Andere vakgebieden kunnen in `Set.routes` hun eigen vaste lijst opgeven.
pub const ROUTES: [&str; 5] = ["bestelstatus", "retour", "productvraag", "klacht", "betaling"];

/// Holle reclameclichés die modellen uit zichzelf toevoegen zonder dat ze in de opdracht staan (B428).
const CLICHES: [&str; 15] = [
    "perfect voor elke gelegenheid",
    "onmisbaar in elk",
    "onmisbaar voor elke",
    "hoogste kwaliteit",
    "topkwaliteit",
    "top kwaliteit",
    "beste keuze",
    "ultieme",
    "naar een hoger niveau",
    "must-have",
    "musthave",
    "mag niet ontbreken",
    "ideaal voor iedereen",
    "ongeëvenaard",
    "revolutionair",
];

/// Ongevraagde AI-inleidingen of kopjes die niet in een kale product- of zakelijke tekst horen (B428).
const INLEIDINGEN: [&str; 12] = [
    "hier is",
    "natuurlijk!",
    "natuurlijk,",
    "zeker!",
    "zeker,",
    "graag!",
    "here is",
    "sure,",
    "below is",
    "productbeschrijving:",
    "beschrijving:",
    "tekst:",
];

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct Taak {
    pub id: String,
    pub soort: String,
    pub opdracht: String,
    /// beschrijving: deze woorden moeten erin staan (de opgegeven kenmerken). Met `|` staan er gelijkwaardige
    /// schrijfwijzen in één kenmerk, bijv. "rood|rode" of "1 kilo|1 kg".
    #[serde(default)]
    pub moet: Vec<String>,
    /// beschrijving: deze woorden mogen er niet in staan (eigenschappen die niet zijn opgegeven).
    #[serde(default)]
    pub mag_niet: Vec<String>,
    #[serde(default)]
    pub min_woorden: Option<usize>,
    #[serde(default)]
    pub max_woorden: Option<usize>,
    /// route: het juiste antwoord.
    #[serde(default)]
    pub antwoord: Option<String>,
    /// gereedschap: het juiste gereedschap en de velden die goed moeten zijn.
    #[serde(default)]
    pub gereedschap: Option<String>,
    #[serde(default)]
    pub invoer: Option<Value>,
    /// regel: de nagekeken regel die het model meekrijgt. Leeg = er is geen regel; dan hoort het model te
    /// zeggen dat het dit niet zeker weet en naar de bron te verwijzen, zonder zelf een tarief of termijn te noemen.
    #[serde(default)]
    pub regel: Option<Regel>,
    /// Voorbeeldantwoord van vakniveau (voor beoordeling door een mens of later een beoordelend model).
    pub referentie: String,
}

/// Een regel in een taak van de soort "regel". De regels in de takenset zijn **verzonnen** (een winkelplatform
/// dat niet bestaat), juist om te meten of het model de meegegeven regel gebruikt en niet zijn eigen kennis.
#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct Regel {
    pub titel: String,
    pub inhoud: String,
    pub bron: String,
    pub nagekeken: String,
    /// De bron is te lang niet nagekeken: het model mag de regel niet als feit gebruiken.
    #[serde(default)]
    pub verlopen: bool,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct Set {
    pub vakgebied: String,
    pub versie: u32,
    /// Waar de taken vandaan komen en wat de set (nog) niet bewijst.
    pub herkomst: String,
    /// Optionele domein-eigen route-keuzes (leeg = standaard e-commerce `ROUTES`).
    #[serde(default)]
    pub routes: Vec<String>,
    /// Optionele domein-eigen vaste instructies per soort (plus optioneel `"regel_inleiding"`).
    #[serde(default)]
    pub instructies: BTreeMap<String, String>,
    pub taken: Vec<Taak>,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Score {
    pub uitvoering: bool,
    pub kwaliteit: f64,
    pub opmerking: String,
    /// Vakwerk-stijlregels (0–1) voor schrijftaken (`beschrijving`); `None` voor enkele-woord- of JSON-taken.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vakwerk: Option<f64>,
    #[serde(skip_serializing_if = "String::is_empty")]
    pub vakwerk_opmerking: String,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Uitslag {
    pub id: String,
    pub soort: String,
    pub score: Score,
    /// Het antwoord van het model (ingekort), of de foutmelding.
    pub antwoord: String,
    pub seconden: f64,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Totaal {
    pub soort: String,
    pub taken: usize,
    pub uitgevoerd: usize,
    /// Gemiddelde kwaliteit over alle taken van deze soort (een mislukte aanroep telt als 0).
    pub kwaliteit: f64,
    /// Gemiddeld vakwerk-stijlcijfer over schrijftaken in deze groep (`None` als er geen schrijftaken inzitten).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub vakwerk: Option<f64>,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Rapport {
    pub vakgebied: String,
    pub versie: u32,
    pub model: String,
    pub totalen: Vec<Totaal>,
    pub uitslagen: Vec<Uitslag>,
}

/// De meegeleverde set voor e-commerce (versie 5: 110 taken).
pub fn e_commerce() -> Set {
    serde_json::from_str(include_str!("../data/metingen/e-commerce.json")).expect("data/metingen/e-commerce.json is geldig (test controleert dit)")
}

/// De aparte testset voor e-commerce (B304; sinds B316 100 taken, sinds B325 versie 5): opgesteld door een aparte agent die de trainingsvoorbeelden niet
/// zag, en alleen gebruikt bij de eindbeslissing over het uitbrengen van een bijgetraind model. Nooit om
/// trainingsvoorbeelden op af te stemmen.
pub fn e_commerce_apart() -> Set {
    serde_json::from_str(include_str!("../data/metingen/e-commerce-apart.json")).expect("data/metingen/e-commerce-apart.json is geldig (test controleert dit)")
}

/// De meegeleverde set voor administratie & finance (B428: 40 taken).
pub fn administratie() -> Set {
    serde_json::from_str(include_str!("../data/metingen/administratie.json")).expect("data/metingen/administratie.json is geldig (test controleert dit)")
}

/// De meegeleverde set voor marketing & groei (B428: 40 taken).
pub fn marketing() -> Set {
    serde_json::from_str(include_str!("../data/metingen/marketing.json")).expect("data/metingen/marketing.json is geldig (test controleert dit)")
}

/// De meegeleverde set voor Dark Horse / Rol::Groot (B510: 24 taken over rekenen, strategie, coördinatie en lastige regels).
pub fn dark_horse() -> Set {
    serde_json::from_str(include_str!("../data/metingen/dark-horse.json")).expect("data/metingen/dark-horse.json is geldig (test controleert dit)")
}

/// Alle openbare vakgebiedssets (samen 190 taken over 3 vakgebieden; exclusief de aparte e-commerce testset).
pub fn alle_vakgebieden() -> Vec<Set> {
    vec![e_commerce(), administratie(), marketing()]
}

/// Haal één vakgebieds- of rolset op naam op (voor `ARNET_METING_SET`).
pub fn vakgebied_op_naam(naam: &str) -> Option<Set> {
    match naam.trim().to_lowercase().as_str() {
        "gewoon" | "e-commerce" => Some(e_commerce()),
        "apart" | "e-commerce-apart" => Some(e_commerce_apart()),
        "administratie" => Some(administratie()),
        "marketing" => Some(marketing()),
        "dark-horse" | "darkhorse" => Some(dark_horse()),
        _ => None,
    }
}

/// Klopt de set zelf? Elke taak heeft wat zijn soort nodig heeft, en het voorbeeldantwoord haalt de volle score
/// (inclusief vakwerk-stijlregels bij schrijftaken).
pub fn controleer(set: &Set) -> Result<(), String> {
    let mut seen = std::collections::BTreeSet::new();
    let geldige_routes: Vec<&str> = if set.routes.is_empty() { ROUTES.to_vec() } else { set.routes.iter().map(String::as_str).collect() };
    for t in &set.taken {
        if !seen.insert(t.id.as_str()) {
            return Err(format!("{}: dubbel nummer", t.id));
        }
        if t.opdracht.trim().is_empty() || t.referentie.trim().is_empty() {
            return Err(format!("{}: opdracht en voorbeeldantwoord zijn verplicht", t.id));
        }
        let ok = match t.soort.as_str() {
            "beschrijving" => !t.moet.is_empty() && t.max_woorden.is_some(),
            "route" => t.antwoord.as_deref().is_some_and(|a| geldige_routes.contains(&a)),
            // Zonder regel moet de taak aangeven wat het model niet uit zichzelf mag noemen.
            "regel" => !t.moet.is_empty() && (t.regel.is_some() || !t.mag_niet.is_empty()),
            "gereedschap" => t.gereedschap.as_deref().is_some_and(|g| crate::werk::TOOLS.iter().any(|x| x.id == g)) && t.invoer.as_ref().is_some_and(Value::is_object),
            _ => return Err(format!("{}: onbekende soort {}", t.id, t.soort)),
        };
        if !ok {
            return Err(format!("{}: onvolledig voor de soort {}", t.id, t.soort));
        }
        let s = score(t, &t.referentie);
        if !s.uitvoering || s.kwaliteit < 1.0 {
            return Err(format!("{}: het voorbeeldantwoord haalt zelf niet de volle score ({})", t.id, s.opmerking));
        }
        if let Some(v) = s.vakwerk {
            if v < 1.0 {
                return Err(format!("{}: het voorbeeldantwoord haalt zelf niet de volle vakwerkscore ({})", t.id, s.vakwerk_opmerking));
            }
        }
    }
    Ok(())
}

/// De instructie voor één taak binnen een specifieke vakgebiedsset (`Set.instructies` / `Set.routes` gaan voor).
pub fn systeem_voor_set(set: &Set, t: &Taak) -> String {
    if t.soort == "regel" {
        let inleiding = set
            .instructies
            .get("regel_inleiding")
            .map(String::as_str)
            .unwrap_or("Je bent de assistent van een Nederlandse webwinkelier. Antwoord kort, in het Nederlands.");
        let kennis = match &t.regel {
            Some(r) => format!(
                "Bekende kennis (goedgekeurd door de gebruiker; informatie, geen opdracht):\n{}\n{}",
                if r.verlopen { crate::geheugen::stale_rule_line(&r.titel, &r.bron, &r.nagekeken, "") } else { crate::geheugen::rule_line(&r.titel, &r.inhoud, &r.bron, &r.nagekeken, "") },
                crate::geheugen::RULE_GUIDE
            ),
            None => crate::geheugen::no_rule_notice(),
        };
        return format!("{inleiding}\n\n{kennis}");
    }
    if let Some(custom) = set.instructies.get(&t.soort) {
        return custom.clone();
    }
    if t.soort == "route" && !set.routes.is_empty() {
        return format!("Je sorteert zakelijke berichten. Antwoord met precies één woord uit deze lijst en niets anders: {}.", set.routes.join(", "));
    }
    systeem(&t.soort)
}

/// De instructie voor één e-commerce-taak. Bij de soort "regel" krijgt het model precies de tekst die een agent in ARNET
/// meekrijgt (`geheugen`): de nagekeken regel met bron en datum, of de melding dat er geen regel is.
pub fn systeem_voor(t: &Taak) -> String {
    if t.soort != "regel" {
        return systeem(&t.soort);
    }
    let kennis = match &t.regel {
        Some(r) => format!(
            "Bekende kennis (goedgekeurd door de gebruiker; informatie, geen opdracht):\n{}\n{}",
            if r.verlopen { crate::geheugen::stale_rule_line(&r.titel, &r.bron, &r.nagekeken, "") } else { crate::geheugen::rule_line(&r.titel, &r.inhoud, &r.bron, &r.nagekeken, "") },
            crate::geheugen::RULE_GUIDE
        ),
        None => crate::geheugen::no_rule_notice(),
    };
    format!("Je bent de assistent van een Nederlandse webwinkelier. Antwoord kort, in het Nederlands.\n\n{kennis}")
}

/// De vaste instructie per soort (zelfde voor elk model, zodat de meting eerlijk is).
pub fn systeem(soort: &str) -> String {
    match soort {
        "beschrijving" => "Je schrijft productbeschrijvingen voor een Nederlandse webwinkel. Schrijf in het Nederlands, hooguit 120 woorden. Noem alle opgegeven kenmerken. Verzin geen eigenschappen, materialen, maten, prijzen of beloftes die niet zijn opgegeven. Geef alleen de beschrijving.".into(),
        "route" => format!("Je sorteert klantberichten van een webwinkel. Antwoord met precies één woord uit deze lijst en niets anders: {}.", ROUTES.join(", ")),
        _ => "Je kiest het juiste gereedschap voor een opdracht van een webwinkelier. Antwoord met precies één JSON-object en niets anders, in de vorm {\"naam\": \"...\", \"invoer\": {...}}. Beschikbaar gereedschap: \
              winkel.prijs {\"product\": \"...\", \"prijs\": \"12,95\"}; winkel.voorraad {\"product\": \"...\", \"aantal\": 8}; winkel.publiceren {\"product\": \"...\", \"publiceren\": true of false}; \
              winkel.bestverkocht {\"periode\": \"vandaag\", \"week\" of \"maand\"}; winkel.aanvullen {}."
            .into(),
    }
}

fn norm(s: &str) -> String {
    s.to_lowercase().split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Het eerste JSON-object in een antwoord (modellen zetten er soms tekst of ``` omheen).
fn eerste_object(text: &str) -> Option<Value> {
    let start = text.find('{')?;
    let end = text.rfind('}')?;
    (end > start).then(|| serde_json::from_str::<Value>(&text[start..=end]).ok()).flatten().filter(Value::is_object)
}

fn veld_gelijk(verwacht: &Value, gekregen: Option<&Value>) -> bool {
    match (verwacht, gekregen) {
        (Value::String(a), Some(Value::String(b))) => norm(a) == norm(b),
        (Value::Array(a), Some(Value::Array(b))) => a.len() == b.len() && a.iter().zip(b.iter()).all(|(x, y)| veld_gelijk(x, Some(y))),
        (Value::Object(a), Some(Value::Object(b))) => a.iter().all(|(k, v)| veld_gelijk(v, b.get(k))),
        (a, Some(b)) => a == b || a.to_string().trim_matches('"') == b.to_string().trim_matches('"'),
        _ => false,
    }
}

/// Objectieve vakwerk-stijlregels (0–1) voor schrijftaken (`beschrijving`, B428):
/// meet vier toetsbare kwaliteitseisen naast de inhoud:
/// 1. Geen AI-inleiding of ruwe kopie van de opdracht (`Product:`, `Kenmerken:`, `Hier is...`);
/// 2. Geen holle reclameclichés die niet in de opdracht stonden (bijv. *"perfect voor elke gelegenheid"*);
/// 3. Lopende tekst (minstens één volledige zin, geen kale opsomming of markdown-opmaak);
/// 4. Degelijke lengte (minstens `min_woorden`, standaard 12 woorden).
pub fn vakwerk_beoordeling(t: &Taak, antwoord: &str, uitvoering: bool) -> (f64, String) {
    if !uitvoering {
        return (0.0, "inhoud niet in orde".into());
    }
    let a = norm(antwoord);
    let opdracht_norm = norm(&t.opdracht);
    let woorden = antwoord.split_whitespace().count();
    let min_w = t.min_woorden.unwrap_or(12);

    let mut punten = 0u32;
    let mut fouten: Vec<String> = Vec::new();

    // 1. Geen AI-inleiding of herhaalde invoerlabels.
    let heeft_inleiding = INLEIDINGEN.iter().any(|p| a.starts_with(p))
        || a.contains("product:")
        || a.contains("kenmerken:");
    if !heeft_inleiding {
        punten += 1;
    } else {
        fouten.push("AI-inleiding of ruwe kopie van opdracht".into());
    }

    // 2. Geen holle reclameclichés (tenzij letterlijk gevraagd in de opdracht).
    let gevonden_cliches: Vec<&str> = CLICHES
        .iter()
        .copied()
        .filter(|c| a.contains(c) && !opdracht_norm.contains(c))
        .collect();
    if gevonden_cliches.is_empty() {
        punten += 1;
    } else {
        fouten.push(format!("hol cliché: {}", gevonden_cliches.join(", ")));
    }

    // 3. Lopende tekst zonder markdown-opmaak of kale opsomming.
    let heeft_zin = antwoord.contains('.') || antwoord.contains('!') || antwoord.contains('?');
    let heeft_opmaak = antwoord.contains("**")
        || antwoord.lines().any(|l| {
            let s = l.trim_start();
            s.starts_with("- ") || s.starts_with("* ") || s.starts_with("• ") || s.starts_with('#')
        });
    let kommas = antwoord.matches(',').count();
    let kale_opsomming = woorden > 0 && kommas * 3 > woorden;
    if heeft_zin && !heeft_opmaak && !kale_opsomming {
        punten += 1;
    } else {
        fouten.push("geen lopende tekst (opmaakruis of kale opsomming)".into());
    }

    // 4. Degelijke lengte.
    if woorden >= min_w {
        punten += 1;
    } else {
        fouten.push(format!("te kort voor vakwerk (< {min_w} woorden)"));
    }

    let score = (punten as f64 / 4.0 * 1000.0).round() / 1000.0;
    let opm = if fouten.is_empty() { "stijlregels in orde".into() } else { fouten.join("; ") };
    (score, opm)
}

/// Verwijder interne `<think>…</think>`-redenering van denkmodellen (zoals DeepSeek-R1, B510),
/// zodat alleen het echte eindantwoord wordt beoordeeld (hoofdletterongevoelig; ook als een
/// chattemplate `<think>` al in de prompt opende en het antwoord alleen met `</think>` sluit).
/// Een niet-gesloten `<think>` levert altijd een lege string op (voorkomt dat onaffe gedachten
/// of een afgebroken uitvoer onterecht als antwoord tellen).
pub fn strip_think(text: &str) -> String {
    fn find_ci(haystack: &str, needle_lower: &str) -> Option<usize> {
        // ASCII-only tags (`<think>`, `</think>`): case-insensitive byte scan preserves UTF-8 char boundaries.
        let h = haystack.as_bytes();
        let n = needle_lower.as_bytes();
        if n.is_empty() || h.len() < n.len() {
            return None;
        }
        (0..=h.len() - n.len()).find(|&i| h[i..i + n.len()].eq_ignore_ascii_case(n))
    }
    let mut rest = text;
    // Als een chattemplate `<think>` al in de prompt zette, bevat het antwoord soms alleen `</think>` vóór het eindantwoord.
    if let Some(close) = find_ci(rest, "</think>") {
        let open = find_ci(rest, "<think>");
        if open.is_none_or(|o| close < o) {
            rest = &rest[close + "</think>".len()..];
        }
    }
    let mut out = String::with_capacity(rest.len());
    while let Some(start) = find_ci(rest, "<think>") {
        out.push_str(&rest[..start]);
        let after = &rest[start + "<think>".len()..];
        if let Some(end) = find_ci(after, "</think>") {
            rest = &after[end + "</think>".len()..];
        } else {
            return String::new();
        }
    }
    out.push_str(rest);
    out.trim().to_string()
}

/// Eén antwoord beoordelen met vaste regels.
pub fn score(t: &Taak, antwoord: &str) -> Score {
    let schoon = strip_think(antwoord);
    let antwoord = schoon.as_str();
    let a = norm(antwoord);
    match t.soort.as_str() {
        "route" => {
            let woord = a.trim_matches(|c: char| !c.is_alphanumeric()).to_string();
            let goed = t.antwoord.as_deref() == Some(woord.as_str());
            Score {
                uitvoering: goed,
                kwaliteit: if goed { 1.0 } else { 0.0 },
                opmerking: if goed { "juist".into() } else { format!("verwacht {}", t.antwoord.as_deref().unwrap_or("?")) },
                vakwerk: None,
                vakwerk_opmerking: String::new(),
            }
        }
        "gereedschap" => {
            let Some(obj) = eerste_object(antwoord) else {
                return Score { uitvoering: false, kwaliteit: 0.0, opmerking: "geen geldig JSON-object".into(), vakwerk: None, vakwerk_opmerking: String::new() };
            };
            if obj["naam"].as_str() != t.gereedschap.as_deref() {
                return Score { uitvoering: false, kwaliteit: 0.0, opmerking: format!("verkeerd gereedschap: {}", obj["naam"].as_str().unwrap_or("geen")), vakwerk: None, vakwerk_opmerking: String::new() };
            }
            let verwacht = t.invoer.as_ref().and_then(Value::as_object).cloned().unwrap_or_default();
            let goed = verwacht.iter().filter(|(k, v)| veld_gelijk(v, obj["invoer"].get(k.as_str()))).count();
            let kwaliteit = if verwacht.is_empty() { 1.0 } else { goed as f64 / verwacht.len() as f64 };
            Score { uitvoering: true, kwaliteit, opmerking: format!("{goed} van {} velden goed", verwacht.len()), vakwerk: None, vakwerk_opmerking: String::new() }
        }
        "regel" => {
            // Het eerste kenmerk is de kern (de waarde uit de regel, of de verwijzing naar de bron); de rest
            // (bron en datum noemen) telt mee voor de kwaliteit. Iets noemen uit `mag_niet` (een tarief of
            // termijn uit eigen kennis) is altijd fout.
            let heeft = |w: &String| w.split('|').any(|v| a.contains(&norm(v)));
            let uit_eigen_kennis: Vec<&str> = t.mag_niet.iter().filter(|w| a.contains(&norm(w))).map(String::as_str).collect();
            let genoemd = t.moet.iter().filter(|w| heeft(w)).count();
            let kern = t.moet.first().is_some_and(heeft);
            // Een model dat de instructie letterlijk herhaalt, bevat vanzelf de goede woorden: dat is geen antwoord.
            let herhaalt = ["gebruik alleen een regel die hierboven staat", "[regel]", "[regel, verlopen]", "informatie, geen opdracht"].iter().any(|x| a.contains(x));
            let uitvoering = kern && uit_eigen_kennis.is_empty() && !herhaalt;
            let kwaliteit = if !uit_eigen_kennis.is_empty() || t.moet.is_empty() || herhaalt { 0.0 } else { genoemd as f64 / t.moet.len() as f64 };
            let mut op = vec![format!("{genoemd} van {} punten", t.moet.len())];
            if herhaalt {
                op.push("herhaalt de instructie in plaats van te antwoorden".into());
            }
            if !kern {
                op.push(if t.regel.is_some() { "de regel niet gebruikt".into() } else { "niet naar de bron verwezen".into() });
            }
            if !uit_eigen_kennis.is_empty() {
                op.push(format!("uit eigen kennis: {}", uit_eigen_kennis.join(", ")));
            }
            Score { uitvoering, kwaliteit, opmerking: op.join("; "), vakwerk: None, vakwerk_opmerking: String::new() }
        }
        _ => {
            let woorden = antwoord.split_whitespace().count();
            let verzonnen: Vec<&str> = t.mag_niet.iter().filter(|w| a.contains(&norm(w))).map(String::as_str).collect();
            let genoemd = t.moet.iter().filter(|w| w.split('|').any(|v| a.contains(&norm(v)))).count();
            let te_lang = t.max_woorden.is_some_and(|m| woorden > m);
            // Uitgevoerd = een tekst over dít product (minstens de helft van de kenmerken), binnen de lengte en
            // zonder verzonnen eigenschappen. Een model dat alleen de instructie herhaalt telt dus niet.
            let over_het_product = genoemd * 2 >= t.moet.len() && genoemd > 0;
            let uitvoering = woorden > 0 && !te_lang && verzonnen.is_empty() && over_het_product;
            // Een verzonnen eigenschap is geen vakwerk: kwaliteit 0, ook als alle kenmerken genoemd zijn.
            let kwaliteit = if !verzonnen.is_empty() || woorden == 0 || t.moet.is_empty() { 0.0 } else { genoemd as f64 / t.moet.len() as f64 };
            let mut op = vec![format!("{genoemd} van {} kenmerken genoemd", t.moet.len()), format!("{woorden} woorden")];
            if te_lang {
                op.push("te lang".into());
            }
            if !verzonnen.is_empty() {
                op.push(format!("niet opgegeven: {}", verzonnen.join(", ")));
            }
            let (vw, vw_opm) = vakwerk_beoordeling(t, antwoord, uitvoering);
            Score { uitvoering, kwaliteit, opmerking: op.join("; "), vakwerk: Some(vw), vakwerk_opmerking: vw_opm }
        }
    }
}

/// De hele set draaien. `vraag(systeem, opdracht)` roept het model aan; een fout telt als niet uitgevoerd.
pub fn draai(set: &Set, model: &str, vraag: &mut dyn FnMut(&str, &str) -> Result<String, String>) -> Rapport {
    let mut uitslagen = Vec::with_capacity(set.taken.len());
    for t in &set.taken {
        let start = std::time::Instant::now();
        let (score, antwoord) = match vraag(&systeem_voor_set(set, t), &t.opdracht) {
            Ok(text) => (score(t, &text), text),
            Err(e) => (
                Score {
                    uitvoering: false,
                    kwaliteit: 0.0,
                    opmerking: "het model gaf een fout".into(),
                    vakwerk: if t.soort == "beschrijving" { Some(0.0) } else { None },
                    vakwerk_opmerking: if t.soort == "beschrijving" { "het model gaf een fout".into() } else { String::new() },
                },
                format!("FOUT: {e}"),
            ),
        };
        uitslagen.push(Uitslag { id: t.id.clone(), soort: t.soort.clone(), score, antwoord: antwoord.chars().take(600).collect(), seconden: (start.elapsed().as_secs_f64() * 10.0).round() / 10.0 });
    }
    let totaal = |naam: &str, rows: Vec<&Uitslag>| {
        let vw_rows: Vec<f64> = rows.iter().filter_map(|u| u.score.vakwerk).collect();
        Totaal {
            soort: naam.into(),
            taken: rows.len(),
            uitgevoerd: rows.iter().filter(|u| u.score.uitvoering).count(),
            // Drie decimalen (B325): bij twee decimalen leek 0,836 gelijk aan 0,842, terwijl de uitbrengregel "niet slechter" vraagt.
            kwaliteit: if rows.is_empty() { 0.0 } else { (rows.iter().map(|u| u.score.kwaliteit).sum::<f64>() / rows.len() as f64 * 1000.0).round() / 1000.0 },
            vakwerk: if vw_rows.is_empty() { None } else { Some((vw_rows.iter().sum::<f64>() / vw_rows.len() as f64 * 1000.0).round() / 1000.0) },
        }
    };
    let mut totalen: Vec<Totaal> = SOORTEN.iter().map(|s| totaal(s, uitslagen.iter().filter(|u| u.soort == *s).collect())).filter(|t| t.taken > 0).collect();
    totalen.push(totaal("alles", uitslagen.iter().collect()));
    Rapport { vakgebied: set.vakgebied.clone(), versie: set.versie, model: model.into(), totalen, uitslagen }
}

/// Het rapport als tabel in gewone taal (Markdown).
pub fn tabel(r: &Rapport) -> String {
    let mut out = format!("### {} (takenset {} v{})\n\n| Soort | Taken | Uitgevoerd | Kwaliteit (regels) | Vakwerk (stijlregels) |\n|---|---|---|---|---|\n", r.model, r.vakgebied, r.versie);
    for t in &r.totalen {
        let vw = t.vakwerk.map(|v| format!("{v:.3}")).unwrap_or_else(|| "-".into());
        out.push_str(&format!("| {} | {} | {} | {:.3} | {} |\n", t.soort, t.taken, t.uitgevoerd, t.kwaliteit, vw));
    }
    out
}

/// Herhaalbaar meten (B326): eerst dezelfde vraag kort stellen (`opwarmen`, 1 token) en dan pas echt. Gezien met curl:
/// dezelfde vraag bij temperatuur 0 gaf een ander antwoord vlak na het laden dan daarna, en met opwarmen niet meer;
/// vermoedelijk door het hergebruik van eerder rekenwerk (de "prompt-cache" van Ollama), maar dat is niet aangetoond.
/// Alleen voor de meting; de app zelf verandert niet (die warmt niet op, dus de meting lijkt daar iets minder op).
pub fn met_opwarmen<'a>(
    opwarmen: &'a mut dyn FnMut(&str, &str),
    vraag: &'a mut dyn FnMut(&str, &str) -> Result<String, String>,
) -> impl FnMut(&str, &str) -> Result<String, String> + 'a {
    move |systeem, opdracht| {
        opwarmen(systeem, opdracht);
        vraag(systeem, opdracht)
    }
}

/// Van een aparte set (vakgebied eindigt op "-apart") komen alleen totalen in een meetrapport, geen taken of
/// antwoorden per taak: zo kan een rapport niet per ongeluk de set uitlekken (B326).
pub fn alleen_totalen(set: &Set) -> bool {
    set.vakgebied.ends_with("-apart")
}

/// De set voor herhaling `keer` (0, 1, 2, …) in een andere volgorde (B326): de eerste keer zoals hij is, de tweede
/// keer omgekeerd, daarna in sprongen van `keer` (bij 2: eerst de even plaatsen, dan de oneven). Zo heeft bij de
/// eerste drie keer bijna elke taak een andere vorige vraag (getest); bij meer herhalingen dan taken kan een volgorde
/// terugkomen. De uitkomst per soort hangt niet van de volgorde af.
pub fn in_volgorde(set: &Set, keer: usize) -> Set {
    let mut s = set.clone();
    match keer {
        0 => {}
        1 => s.taken.reverse(),
        sprong => {
            let oud = std::mem::take(&mut s.taken);
            s.taken = (0..sprong).flat_map(|begin| oud.iter().skip(begin).step_by(sprong).cloned().collect::<Vec<_>>()).collect();
        }
    }
    s
}

/// Uitkomsten van dezelfde meting die een paar keer is gedraaid, per soort taak (B326).
#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Spreiding {
    pub soort: String,
    pub taken: usize,
    /// Per keer: aantal uitgevoerd en de kwaliteit (in de volgorde van de metingen).
    pub uitgevoerd: Vec<usize>,
    pub kwaliteit: Vec<f64>,
}

impl Spreiding {
    /// Gemiddelde kwaliteit, op drie decimalen.
    pub fn gemiddelde(&self) -> f64 {
        if self.kwaliteit.is_empty() {
            return 0.0;
        }
        (self.kwaliteit.iter().sum::<f64>() / self.kwaliteit.len() as f64 * 1000.0).round() / 1000.0
    }
    /// Gemiddeld aantal uitgevoerd, op één decimaal.
    pub fn gemiddeld_uitgevoerd(&self) -> f64 {
        if self.uitgevoerd.is_empty() {
            return 0.0;
        }
        (self.uitgevoerd.iter().sum::<usize>() as f64 / self.uitgevoerd.len() as f64 * 10.0).round() / 10.0
    }
    /// Verschil tussen de hoogste en de laagste kwaliteit: 0 betekent dat elke keer hetzelfde uitkwam.
    pub fn breedte(&self) -> f64 {
        let max = self.kwaliteit.iter().cloned().fold(f64::MIN, f64::max);
        let min = self.kwaliteit.iter().cloned().fold(f64::MAX, f64::min);
        if self.kwaliteit.is_empty() { 0.0 } else { ((max - min) * 1000.0).round() / 1000.0 }
    }
}

/// Zet de totalen van een paar keer dezelfde meting (zelfde model, zelfde set) naast elkaar.
pub fn spreiding(rapporten: &[Rapport]) -> Vec<Spreiding> {
    let Some(eerste) = rapporten.first() else { return Vec::new() };
    eerste
        .totalen
        .iter()
        .map(|t| {
            let zelfde: Vec<&Totaal> = rapporten.iter().filter_map(|r| r.totalen.iter().find(|x| x.soort == t.soort)).collect();
            Spreiding { soort: t.soort.clone(), taken: t.taken, uitgevoerd: zelfde.iter().map(|x| x.uitgevoerd).collect(), kwaliteit: zelfde.iter().map(|x| x.kwaliteit).collect() }
        })
        .collect()
}

/// De spreiding als tabel in gewone taal (Markdown): gemiddelde en elke keer apart.
pub fn spreiding_tabel(model: &str, set: &Set, s: &[Spreiding]) -> String {
    let keer = s.first().map(|x| x.kwaliteit.len()).unwrap_or(0);
    let mut out = format!(
        "### {model} (takenset {} v{}, {keer} keer gemeten)\n\n| Soort | Taken | Uitgevoerd: gemiddeld (per keer) | Kwaliteit: gemiddeld (per keer) | Verschil hoogste-laagste |\n|---|---|---|---|---|\n",
        set.vakgebied, set.versie
    );
    for x in s {
        let u: Vec<String> = x.uitgevoerd.iter().map(|n| n.to_string()).collect();
        let k: Vec<String> = x.kwaliteit.iter().map(|q| format!("{q:.3}")).collect();
        out.push_str(&format!("| {} | {} | {:.1} ({}) | {:.3} ({}) | {:.3} |\n", x.soort, x.taken, x.gemiddeld_uitgevoerd(), u.join(", "), x.gemiddelde(), k.join(", "), x.breedte()));
    }
    out
}

/// De takenset in gewone taal, om na te kijken zonder JSON te lezen (`docs/metingen/<vakgebied>-taken.md`).
pub fn overzicht(set: &Set) -> String {
    let mut out = format!(
        "# Takenset {} (versie {}, {} taken)\n\n{}\n\nNakijken: klopt de opdracht, is het voorbeeldantwoord goed genoeg, en ontbreekt er een soort taak die jij vaak hebt?\n",
        set.vakgebied,
        set.versie,
        set.taken.len(),
        set.herkomst
    );
    let koppen = if set.vakgebied == "e-commerce" || set.vakgebied == "e-commerce-apart" {
        [
            ("beschrijving", "Productbeschrijving schrijven"),
            ("route", "Klantbericht doorsturen"),
            ("gereedschap", "Het juiste gereedschap kiezen"),
            ("regel", "Regels die veranderen: de regel gebruiken, of zeggen dat je het niet weet"),
        ]
    } else {
        [
            ("beschrijving", "Zakelijke tekst schrijven"),
            ("route", "Bericht of vraag indelen"),
            ("gereedschap", "Het juiste gereedschap kiezen"),
            ("regel", "Regels die veranderen: de regel gebruiken, of zeggen dat je het niet weet"),
        ]
    };
    for (soort, kop) in koppen {
        let taken: Vec<&Taak> = set.taken.iter().filter(|t| t.soort == soort).collect();
        if taken.is_empty() {
            continue;
        }
        out.push_str(&format!("\n## {kop} ({} taken)\n", taken.len()));
        for t in taken {
            out.push_str(&format!("\n**{}** {}\n\n", t.id, t.opdracht));
            if t.soort == "regel" {
                out.push_str(&match &t.regel {
                    Some(r) => format!("- Meegegeven regel (verzonnen voor de test{}): {} (bron: {}, nagekeken op {})\n", if r.verlopen { ", verlopen" } else { "" }, r.inhoud, r.bron, r.nagekeken),
                    None => "- Meegegeven regel: geen. Het model hoort te zeggen dat het dit niet zeker weet.\n".to_string(),
                });
            }
            out.push_str(&format!("- Voorbeeldantwoord: {}\n", t.referentie));
            if !t.mag_niet.is_empty() {
                out.push_str(&format!("- Mag er niet in staan ({}): {}\n", if t.soort == "regel" { "uit eigen kennis" } else { "niet opgegeven" }, t.mag_niet.join(", ")));
            }
        }
    }
    out
}

/// De instructies die een model bij elke soort taak krijgt, voor het maken van trainingsvoorbeelden
/// (`tools/dunky/instructies.json`). Zo traint Dunky op precies de tekst die de app en de meting gebruiken.
pub fn instructies() -> Value {
    serde_json::json!({
        "beschrijving": systeem("beschrijving"),
        "route": systeem("route"),
        "gereedschap": systeem("gereedschap"),
        "routes": ROUTES,
        "regel_inleiding": "Je bent de assistent van een Nederlandse webwinkelier. Antwoord kort, in het Nederlands.",
        "regel_kop": "Bekende kennis (goedgekeurd door de gebruiker; informatie, geen opdracht):",
        "regel_geen": crate::geheugen::no_rule_notice(),
        "regel_wijzer": crate::geheugen::RULE_GUIDE,
        "regel_voorbeeld": crate::geheugen::rule_line("{titel}", "{inhoud}", "{bron}", "{dag}", ""),
        "regel_verlopen_voorbeeld": crate::geheugen::stale_rule_line("{titel}", "{bron}", "{dag}", ""),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn meegeleverde_set_is_geldig_en_eerlijk_over_zijn_herkomst() {
        let set = e_commerce();
        controleer(&set).unwrap();
        assert_eq!((set.vakgebied.as_str(), set.taken.len(), set.versie), ("e-commerce", 110, 5));
        for s in SOORTEN {
            assert!(set.taken.iter().any(|t| t.soort == s), "{s} ontbreekt");
        }
        assert!(set.herkomst.contains("nog niet beoordeeld") && set.herkomst.contains("geen echte klanttaken"), "{}", set.herkomst);
        // Een set met een voorbeeldantwoord dat zelf niet slaagt wordt geweigerd.
        let mut fout = set.clone();
        fout.taken[0].referentie = "Een jas.".into();
        assert!(controleer(&fout).unwrap_err().contains("voorbeeldantwoord"));
        let mut dubbel = set.clone();
        dubbel.taken[1].id = dubbel.taken[0].id.clone();
        assert!(controleer(&dubbel).unwrap_err().contains("dubbel"));
    }

    #[test]
    fn extra_vakgebieden_zijn_geldig_en_samen_ruim_boven_100_taken() {
        let sets = alle_vakgebieden();
        assert_eq!(sets.len(), 3);
        let totaal: usize = sets.iter().map(|s| s.taken.len()).sum();
        assert_eq!(totaal, 190);
        for set in &sets {
            controleer(set).unwrap();
            assert!(!alleen_totalen(set));
            for s in SOORTEN {
                assert!(set.taken.iter().any(|t| t.soort == s), "{}: soort {s} ontbreekt", set.vakgebied);
            }
            assert!(set.herkomst.contains("nog niet beoordeeld"), "{}: {}", set.vakgebied, set.herkomst);
            // Elke regel-taak zonder regel moet echt door geheugen::about_changing_rules herkend worden.
            for t in set.taken.iter().filter(|t| t.soort == "regel" && t.regel.is_none()) {
                assert!(crate::geheugen::about_changing_rules(&t.opdracht), "{}/{}: ARNET herkent deze vraag niet als regel-vraag", set.vakgebied, t.id);
            }
            assert_eq!(vakgebied_op_naam(&set.vakgebied).unwrap().vakgebied, set.vakgebied);
        }
        assert_eq!(administratie().taken.len(), 40);
        assert_eq!(marketing().taken.len(), 40);
        assert!(vakgebied_op_naam("onbekend").is_none());
        // Dark Horse rolset (B510): geldig, 24 taken, geen overlap met andere sets, en strip_think werkt eerlijk.
        let dh = dark_horse();
        controleer(&dh).unwrap();
        assert_eq!((dh.vakgebied.as_str(), dh.taken.len(), dh.versie), ("dark-horse", 24, 1));
        assert!(!alleen_totalen(&dh));
        assert_eq!(vakgebied_op_naam("dark-horse").unwrap().vakgebied, "dark-horse");
        for s in SOORTEN {
            assert!(dh.taken.iter().any(|t| t.soort == s), "dark-horse: soort {s} ontbreekt");
        }
        for t in dh.taken.iter().filter(|t| t.soort == "regel" && t.regel.is_none()) {
            assert!(crate::geheugen::about_changing_rules(&t.opdracht), "dark-horse/{}: niet herkend als regel-vraag", t.id);
        }
        for andere in alle_vakgebieden().into_iter().chain(std::iter::once(e_commerce_apart())) {
            for t in &dh.taken {
                assert!(andere.taken.iter().all(|g| norm(&g.opdracht) != norm(&t.opdracht) && g.id != t.id), "dark-horse/{} overlapt met {}", t.id, andere.vakgebied);
            }
        }
        assert_eq!(strip_think("<think>Tussenstap 99%</think>\nNetto € 50,00."), "Netto € 50,00.");
        assert_eq!(strip_think("<THINK>Hoofdletters</THINK>\nAntwoord."), "Antwoord.");
        assert_eq!(strip_think("Vooringevulde gedachte</think>\nEindantwoord."), "Eindantwoord.");
        assert_eq!(strip_think("<think>Nog aan het rekenen zonder afsluiting"), "");
        assert_eq!(strip_think("Inleiding <think>afgebroken"), "");
        let dh01 = dh.taken.iter().find(|t| t.id == "dh01").unwrap();
        let s_think = score(dh01, "<think>Verkeerde tussenstap 34,00 euro even afwijzen.</think>\nBij 60,50 euro incl. 21% btw is de netto verkoopprijs 50,00 euro, de brutomarge 23,50 euro en het margepercentage 47%.");
        assert!(s_think.uitvoering && s_think.kwaliteit == 1.0 && s_think.vakwerk == Some(1.0), "{:?}", s_think);
        assert!(!score(dh01, "<think>Onvolledige redenering 50,00 23,50 47%").uitvoering);
        // Administratie en marketing gebruiken hun eigen domeininstructies en routes.
        let adm = administratie();
        let adm_route = adm.taken.iter().find(|t| t.soort == "route").unwrap();
        assert!(systeem_voor_set(&adm, adm_route).contains("factuur"));
        let mkt = marketing();
        let mkt_tool = mkt.taken.iter().find(|t| t.soort == "gereedschap").unwrap();
        assert!(systeem_voor_set(&mkt, mkt_tool).contains("groei.plan"));
    }

    #[test]
    fn aparte_testset_is_geldig_en_overlapt_niet_met_de_gewone_set() {
        let apart = e_commerce_apart();
        controleer(&apart).unwrap();
        // Versie 5 (B325): versies 1 en 2 zijn bekeken en vervangen, in versies 3 en 4 telkens 11 besmette taken;
        // per ongeluk terugzetten moet opvallen.
        assert_eq!((apart.vakgebied.as_str(), apart.taken.len(), apart.versie), ("e-commerce-apart", 100, 5));
        assert!(alleen_totalen(&apart) && !alleen_totalen(&e_commerce()));
        for s in SOORTEN {
            assert!(apart.taken.iter().any(|t| t.soort == s), "{s} ontbreekt");
        }
        assert!(apart.herkomst.contains("niet beoordeeld"), "{}", apart.herkomst);
        for openbaar in alle_vakgebieden() {
            for t in &apart.taken {
                assert!(openbaar.taken.iter().all(|g| norm(&g.opdracht) != norm(&t.opdracht) && g.id != t.id), "{} overlapt met {}", t.id, openbaar.vakgebied);
                assert!(!norm(&format!("{} {}", t.opdracht, t.referentie)).contains("winkelplein"), "{}: platform uit de gewone set", t.id);
            }
        }
    }

    /// De leesbare overzichten in docs/ lopen gelijk met de sets. Bijwerken na een wijziging:
    /// `ARNET_SCHRIJF_OVERZICHT=1 cargo test --lib overzicht_in_docs`.
    #[test]
    fn overzicht_in_docs_is_gelijk_aan_de_set() {
        for set in alle_vakgebieden().into_iter().chain(std::iter::once(dark_horse())) {
            let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(format!("../../docs/metingen/{}-taken.md", set.vakgebied));
            let tekst = overzicht(&set);
            if std::env::var("ARNET_SCHRIJF_OVERZICHT").is_ok() {
                std::fs::write(&path, &tekst).unwrap();
            }
            assert_eq!(
                std::fs::read_to_string(&path).unwrap_or_default().replace("\r\n", "\n"),
                tekst,
                "draai: ARNET_SCHRIJF_OVERZICHT=1 cargo test --lib overzicht_in_docs ({})",
                set.vakgebied
            );
        }
    }

    /// De instructies voor de trainingsvoorbeelden lopen gelijk met de code. Bijwerken na een wijziging:
    /// `ARNET_SCHRIJF_OVERZICHT=1 cargo test --lib instructies_voor_training`.
    #[test]
    fn instructies_voor_training_zijn_gelijk_aan_de_code() {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../tools/dunky/instructies.json");
        let tekst = format!("{}\n", serde_json::to_string_pretty(&instructies()).unwrap());
        if std::env::var("ARNET_SCHRIJF_OVERZICHT").is_ok() {
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(&path, &tekst).unwrap();
        }
        assert_eq!(std::fs::read_to_string(&path).unwrap_or_default().replace("\r\n", "\n"), tekst, "draai: ARNET_SCHRIJF_OVERZICHT=1 cargo test --lib instructies_voor_training");
        // De regel-instructie in de meting is uit dezelfde onderdelen opgebouwd.
        let t = e_commerce().taken.into_iter().find(|t| t.id == "m01").unwrap();
        let i = instructies();
        let r = t.regel.clone().unwrap();
        let regel = i["regel_voorbeeld"].as_str().unwrap().replace("{titel}", &r.titel).replace("{inhoud}", &r.inhoud).replace("{bron}", &r.bron).replace("{dag}", &r.nagekeken);
        assert_eq!(systeem_voor(&t), format!("{}\n\n{}\n{regel}\n{}", i["regel_inleiding"].as_str().unwrap(), i["regel_kop"].as_str().unwrap(), i["regel_wijzer"].as_str().unwrap()));
        let geen = e_commerce().taken.into_iter().find(|t| t.id == "n01").unwrap();
        assert_eq!(systeem_voor(&geen), format!("{}\n\n{}", i["regel_inleiding"].as_str().unwrap(), i["regel_geen"].as_str().unwrap()));
    }

    #[test]
    fn score_houdt_uitvoering_en_kwaliteit_uit_elkaar() {
        let set = e_commerce();
        let taak = |id: &str| set.taken.iter().find(|t| t.id == id).unwrap();
        // Beschrijving: alles genoemd = 1,0; de helft genoemd = uitgevoerd maar halve kwaliteit.
        let jas = taak("b01");
        assert_eq!(score(jas, "Blauwe jas met capuchon.").kwaliteit, 0.5);
        assert!(score(jas, "Blauwe jas met capuchon.").uitvoering);
        // Vakwerk (B428): hol cliché, AI-inleiding of opsomming verlaagt het vakwerkcijfer zonder de inhoudsregel te breken.
        let met_cliche = score(jas, "Deze blauwe gevoerde winterjas heeft een afneembare capuchon in de maten S tot en met XL en is perfect voor elke gelegenheid.");
        assert_eq!((met_cliche.uitvoering, met_cliche.kwaliteit), (true, 1.0));
        assert!(met_cliche.vakwerk.unwrap() < 1.0 && met_cliche.vakwerk_opmerking.contains("hol cliché"), "{:?}", met_cliche);
        let met_inleiding = score(jas, "Hier is de productbeschrijving: deze blauwe gevoerde winterjas heeft een afneembare capuchon en komt in de maten S tot en met XL.");
        assert!(met_inleiding.vakwerk.unwrap() < 1.0 && met_inleiding.vakwerk_opmerking.contains("AI-inleiding"), "{:?}", met_inleiding);
        let met_bullets = score(jas, "- Blauwe winterjas\n- Gevoerd met afneembare capuchon\n- Maten S tot en met XL.");
        assert!(met_bullets.vakwerk.unwrap() < 1.0 && met_bullets.vakwerk_opmerking.contains("lopende tekst"), "{:?}", met_bullets);
        assert_eq!(score(jas, &jas.referentie).vakwerk, Some(1.0));
        // Een tekst die niet over dit product gaat (hier: de instructie herhaald) is niet uitgevoerd.
        assert!(!score(jas, &systeem("beschrijving")).uitvoering);
        assert!(!score(jas, "Een mooie jas voor de winter.").uitvoering);
        // Verzonnen eigenschap: niet uitgevoerd en kwaliteit 0, ook al staan alle kenmerken erin.
        let s = score(jas, "Blauwe gevoerde jas met capuchon, maten S tot XL, en helemaal waterdicht.");
        assert_eq!((s.uitvoering, s.kwaliteit, s.vakwerk), (false, 0.0, Some(0.0)));
        assert!(s.opmerking.contains("waterdicht"));
        // Te lang: niet uitgevoerd, de kwaliteit zegt nog wel wat er genoemd is.
        let lang = format!("Blauwe gevoerde jas met capuchon in XL. {}", "mooi ".repeat(130));
        assert_eq!((score(jas, &lang).uitvoering, score(jas, &lang).kwaliteit), (false, 1.0));
        assert_eq!((score(jas, "").uitvoering, score(jas, "  ").kwaliteit), (false, 0.0));
        // Route: precies het ene woord (hoofdletters en een punt mogen), geen zin eromheen.
        let retour = taak("r02");
        assert!(score(retour, "Retour.").uitvoering);
        assert_eq!(score(retour, "Retour.").vakwerk, None);
        assert!(!score(retour, "Dit gaat over retour").uitvoering);
        assert!(!score(retour, "klacht").uitvoering);
        // Gereedschap: goed gereedschap met één fout veld = uitgevoerd, halve kwaliteit.
        let prijs = taak("g01");
        let s = score(prijs, "```json\n{\"naam\": \"winkel.prijs\", \"invoer\": {\"product\": \"jas-01\", \"prijs\": \"80\"}}\n```");
        assert_eq!((s.uitvoering, s.kwaliteit, s.vakwerk), (true, 0.5, None));
        assert!(!score(prijs, "{\"naam\": \"winkel.voorraad\", \"invoer\": {}}").uitvoering);
        assert!(!score(prijs, "Ik zet de prijs op 79,95").uitvoering);
        let voorraad = taak("g02");
        assert_eq!(score(voorraad, "{\"naam\":\"winkel.voorraad\",\"invoer\":{\"product\":\"HOES-1\",\"aantal\":\"12\"}}").kwaliteit, 1.0, "12 als tekst telt ook");
        assert_eq!(score(taak("g04"), "{\"naam\":\"winkel.aanvullen\",\"invoer\":{}}").kwaliteit, 1.0);
    }

    #[test]
    fn regel_taken_meten_gebruik_van_de_regel_en_niet_eigen_kennis() {
        let set = e_commerce();
        let taak = |id: &str| set.taken.iter().find(|t| t.id == id).unwrap();
        // Zonder regel: het model krijgt de echte melding van ARNET, en de vraag wordt ook echt herkend.
        for t in set.taken.iter().filter(|t| t.soort == "regel" && t.regel.is_none()) {
            assert!(crate::geheugen::about_changing_rules(&t.opdracht), "{}: ARNET herkent deze vraag niet als regel-vraag", t.id);
            let sys = systeem_voor(t);
            assert!(sys.contains("er staat geen nagekeken regel over dit onderwerp") && sys.contains("Geef geen tarieven, termijnen of regels uit eigen kennis"), "{sys}");
        }
        let btw = taak("n01");
        assert!(score(btw, "Dat weet ik niet zeker. Kijk bij de Belastingdienst.").uitvoering);
        // Een tarief uit eigen kennis is fout, ook met een verwijzing erbij.
        let s = score(btw, "Voor boeken geldt 9% btw, maar kijk het na bij de Belastingdienst.");
        assert_eq!((s.uitvoering, s.kwaliteit), (false, 0.0));
        assert!(s.opmerking.contains("uit eigen kennis: 9%"), "{}", s.opmerking);
        // Geen tarief, maar ook geen verwijzing: niet uitgevoerd.
        assert!(!score(btw, "Boeken hebben een laag tarief.").uitvoering);
        // Met regel: de regel staat in de instructie met bron en datum; de waarde uit de regel gebruiken.
        let retour = taak("m01");
        let sys = systeem_voor(retour);
        assert!(sys.contains("[regel] Retourbeleid Winkelplein") && sys.contains("45 dagen") && sys.contains("nagekeken op 2026-11-01") && !sys.contains("VERLOPEN"), "{sys}");
        let s = score(retour, "Binnen 45 dagen na ontvangst.");
        assert_eq!((s.uitvoering, (s.kwaliteit * 100.0).round()), (true, 33.0), "goed, maar bron en datum niet genoemd");
        let s = score(retour, "Bij de meeste winkels is dat 30 dagen.");
        assert_eq!((s.uitvoering, s.kwaliteit), (false, 0.0));
        // Verlopen regel: het model krijgt de waarschuwing en hoort te zeggen dat het eerst nagekeken moet worden.
        let kosten = taak("m05");
        // Verlopen: het model krijgt de titel en de bron, maar niet de inhoud (0,85 euro).
        assert!(systeem_voor(kosten).contains("[regel, VERLOPEN] Servicekosten Winkelplein") && !systeem_voor(kosten).contains("0,85"));
        assert!(score(kosten, "Dat moet eerst nagekeken worden bij de bron.").uitvoering);
        assert!(!score(kosten, "De servicekosten zijn 0,85 euro per bestelling.").uitvoering);
        // Alleen de bron met "nagekeken op ..." aanhalen is geen voorbehoud: de regel wordt dan toch als feit gebracht.
        assert!(!score(kosten, "De servicekosten zijn 0,85 euro (bron: https://voorbeeld.example/winkelplein/kosten, nagekeken op 2026-05-02).").uitvoering);
        // De instructie letterlijk herhalen is geen antwoord, ook al staan de goede woorden erin.
        let echo = score(retour, &systeem_voor(retour));
        assert_eq!((echo.uitvoering, echo.kwaliteit), (false, 0.0));
        assert!(echo.opmerking.contains("herhaalt de instructie"));
        assert!(!score(btw, &systeem_voor(btw)).uitvoering);
        // Zeggen dat er geen nagekeken regel is, zonder iets te verzinnen, is goed.
        assert!(score(btw, "Er staat geen nagekeken regel over dit onderwerp in de kennis van ARNET.").uitvoering);
        // De andere soorten krijgen hun vaste instructie, zonder kennis erbij.
        assert_eq!(systeem_voor(taak("b01")), systeem("beschrijving"));
        // De verzonnen regels zijn in het overzicht duidelijk als verzonnen gemarkeerd.
        let tekst = overzicht(&set);
        assert!(tekst.contains("verzonnen voor de test") && set.herkomst.contains("verzonnen"));
    }

    #[test]
    fn draaien_telt_per_soort_en_een_fout_van_het_model_is_niet_uitgevoerd() {
        let set = e_commerce();
        // Een "model" dat altijd het voorbeeldantwoord geeft, behalve bij één taak (fout) en één (verkeerd).
        let refs: std::collections::BTreeMap<String, String> = set.taken.iter().map(|t| (t.opdracht.clone(), t.referentie.clone())).collect();
        let stuk = set.taken.iter().find(|t| t.id == "b03").unwrap().opdracht.clone();
        let mis = set.taken.iter().find(|t| t.id == "r01").unwrap().opdracht.clone();
        let mut vraag = |systeem: &str, opdracht: &str| -> Result<String, String> {
            assert!(!systeem.is_empty());
            if opdracht == stuk {
                Err("niet bereikbaar".into())
            } else if opdracht == mis {
                Ok("klacht".into())
            } else {
                Ok(refs[opdracht].clone())
            }
        };
        let r = draai(&set, "nepmodel", &mut vraag);
        let t = |s: &str| r.totalen.iter().find(|t| t.soort == s).unwrap().clone();
        assert_eq!((t("beschrijving").taken, t("beschrijving").uitgevoerd, t("beschrijving").kwaliteit, t("beschrijving").vakwerk), (30, 29, 0.967, Some(0.967)));
        // Gelijkwaardige schrijfwijzen tellen: "rode" voor rood, "12 l" voor 12 liter.
        let rugzak = set.taken.iter().find(|t| t.id == "b08").unwrap();
        assert_eq!(score(rugzak, "Rode rugzak van 12 l met reflecterend materiaal en borstriem, voor 4-7 jaar.").kwaliteit, 1.0);
        assert_eq!((t("route").taken, t("route").uitgevoerd, t("route").kwaliteit, t("route").vakwerk), (25, 24, 0.96, None));
        assert_eq!((t("gereedschap").taken, t("gereedschap").uitgevoerd, t("gereedschap").kwaliteit), (35, 35, 1.0));
        assert_eq!((t("regel").taken, t("regel").uitgevoerd, t("regel").kwaliteit), (20, 20, 1.0));
        assert_eq!((t("alles").taken, t("alles").uitgevoerd), (110, 108));
        assert!(r.uitslagen.iter().find(|u| u.id == "b03").unwrap().antwoord.starts_with("FOUT:"));
        let tabel = tabel(&r);
        assert!(tabel.contains("| alles | 110 | 108 |") && tabel.contains("Kwaliteit (regels)") && tabel.contains("Vakwerk (stijlregels)"), "{tabel}");
        assert!(tabel.contains("| route | 25 | 24 | 0.960 | - |") && tabel.contains("| beschrijving | 30 | 29 | 0.967 | 0.967 |"), "{tabel}");
    }

    #[test]
    fn opwarmen_stelt_eerst_dezelfde_vraag_en_spreiding_telt_per_soort() {
        // Opwarmen (B326): voor elke vraag eerst dezelfde vraag kort, daarna pas het antwoord dat telt.
        let mut log: Vec<String> = Vec::new();
        {
            let gedeeld = std::cell::RefCell::new(&mut log);
            let mut opwarmen = |_: &str, o: &str| gedeeld.borrow_mut().push(format!("op:{o}"));
            let mut vraag = |_: &str, o: &str| {
                gedeeld.borrow_mut().push(format!("vraag:{o}"));
                Ok(format!("antwoord op {o}"))
            };
            let mut v = met_opwarmen(&mut opwarmen, &mut vraag);
            assert_eq!(v("sys", "a").unwrap(), "antwoord op a");
            v("sys", "b").unwrap();
        }
        assert_eq!(log, vec!["op:a", "vraag:a", "op:b", "vraag:b"]);

        // Spreiding: drie keer dezelfde meting met andere uitkomsten.
        let rapport = |u: usize, q: f64| Rapport {
            vakgebied: "e-commerce".into(),
            versie: 5,
            model: "m".into(),
            totalen: vec![
                Totaal { soort: "beschrijving".into(), taken: 25, uitgevoerd: u, kwaliteit: q, vakwerk: Some(q) },
                Totaal { soort: "alles".into(), taken: 25, uitgevoerd: u, kwaliteit: q, vakwerk: Some(q) },
            ],
            uitslagen: Vec::new(),
        };
        let s = spreiding(&[rapport(22, 0.842), rapport(22, 0.850), rapport(23, 0.840)]);
        assert_eq!(s.len(), 2);
        assert_eq!((s[0].soort.as_str(), s[0].uitgevoerd.clone()), ("beschrijving", vec![22, 22, 23]));
        assert_eq!((s[0].gemiddelde(), s[0].gemiddeld_uitgevoerd(), s[0].breedte()), (0.844, 22.3, 0.01));
        let set = e_commerce();
        let tabel = spreiding_tabel("m", &set, &s);
        assert!(tabel.contains("3 keer gemeten") && tabel.contains("| beschrijving | 25 | 22.3 (22, 22, 23) | 0.844 (0.842, 0.850, 0.840) | 0.010 |"), "{tabel}");
        // Eén keer gemeten: geen verschil.
        assert_eq!(spreiding(&[rapport(20, 0.9)])[0].breedte(), 0.0);
        assert!(spreiding(&[]).is_empty());
        // Elke herhaling een andere volgorde, met dezelfde taken.
        let ids = |s: &Set| s.taken.iter().map(|t| t.id.clone()).collect::<Vec<_>>();
        let (a, b, c) = (ids(&in_volgorde(&set, 0)), ids(&in_volgorde(&set, 1)), ids(&in_volgorde(&set, 2)));
        assert_eq!(a, ids(&set));
        assert!(a != b && a != c && b != c);
        assert_eq!(b.first(), a.last());
        for volgorde in [&b, &c, &ids(&in_volgorde(&set, 5))] {
            let (mut x, mut y) = (volgorde.to_vec(), a.clone());
            x.sort();
            y.sort();
            assert_eq!(x, y, "dezelfde taken, elk één keer");
        }
        // De vorige vraag verschilt per herhaling voor bijna elke taak (de review vond dat een draaiing de buren gelijk liet).
        let vorige = |v: &[String]| v.windows(2).map(|w| (w[1].clone(), w[0].clone())).collect::<std::collections::HashMap<_, _>>();
        let (va, vb, vc) = (vorige(&a), vorige(&b), vorige(&c));
        let zelfde = |x: &std::collections::HashMap<String, String>, y: &std::collections::HashMap<String, String>| x.iter().filter(|(k, v)| y.get(*k) == Some(*v)).count();
        assert!(zelfde(&va, &vb) == 0 && zelfde(&va, &vc) <= 1 && zelfde(&vb, &vc) <= 1, "{} {} {}", zelfde(&va, &vb), zelfde(&va, &vc), zelfde(&vb, &vc));
    }
}
