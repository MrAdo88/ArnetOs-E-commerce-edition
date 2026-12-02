//! "Controleer mijn koppelingen" (B394, ARIA's keuze voor ARNET Brain uit het interview, `docs/ARIA-FEEDBACK.md`).
//!
//! Eén overzicht met per koppeling één van vijf standen, gemaakt uit de controles die ARNET al heeft (geen tweede
//! systeem, B208):
//! - **AI-aanbieders**: `modelregister::verify` (gratis: alleen de lijst met modellen of de status van Ollama).
//! - **Winkels**: `winkelrechten::check` (Shopify: de toegekende rechten lezen; bol.com, WooCommerce, Amazon: de laatste
//!   ophaalronde en eerder geweigerde wijzigingen).
//! - **Overige koppelingen** uit het register (`capabilities`): daar heeft ARNET nog geen testaanroep voor. Dat staat er
//!   dan eerlijk bij ("sleutel aanwezig, niet getest"), nooit "werkt".
//!
//! Een controle leest alleen; er wordt nooit iets verstuurd, geplaatst of gewijzigd bij een dienst.

use crate::ai::Endpoints;
use crate::modelregister::Status;
use crate::store::{append_log, Paths, Settings};
use rusqlite::Connection;
use serde::Serialize;

/// De vijf standen. "Werkt" alleen na een echte, gelukte leesaanroep.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Stand {
    NietGekoppeld,
    SleutelNietGetest,
    Werkt,
    WerktRechtenOntbreken,
    WerktNiet,
}

impl Stand {
    pub fn label(self) -> &'static str {
        match self {
            Stand::NietGekoppeld => "niet gekoppeld",
            Stand::SleutelNietGetest => "sleutel aanwezig, niet getest",
            Stand::Werkt => "werkt",
            Stand::WerktRechtenOntbreken => "werkt, maar rechten ontbreken",
            Stand::WerktNiet => "werkt niet",
        }
    }
    fn teken(self) -> &'static str {
        match self {
            Stand::Werkt => "✅",
            Stand::WerktRechtenOntbreken => "⚠️",
            Stand::WerktNiet => "❌",
            Stand::SleutelNietGetest => "❔",
            Stand::NietGekoppeld => "—",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Uitkomst {
    pub naam: String,
    pub stand: Stand,
    /// Wat ARNET zag, in gewone taal (zonder sleutels).
    pub detail: String,
    /// Wat de gebruiker kan doen; leeg als alles in orde is.
    pub actie: String,
}

fn u(naam: &str, stand: Stand, detail: &str, actie: &str) -> Uitkomst {
    Uitkomst { naam: naam.into(), stand, detail: detail.into(), actie: actie.into() }
}

/// AI-aanbieders: de stand die `modelregister` vastlegde, vertaald naar de vijf standen.
pub fn ai_stand(e: &crate::modelregister::Entry) -> Uitkomst {
    let waar = "Instellingen → AI-aanbieders";
    match e.status {
        Status::Available => u(&e.label, Stand::Werkt, &e.message, ""),
        Status::Unconfigured | Status::Disabled => u(&e.label, Stand::NietGekoppeld, &e.message, ""),
        Status::Unverified => u(&e.label, Stand::SleutelNietGetest, &e.message, ""),
        Status::QuotaExceeded | Status::BudgetBlocked => u(&e.label, Stand::WerktRechtenOntbreken, &e.message, "Kijk naar het tegoed of het budget bij de aanbieder"),
        Status::CapabilityMismatch => u(&e.label, Stand::WerktRechtenOntbreken, &e.message, &format!("Kies een ander model bij {waar}")),
        Status::AuthFailed => u(&e.label, Stand::WerktNiet, &e.message, &format!("Vervang de sleutel bij {waar}")),
        Status::Offline => u(&e.label, Stand::WerktNiet, &e.message, "Controleer de internetverbinding, of start het programma (bij Ollama)"),
    }
}

/// Winkels: uit het rechtenoverzicht.
pub fn winkel_stand(w: &crate::winkelrechten::ShopRights) -> Uitkomst {
    use crate::winkelrechten::{JA, NEE};
    if !w.connected {
        return u(&w.name, Stand::NietGekoppeld, "", "");
    }
    let mislukt = w.note.starts_with("Controle mislukt") || w.note.starts_with("Laatste controle mislukt");
    let lezen = w.rights.iter().find(|r| r.action == "lezen");
    if mislukt || lezen.is_some_and(|r| r.state == NEE) {
        let detail = if mislukt { w.note.clone() } else { lezen.map(|r| r.hint.clone()).unwrap_or_default() };
        return u(&w.name, Stand::WerktNiet, &detail, "Controleer de koppeling bij Apps; vaak is de sleutel verlopen of ingetrokken");
    }
    if lezen.is_some_and(|r| r.state == JA) {
        let ontbreekt: Vec<&crate::winkelrechten::Right> = w.rights.iter().filter(|r| r.state == NEE).collect();
        if ontbreekt.is_empty() {
            return u(&w.name, Stand::Werkt, "Lezen lukt; geen ontbrekende rechten bekend", "");
        }
        let welke: Vec<&str> = ontbreekt.iter().map(|r| r.action.as_str()).collect();
        return u(&w.name, Stand::WerktRechtenOntbreken, &format!("Lezen lukt; ontbreekt voor: {}", welke.join(", ")), &ontbreekt[0].hint);
    }
    u(&w.name, Stand::SleutelNietGetest, "Gekoppeld, maar er is nog niets gelezen", "Haal één keer gegevens op (bij de winkel: Nu ophalen)")
}

/// Overige koppelingen uit het register: zonder eigen testaanroep is "werkt" nooit te zeggen.
pub fn register_stand(c: &crate::capabilities::Capability) -> Uitkomst {
    match c.status.as_str() {
        "verbonden" | "sleutel_aanwezig" => u(&c.name, Stand::SleutelNietGetest, "Gekoppeld; ARNET heeft voor deze dienst nog geen testaanroep", ""),
        "geblokkeerd" => u(&c.name, Stand::WerktNiet, &c.detail, "De noodstop staat aan"),
        _ => u(&c.name, Stand::NietGekoppeld, "", &c.next),
    }
}

/// Register-koppelingen die al door de winkelcontrole worden gedekt (niet dubbel tonen).
const AL_GEDEKT: [&str; 1] = ["shopify"];

/// Alles nu controleren (alleen lezen) en één overzicht teruggeven: eerst wat niet werkt, dan de rest.
pub fn controleer(conn: &Connection, paths: &Paths, settings: &Settings, endpoints: &Endpoints) -> Result<Vec<Uitkomst>, String> {
    let mut uit: Vec<Uitkomst> = crate::modelregister::refresh(conn, settings, endpoints, 0).iter().map(ai_stand).collect();
    uit.extend(crate::winkelrechten::check(conn, settings)?.iter().map(winkel_stand));
    let has = |n: &str| crate::secrets::get(n).map(|v| v.is_some()).unwrap_or(false);
    let accounts = crate::apps::accounts(conn).map(|l| l.into_iter().map(|a| a.app).collect()).unwrap_or_default();
    let caps = crate::capabilities::registry(&crate::capabilities::Inputs { settings, emergency: crate::store::emergency_active(paths), has_secret: &has, accounts });
    uit.extend(caps.iter().filter(|c| c.kind == "koppeling" && !AL_GEDEKT.contains(&c.id.as_str())).map(register_stand));
    uit.sort_by_key(|x| match x.stand {
        Stand::WerktNiet => 0,
        Stand::WerktRechtenOntbreken => 1,
        Stand::SleutelNietGetest => 2,
        Stand::Werkt => 3,
        Stand::NietGekoppeld => 4,
    });
    let tel = |s: Stand| uit.iter().filter(|x| x.stand == s).count();
    append_log(
        paths,
        "ARNET",
        "Koppelingen gecontroleerd",
        &format!("{} werkt, {} werkt niet, {} rechten ontbreken, {} niet getest", tel(Stand::Werkt), tel(Stand::WerktNiet), tel(Stand::WerktRechtenOntbreken), tel(Stand::SleutelNietGetest)),
    )?;
    Ok(uit)
}

/// Het overzicht als chatantwoord. Niet-gekoppelde diensten worden alleen geteld, niet allemaal opgesomd.
pub fn tekst(uit: &[Uitkomst], tijd: &str) -> String {
    let mut regels = Vec::new();
    for x in uit.iter().filter(|x| x.stand != Stand::NietGekoppeld) {
        let mut r = format!("{} {}: {}", x.stand.teken(), x.naam, x.stand.label());
        if !x.detail.is_empty() {
            r.push_str(&format!(" ({})", x.detail));
        }
        if !x.actie.is_empty() {
            r.push_str(&format!(". Oplossen: {}", x.actie));
        }
        regels.push(r);
    }
    let niet: Vec<&str> = uit.iter().filter(|x| x.stand == Stand::NietGekoppeld).map(|x| x.naam.as_str()).collect();
    let mut t = format!("{KOP} (stand van {tijd}; alleen gelezen, niets verstuurd of gewijzigd):\n\n");
    if regels.is_empty() {
        t.push_str("Er is nog niets gekoppeld.");
    } else {
        t.push_str(&regels.join("\n"));
    }
    if !niet.is_empty() {
        t.push_str(&format!("\n\nNiet gekoppeld ({}): {}.", niet.len(), niet.join(", ")));
    }
    t.push_str("\n\n\"Niet getest\" betekent: er staat een sleutel, maar ARNET heeft voor die dienst (nog) geen testaanroep; of hij werkt, blijkt pas bij gebruik.");
    t
}

pub const KOP: &str = "Stand van je koppelingen";

/// Vraagt de gebruiker om de koppelingen te controleren?
pub fn gevraagd(text: &str) -> bool {
    let t = crate::intentie::normalize(text);
    let over = t.contains("koppeling") || t.contains("connections") || t.contains("integrations") || t.contains("integraties");
    // Review B394: hele woorden ("standaard" en "bestand" zijn geen "stand"), en "hoe werkt een koppeling?" is uitleg.
    let woorden: Vec<&str> = t.split_whitespace().collect();
    let actie = ["controleer", "controleren", "check", "test", "testen", "stand", "status"].iter().any(|w| woorden.contains(w))
        || ["werken mijn", "werkt mijn", "werken de", "werken al mijn", "are my", "do my"].iter().any(|w| t.contains(w));
    over && actie
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::modelregister::Entry;

    fn entry(status: Status) -> Entry {
        Entry { provider: "openai".into(), label: "OpenAI".into(), status, message: "m".into(), models: vec![], checked_at: String::new() }
    }

    #[test]
    fn b394_ai_standen() {
        assert_eq!(ai_stand(&entry(Status::Available)).stand, Stand::Werkt);
        assert_eq!(ai_stand(&entry(Status::Unconfigured)).stand, Stand::NietGekoppeld);
        assert_eq!(ai_stand(&entry(Status::Unverified)).stand, Stand::SleutelNietGetest);
        assert_eq!(ai_stand(&entry(Status::AuthFailed)).stand, Stand::WerktNiet);
        assert!(ai_stand(&entry(Status::AuthFailed)).actie.contains("Vervang de sleutel"));
        assert_eq!(ai_stand(&entry(Status::QuotaExceeded)).stand, Stand::WerktRechtenOntbreken);
    }

    #[test]
    fn b394_winkel_standen() {
        use crate::winkelrechten::{Right, ShopRights};
        let r = |a: &str, s: &str| Right { action: a.into(), state: s.into(), hint: format!("hint {a}") };
        let w = |connected, rights, note: &str| ShopRights { platform: "shopify".into(), name: "Shopify".into(), connected, rights, checked_at: None, note: note.into() };
        assert_eq!(winkel_stand(&w(false, vec![], "Niet gekoppeld")).stand, Stand::NietGekoppeld);
        assert_eq!(winkel_stand(&w(true, vec![r("lezen", "ja"), r("prijs", "ja")], "")).stand, Stand::Werkt);
        let x = winkel_stand(&w(true, vec![r("lezen", "ja"), r("voorraad", "nee")], ""));
        assert_eq!((x.stand, x.detail.as_str(), x.actie.as_str()), (Stand::WerktRechtenOntbreken, "Lezen lukt; ontbreekt voor: voorraad", "hint voorraad"));
        assert_eq!(winkel_stand(&w(true, vec![], "Controle mislukt: 401")).stand, Stand::WerktNiet);
        assert_eq!(winkel_stand(&w(true, vec![r("lezen", "onbekend")], "")).stand, Stand::SleutelNietGetest);
    }

    #[test]
    fn b394_overzicht_en_vraag() {
        let uit = vec![
            u("OpenAI", Stand::WerktNiet, "sleutel geweigerd", "Vervang de sleutel"),
            u("Notion", Stand::SleutelNietGetest, "", ""),
            u("Gemini", Stand::NietGekoppeld, "", ""),
        ];
        let t = tekst(&uit, "02:10");
        assert!(t.starts_with("Stand van je koppelingen (stand van 02:10"), "{t}");
        assert!(t.contains("❌ OpenAI: werkt niet (sleutel geweigerd). Oplossen: Vervang de sleutel"));
        assert!(t.contains("❔ Notion: sleutel aanwezig, niet getest") && t.contains("Niet gekoppeld (1): Gemini."));
        assert!(gevraagd("Controleer mijn koppelingen") && gevraagd("werken mijn koppelingen nog?") && gevraagd("check my connections"));
        assert!(!gevraagd("Hoe ging de verkoop?") && !gevraagd("maak een koppeling met notion"));
        assert!(!gevraagd("Hoe werkt een koppeling met Notion?") && !gevraagd("Welke integraties zijn er standaard?"));
    }
}
