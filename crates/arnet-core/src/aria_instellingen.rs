//! B517: agents instellen vanuit de chat met ARIA ("geef de Shopify-agent schrijfrechten voor apps",
//! "zet de marketing-agent op beperkt", "gebruik anthropic claude-opus-5-5 voor de Shopify-agent").
//!
//! Altijd in twee stappen:
//! 1. [`plan`]: laat zien wat er verandert (nu → straks), zonder iets te bewaren.
//! 2. [`toepassen`]: pas na de knop "Bevestigen" van de gebruiker. Gaat via dezelfde route als het scherm Agents
//!    (`agentconfig::save`, `agentbeheer::apply_preset`, `agentbeheer::set_model`): elke wijziging is een nieuwe versie
//!    die je terug kunt zetten en staat in het actielogboek.
//!
//! Grenzen:
//! - Het recht om te betalen (`geld`/`betalen`) verandert ARIA niet: dat blijft een aparte keuze in het scherm Agents,
//!   met de harde limieten en goedkeuringen van `approvals.rs` (zelfde regel als de voorkeuzes in `agentbeheer`).
//! - Bij de noodstop verandert er niets.
//! - Een agentnaam die op meer dan één agent past, wordt niet gegokt.

use crate::agentbeheer;
use crate::agentconfig::{self, OPS, PROVIDERS, TOOLS};
use crate::agents::{self, Agent};
use crate::instellingen_cockpit::{self, ARIA_AGENT, ARIA_AGENT_EIGEN};
use crate::store::{emergency_active, Paths};
use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::collections::BTreeMap;

/// Wie de wijziging doet: de gebruiker, met de knop Bevestigen in de chat (`agentconfig::save` accepteert alleen de
/// gebruiker; ARIA zelf kan dus nooit zonder die klik iets veranderen).
const DOOR: &str = agentconfig::USER;

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(tag = "soort", rename_all = "lowercase")]
pub enum Wijziging {
    /// Eén recht aan- of uitzetten: gereedschap (`winkel`, `apps`, …) en handeling (`lezen`, `schrijven`, …).
    Recht { gereedschap: String, handeling: String, aan: bool },
    /// Voorkeuze: aanbevolen, beperkt of ontwikkelaar.
    Profiel { profiel: String },
    /// Eigen AI-model, of "standaard" (het model uit Instellingen).
    Model { aanbieder: String, model: String },
}

/// Wat er verandert (of veranderd is) bij één agent.
#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Uitkomst {
    pub agent_id: String,
    pub agent: String,
    /// Korte zin: wat er verandert.
    pub wat: String,
    pub nu: String,
    pub straks: String,
    /// False als het al zo stond (dan wordt er niets bewaard).
    pub verandert: bool,
}

fn schoon(t: &str) -> String {
    t.to_lowercase().replace(['-', '_'], " ").split_whitespace().collect::<Vec<_>>().join(" ")
}

/// "de Shopify-agent", "shopify agent", "Shopify" → "shopify".
fn kern(t: &str) -> String {
    let t = schoon(t);
    let woorden: Vec<&str> = t.split(' ').filter(|w| !matches!(*w, "de" | "het" | "mijn" | "onze" | "agent" | "agents" | "the" | "my")).collect();
    woorden.join(" ")
}

/// Zoekt één agent uit het team op id of naam. Meer dan één treffer: niet gokken.
pub fn vind_agent(conn: &Connection, vraag: &str) -> Result<Agent, String> {
    let q = kern(vraag);
    if q.is_empty() {
        return Err("Noem de agent die je wilt aanpassen".into());
    }
    let team = agents::list(conn)?;
    let exact: Vec<&Agent> = team.iter().filter(|a| kern(&a.id) == q || kern(&a.name) == q || kern(&a.template_id) == q).collect();
    let hits: Vec<&Agent> = if exact.is_empty() { team.iter().filter(|a| kern(&a.name).contains(&q) || kern(&a.id).contains(&q)).collect() } else { exact };
    match hits.as_slice() {
        [a] => Ok((*a).clone()),
        [] => Err(format!("Ik vond geen agent \"{vraag}\". In je team: {}", team.iter().map(|a| a.name.as_str()).collect::<Vec<_>>().join(", "))),
        meer => Err(format!("Meerdere agents passen bij \"{vraag}\": {}. Noem de volledige naam", meer.iter().map(|a| a.name.as_str()).collect::<Vec<_>>().join(", "))),
    }
}

/// Rechten als leesbare tekst: "winkel: lezen, schrijven · apps: schrijven".
pub fn rechten_tekst(tools: &BTreeMap<String, Vec<String>>) -> String {
    let delen: Vec<String> = tools.iter().filter(|(_, o)| !o.is_empty()).map(|(t, o)| format!("{t}: {}", o.join(", "))).collect();
    if delen.is_empty() { "geen".into() } else { delen.join(" · ") }
}

fn model_tekst(m: &agentconfig::ModelChoice) -> String {
    if m.provider == "standaard" || m.provider.is_empty() { "het model uit Instellingen".into() } else { format!("{} {}", m.provider, m.model).trim().to_string() }
}

fn gereedschap(t: &str) -> Result<&'static str, String> {
    let t = schoon(t);
    let alias = match t.as_str() {
        "shopify" | "webshop" | "winkels" | "producten" => "winkel",
        "internet" => "web",
        "mail" | "e mail" | "berichten sturen" => "berichten",
        "boekhouding" | "facturen" => "administratie",
        "betalen" | "geld uitgeven" => "geld",
        "koppelingen" | "gekoppelde apps" => "apps",
        x => x,
    };
    TOOLS.iter().map(|(id, _)| *id).find(|id| *id == alias).ok_or_else(|| format!("Onbekend soort recht \"{t}\". Kies uit: {}", TOOLS.iter().map(|(id, _)| *id).collect::<Vec<_>>().join(", ")))
}

fn handeling(t: &str) -> Result<&'static str, String> {
    let t = schoon(t);
    let alias = match t.as_str() {
        "schrijfrechten" | "schrijfrecht" | "wijzigen" | "maken" | "write" => "schrijven",
        "leesrechten" | "leesrecht" | "read" => "lezen",
        "versturen" | "naar buiten sturen" => "extern",
        x => x,
    };
    OPS.iter().map(|(id, _)| *id).find(|id| *id == alias).ok_or_else(|| format!("Onbekende handeling \"{t}\". Kies uit: {}", OPS.iter().map(|(id, _)| *id).collect::<Vec<_>>().join(", ")))
}

/// Laat zien wat er zou veranderen; bewaart niets.
pub fn plan(conn: &Connection, agent: &str, w: &Wijziging) -> Result<Uitkomst, String> {
    let a = vind_agent(conn, agent)?;
    let stored = agentconfig::get(conn, &a.id)?;
    let cfg = &stored.config;
    let uit = |wat: String, nu: String, straks: String| Uitkomst { agent_id: a.id.clone(), agent: a.name.clone(), verandert: nu != straks, wat, nu, straks };
    match w {
        Wijziging::Recht { gereedschap: g, handeling: h, aan } => {
            let (g, h) = (gereedschap(g)?, handeling(h)?);
            if g == "geld" || h == "betalen" {
                return Err(format!(
                    "Het recht om te betalen zet ik niet vanuit de chat. Dat doe je zelf bij Agents → {} → Rechten, met een harde limiet; zo blijft geld uitgeven altijd jouw eigen keuze",
                    a.name
                ));
            }
            if *aan && a.id == ARIA_AGENT {
                return Err(ARIA_AGENT_EIGEN.into());
            }
            let mut tools = cfg.tools.clone();
            let ops = tools.entry(g.to_string()).or_default();
            if *aan {
                if !ops.iter().any(|o| o == h) {
                    ops.push(h.to_string());
                }
            } else {
                ops.retain(|o| o != h);
            }
            tools.retain(|_, o| !o.is_empty());
            let wat = format!("{} het recht \"{g}: {h}\" {}", if *aan { "Geeft" } else { "Haalt" }, if *aan { format!("aan {}", a.name) } else { format!("weg bij {}", a.name) });
            Ok(uit(wat, rechten_tekst(&cfg.tools), rechten_tekst(&tools)))
        }
        Wijziging::Profiel { profiel: p } => {
            let p = schoon(p);
            let (straks, naam) = match p.as_str() {
                "aanbevolen" | "standaard" => (agentbeheer::recommended(&a, &cfg.tools), "Aanbevolen"),
                "beperkt" | "minimaal" => (agentbeheer::limited(&a, &cfg.tools), "Beperkt"),
                "ontwikkelaar" | "developer" => (agentbeheer::developer(&a, &cfg.tools), "Ontwikkelaar"),
                _ => return Err("Kies Aanbevolen, Beperkt of Ontwikkelaar".into()),
            };
            if a.id == ARIA_AGENT {
                let ruimer = straks.iter().any(|(g, ops)| ops.iter().any(|h| !cfg.tools.get(g).is_some_and(|cur| cur.contains(h))));
                if ruimer {
                    return Err(ARIA_AGENT_EIGEN.into());
                }
            }
            Ok(uit(format!("Zet de rechten van {} op {naam}", a.name), rechten_tekst(&cfg.tools), rechten_tekst(&straks)))
        }
        Wijziging::Model { aanbieder, model } => {
            let ab = schoon(aanbieder).replace(' ', "_");
            let ab = if matches!(ab.as_str(), "instellingen" | "standaard" | "default") { "standaard".to_string() } else { ab };
            if !PROVIDERS.contains(&ab.as_str()) {
                return Err(format!("Onbekende AI-dienst \"{aanbieder}\". Kies uit: {}", PROVIDERS.join(", ")));
            }
            if ab != "standaard" && model.trim().is_empty() {
                return Err("Noem ook het model (bijvoorbeeld claude-opus-5-5)".into());
            }
            let straks = agentconfig::ModelChoice { provider: ab.clone(), model: if ab == "standaard" { String::new() } else { model.trim().to_string() } };
            Ok(uit(format!("Zet het AI-model van {} op {}", a.name, model_tekst(&straks)), model_tekst(&cfg.model.primary), model_tekst(&straks)))
        }
    }
}

/// Voert de wijziging uit (na "Bevestigen"). Nieuwe versie via de gewone route; terug te zetten bij Agents.
pub fn toepassen(conn: &Connection, paths: &Paths, agent: &str, w: &Wijziging) -> Result<Uitkomst, String> {
    if emergency_active(paths) {
        return Err(crate::brain_core::ARIA_NOODSTOP.into());
    }
    let u = plan(conn, agent, w)?;
    if !u.verandert {
        return Ok(u);
    }
    let voor_cfg = agentconfig::get(conn, &u.agent_id)?.config;
    match w {
        Wijziging::Recht { gereedschap: g, handeling: h, aan } => {
            let (g, h) = (gereedschap(g)?, handeling(h)?);
            let mut cfg = voor_cfg.clone();
            let ops = cfg.tools.entry(g.to_string()).or_default();
            if *aan {
                ops.push(h.to_string());
            } else {
                ops.retain(|o| o != h);
            }
            cfg.tools.retain(|_, o| !o.is_empty());
            agentconfig::save(conn, paths, &u.agent_id, &cfg, DOOR, &format!("recht {g}: {h} {} (via de chat met ARIA)", if *aan { "aan" } else { "uit" }))?;
            // B570: ook vastleggen in de instellingen-geschiedenis (zodat geschiedenis en terugzetten compleet zijn).
            let _ = instellingen_cockpit::noteer_toegepast(
                conn,
                &format!("agent.{}.recht.{g}.{h}", u.agent_id),
                json!(!*aan),
                json!(*aan),
                "ARIA",
                "Toegepast via de chat met ARIA",
            );
        }
        Wijziging::Profiel { profiel: p } => {
            let p_naam = match schoon(p).as_str() {
                "beperkt" | "minimaal" => agentbeheer::BEPERKT,
                "ontwikkelaar" | "developer" => agentbeheer::ONTWIKKELAAR,
                _ => agentbeheer::AANBEVOLEN,
            };
            agentbeheer::apply_preset(conn, paths, &u.agent_id, p_naam, DOOR)?;
            if let Ok(na) = agentconfig::get(conn, &u.agent_id) {
                for (g, _) in TOOLS {
                    for (h, _) in OPS {
                        let had = voor_cfg.tools.get(g).is_some_and(|o| o.iter().any(|x| x == h));
                        let heeft = na.config.tools.get(g).is_some_and(|o| o.iter().any(|x| x == h));
                        if had != heeft {
                            let _ = instellingen_cockpit::noteer_toegepast(
                                conn,
                                &format!("agent.{}.recht.{g}.{h}", u.agent_id),
                                json!(had),
                                json!(heeft),
                                "ARIA",
                                &format!("Profiel {p_naam} toegepast via de chat met ARIA"),
                            );
                        }
                    }
                }
            }
        }
        Wijziging::Model { aanbieder, model } => {
            let ab = schoon(aanbieder).replace(' ', "_");
            let ab = if matches!(ab.as_str(), "instellingen" | "standaard" | "default") { "standaard".to_string() } else { ab };
            agentbeheer::set_model(conn, paths, &u.agent_id, &ab, model, DOOR)?;
            let oud_m = if voor_cfg.model.primary.provider.is_empty() || voor_cfg.model.primary.provider == "standaard" {
                "standaard".to_string()
            } else {
                format!("{} {}", voor_cfg.model.primary.provider, voor_cfg.model.primary.model).trim().to_string()
            };
            let nieuw_m = if ab == "standaard" { "standaard".to_string() } else { format!("{ab} {}", model.trim()) };
            let _ = instellingen_cockpit::noteer_toegepast(
                conn,
                &format!("agent.{}.model", u.agent_id),
                json!(oud_m),
                json!(nieuw_m),
                "ARIA",
                "Toegepast via de chat met ARIA",
            );
        }
    }
    Ok(u)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::open_in_memory;

    fn setup() -> (tempfile::TempDir, Paths, Connection) {
        let d = tempfile::tempdir().unwrap();
        let p = Paths { config_dir: d.path().join("c"), data_dir: d.path().join("d") };
        (d, p, open_in_memory().unwrap())
    }

    #[test]
    fn agent_vinden_op_naam_en_niet_gokken() {
        let (_d, _p, conn) = setup();
        assert_eq!(vind_agent(&conn, "de Shopify-agent").unwrap().id, "shopify");
        assert_eq!(vind_agent(&conn, "shopify agent").unwrap().id, "shopify");
        assert!(vind_agent(&conn, "bestaat-niet").unwrap_err().contains("In je team"));
        assert!(vind_agent(&conn, "").is_err());
    }

    #[test]
    fn plan_bewaart_niets_en_toepassen_maakt_een_nieuwe_versie() {
        let (_d, p, conn) = setup();
        let w = Wijziging::Recht { gereedschap: "web".into(), handeling: "lezen".into(), aan: true };
        let voor = agentconfig::get(&conn, "shopify").unwrap().version;
        let u = plan(&conn, "shopify", &w).unwrap();
        assert!(u.verandert && u.straks.contains("web: lezen") && !u.nu.contains("web: lezen"), "{u:?}");
        assert_eq!(agentconfig::get(&conn, "shopify").unwrap().version, voor, "plan bewaart niets");
        toepassen(&conn, &p, "shopify", &w).unwrap();
        let na = agentconfig::get(&conn, "shopify").unwrap();
        assert_eq!(na.version, voor + 1);
        assert!(na.config.tools["web"].contains(&"lezen".to_string()));
        // Nog een keer: staat al zo, geen nieuwe versie.
        assert!(!toepassen(&conn, &p, "shopify", &w).unwrap().verandert);
        assert_eq!(agentconfig::get(&conn, "shopify").unwrap().version, voor + 1);
        // En weer weghalen.
        toepassen(&conn, &p, "shopify", &Wijziging::Recht { gereedschap: "internet".into(), handeling: "leesrechten".into(), aan: false }).unwrap();
        assert!(!agentconfig::get(&conn, "shopify").unwrap().config.tools.contains_key("web"));
    }

    #[test]
    fn betalen_nooit_vanuit_de_chat() {
        let (_d, p, conn) = setup();
        for w in [
            Wijziging::Recht { gereedschap: "geld".into(), handeling: "betalen".into(), aan: true },
            Wijziging::Recht { gereedschap: "winkel".into(), handeling: "betalen".into(), aan: true },
            Wijziging::Recht { gereedschap: "geld".into(), handeling: "betalen".into(), aan: false },
        ] {
            assert!(plan(&conn, "shopify", &w).unwrap_err().contains("betalen"), "{w:?}");
            assert!(toepassen(&conn, &p, "shopify", &w).is_err());
        }
    }

    #[test]
    fn profiel_en_model() {
        let (_d, p, conn) = setup();
        let u = toepassen(&conn, &p, "marketing", &Wijziging::Profiel { profiel: "beperkt".into() }).unwrap();
        assert!(u.wat.contains("Beperkt"));
        let u = toepassen(&conn, &p, "shopify", &Wijziging::Model { aanbieder: "anthropic".into(), model: "claude-opus-5-5".into() }).unwrap();
        assert!(u.verandert && u.straks.contains("claude-opus-5-5"));
        assert_eq!(agentconfig::get(&conn, "shopify").unwrap().config.model.primary.model, "claude-opus-5-5");
        assert!(plan(&conn, "shopify", &Wijziging::Model { aanbieder: "nepdienst".into(), model: "x".into() }).is_err());
        assert!(plan(&conn, "shopify", &Wijziging::Model { aanbieder: "anthropic".into(), model: " ".into() }).is_err());
        let u = toepassen(&conn, &p, "shopify", &Wijziging::Model { aanbieder: "standaard".into(), model: String::new() }).unwrap();
        assert_eq!(u.straks, "het model uit Instellingen");
    }

    #[test]
    fn wijziging_uit_de_app() {
        let w: Wijziging = serde_json::from_value(serde_json::json!({"soort": "recht", "gereedschap": "apps", "handeling": "schrijven", "aan": true})).unwrap();
        assert_eq!(w, Wijziging::Recht { gereedschap: "apps".into(), handeling: "schrijven".into(), aan: true });
        let w: Wijziging = serde_json::from_value(serde_json::json!({"soort": "profiel", "profiel": "beperkt"})).unwrap();
        assert_eq!(w, Wijziging::Profiel { profiel: "beperkt".into() });
        assert!(serde_json::from_value::<Wijziging>(serde_json::json!({"soort": "geld"})).is_err());
    }

    #[test]
    fn noodstop_houdt_alles_tegen() {
        let (_d, p, conn) = setup();
        crate::store::set_emergency_stop(&p, true, "test").unwrap();
        assert!(toepassen(&conn, &p, "shopify", &Wijziging::Profiel { profiel: "beperkt".into() }).is_err());
    }

    #[test]
    fn b570_stel_agent_in_komt_in_instellingen_geschiedenis_en_is_terug_te_zetten() {
        let (_d, p, conn) = setup();
        // 1. Recht aanzetten via stel agent in → zichtbaar in instellingen-geschiedenis en terug te zetten.
        let w = Wijziging::Recht { gereedschap: "web".into(), handeling: "lezen".into(), aan: true };
        assert!(toepassen(&conn, &p, "shopify", &w).unwrap().verandert);
        let hist = instellingen_cockpit::geschiedenis(&conn, "vandaag", Some("shopify"), 20).unwrap();
        assert_eq!(hist.len(), 1, "{hist:?}");
        assert_eq!(hist[0].sleutel, "agent.shopify.recht.web.lezen");
        assert_eq!((hist[0].nu.as_str(), hist[0].straks.as_str(), hist[0].status.as_str()), ("uit", "aan", "toegepast"));
        // Terugzetten via de cockpit werkt meteen.
        let terug = instellingen_cockpit::terugzetten(&conn, &p, hist[0].id, "ARIA").unwrap();
        instellingen_cockpit::bevestigen(&conn, &p, terug.id).unwrap();
        assert!(!agentconfig::get(&conn, "shopify").unwrap().config.tools.contains_key("web"));

        // 2. Model wijzigen via stel agent in → ook in geschiedenis.
        toepassen(&conn, &p, "shopify", &Wijziging::Model { aanbieder: "anthropic".into(), model: "claude-opus-5-5".into() }).unwrap();
        let hist = instellingen_cockpit::geschiedenis(&conn, "vandaag", Some("agent.shopify.model"), 10).unwrap();
        assert_eq!(hist.len(), 1);
        assert_eq!((hist[0].nu.as_str(), hist[0].straks.as_str()), ("standaard", "anthropic claude-opus-5-5"));

        // 3. Profiel wijzigen → elke gewijzigde schakelaar in geschiedenis.
        toepassen(&conn, &p, "marketing", &Wijziging::Profiel { profiel: "beperkt".into() }).unwrap();
        let mhist = instellingen_cockpit::geschiedenis(&conn, "vandaag", Some("agent.marketing.recht."), 50).unwrap();
        assert!(!mhist.is_empty(), "profielwijziging moet in de geschiedenis staan");
        assert!(mhist.iter().all(|r| r.status == "toegepast"));

        // 4. Harde grens (B559): ook via stel agent in mag ARIA de CEO-agent nooit ruimere rechten geven.
        assert!(plan(&conn, "ceo", &Wijziging::Recht { gereedschap: "apps".into(), handeling: "schrijven".into(), aan: true }).is_err());
        assert!(plan(&conn, "ceo", &Wijziging::Profiel { profiel: "ontwikkelaar".into() }).is_err());
    }
}
