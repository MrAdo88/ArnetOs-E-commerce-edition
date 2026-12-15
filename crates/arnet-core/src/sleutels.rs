//! B509: een sleutel voor een winkelkoppeling (Shopify, bol.com, WooCommerce, Amazon) van het klembord in ARNET zetten.
//!
//! De founder wil dat ARIA via de browser zelf sleutels aanmaakt en in ARNET instelt. De agent klikt op de
//! ontwikkelaarspagina op de kopieerknop; daarna leest ARNET het klembord zelf, slaat de waarde op (sleutels in de
//! sleutelkluis van Windows, adressen en id's in de instellingen) en maakt het klembord leeg. De waarde komt nooit in
//! het antwoord aan de agent, in het logboek of in de goedkeuring. Elke sleutel vraagt een eigen goedkeuring: die valt
//! nooit onder de goedkeuring voor een hele opdracht.

use crate::store::{append_log, load_settings, save_settings, Paths};

/// Wat er van het klembord mag komen: (veld, naam voor de gebruiker, soort).
const VELDEN: [(&str, &str, Soort); 13] = [
    ("shopify_shop", "Shopify-winkeladres", Soort::Instelling),
    ("shopify_client_id", "Shopify Client ID", Soort::Instelling),
    ("shopify_client_secret", "Shopify Client-secret", Soort::Sleutel),
    ("shopify_access_token", "Shopify Admin API-sleutel", Soort::Sleutel),
    ("bol_client_id", "bol.com Client ID", Soort::Sleutel),
    ("bol_client_secret", "bol.com Client secret", Soort::Sleutel),
    ("woo_url", "WooCommerce winkeladres", Soort::Sleutel),
    ("woo_consumer_key", "WooCommerce Consumer key", Soort::Sleutel),
    ("woo_consumer_secret", "WooCommerce Consumer secret", Soort::Sleutel),
    ("amazon_client_id", "Amazon (SP-API) Client ID", Soort::Sleutel),
    ("amazon_client_secret", "Amazon (SP-API) Client secret", Soort::Sleutel),
    ("amazon_refresh_token", "Amazon (SP-API) vernieuwingssleutel", Soort::Sleutel),
    ("amazon_seller_id", "Amazon Verkopers-ID", Soort::Sleutel),
];

#[derive(Clone, Copy, PartialEq)]
enum Soort {
    Instelling,
    Sleutel,
}

fn veld(naam: &str) -> Result<(&'static str, &'static str, Soort), String> {
    VELDEN.iter().find(|(v, _, _)| *v == naam).copied().ok_or_else(|| {
        format!("Onbekend veld \"{naam}\". Kies uit: {}", VELDEN.iter().map(|(v, _, _)| *v).collect::<Vec<_>>().join(", "))
    })
}

/// Titel en uitleg van de goedkeuring. Zonder de waarde: die staat dan nog op het klembord.
pub fn aanvraag_tekst(wie: &str, naam: &str) -> Result<(String, String), String> {
    let (_, label, soort) = veld(naam)?;
    let waar = if soort == Soort::Sleutel { "in de sleutelkluis van Windows" } else { "in de instellingen van ARNET" };
    Ok((
        format!("Sleutel opslaan: {label}"),
        format!(
            "{wie} heeft op de website een waarde gekopieerd en wil die opslaan als: {label}.\n\nKeur je dit goed, dan leest ARNET je klembord zelf, slaat de waarde op {waar} en maakt het klembord daarna leeg. De agent en het AI-model krijgen de waarde niet te zien, en hij komt niet in het logboek. Heb je zelf intussen iets anders gekopieerd? Wijs dit dan af."
        ),
    ))
}

#[cfg(test)]
thread_local! {
    /// In tests wordt nooit het echte klembord gelezen.
    pub(crate) static NEP_KLEMBORD: std::cell::RefCell<Option<String>> = const { std::cell::RefCell::new(None) };
}

fn klembord() -> Result<String, String> {
    #[cfg(test)]
    return NEP_KLEMBORD.with(|k| k.borrow_mut().take()).ok_or_else(|| "Er staat geen tekst op het klembord".to_string());
    #[cfg(not(test))]
    crate::bediening::klembord_nemen()
}

/// Wat een sleutel nooit is: leeg, heel lang, met spaties of regels erin (dan is er iets anders gekopieerd).
fn controleer(label: &str, w: &str) -> Result<(), String> {
    if w.is_empty() {
        return Err(format!("Er stond niets op het klembord voor {label}; klik eerst op de kopieerknop op de website"));
    }
    if w.chars().count() > 4096 || w.chars().any(char::is_whitespace) || w.chars().any(char::is_control) {
        return Err(format!("Wat op het klembord stond, lijkt geen {label} (spaties, regels of te lang); er is niets opgeslagen"));
    }
    Ok(())
}

/// De waarde van het klembord opslaan. Het antwoord noemt alleen wat er is opgeslagen en of de koppeling werkt.
pub fn overnemen(paths: &Paths, wie: &str, naam: &str) -> Result<String, String> {
    let (v, label, soort) = veld(naam)?;
    let ruw = klembord()?;
    let w = ruw.trim();
    controleer(label, w)?;
    match (v, soort) {
        ("woo_url", _) if !w.starts_with("https://") => return Err("Het WooCommerce-adres moet met https:// beginnen; er is niets opgeslagen".into()),
        ("shopify_shop", _) => {
            let mut s = load_settings(paths)?;
            s.shopify_shop = crate::shopify::normalize_shop(w)?;
            save_settings(paths, &s)?;
        }
        ("shopify_client_id", _) => {
            let mut s = load_settings(paths)?;
            s.shopify_client_id = w.to_string();
            save_settings(paths, &s)?;
        }
        _ => crate::secrets::set(v, w)?,
    }
    append_log(paths, wie, "Sleutel opgeslagen van het klembord", &format!("{label} (de waarde staat niet in het logboek)"))?;
    Ok(format!("{label} is opgeslagen en het klembord is leeggemaakt. {}", test(paths, v)))
}

/// Na een Shopify-veld: werkt de koppeling al? Bij de andere winkels test de gebruiker bij Instellingen → Webshop.
fn test(paths: &Paths, v: &str) -> String {
    if !v.starts_with("shopify") || cfg!(test) {
        return "Test de koppeling bij Instellingen → Webshop zodra alle velden er zijn.".into();
    }
    let s = load_settings(paths).unwrap_or_default();
    match crate::shopify::test_connection(&s) {
        Ok(i) => format!("Verbinding met Shopify gelukt: {} ({}).", i.name, i.domain),
        Err(e) => format!("Shopify werkt nog niet: {e}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn zet(t: &str) {
        NEP_KLEMBORD.with(|k| *k.borrow_mut() = Some(t.into()));
    }

    #[test]
    fn alleen_bekende_velden_en_nooit_de_waarde_in_antwoord_of_logboek() {
        let d = tempfile::tempdir().unwrap();
        let p = Paths { config_dir: d.path().join("c"), data_dir: d.path().join("d") };
        std::fs::create_dir_all(&p.config_dir).unwrap();
        std::fs::create_dir_all(&p.data_dir).unwrap();
        assert!(aanvraag_tekst("Developer", "openai_api_key").unwrap_err().contains("Onbekend veld"));
        let (titel, uitleg) = aanvraag_tekst("Developer", "shopify_client_id").unwrap();
        assert!(titel.contains("Shopify Client ID") && uitleg.contains("leest ARNET je klembord zelf") && uitleg.contains("niet te zien"));
        // Een instelling: opgeslagen, klembord leeg, waarde nergens in het antwoord of het logboek.
        zet("  abc123def456  ");
        let uit = overnemen(&p, "Developer", "shopify_client_id").unwrap();
        assert!(uit.contains("opgeslagen") && !uit.contains("abc123def456"), "{uit}");
        assert_eq!(load_settings(&p).unwrap().shopify_client_id, "abc123def456");
        assert!(NEP_KLEMBORD.with(|k| k.borrow().is_none()));
        let log = std::fs::read_to_string(p.data_dir.join("actielog.jsonl")).unwrap_or_default();
        assert!(!log.contains("abc123def456"));
        // Iets anders op het klembord, of niets: niets opgeslagen.
        zet("Dit is een hele zin met spaties");
        assert!(overnemen(&p, "Developer", "shopify_client_id").unwrap_err().contains("lijkt geen"));
        assert!(overnemen(&p, "Developer", "shopify_client_id").unwrap_err().contains("geen tekst"));
        zet("http://winkel.nl");
        assert!(overnemen(&p, "Developer", "woo_url").unwrap_err().contains("https://"));
        assert_eq!(load_settings(&p).unwrap().shopify_client_id, "abc123def456");
    }
}
