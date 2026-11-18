//! ARNET Server-pakket (B176): optionele programma's die je zelf host, in containers (Docker of Podman).
//!
//! Alleen wat met echte containers is getest, zit in het pakket: n8n (automatisering), Metabase
//! (dashboards) en listmonk (nieuwsbrieven, met een eigen database). De andere programma's uit de
//! software-inventaris staan in de lijst met de reden waarom ze er (nog) niet in zitten.
//!
//! Regels:
//! - niets gebeurt vanzelf: installeren (= downloaden, honderden MB), starten, stoppen en verwijderen
//!   doe je zelf met een knop;
//! - poorten alleen op 127.0.0.1 (alleen deze computer);
//! - wachtwoorden en sleutels worden afgeleid van één geheim in de keyring (`serverpakket_geheim`) en
//!   gaan als omgevingsvariabele naar compose; ze staan niet in bestanden, de database of het logboek;
//! - "draait" alleen als het programma echt antwoordt op zijn adres.

use crate::store::{append_log, Paths};
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::path::PathBuf;
use std::process::Command;
use std::time::Duration;

pub const SECRET: &str = "serverpakket_geheim";

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Service {
    pub id: String,
    pub name: String,
    pub purpose: String,
    pub license: String,
    /// Adres op deze computer.
    pub url: String,
    /// Ongeveer hoeveel er gedownload wordt (in MB).
    pub download_mb: u32,
    /// Zit het in het pakket? Zo niet: `reason` zegt waarom.
    pub included: bool,
    pub reason: String,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Status {
    /// "docker", "podman" of leeg.
    pub runtime: String,
    pub runtime_note: String,
    pub services: Vec<ServiceStatus>,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct ServiceStatus {
    pub service: Service,
    /// "niet_geinstalleerd", "gestopt", "start_op" (containers draaien, adres antwoordt nog niet),
    /// "draait" of "onbekend" (geen containerprogramma).
    pub state: String,
}

/// (id, naam, waarvoor, licentie, poort, pad voor de controle, MB, compose-sjabloon of None + reden)
type Def = (&'static str, &'static str, &'static str, &'static str, u16, &'static str, u32, Result<&'static str, &'static str>);

const DEFS: [Def; 9] = [
    ("n8n", "n8n", "Automatiseringen bouwen (zoals Zapier), op je eigen computer", "Sustainable Use License (gratis voor eigen gebruik, geen open source)", 5678, "/healthz", 600, Ok(include_str!("../data/serverpakket/n8n.yml"))),
    ("metabase", "Metabase", "Dashboards en rapporten over je gegevens", "AGPL-3.0", 3000, "/api/health", 600, Ok(include_str!("../data/serverpakket/metabase.yml"))),
    ("listmonk", "listmonk", "Nieuwsbrieven naar je eigen (opt-in) lijsten", "AGPL-3.0", 9000, "/", 160, Ok(include_str!("../data/serverpakket/listmonk.yml"))),
    ("activepieces", "Activepieces", "Automatiseringen (open source, MIT)", "MIT", 0, "", 0, Err("Nog niet: getest, maar het startte niet in een omgeving zonder IPv6. Eerst testen op een gewone computer.")),
    ("chatwoot", "Chatwoot", "Klantgesprekken op één plek", "MIT", 0, "", 0, Err("Nog niet: meerdere onderdelen (database, Redis, achtergrondtaken) en groot; eerst echt testen.")),
    ("postiz", "Postiz", "Social-mediaberichten inplannen", "AGPL-3.0", 0, "", 0, Err("Nog niet: meerdere onderdelen; eerst echt testen.")),
    ("twenty", "Twenty", "CRM (klanten en verkoopkansen)", "AGPL-3.0", 0, "", 0, Err("Nog niet: meerdere onderdelen (server, werker, database, Redis); eerst echt testen.")),
    ("penpot", "Penpot", "Ontwerpen (zoals Figma)", "MPL-2.0", 0, "", 0, Err("Nog niet: zes onderdelen en enkele GB; eerst echt testen.")),
    ("kitsu", "Kitsu", "Video-productie plannen en reviewen", "AGPL-3.0", 0, "", 0, Err("Nog niet: groot en nog niet getest.")),
];

pub fn services() -> Vec<Service> {
    DEFS.iter()
        .map(|(id, name, purpose, license, port, _, mb, tpl)| Service {
            id: (*id).into(),
            name: (*name).into(),
            purpose: (*purpose).into(),
            license: (*license).into(),
            url: if *port > 0 { format!("http://127.0.0.1:{port}") } else { String::new() },
            download_mb: *mb,
            included: tpl.is_ok(),
            reason: tpl.err().unwrap_or("").into(),
        })
        .collect()
}

fn def(id: &str) -> Result<&'static Def, String> {
    let d = DEFS.iter().find(|d| d.0 == id).ok_or("Onbekend programma")?;
    if let Err(r) = d.7 {
        return Err(r.into());
    }
    Ok(d)
}

// --- Containerprogramma ---

fn run(program: &str, args: &[&str], envs: &[(String, String)], timeout: Duration) -> Result<String, String> {
    use std::io::Read;
    use std::process::Stdio;
    let mut cmd: Command = crate::proces::stil(program);
    cmd.args(args).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
    for (k, v) in envs {
        cmd.env(k, v);
    }
    let mut child = cmd.spawn().map_err(|e| format!("Kon {program} niet starten: {e}"))?;
    // Uitvoer lezen terwijl het programma loopt (een download geeft veel uitvoer).
    let read = |mut r: Box<dyn Read + Send>| {
        std::thread::spawn(move || {
            let mut buf = Vec::new();
            let _ = r.read_to_end(&mut buf);
            String::from_utf8_lossy(&buf).into_owned()
        })
    };
    let out = read(Box::new(child.stdout.take().ok_or("Geen uitvoer")?));
    let err = read(Box::new(child.stderr.take().ok_or("Geen foutuitvoer")?));
    let end = std::time::Instant::now() + timeout;
    let status = loop {
        match child.try_wait() {
            Ok(Some(st)) => break st,
            Ok(None) if std::time::Instant::now() < end => std::thread::sleep(Duration::from_millis(100)),
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                return Err(format!("{program} duurde te lang (meer dan {} minuten)", timeout.as_secs() / 60));
            }
        }
    };
    let (out, err) = (out.join().unwrap_or_default(), err.join().unwrap_or_default());
    if status.success() {
        Ok(out)
    } else {
        // Uitvoer van buiten: schoonmaken en inkorten (wachtwoorden staan niet in de uitvoer).
        let text = if err.trim().is_empty() { out } else { err };
        Err(crate::liveshell::clean(&text).chars().rev().take(600).collect::<Vec<_>>().into_iter().rev().collect())
    }
}

/// Welk containerprogramma met compose is er? Eerst Docker, dan Podman.
pub fn runtime() -> Option<&'static str> {
    ["docker", "podman"].into_iter().find(|p| run(p, &["compose", "version"], &[], Duration::from_secs(20)).is_ok())
}

// --- Geheimen ---

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

/// Afgeleide waarde per programma en doel; altijd hetzelfde bij hetzelfde hoofdgeheim.
pub fn derive(master: &str, service: &str, purpose: &str) -> String {
    hex(&Sha256::digest(format!("arnet-serverpakket|{master}|{service}|{purpose}").as_bytes()))
}

fn master() -> Result<String, String> {
    if let Some(v) = crate::secrets::get(SECRET)? {
        return Ok(v);
    }
    use rand_core::{OsRng, RngCore};
    let mut b = [0u8; 32];
    OsRng.fill_bytes(&mut b);
    let v = hex(&b);
    crate::secrets::set(SECRET, &v)?;
    Ok(v)
}

/// Omgevingsvariabelen voor compose: alleen wat het sjabloon vraagt.
pub fn envs(template: &str, master: &str, service: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    if template.contains("ARNET_DB_PASSWORD") {
        out.push(("ARNET_DB_PASSWORD".into(), derive(master, service, "db")[..32].to_string()));
    }
    if template.contains("ARNET_KEY_HEX32") {
        out.push(("ARNET_KEY_HEX32".into(), derive(master, service, "key")[..32].to_string()));
    }
    if template.contains("ARNET_SECRET") {
        out.push(("ARNET_SECRET".into(), derive(master, service, "secret")));
    }
    out
}

fn dir(paths: &Paths, id: &str) -> PathBuf {
    paths.data_dir.join("serverpakket").join(id)
}

/// Schrijft het (nieuwste) sjabloon weg en geeft de compose-argumenten.
fn prepare(paths: &Paths, id: &str) -> Result<(PathBuf, &'static str), String> {
    let d = def(id)?;
    let tpl = d.7.map_err(str::to_string)?;
    let folder = dir(paths, id);
    std::fs::create_dir_all(&folder).map_err(|e| format!("Kan {} niet aanmaken: {e}", folder.display()))?;
    let file = folder.join("compose.yml");
    std::fs::write(&file, tpl).map_err(|e| format!("Kan {} niet schrijven: {e}", file.display()))?;
    Ok((file, tpl))
}

fn compose(paths: &Paths, id: &str, action: &[&str], timeout: Duration) -> Result<String, String> {
    let rt = runtime().ok_or("Geen Docker of Podman (met compose) gevonden. Installeer Docker Desktop of Podman Desktop.")?;
    let (file, tpl) = prepare(paths, id)?;
    let project = format!("arnet-{id}");
    let file = file.to_string_lossy().to_string();
    let mut args: Vec<&str> = vec!["compose", "-p", &project, "-f", &file];
    args.extend_from_slice(action);
    run(rt, &args, &envs(tpl, &master()?, id), timeout)
}

/// Installeren of starten (downloadt de eerste keer). Kan minuten duren.
pub fn start(paths: &Paths, id: &str) -> Result<(), String> {
    compose(paths, id, &["up", "-d"], Duration::from_secs(30 * 60))?;
    append_log(paths, crate::agentconfig::USER, "Server-pakket gestart", id)
}

pub fn stop(paths: &Paths, id: &str) -> Result<(), String> {
    compose(paths, id, &["stop"], Duration::from_secs(5 * 60))?;
    append_log(paths, crate::agentconfig::USER, "Server-pakket gestopt", id)
}

/// Verwijderen. Met `data` gaan ook de gegevens (volumes) weg; dat is niet terug te draaien.
pub fn remove(paths: &Paths, id: &str, data: bool) -> Result<(), String> {
    let action: &[&str] = if data { &["down", "-v"] } else { &["down"] };
    compose(paths, id, action, Duration::from_secs(5 * 60))?;
    append_log(paths, crate::agentconfig::USER, if data { "Server-pakket verwijderd met gegevens" } else { "Server-pakket verwijderd (gegevens bewaard)" }, id)
}

/// Draaiende containers volgens `compose ps` (JSON per regel of als lijst).
pub fn running_count(ps_json: &str) -> usize {
    let items: Vec<serde_json::Value> = match serde_json::from_str::<serde_json::Value>(ps_json.trim()) {
        Ok(serde_json::Value::Array(a)) => a,
        Ok(v) => vec![v],
        Err(_) => ps_json.lines().filter_map(|l| serde_json::from_str(l).ok()).collect(),
    };
    items.iter().filter(|v| v.get("State").and_then(|s| s.as_str()).is_some_and(|s| s.eq_ignore_ascii_case("running"))).count()
}

fn answers(url: &str) -> bool {
    crate::http::agent(Duration::from_secs(3)).get(url).call().is_ok()
}

pub fn status(paths: &Paths) -> Status {
    let rt = runtime();
    let services = services()
        .into_iter()
        .map(|s| {
            let state = if !s.included {
                "niet_geinstalleerd".to_string()
            } else if rt.is_none() {
                "onbekend".to_string()
            } else if !dir(paths, &s.id).join("compose.yml").exists() {
                "niet_geinstalleerd".to_string()
            } else {
                let d = def(&s.id).expect("opgenomen programma");
                let ps = compose(paths, &s.id, &["ps", "--format", "json"], Duration::from_secs(30)).unwrap_or_default();
                if running_count(&ps) == 0 {
                    "gestopt".to_string()
                } else if answers(&format!("{}{}", s.url, d.5)) {
                    "draait".to_string()
                } else {
                    "start_op".to_string()
                }
            };
            ServiceStatus { service: s, state }
        })
        .collect();
    Status {
        runtime: rt.unwrap_or("").into(),
        runtime_note: match rt {
            Some(r) => format!("{r} met compose gevonden."),
            None => "Geen Docker of Podman (met compose) gevonden. Installeer Docker Desktop of Podman Desktop (gratis); daarna kun je hier installeren.".into(),
        },
        services,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn catalogus_en_sjablonen_veilig() {
        let all = services();
        assert_eq!(all.iter().filter(|s| s.included).map(|s| s.id.as_str()).collect::<Vec<_>>(), ["n8n", "metabase", "listmonk"]);
        assert!(all.iter().filter(|s| !s.included).all(|s| !s.reason.is_empty()), "elke ontbrekende heeft een reden");
        for d in DEFS.iter().filter_map(|d| d.7.ok()) {
            // Poorten alleen op deze computer; geen vaste wachtwoorden in het bestand.
            for line in d.lines().filter(|l| l.trim_start().starts_with("- \"") && l.contains(':')) {
                assert!(line.contains("\"127.0.0.1:"), "poort niet alleen lokaal: {line}");
            }
            assert!(!d.to_lowercase().contains("password: ") || d.contains("${ARNET_DB_PASSWORD:?}"), "wachtwoord alleen via variabele");
            assert!(!d.contains(":latest"), "vaste, geteste versies");
        }
    }

    #[test]
    fn geheimen_afgeleid_en_alleen_wat_nodig_is() {
        let a = derive("hoofd", "listmonk", "db");
        assert_eq!(a, derive("hoofd", "listmonk", "db"), "altijd hetzelfde");
        assert_ne!(a, derive("hoofd", "metabase", "db"), "per programma anders");
        assert_ne!(a, derive("ander", "listmonk", "db"));
        assert_eq!(a.len(), 64);
        let e = envs(def("listmonk").unwrap().7.unwrap(), "hoofd", "listmonk");
        assert_eq!(e.len(), 1);
        assert_eq!(e[0].0, "ARNET_DB_PASSWORD");
        assert!(envs(def("metabase").unwrap().7.unwrap(), "hoofd", "metabase").is_empty());
        assert!(def("chatwoot").unwrap_err().contains("Nog niet"));
    }

    #[test]
    fn draaiende_containers_tellen() {
        assert_eq!(running_count(r#"{"Name":"a","State":"running"}"#), 1);
        assert_eq!(running_count("{\"State\":\"running\"}\n{\"State\":\"exited\"}\n"), 1);
        assert_eq!(running_count(r#"[{"State":"running"},{"State":"running"}]"#), 2);
        assert_eq!(running_count(""), 0);
    }

    /// Echt met containers (vraagt Docker of Podman en downloadt): `ARNET_SERVERPAKKET_ECHT=1 cargo test
    /// --lib serverpakket::tests::echt -- --ignored`. Met ARNET_IMAGE_* kun je een spiegel gebruiken.
    #[test]
    #[ignore]
    fn echt_listmonk_starten_controleren_en_verwijderen() {
        if std::env::var("ARNET_SERVERPAKKET_ECHT").as_deref() != Ok("1") || runtime().is_none() {
            return;
        }
        let d = tempfile::tempdir().unwrap();
        let paths = Paths { config_dir: d.path().join("c"), data_dir: d.path().join("d") };
        // Geen keyring in de test: het hoofdgeheim via compose zelf zetten kan niet, dus de omgeving.
        let tpl = def("listmonk").unwrap().7.unwrap();
        let (file, _) = prepare(&paths, "listmonk").unwrap();
        let file = file.to_string_lossy().to_string();
        let rt = runtime().unwrap();
        let env = envs(tpl, "testgeheim", "listmonk");
        run(rt, &["compose", "-p", "arnet-listmonk", "-f", &file, "up", "-d"], &env, Duration::from_secs(1800)).unwrap();
        let mut ok = false;
        for _ in 0..60 {
            if answers("http://127.0.0.1:9000/") {
                ok = true;
                break;
            }
            std::thread::sleep(Duration::from_secs(2));
        }
        let ps = run(rt, &["compose", "-p", "arnet-listmonk", "-f", &file, "ps", "--format", "json"], &env, Duration::from_secs(60)).unwrap();
        let running = running_count(&ps);
        run(rt, &["compose", "-p", "arnet-listmonk", "-f", &file, "down", "-v"], &env, Duration::from_secs(300)).unwrap();
        assert!(ok, "listmonk antwoordde niet");
        assert_eq!(running, 2, "app en database draaiden");
    }
}
