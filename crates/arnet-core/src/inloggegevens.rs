//! B545: ARIA logt zelf in, op elke website en in elk programma (founder, 2026-12-16: "aria moet zelf kunnen inloggen
//! … met alle mogelijke websites, elke website of app").
//!
//! De gebruiker bewaart een login één keer bij Instellingen → Inloggegevens: een naam, woorden waaraan het venster te
//! herkennen is (bijv. "shopify"), de gebruikersnaam, het wachtwoord en eventueel de sleutel van de authenticator-app.
//! Wachtwoord en authenticatorsleutel staan in de sleutelkluis van het systeem (Windows: Credential Manager); de rest
//! staat in `inloggegevens.json` in de datamap.
//!
//! Een agent ziet het wachtwoord en de code nooit. Hij zet in `computer.bedienen` de stap
//! `{"soort": "typ", "tekst": "{wachtwoord}"}` met `"inlog": "<naam>"`, en ARNET typt de waarde zelf, alleen als het venster
//! dat voor staat bij die login hoort. De code van de authenticator maakt ARNET zelf (TOTP, RFC 6238).
//!
//! Eerlijke grens: ARNET herkent het venster aan de titel en de programmanaam, niet aan het webadres. Een pagina kan
//! zichzelf elke titel geven; kies daarom herkenningswoorden die echt bij de site horen, en log niet in via links uit
//! onbekende mails of pagina's.

use serde::{Deserialize, Serialize};

use crate::store::{append_log, Paths};

pub const MAX_LOGINS: usize = 200;
const BESTAND: &str = "inloggegevens.json";

/// Wat een agent in een typstap mag zetten in plaats van de echte waarde.
pub const GEBRUIKERSNAAM: &str = "{gebruikersnaam}";
pub const WACHTWOORD: &str = "{wachtwoord}";
pub const CODE: &str = "{code}";
pub const PLAATSHOUDERS: [&str; 3] = [GEBRUIKERSNAAM, WACHTWOORD, CODE];

/// Woorden die bij bijna elk venster passen: daaraan is geen site te herkennen.
const TE_ALGEMEEN: [&str; 22] = [
    "log in", "login", "inloggen", "aanmelden", "sign in", "sign-in", "account", "google chrome", "chrome", "firefox", "mozilla", "edge", "microsoft edge", "brave", "opera", "browser", "www", "http", "https", "welkom", "welcome", "home",
];

/// Een opgeslagen login, zonder geheimen.
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Inlog {
    pub id: String,
    pub naam: String,
    /// Kleine letters; minstens één moet in de titel of de programmanaam van het venster staan.
    pub herkenning: Vec<String>,
    pub gebruikersnaam: String,
    #[serde(default)]
    pub heeft_wachtwoord: bool,
    #[serde(default)]
    pub heeft_code: bool,
}

/// Wat de gebruiker invult. `wachtwoord`/`code` leeg of weggelaten = het bestaande houden.
#[derive(Clone, Debug, Default, Deserialize)]
pub struct NieuweInlog {
    #[serde(default)]
    pub id: Option<String>,
    pub naam: String,
    /// Komma's of regels tussen de woorden.
    pub herkenning: String,
    pub gebruikersnaam: String,
    #[serde(default)]
    pub wachtwoord: Option<String>,
    #[serde(default)]
    pub code: Option<String>,
    #[serde(default)]
    pub code_wissen: bool,
}

impl Inlog {
    /// Hoort dit venster bij deze login?
    pub fn past(&self, app: &str, titel: &str) -> bool {
        past_bij(&self.herkenning, app, titel)
    }
}

pub fn past_bij(herkenning: &[String], app: &str, titel: &str) -> bool {
    let (app, titel) = (app.to_lowercase(), titel.to_lowercase());
    herkenning.iter().any(|w| !w.is_empty() && (app.contains(w.as_str()) || titel.contains(w.as_str())))
}

fn bestand(paths: &Paths) -> std::path::PathBuf {
    paths.data_dir.join(BESTAND)
}

pub fn lijst(paths: &Paths) -> Result<Vec<Inlog>, String> {
    match std::fs::read_to_string(bestand(paths)) {
        Ok(t) => serde_json::from_str(&t).map_err(|e| format!("De lijst met inloggegevens is beschadigd: {e}")),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(e) => Err(format!("De lijst met inloggegevens is niet te lezen: {e}")),
    }
}

fn bewaar(paths: &Paths, l: &[Inlog]) -> Result<(), String> {
    std::fs::create_dir_all(&paths.data_dir).map_err(|e| e.to_string())?;
    let tmp = paths.data_dir.join(format!("{BESTAND}.tmp"));
    std::fs::write(&tmp, serde_json::to_string_pretty(l).map_err(|e| e.to_string())?).map_err(|e| format!("Opslaan is mislukt: {e}"))?;
    std::fs::rename(&tmp, bestand(paths)).map_err(|e| format!("Opslaan is mislukt: {e}"))
}

/// Een login op id of naam (hoofdletters maken niet uit).
pub fn vind(paths: &Paths, naam: &str) -> Result<Option<Inlog>, String> {
    let n = naam.trim().to_lowercase();
    Ok(lijst(paths)?.into_iter().find(|i| i.id == n || i.naam.to_lowercase() == n))
}

/// De herkenningswoorden van alle logins (voor de vensterregels in `bediening`). Zonder lijst: geen.
pub fn herkenningen(paths: &Paths) -> Vec<Vec<String>> {
    lijst(paths).unwrap_or_default().into_iter().filter(|i| i.heeft_wachtwoord || i.heeft_code).map(|i| i.herkenning).collect()
}

fn slug(naam: &str) -> String {
    let mut s = String::new();
    for c in naam.to_lowercase().chars() {
        if c.is_ascii_alphanumeric() {
            s.push(c);
        } else if !s.ends_with('-') && !s.is_empty() {
            s.push('-');
        }
    }
    let s: String = s.trim_end_matches('-').chars().take(24).collect();
    if s.is_empty() {
        "login".into()
    } else {
        s
    }
}

fn herkenning_lezen(t: &str) -> Result<Vec<String>, String> {
    let mut w: Vec<String> = Vec::new();
    for x in t.split([',', '\n', ';']).map(|x| x.trim().to_lowercase()) {
        if x.is_empty() || w.contains(&x) {
            continue;
        }
        if x.chars().count() < 3 || x.chars().count() > 60 {
            return Err(format!("Herkenningswoord \"{x}\": 3 tot 60 tekens"));
        }
        if TE_ALGEMEEN.contains(&x.as_str()) {
            return Err(format!("\"{x}\" staat in bijna elk venster; kies een woord dat echt bij deze site of dit programma hoort (bijv. de naam)"));
        }
        w.push(x);
    }
    if w.is_empty() || w.len() > 10 {
        return Err("Geef 1 tot 10 herkenningswoorden, bijvoorbeeld de naam van de site zoals die in de titel van het venster staat".into());
    }
    Ok(w)
}

fn geheim_ok(wat: &str, w: &str) -> Result<(), String> {
    if w.chars().count() > 1024 || w.chars().any(|c| c.is_control()) {
        return Err(format!("{wat}: hooguit 1024 tekens, zonder regels of stuurtekens"));
    }
    Ok(())
}

/// De authenticatorsleutel zoals sites hem tonen ("JBSW Y3DP …"): base32, spaties en streepjes mogen.
pub fn base32(t: &str) -> Result<Vec<u8>, String> {
    let fout = || "Dit is geen geldige authenticatorsleutel (letters A-Z en cijfers 2-7, zoals de site hem toont bij \"kan je niet scannen?\")".to_string();
    let mut bits: u64 = 0;
    let mut n = 0u32;
    let mut uit = Vec::new();
    for c in t.chars().filter(|c| !c.is_whitespace() && *c != '-' && *c != '=') {
        let v = match c.to_ascii_uppercase() {
            c @ 'A'..='Z' => c as u64 - 'A' as u64,
            c @ '2'..='7' => c as u64 - '2' as u64 + 26,
            _ => return Err(fout()),
        };
        bits = (bits << 5) | v;
        n += 5;
        if n >= 8 {
            n -= 8;
            uit.push((bits >> n) as u8);
            bits &= (1 << n) - 1;
        }
    }
    if uit.len() < 10 {
        return Err(fout());
    }
    Ok(uit)
}

/// De 6-cijferige code van de authenticator op tijdstip `unix` (RFC 6238: HMAC-SHA1, 30 seconden).
pub fn totp(sleutel: &[u8], unix: u64) -> String {
    let k = ring::hmac::Key::new(ring::hmac::HMAC_SHA1_FOR_LEGACY_USE_ONLY, sleutel);
    let tag = ring::hmac::sign(&k, &(unix / 30).to_be_bytes());
    let h = tag.as_ref();
    let o = (h[h.len() - 1] & 0x0f) as usize;
    let bin = (u32::from(h[o]) & 0x7f) << 24 | u32::from(h[o + 1]) << 16 | u32::from(h[o + 2]) << 8 | u32::from(h[o + 3]);
    format!("{:06}", bin % 1_000_000)
}

// --- Geheimen: in de sleutelkluis; in tests in het geheugen. ---

#[cfg(test)]
thread_local! {
    static NEP_KLUIS: std::cell::RefCell<std::collections::HashMap<String, String>> = std::cell::RefCell::new(std::collections::HashMap::new());
}

fn kluis_zet(naam: &str, w: &str) -> Result<(), String> {
    #[cfg(test)]
    return NEP_KLUIS.with(|k| {
        k.borrow_mut().insert(naam.into(), w.into());
        Ok(())
    });
    #[cfg(not(test))]
    crate::secrets::set_inlog(naam, w)
}

fn kluis_lees(naam: &str) -> Result<Option<String>, String> {
    #[cfg(test)]
    return Ok(NEP_KLUIS.with(|k| k.borrow().get(naam).cloned()));
    #[cfg(not(test))]
    crate::secrets::get_inlog(naam)
}

fn kluis_weg(naam: &str) -> Result<(), String> {
    #[cfg(test)]
    return NEP_KLUIS.with(|k| {
        k.borrow_mut().remove(naam);
        Ok(())
    });
    #[cfg(not(test))]
    crate::secrets::delete_inlog(naam)
}

fn wachtwoord_naam(id: &str) -> String {
    format!("inlog_{id}_wachtwoord")
}

fn code_naam(id: &str) -> String {
    format!("inlog_{id}_code")
}

/// Opslaan of bijwerken (alleen de gebruiker, vanuit Instellingen; nooit vanuit de chat of een agent).
pub fn opslaan(paths: &Paths, n: &NieuweInlog) -> Result<Inlog, String> {
    let naam = n.naam.trim();
    if naam.is_empty() || naam.chars().count() > 80 {
        return Err("Geef de login een naam (hooguit 80 tekens), bijvoorbeeld \"Shopify\"".into());
    }
    let gebruiker = n.gebruikersnaam.trim();
    if gebruiker.is_empty() || gebruiker.chars().count() > 200 || gebruiker.chars().any(char::is_control) {
        return Err("Vul de gebruikersnaam of het e-mailadres in (hooguit 200 tekens)".into());
    }
    let herkenning = herkenning_lezen(&n.herkenning)?;
    let wachtwoord = n.wachtwoord.as_deref().filter(|w| !w.is_empty());
    let code = n.code.as_deref().map(str::trim).filter(|w| !w.is_empty());
    if let Some(w) = wachtwoord {
        geheim_ok("Wachtwoord", w)?;
    }
    let code_sleutel = code.map(base32).transpose()?;
    let mut l = lijst(paths)?;
    let bestaand = n.id.as_deref().and_then(|id| l.iter().position(|i| i.id == id));
    if n.id.is_some() && bestaand.is_none() {
        return Err("Deze login bestaat niet meer; vernieuw de lijst".into());
    }
    if l.iter().enumerate().any(|(p, i)| Some(p) != bestaand && i.naam.eq_ignore_ascii_case(naam)) {
        return Err(format!("Er is al een login met de naam \"{naam}\""));
    }
    if bestaand.is_none() && l.len() >= MAX_LOGINS {
        return Err(format!("Hooguit {MAX_LOGINS} logins"));
    }
    let id = match bestaand {
        Some(p) => l[p].id.clone(),
        None => {
            let basis = slug(naam);
            let mut id = basis.clone();
            let mut k = 2;
            while l.iter().any(|i| i.id == id) {
                id = format!("{basis}-{k}");
                k += 1;
            }
            id
        }
    };
    let oud = bestaand.map(|p| l[p].clone());
    if bestaand.is_none() && wachtwoord.is_none() {
        return Err("Vul het wachtwoord in".into());
    }
    if let Some(w) = wachtwoord {
        kluis_zet(&wachtwoord_naam(&id), w)?;
    }
    let heeft_code = if n.code_wissen {
        kluis_weg(&code_naam(&id))?;
        false
    } else if let Some(c) = code {
        let _ = code_sleutel;
        kluis_zet(&code_naam(&id), &c.replace([' ', '-'], "").to_uppercase())?;
        true
    } else {
        oud.as_ref().is_some_and(|o| o.heeft_code)
    };
    let inlog = Inlog { id: id.clone(), naam: naam.to_string(), herkenning, gebruikersnaam: gebruiker.to_string(), heeft_wachtwoord: true, heeft_code };
    match bestaand {
        Some(p) => l[p] = inlog.clone(),
        None => l.push(inlog.clone()),
    }
    bewaar(paths, &l)?;
    append_log(paths, "gebruiker", if oud.is_some() { "Login bijgewerkt" } else { "Login opgeslagen" }, &format!("{naam} (wachtwoord en code staan niet in het logboek)"))?;
    Ok(inlog)
}

pub fn verwijderen(paths: &Paths, id: &str) -> Result<(), String> {
    let mut l = lijst(paths)?;
    let Some(p) = l.iter().position(|i| i.id == id) else { return Ok(()) };
    let weg = l.remove(p);
    kluis_weg(&wachtwoord_naam(id))?;
    kluis_weg(&code_naam(id))?;
    bewaar(paths, &l)?;
    append_log(paths, "gebruiker", "Login verwijderd", &weg.naam)
}

/// De echte waarde voor een plaatshouder. Alleen voor het typen door ARNET zelf; gaat nooit naar een agent of het logboek.
pub fn waarde(inlog: &Inlog, plaatshouder: &str) -> Result<String, String> {
    match plaatshouder {
        GEBRUIKERSNAAM => Ok(inlog.gebruikersnaam.clone()),
        WACHTWOORD => kluis_lees(&wachtwoord_naam(&inlog.id))?.ok_or_else(|| format!("Voor de login \"{}\" staat geen wachtwoord in de sleutelkluis; vul het opnieuw in bij Instellingen → Inloggegevens", inlog.naam)),
        CODE => {
            let s = kluis_lees(&code_naam(&inlog.id))?.ok_or_else(|| {
                format!("Voor de login \"{}\" is geen authenticatorsleutel opgeslagen; voeg hem toe bij Instellingen → Inloggegevens, of vraag de gebruiker de code", inlog.naam)
            })?;
            let mut nu = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_err(|e| e.to_string())?.as_secs();
            // Een code die bijna verloopt, is bij het versturen vaak al ongeldig: wacht dan op de volgende.
            if 30 - nu % 30 < 4 {
                let wacht = 30 - nu % 30 + 1;
                std::thread::sleep(std::time::Duration::from_secs(wacht));
                nu += wacht;
            }
            Ok(totp(&base32(&s)?, nu))
        }
        _ => Err("Onbekende plaatshouder".into()),
    }
}

/// Wat een agent over de logins mag weten: namen en herkenning, nooit een wachtwoord of code.
pub fn agent_tekst(paths: &Paths) -> String {
    let l: Vec<Inlog> = lijst(paths).unwrap_or_default().into_iter().filter(|i| i.heeft_wachtwoord).collect();
    if l.is_empty() {
        return "\nInloggen (B545): de gebruiker heeft nog geen login opgeslagen. Vraagt een site of programma om in te loggen, dan wacht de opdracht tot de gebruiker inlogt of een login opslaat bij Instellingen → Inloggegevens. Vraag nooit om een wachtwoord.".into();
    }
    format!(
        "\nInloggen (B545): je mag zelf inloggen met deze opgeslagen logins (\"inlog\" = de naam):\n{}\nWerkwijze: kijk met computer.kijken waar de velden staan, en gebruik dan computer.bedienen met \"inlog\": \"<naam>\" en typstappen met precies \"{GEBRUIKERSNAAM}\", \"{WACHTWOORD}\" of \"{CODE}\" (de code van de authenticator-app). ARNET typt de echte waarde zelf, alleen in een venster dat bij die login hoort; jij ziet hem nooit. Bijvoorbeeld: klik in het e-mailveld, typ \"{GEBRUIKERSNAAM}\", toets enter; daarna klik in het wachtwoordveld, typ \"{WACHTWOORD}\", toets enter. Vraagt de site daarna om een code, typ dan \"{CODE}\". Kijk na elke pagina opnieuw. Vraagt de site om een code per sms of e-mail, of om iets wat geen login heeft, blokkeer dan en zeg wat de gebruiker moet doen. Typ nooit een wachtwoord of code zelf en zet ze nergens in.",
        l.iter().map(|i| format!("- \"{}\": herkend aan {} (gebruiker {}{})", i.naam, i.herkenning.join(", "), i.gebruikersnaam, if i.heeft_code { ", met authenticatorcode" } else { "" })).collect::<Vec<_>>().join("\n")
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn paths() -> (tempfile::TempDir, Paths) {
        let d = tempfile::tempdir().unwrap();
        let p = Paths { config_dir: d.path().join("c"), data_dir: d.path().join("d") };
        (d, p)
    }

    fn nieuw(naam: &str, herkenning: &str, ww: Option<&str>, code: Option<&str>) -> NieuweInlog {
        NieuweInlog { naam: naam.into(), herkenning: herkenning.into(), gebruikersnaam: "founder@voorbeeld.nl".into(), wachtwoord: ww.map(Into::into), code: code.map(Into::into), ..Default::default() }
    }

    #[test]
    fn b545_totp_volgens_rfc_6238() {
        let k = b"12345678901234567890";
        assert_eq!(totp(k, 59), "287082");
        assert_eq!(totp(k, 1_111_111_109), "081804");
        assert_eq!(totp(k, 1_234_567_890), "005924");
        // Base32 zoals sites hem tonen, met spaties en kleine letters.
        assert_eq!(base32("GEZD GNBV GY3T QOJQ GEZD GNBV GY3T QOJQ").unwrap(), k.to_vec());
        assert_eq!(base32("gezdgnbvgy3tqojqgezdgnbvgy3tqojq").unwrap(), k.to_vec());
        assert!(base32("geen sleutel!").is_err() && base32("ABC").is_err());
    }

    #[test]
    fn b545_opslaan_houdt_geheimen_buiten_de_lijst() {
        let (_d, p) = paths();
        let i = opslaan(&p, &nieuw("Shopify", "shopify, accounts.shopify", Some("Geheim wachtwoord 1!"), Some("GEZD GNBV GY3T QOJQ GEZD GNBV GY3T QOJQ"))).unwrap();
        assert_eq!((i.id.as_str(), i.heeft_wachtwoord, i.heeft_code), ("shopify", true, true));
        let bestand = std::fs::read_to_string(p.data_dir.join(BESTAND)).unwrap();
        assert!(!bestand.contains("Geheim") && !bestand.contains("GEZD"), "geen geheimen in het bestand: {bestand}");
        let log = std::fs::read_to_string(p.data_dir.join("actions.log")).unwrap_or_default() + &std::fs::read_to_string(p.config_dir.join("actions.log")).unwrap_or_default();
        assert!(!log.contains("Geheim"));
        assert_eq!(waarde(&i, WACHTWOORD).unwrap(), "Geheim wachtwoord 1!");
        assert_eq!(waarde(&i, GEBRUIKERSNAAM).unwrap(), "founder@voorbeeld.nl");
        assert_eq!(waarde(&i, CODE).unwrap().len(), 6);
        assert_eq!(vind(&p, "SHOPIFY").unwrap().unwrap().id, "shopify");
        // Bijwerken zonder nieuw wachtwoord houdt het oude; de code wissen haalt hem weg.
        let mut b = nieuw("Shopify", "shopify", None, None);
        b.id = Some("shopify".into());
        b.code_wissen = true;
        let i = opslaan(&p, &b).unwrap();
        assert!(!i.heeft_code && waarde(&i, WACHTWOORD).unwrap() == "Geheim wachtwoord 1!");
        assert!(waarde(&i, CODE).unwrap_err().contains("authenticatorsleutel"));
        // Verwijderen haalt ook het wachtwoord weg.
        verwijderen(&p, "shopify").unwrap();
        assert!(lijst(&p).unwrap().is_empty() && waarde(&i, WACHTWOORD).is_err());
    }

    #[test]
    fn b545_herkenning_en_regels() {
        let (_d, p) = paths();
        assert!(opslaan(&p, &nieuw("X", "login", Some("a"), None)).unwrap_err().contains("bijna elk venster"));
        assert!(opslaan(&p, &nieuw("X", "", Some("a"), None)).is_err());
        assert!(opslaan(&p, &nieuw("Bol", "bol.com", None, None)).unwrap_err().contains("wachtwoord"));
        assert!(opslaan(&p, &nieuw("Bol", "bol.com", Some("a\nb"), None)).is_err());
        assert!(opslaan(&p, &nieuw("Bol", "bol.com", Some("x"), Some("niet base32 !"))).is_err());
        let a = opslaan(&p, &nieuw("Mijn Bol.com winkel", "bol.com, partnerplatform", Some("x"), None)).unwrap();
        assert_eq!(a.id, "mijn-bol-com-winkel");
        assert!(opslaan(&p, &nieuw("mijn bol.com winkel", "bol", Some("x"), None)).unwrap_err().contains("al een login"));
        assert!(a.past("Google Chrome", "Inloggen - Partnerplatform bol.com"));
        assert!(a.past("firefox", "BOL.COM"));
        assert!(!a.past("Google Chrome", "Log in - Shopify"));
        assert_eq!(herkenningen(&p), vec![vec!["bol.com".to_string(), "partnerplatform".to_string()]]);
        let t = agent_tekst(&p);
        assert!(t.contains("Mijn Bol.com winkel") && t.contains(WACHTWOORD) && !t.contains("\"x\""));
    }
}
