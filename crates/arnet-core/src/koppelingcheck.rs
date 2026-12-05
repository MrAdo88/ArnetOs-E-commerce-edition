//! "Controleer mijn koppelingen" (B396 + B414, ARIA's keuze voor ARNET Brain uit het interview, `docs/ARIA-FEEDBACK.md`).
//!
//! Eén overzicht met per koppeling één van vijf standen, gemaakt uit de controles die ARNET al heeft (geen tweede
//! systeem, B208):
//! - **AI-aanbieders**: `modelregister::refresh` (gratis: alleen de lijst met modellen of de status van Ollama).
//! - **Winkels**: `winkelrechten::check` (Shopify: toegekende rechten lezen; bol.com, WooCommerce, Amazon: laatste
//!   ophaalronde en eerder geweigerde wijzigingen).
//! - **Meta Ads, Notion, Google en Microsoft (B414)**: echte alleen-lezen testaanroepen (`marketing::check_token`,
//!   `notion::me`, `google_werk::profile`, `microsoft::me`) — versturen, plaatsen of wijzigen nooit iets.
//! - **Overige koppelingen** (zoals webhooks zonder lees-eindpunt): eerlijk "sleutel aanwezig, niet getest", nooit "werkt".
//! - **Overgangsmelding (B414)**: zodra een eerder werkende koppeling stuk gaat (`werkt` → `werkt_niet`), zet ARNET
//!   hooguit één melding klaar via `notify::record_connection_broken` (nooit bij noodstop).

use crate::ai::Endpoints;
use crate::modelregister::Status;
use crate::store::{append_log, emergency_active, now, Paths, Settings};
use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

/// De vijf standen. "Werkt" alleen na een echte, gelukte leesaanroep.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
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
    fn werkte(self) -> bool {
        matches!(self, Stand::Werkt | Stand::WerktRechtenOntbreken)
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

/// Register-koppelingen die al door de winkelcontrole of B414-leesproeven worden gedekt (niet dubbel tonen).
const AL_GEDEKT: [&str; 5] = ["shopify", "meta-ads", "notion", "google", "microsoft"];

fn is_permission_error(err: &str) -> bool {
    let l = err.to_lowercase();
    l.contains("403")
        || l.contains("recht")
        || l.contains("toestemming")
        || l.contains("scope")
        || l.contains("permission")
        || l.contains("ads_read")
        || l.contains("geen toegang")
}

/// B414: alleen-lezen proef op Meta Ads (`GET /me` + `GET /me/permissions`). Verstuurt of wijzigt niets.
pub fn probe_meta_token(base: &str, token: &str) -> Uitkomst {
    let naam = "Meta Ads (Facebook en Instagram advertenties)";
    match crate::marketing::check_token(base, token) {
        Ok(chk) if chk.ads_read => u(naam, Stand::Werkt, &format!("Ingelogd als {}; recht ads_read actief", chk.user), ""),
        Ok(chk) => u(
            naam,
            Stand::WerktRechtenOntbreken,
            &format!("Ingelogd als {}, maar het recht ads_read ontbreekt", chk.user),
            "Vernieuw de Meta-sleutel met het recht ads_read bij Instellingen → Marketing",
        ),
        Err(e) if is_permission_error(&e) => u(
            naam,
            Stand::WerktRechtenOntbreken,
            &e,
            "Controleer het recht ads_read en het advertentieaccount bij Instellingen → Marketing",
        ),
        Err(e) => u(naam, Stand::WerktNiet, &e, "Vervang of controleer de Meta-sleutel bij Instellingen → Marketing"),
    }
}

/// B414: alleen-lezen proef op Notion (`GET /users/me`). Verstuurt of wijzigt niets.
pub fn probe_notion_token(api: &str, token: &str) -> Uitkomst {
    let naam = "Notion";
    match crate::notion::me(api, token) {
        Ok(ws) => u(naam, Stand::Werkt, &format!("Werkgebied: {ws}; alleen gedeelde pagina's leesbaar"), ""),
        Err(e) if is_permission_error(&e) => u(
            naam,
            Stand::WerktRechtenOntbreken,
            &e,
            "Controleer de rechten van je Notion-integratie en deel pagina's bij Apps",
        ),
        Err(e) => u(naam, Stand::WerktNiet, &e, "Controleer of vervang de Notion-sleutel bij Apps"),
    }
}

/// B414: alleen-lezen proef op Google Workspace (`GET /gmail/v1/users/me/profile`). Verstuurt of wijzigt niets.
pub fn probe_google_access(api: &str, access_token: &str) -> Uitkomst {
    let naam = "Google (Gmail, Agenda, Drive)";
    match crate::google_werk::profile(api, access_token) {
        Ok(email) => u(naam, Stand::Werkt, &format!("Account: {email}; Gmail/Agenda/Drive bereikbaar"), ""),
        Err(e) if is_permission_error(&e) => u(
            naam,
            Stand::WerktRechtenOntbreken,
            &e,
            "Koppel Google opnieuw bij Apps en geef toestemming voor Gmail, Agenda en Drive",
        ),
        Err(e) => u(naam, Stand::WerktNiet, &e, "Koppel Google opnieuw bij Apps"),
    }
}

/// B414: alleen-lezen proef op Microsoft (`GET /me`). Verstuurt of wijzigt niets.
pub fn probe_microsoft_access(graph: &str, access_token: &str) -> Uitkomst {
    let naam = "Microsoft (Outlook, Agenda, OneDrive)";
    match crate::microsoft::me(graph, access_token) {
        Ok(email) => u(naam, Stand::Werkt, &format!("Account: {email}; Outlook/Agenda/OneDrive bereikbaar"), ""),
        Err(e) if is_permission_error(&e) => u(
            naam,
            Stand::WerktRechtenOntbreken,
            &e,
            "Koppel Microsoft opnieuw bij Apps en geef de gevraagde rechten",
        ),
        Err(e) => u(naam, Stand::WerktNiet, &e, "Koppel Microsoft opnieuw bij Apps"),
    }
}

fn probe_apps(conn: &Connection, settings: &Settings, endpoints: &Endpoints, accounts: &[String]) -> Vec<Uitkomst> {
    let mut out = Vec::new();

    // 1. Meta Ads
    let meta_token = crate::secrets::get("meta_access_token").ok().flatten().filter(|s| !s.trim().is_empty());
    match meta_token {
        Some(tok) => out.push(probe_meta_token(&endpoints.meta, &tok)),
        None if !settings.meta_ad_account_id.trim().is_empty() => out.push(u(
            "Meta Ads (Facebook en Instagram advertenties)",
            Stand::WerktNiet,
            "Advertentieaccount is ingevuld, maar de Meta-sleutel ontbreekt in de keyring",
            "Sla je Meta-toegangssleutel op bij Instellingen → Marketing",
        )),
        None => out.push(u(
            "Meta Ads (Facebook en Instagram advertenties)",
            Stand::NietGekoppeld,
            "",
            "Koppel bij Instellingen → Marketing",
        )),
    }

    // 2. Notion
    let has_notion_acc = accounts.iter().any(|a| a == "notion");
    match crate::secrets::get(crate::notion::SECRET).ok().flatten().filter(|s| !s.trim().is_empty()) {
        Some(tok) => out.push(probe_notion_token(&endpoints.notion, &tok)),
        None if has_notion_acc => out.push(u(
            "Notion",
            Stand::WerktNiet,
            "Notion staat als gekoppeld, maar de sleutel ontbreekt in de keyring",
            "Koppel Notion opnieuw bij Apps",
        )),
        None => out.push(u("Notion", Stand::NietGekoppeld, "", "Koppel bij Apps")),
    }

    // 3. Google (Gmail, Agenda, Drive)
    let has_google_acc = accounts.iter().any(|a| a == "google");
    let has_google_tok = crate::secrets::get("google_workspace_refresh_token").ok().flatten().is_some_and(|s| !s.trim().is_empty());
    if has_google_acc || has_google_tok {
        match crate::google_werk::token(settings, endpoints) {
            Ok(access) => out.push(probe_google_access(&endpoints.youtube, &access)),
            Err(e) => out.push(u(
                "Google (Gmail, Agenda, Drive)",
                if is_permission_error(&e) { Stand::WerktRechtenOntbreken } else { Stand::WerktNiet },
                &e,
                "Koppel Google opnieuw bij Apps",
            )),
        }
    } else {
        out.push(u("Google (Gmail, Agenda, Drive)", Stand::NietGekoppeld, "", "Koppel bij Apps"));
    }

    // 4. Microsoft (Outlook, Agenda, OneDrive)
    let has_ms_acc = accounts.iter().any(|a| a == "microsoft");
    let has_ms_tok = crate::secrets::get("microsoft_refresh_token").ok().flatten().is_some_and(|s| !s.trim().is_empty());
    if has_ms_acc || has_ms_tok {
        match crate::microsoft::token(settings, endpoints) {
            Ok(access) => out.push(probe_microsoft_access(&endpoints.graph, &access)),
            Err(e) => out.push(u(
                "Microsoft (Outlook, Agenda, OneDrive)",
                if is_permission_error(&e) { Stand::WerktRechtenOntbreken } else { Stand::WerktNiet },
                &e,
                "Koppel Microsoft opnieuw bij Apps",
            )),
        }
    } else {
        out.push(u("Microsoft (Outlook, Agenda, OneDrive)", Stand::NietGekoppeld, "", "Koppel bij Apps"));
    }

    let _ = conn;
    out
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
struct StateFile {
    checked_at: String,
    standen: BTreeMap<String, Stand>,
}

fn state_path(paths: &Paths) -> PathBuf {
    paths.data_dir.join("koppeling-standen.json")
}

fn load_state(paths: &Paths) -> StateFile {
    fs::read_to_string(state_path(paths))
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

fn save_state(paths: &Paths, state: &StateFile) {
    let path = state_path(paths);
    if let Some(parent) = path.parent() {
        let _ = fs::create_dir_all(parent);
    }
    if let Ok(json) = serde_json::to_string_pretty(state) {
        let tmp = path.with_extension("json.tmp");
        if fs::write(&tmp, json).is_ok() {
            let _ = fs::rename(&tmp, &path);
        }
    }
}

/// B414: vergelijkt de nieuwe standen met de vorige opgeslagen standen en zet bij een echte terugval
/// (`werkt` of `werkt_rechten_ontbreken` → `werkt_niet`) hooguit één melding klaar (nooit tijdens noodstop).
pub fn record_transitions(conn: &Connection, paths: &Paths, uit: &[Uitkomst]) -> Result<usize, String> {
    let prev = load_state(paths);
    let stopped = emergency_active(paths);
    let mut alerted = 0usize;
    let mut next_map = BTreeMap::new();
    for x in uit {
        next_map.insert(x.naam.clone(), x.stand);
        if !stopped && x.stand == Stand::WerktNiet && prev.standen.get(&x.naam).is_some_and(|s| s.werkte()) {
            if crate::notify::record_connection_broken(conn, &x.naam, &x.detail, &x.actie)? {
                alerted += 1;
            }
            let _ = append_log(paths, "ARNET", "Koppeling werkt niet meer", &format!("{}: {}", x.naam, x.detail));
        }
    }
    save_state(paths, &StateFile { checked_at: now(), standen: next_map });
    Ok(alerted)
}

/// Alles nu controleren (alleen lezen) en één overzicht teruggeven: eerst wat niet werkt, dan de rest.
pub fn controleer(conn: &Connection, paths: &Paths, settings: &Settings, endpoints: &Endpoints) -> Result<Vec<Uitkomst>, String> {
    let mut uit: Vec<Uitkomst> = crate::modelregister::refresh(conn, settings, endpoints, 0).iter().map(ai_stand).collect();
    uit.extend(crate::winkelrechten::check(conn, settings)?.iter().map(winkel_stand));
    let has = |n: &str| crate::secrets::get(n).map(|v| v.is_some()).unwrap_or(false);
    let accounts: Vec<String> = crate::apps::accounts(conn).map(|l| l.into_iter().map(|a| a.app).collect()).unwrap_or_default();
    uit.extend(probe_apps(conn, settings, endpoints, &accounts));
    let caps = crate::capabilities::registry(&crate::capabilities::Inputs { settings, emergency: emergency_active(paths), has_secret: &has, accounts });
    uit.extend(caps.iter().filter(|c| c.kind == "koppeling" && !AL_GEDEKT.contains(&c.id.as_str())).map(register_stand));
    uit.sort_by_key(|x| match x.stand {
        Stand::WerktNiet => 0,
        Stand::WerktRechtenOntbreken => 1,
        Stand::SleutelNietGetest => 2,
        Stand::Werkt => 3,
        Stand::NietGekoppeld => 4,
    });
    let _ = record_transitions(conn, paths, &uit)?;
    let tel = |s: Stand| uit.iter().filter(|x| x.stand == s).count();
    append_log(
        paths,
        "ARNET",
        "Koppelingen gecontroleerd",
        &format!("{} werkt, {} werkt niet, {} rechten ontbreken, {} niet getest", tel(Stand::Werkt), tel(Stand::WerktNiet), tel(Stand::WerktRechtenOntbreken), tel(Stand::SleutelNietGetest)),
    )?;
    Ok(uit)
}

/// B414: automatische achtergrondcontrole (bijv. bij opstarten) wanneer de laatste controle ouder is dan `max_age_secs`.
/// Slaat over tijdens de noodstop of als er recent al gecontroleerd is.
pub fn check_if_stale(conn: &Connection, paths: &Paths, settings: &Settings, endpoints: &Endpoints, max_age_secs: i64) -> Result<Option<Vec<Uitkomst>>, String> {
    if emergency_active(paths) {
        return Ok(None);
    }
    let prev = load_state(paths);
    if let Ok(ts) = chrono::DateTime::parse_from_rfc3339(&prev.checked_at) {
        let age = (chrono::Utc::now() - ts.with_timezone(&chrono::Utc)).num_seconds();
        if age < max_age_secs {
            return Ok(None);
        }
    }
    controleer(conn, paths, settings, endpoints).map(Some)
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
    // Review B396: hele woorden ("standaard" en "bestand" zijn geen "stand"), en "hoe werkt een koppeling?" is uitleg.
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
    fn b396_ai_standen() {
        assert_eq!(ai_stand(&entry(Status::Available)).stand, Stand::Werkt);
        assert_eq!(ai_stand(&entry(Status::Unconfigured)).stand, Stand::NietGekoppeld);
        assert_eq!(ai_stand(&entry(Status::Unverified)).stand, Stand::SleutelNietGetest);
        assert_eq!(ai_stand(&entry(Status::AuthFailed)).stand, Stand::WerktNiet);
        assert!(ai_stand(&entry(Status::AuthFailed)).actie.contains("Vervang de sleutel"));
        assert_eq!(ai_stand(&entry(Status::QuotaExceeded)).stand, Stand::WerktRechtenOntbreken);
    }

    #[test]
    fn b396_winkel_standen() {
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
    fn b396_overzicht_en_vraag() {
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

    fn mock_server(responses: Vec<(u16, &'static str)>) -> (String, std::thread::JoinHandle<()>) {
        use std::io::{Read, Write};
        use std::net::TcpListener;
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = format!("http://{}", listener.local_addr().unwrap());
        let handle = std::thread::spawn(move || {
            for (status, body) in responses {
                let (mut stream, _) = listener.accept().unwrap();
                let mut buf = [0u8; 4096];
                let _ = stream.read(&mut buf);
                let reason = match status {
                    200 => "OK",
                    401 => "Unauthorized",
                    403 => "Forbidden",
                    _ => "Error",
                };
                let resp = format!(
                    "HTTP/1.1 {status} {reason}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                );
                let _ = stream.write_all(resp.as_bytes());
            }
        });
        (addr, handle)
    }

    #[test]
    fn b414_meta_notion_google_microsoft_read_only_probes() {
        // 1. Meta Ads: werkt (ads_read), rechten ontbreken (geen ads_read), en werkt niet (401).
        let (base, h1) = mock_server(vec![
            (200, r#"{"id":"1","name":"Noah"}"#),
            (200, r#"{"data":[{"permission":"ads_read","status":"granted"}]}"#),
            (200, r#"{"id":"1","name":"Noah"}"#),
            (200, r#"{"data":[{"permission":"public_profile","status":"granted"}]}"#),
            (401, r#"{"error":{"code":190,"message":"Invalid OAuth token"}}"#),
        ]);
        let ok_meta = probe_meta_token(&base, "tok");
        assert_eq!(ok_meta.stand, Stand::Werkt, "{ok_meta:?}");
        assert!(ok_meta.detail.contains("Noah") && ok_meta.detail.contains("ads_read"));

        let missing_perm = probe_meta_token(&base, "tok");
        assert_eq!(missing_perm.stand, Stand::WerktRechtenOntbreken, "{missing_perm:?}");
        assert!(missing_perm.detail.contains("ontbreekt"));

        let bad_meta = probe_meta_token(&base, "tok");
        assert_eq!(bad_meta.stand, Stand::WerktNiet, "{bad_meta:?}");
        h1.join().unwrap();

        // 2. Notion: werkt (GET /users/me) en werkt niet (401).
        let (base, h2) = mock_server(vec![
            (200, r#"{"name":"ARNET","bot":{"workspace_name":"Mijn Bedrijf"}}"#),
            (401, r#"{"message":"API token is invalid"}"#),
        ]);
        let ok_notion = probe_notion_token(&base, "ntn_tok");
        assert_eq!(ok_notion.stand, Stand::Werkt, "{ok_notion:?}");
        assert!(ok_notion.detail.contains("Mijn Bedrijf"));
        assert_eq!(probe_notion_token(&base, "ntn_tok").stand, Stand::WerktNiet);
        h2.join().unwrap();

        // 3. Google & Microsoft: werkt, 403 rechten ontbreken, 401 werkt niet.
        let (base, h3) = mock_server(vec![
            (200, r#"{"emailAddress":"noah@voorbeeld.nl"}"#),
            (403, r#"{"error":{"message":"Insufficient Permission"}}"#),
            (200, r#"{"mail":"noah@bedrijf.nl"}"#),
            (401, r#"{"error":{"message":"Unauthorized"}}"#),
        ]);
        let ok_google = probe_google_access(&base, "acc");
        assert_eq!(ok_google.stand, Stand::Werkt, "{ok_google:?}");
        assert!(ok_google.detail.contains("noah@voorbeeld.nl"));
        let perm_google = probe_google_access(&base, "acc");
        assert_eq!(perm_google.stand, Stand::WerktRechtenOntbreken, "{perm_google:?}");

        let ok_ms = probe_microsoft_access(&base, "acc");
        assert_eq!(ok_ms.stand, Stand::Werkt, "{ok_ms:?}");
        assert!(ok_ms.detail.contains("noah@bedrijf.nl"));
        assert_eq!(probe_microsoft_access(&base, "acc").stand, Stand::WerktNiet);
        h3.join().unwrap();
    }

    #[test]
    fn b414_broken_transition_alerts_once_and_respects_emergency_stop_and_stale() {
        let dir = tempfile::tempdir().unwrap();
        let p = Paths { config_dir: dir.path().join("cfg"), data_dir: dir.path().join("data") };
        let conn = crate::db::open_in_memory().unwrap();

        // Eerste keer vastleggen: Notion werkt → nog geen melding.
        let n0 = record_transitions(&conn, &p, &[u("Notion", Stand::Werkt, "Werkgebied: Demo", "")]).unwrap();
        assert_eq!(n0, 0);
        assert!(crate::notify::list(&conn, 10).unwrap().is_empty());

        // Overgang werkt → werkt niet: precies één melding in de wachtrij.
        let n1 = record_transitions(&conn, &p, &[u("Notion", Stand::WerktNiet, "sleutel verlopen", "Koppel opnieuw")]).unwrap();
        assert_eq!(n1, 1);
        let list = crate::notify::list(&conn, 10).unwrap();
        assert_eq!(list.len(), 1);
        assert_eq!(list[0].kind, "koppeling");
        assert!(list[0].text.contains("Notion") && list[0].text.contains("sleutel verlopen"));

        // Tweede keer nog steeds werkt niet: géén dubbele melding.
        let n2 = record_transitions(&conn, &p, &[u("Notion", Stand::WerktNiet, "sleutel verlopen", "Koppel opnieuw")]).unwrap();
        assert_eq!(n2, 0);
        assert_eq!(crate::notify::list(&conn, 10).unwrap().len(), 1);

        // Vers gecontroleerd (< 6 uur) → check_if_stale slaat over.
        let stale = check_if_stale(&conn, &p, &Settings::default(), &Endpoints::default(), 6 * 3600).unwrap();
        assert!(stale.is_none());

        // Noodstop aan → ook bij overgang werkt → werkt niet géén melding en check_if_stale slaat over.
        record_transitions(&conn, &p, &[u("Google", Stand::Werkt, "ok", "")]).unwrap();
        crate::store::set_emergency_stop(&p, true, "test").unwrap();
        let n3 = record_transitions(&conn, &p, &[u("Google", Stand::WerktNiet, "kapot", "")]).unwrap();
        assert_eq!(n3, 0);
        assert!(check_if_stale(&conn, &p, &Settings::default(), &Endpoints::default(), 0).unwrap().is_none());
    }
}
