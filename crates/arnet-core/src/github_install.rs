//! GitHub-software, fase 2 (B551): een programma uit een GitHub-release downloaden en installeren, **alleen na
//! goedkeuring van de gebruiker**.
//!
//! Zo werkt het:
//! 1. `aanvragen`: ARNET haalt de beoordelingskaart vers op (`github_software`), kiest het bestand voor deze computer en
//!    zet een goedkeuring klaar (taak + `approvals::request`, nooit routine of "hele opdracht") met de kaart erbij.
//!    Geldt voor de gebruiker, ARIA en elke agent hetzelfde.
//! 2. Na goedkeuring zet de agent-runtime hem in de wachtrij (`execute`) en start het downloaden in de achtergrond
//!    (`stap`). Voortgang staat in de database (scherm Downloads); annuleren kan; de noodstop stopt elk blok.
//! 3. `uitvoeren`: downloaden via `http::agent` (proxy en systeemcertificaten), zelf omleidingen volgen en alleen naar
//!    GitHub-adressen (https); de grootte moet precies kloppen (max. 2 GB) en er moet genoeg schijfruimte zijn. De
//!    SHA-256 wordt tijdens het downloaden berekend en vergeleken met wat GitHub bewaart of met het controlesombestand;
//!    zonder controlesom heet het eerlijk "niet te controleren". Mislukt of geannuleerd = het halve bestand is weg.
//! 4. Installeren: een AppImage (Linux) zet ARNET zelf klaar (uitvoerbaar maken + menu-item, zodat hij in Apps staat),
//!    zonder hem te starten. Een installatieprogramma (msi, exe, dmg, pkg, deb, rpm) opent pas als de gebruiker op
//!    "Installatieprogramma openen" klikt; ARNET controleert vlak daarvoor de SHA-256 opnieuw. De gewone waarschuwingen
//!    van Windows SmartScreen en macOS Gatekeeper blijven staan: ARNET omzeilt ze nooit. Archieven (zip, tar) pakt ARNET
//!    niet uit en voert niets uit. "Geïnstalleerd" staat er pas als het programma echt in Apps verschijnt.
//!
//! Nooit: scripts uit de repository uitvoeren, een sleutel meesturen bij het downloaden, of een bestandsnaam uit de
//! release blind gebruiken (geen `..`, geen paden).

use crate::approvals;
use crate::github_software::{self, Asset, Kaart};
use crate::store::{append_log, emergency_active, now, Paths};
use crate::tasks;
use rusqlite::{params, Connection, OptionalExtension, Row};
use serde::Serialize;
use sha2::{Digest, Sha256};
use std::collections::HashSet;
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use std::time::{Duration, Instant};

/// Grootste download (B551).
pub const MAX_GROOTTE: i64 = 2 * 1024 * 1024 * 1024;
/// Zoveel moet er na de download nog vrij zijn op de schijf.
const MARGE: u64 = 200 * 1024 * 1024;
/// Zoveel openstaande aanvragen tegelijk (een agent kan de gebruiker niet bedelven).
pub const MAX_OPEN: i64 = 3;
/// Alleen deze adressen; GitHub stuurt downloads door naar de laatste twee.
pub const HOSTS: [&str; 3] = ["github.com", "objects.githubusercontent.com", "release-assets.githubusercontent.com"];
const MAX_OMLEIDINGEN: usize = 5;
const MAX_CONTROLESOM: u64 = 64 * 1024;
/// Zonder nieuw teken van leven zo lang (minuten) geldt een download als onderbroken (ARNET werd gesloten).
const ONDERBROKEN_MINUTEN: i64 = 3;
pub const GEANNULEERD: &str = "Geannuleerd";

/// Soorten die een installatieprogramma van het systeem openen (na een klik van de gebruiker).
pub const INSTALLATIEPROGRAMMA: [&str; 9] = ["msi", "exe", "msix", "dmg", "pkg", "deb", "rpm", "flatpak", "snap"];

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Installatie {
    pub id: i64,
    pub repo: String,
    pub tag: String,
    pub bestand: String,
    pub url: String,
    pub grootte: i64,
    /// Wat GitHub of het controlesombestand opgeeft (bij de aanvraag vastgelegd).
    pub sha256_verwacht: Option<String>,
    /// Wat ARNET zelf berekende over het gedownloade bestand.
    pub sha256: Option<String>,
    /// "gecontroleerd", "niet_te_controleren" of leeg (nog niet gedownload).
    pub controle: String,
    pub soort: String,
    pub os: String,
    /// wacht_op_goedkeuring, afgewezen, wachtrij, downloaden, gedownload, geopend, geinstalleerd, mislukt, geannuleerd
    pub status: String,
    /// Gedownloade bytes (echt gemeten).
    pub gedaan: i64,
    pub pad: Option<String>,
    /// Naam van het programma zoals het in Apps staat (pas na controle).
    pub app: Option<String>,
    pub fout: Option<String>,
    /// Wie het aanvroeg: "gebruiker", "ARIA" of de naam van een agent.
    pub wie: String,
    pub waarom: String,
    pub approval_id: i64,
    pub task_id: i64,
    pub created_at: String,
    pub updated_at: String,
}

const COLS: &str = "id, repo, tag, bestand, url, grootte, sha256_verwacht, sha256, controle, soort, os, status, gedaan, pad, app, fout, wie, waarom, approval_id, task_id, created_at, updated_at";

fn row(r: &Row) -> rusqlite::Result<Installatie> {
    Ok(Installatie {
        id: r.get(0)?,
        repo: r.get(1)?,
        tag: r.get(2)?,
        bestand: r.get(3)?,
        url: r.get(4)?,
        grootte: r.get(5)?,
        sha256_verwacht: r.get(6)?,
        sha256: r.get(7)?,
        controle: r.get(8)?,
        soort: r.get(9)?,
        os: r.get(10)?,
        status: r.get(11)?,
        gedaan: r.get(12)?,
        pad: r.get(13)?,
        app: r.get(14)?,
        fout: r.get(15)?,
        wie: r.get(16)?,
        waarom: r.get(17)?,
        approval_id: r.get(18)?,
        task_id: r.get(19)?,
        created_at: r.get(20)?,
        updated_at: r.get(21)?,
    })
}

fn err(e: rusqlite::Error) -> String {
    e.to_string()
}

pub fn get(conn: &Connection, id: i64) -> Result<Installatie, String> {
    conn.query_row(&format!("SELECT {COLS} FROM github_installaties WHERE id = ?1"), [id], row).optional().map_err(err)?.ok_or_else(|| format!("Installatie #{id} bestaat niet"))
}

pub fn lijst(conn: &Connection, limit: usize) -> Result<Vec<Installatie>, String> {
    let mut stmt = conn.prepare(&format!("SELECT {COLS} FROM github_installaties ORDER BY id DESC LIMIT ?1")).map_err(err)?;
    let rows = stmt.query_map([limit.min(500) as i64], row).map_err(err)?;
    rows.collect::<Result<_, _>>().map_err(err)
}

fn zet(conn: &Connection, id: i64, status: &str, fout: Option<&str>) -> Result<(), String> {
    conn.execute("UPDATE github_installaties SET status = ?1, fout = ?2, updated_at = ?3 WHERE id = ?4", params![status, fout, now(), id]).map_err(err)?;
    Ok(())
}

// ---------------------------------------------------------------- controles

/// Een bestandsnaam uit een release: alleen gebruiken zoals hij is, of weigeren. Nooit stilletjes "repareren".
pub fn veilige_naam(naam: &str) -> Result<&str, String> {
    let ok = !naam.is_empty()
        && naam.len() <= 200
        && naam == naam.trim()
        && !naam.starts_with('.')
        && !naam.contains("..")
        && !naam.chars().any(|c| c.is_control() || "/\\:*?\"<>|".contains(c))
        && Path::new(naam).components().count() == 1;
    if ok {
        Ok(naam)
    } else {
        Err(format!("Onveilige bestandsnaam in de release: {:?}; ARNET downloadt dit niet", naam.chars().take(80).collect::<String>()))
    }
}

#[cfg(test)]
thread_local! {
    /// In tests: een nagebootste server die als GitHub geldt (alleen dit adres, alleen in tests).
    pub(crate) static TEST_GITHUB: std::cell::RefCell<Option<String>> = const { std::cell::RefCell::new(None) };
}

/// In tests: het deel van het adres dat als "https://github.com" geldt (de nagebootste server).
fn test_basis(_url: &str) -> Option<String> {
    #[cfg(test)]
    {
        TEST_GITHUB.with(|t| t.borrow().clone().filter(|b| _url.starts_with(&format!("{b}/"))))
    }
    #[cfg(not(test))]
    {
        None
    }
}

fn test_adres(url: &str) -> bool {
    test_basis(url).is_some()
}

fn host_van(url: &str) -> Option<String> {
    let rest = url.strip_prefix("https://")?;
    let host = rest.split(['/', '?', '#']).next()?;
    if host.contains('@') || host.contains(':') {
        return None; // geen gebruiker:wachtwoord@ en geen eigen poort
    }
    Some(host.to_ascii_lowercase())
}

/// Mag ARNET dit adres ophalen? Alleen https naar GitHub (ook na een omleiding).
pub fn adres_ok(url: &str) -> bool {
    test_adres(url) || host_van(url).is_some_and(|h| HOSTS.contains(&h.as_str()))
}

/// Het downloadadres moet bij deze repository horen: https://github.com/<eigenaar>/<repo>/releases/download/…
pub fn check_download_url(url: &str, repo: &str) -> Result<(), String> {
    let pad = match test_basis(url) {
        Some(b) => url.strip_prefix(&b).map(str::to_string),
        None => url.strip_prefix("https://github.com/").map(|p| format!("/{p}")),
    };
    let pad = pad.ok_or("Het downloadadres is geen https://github.com-adres; ARNET downloadt dit niet")?;
    let want = format!("/{}/releases/download/", repo.to_lowercase());
    if !pad.to_lowercase().starts_with(&want) || pad.contains("..") {
        return Err("Het downloadadres hoort niet bij deze repository; ARNET downloadt dit niet".into());
    }
    Ok(())
}

// ---------------------------------------------------------------- aanvragen

/// Een controlesombestand bij het gekozen bestand ("<bestand>.sha256") of een verzamellijst (SHA256SUMS).
fn controlesom_asset<'a>(k: &'a Kaart, keuze: &Asset) -> Option<&'a Asset> {
    let rel = k.release.as_ref()?;
    let bij = |x: &Asset| x.soort == "controlesom" && x.naam.to_lowercase().starts_with(&keuze.naam.to_lowercase()) && x.naam.len() > keuze.naam.len();
    let verzamel = |x: &Asset| x.soort == "controlesom" && ["sha256sums", "checksums"].iter().any(|s| x.naam.to_lowercase().contains(s));
    rel.assets.iter().find(|a| bij(a)).or_else(|| rel.assets.iter().find(|a| verzamel(a)))
}

/// De tekst bij de goedkeuring: de kaart in het kort, met álle waarschuwingen.
pub fn aanvraag_tekst(k: &Kaart, a: &Asset, wie: &str, waarom: &str) -> (String, String) {
    let tag = k.release.as_ref().map(|r| r.tag.as_str()).unwrap_or("");
    let titel = format!("Van GitHub installeren: {} {}", k.repo.full_name, if tag.is_empty() { "(versie onbekend)" } else { tag });
    let mut d = vec![
        format!("{wie} vraagt om {} ({}) te downloaden van GitHub en te installeren.", a.naam, github_software::grootte_tekst(a.grootte)),
        format!("Maker: {} ({}). Licentie: {} ({}).", if k.maker.is_empty() { "onbekend" } else { &k.maker }, k.maker_soort, if k.repo.license.is_empty() { "geen/onbekend" } else { &k.repo.license }, k.licentie_soort),
        format!("Controlesom: {}", k.controlesom),
        format!("Ondertekening: {}", k.ondertekening),
    ];
    if k.waarschuwingen.is_empty() {
        d.push("Waarschuwingen: geen gevonden.".into());
    } else {
        d.push(format!("Waarschuwingen: {}", k.waarschuwingen.iter().map(|w| w.tekst.as_str()).collect::<Vec<_>>().join(" ")));
    }
    if !waarom.trim().is_empty() {
        d.push(format!("Waarom: {}", crate::github::clip(waarom, 300)));
    }
    d.push(match a.soort.as_str() {
        "appimage" => "Na je akkoord downloadt en controleert ARNET het bestand en zet het in je Apps; het programma start niet vanzelf.".into(),
        "zip" | "tar" => "Na je akkoord downloadt en controleert ARNET het archief; ARNET pakt het niet uit en voert niets uit.".into(),
        _ => "Na je akkoord downloadt en controleert ARNET het bestand. Het installatieprogramma opent pas als jij daarop klikt, met de gewone waarschuwingen van je systeem.".into(),
    });
    d.push(format!("Bron: {}", a.url));
    (titel, d.join("\n"))
}

/// `aanvragen` voor deze computer (de app en ARIA).
pub fn aanvragen_hier(conn: &Connection, paths: &Paths, api: &str, a: &Aanvraag) -> Result<Installatie, String> {
    let (os, arch) = github_software::dit_systeem();
    aanvragen(conn, paths, api, a, &os, &arch, chrono::Utc::now())
}

/// Wat ARIA terugkrijgt: eerlijk dat er nog niets gedownload is.
pub fn aanvraag_resultaat(i: &Installatie) -> String {
    format!(
        "Aanvraag #{} staat klaar: {} {} — {} ({}). Wacht op goedkeuring van de gebruiker (goedkeuring {}); er is nog niets gedownload of geïnstalleerd.",
        i.id, i.repo, i.tag, i.bestand, github_software::grootte_tekst(i.grootte), i.approval_id
    )
}

pub struct Aanvraag<'a> {
    pub repo: &'a str,
    /// Agent bij de goedkeuring (de gebruiker zelf: "assistent").
    pub agent_id: &'a str,
    /// Leesbaar: "gebruiker", "ARIA" of de naam van de agent.
    pub wie: &'a str,
    pub waarom: &'a str,
    /// Bevestigd dat een download boven 500 MB mag.
    pub groot_bevestigd: bool,
}

/// Vraagt goedkeuring om de software te downloaden en te installeren. Er wordt nu nog niets gedownload.
pub fn aanvragen(conn: &Connection, paths: &Paths, api: &str, a: &Aanvraag, os: &str, arch: &str, nu: chrono::DateTime<chrono::Utc>) -> Result<Installatie, String> {
    let k = github_software::kaart(paths, api, a.repo, os, arch, nu)?;
    let keuze = k.keuze.clone().ok_or_else(|| format!("Er is geen installatiebestand voor {}; ARNET kan dit niet installeren", k.systeem))?;
    let rel = k.release.as_ref().ok_or("Geen release")?;
    veilige_naam(&keuze.naam)?;
    check_download_url(&keuze.url, &k.repo.full_name)?;
    if keuze.grootte <= 0 {
        return Err("GitHub geeft de grootte van dit bestand niet op; ARNET downloadt alleen bestanden met een bekende grootte".into());
    }
    if keuze.grootte > MAX_GROOTTE {
        return Err(format!("Dit bestand is te groot ({}; hooguit 2 GB)", github_software::grootte_tekst(keuze.grootte)));
    }
    if keuze.grootte > github_software::GROOT && !a.groot_bevestigd {
        return Err(format!("Dit is een grote download ({}). Bevestig eerst dat dat mag", github_software::grootte_tekst(keuze.grootte)));
    }
    let open: i64 = conn
        .query_row("SELECT COUNT(*) FROM github_installaties WHERE status IN ('wacht_op_goedkeuring', 'wachtrij', 'downloaden')", [], |r| r.get(0))
        .map_err(err)?;
    if open >= MAX_OPEN {
        return Err(format!("Er staan al {open} GitHub-installaties open; rond die eerst af"));
    }
    // Verwachte SHA-256: die van GitHub zelf; anders (bij het downloaden) uit het controlesombestand.
    let som = if keuze.sha256.is_none() { controlesom_asset(&k, &keuze) } else { None };
    if let Some(s) = som {
        veilige_naam(&s.naam)?;
        check_download_url(&s.url, &k.repo.full_name)?;
    }
    let (titel, detail) = aanvraag_tekst(&k, &keuze, a.wie, a.waarom);
    let tx = conn.unchecked_transaction().map_err(err)?;
    let task = tasks::create(&tx, a.agent_id, &titel, &detail, false)?;
    // Altijd wachten op de gebruiker: geen routine, geen limiet, geen "hele opdracht".
    let ap = approvals::request(&tx, paths, approvals::Request { task_id: task.id, agent_id: a.agent_id, kind: approvals::ACTIE, title: &titel, detail: &detail, amount_cents: None, platform: None })?;
    let t = now();
    tx.execute(
        "INSERT INTO github_installaties (repo, tag, bestand, url, grootte, sha256_verwacht, controlesom_url, controlesom_naam, controle, soort, os, status, gedaan, wie, waarom, approval_id, task_id, created_at, updated_at) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, '', ?9, ?10, 'wacht_op_goedkeuring', 0, ?11, ?12, ?13, ?14, ?15, ?15)",
        params![k.repo.full_name, rel.tag, keuze.naam, keuze.url, keuze.grootte, keuze.sha256, som.map(|s| s.url.clone()), som.map(|s| s.naam.clone()), keuze.soort, keuze.os, a.wie, crate::github::clip(a.waarom, 300), ap.id, task.id, t],
    )
    .map_err(err)?;
    let id = tx.last_insert_rowid();
    tx.commit().map_err(err)?;
    append_log(paths, a.wie, "GitHub-installatie aangevraagd (wacht op goedkeuring)", &format!("{} {} — {} ({}) — waarom: {}", k.repo.full_name, rel.tag, keuze.naam, github_software::grootte_tekst(keuze.grootte), if a.waarom.trim().is_empty() { "niet opgegeven" } else { a.waarom.trim() }))?;
    get(conn, id)
}

// ---------------------------------------------------------------- na goedkeuring

/// Agent-runtime: hoort deze goedgekeurde aanvraag bij een GitHub-installatie, dan in de wachtrij (eenmalig).
pub fn execute(conn: &Connection, paths: &Paths, a: &approvals::Approval) -> Result<bool, String> {
    let Some(i) = conn.query_row(&format!("SELECT {COLS} FROM github_installaties WHERE approval_id = ?1"), [a.id], row).optional().map_err(err)? else {
        return Ok(false);
    };
    if emergency_active(paths) {
        return Ok(true); // blijft goedgekeurd; gaat verder als de noodstop eraf is
    }
    approvals::mark_executed(conn, a.id)?;
    let n = conn.execute("UPDATE github_installaties SET status = 'wachtrij', updated_at = ?1 WHERE id = ?2 AND status = 'wacht_op_goedkeuring'", params![now(), i.id]).map_err(err)?;
    if n == 1 {
        append_log(paths, &i.wie, "GitHub-installatie goedgekeurd, in de wachtrij", &format!("{} {} — {}", i.repo, i.tag, i.bestand))?;
    }
    Ok(true)
}

static BEZIG: Mutex<Option<HashSet<i64>>> = Mutex::new(None);

fn bezig_hier(id: i64) -> bool {
    BEZIG.lock().map(|b| b.as_ref().is_some_and(|s| s.contains(&id))).unwrap_or(false)
}

fn markeer(id: i64, aan: bool) {
    if let Ok(mut b) = BEZIG.lock() {
        let s = b.get_or_insert_with(HashSet::new);
        if aan {
            s.insert(id);
        } else {
            s.remove(&id);
        }
    }
}

/// Map voor de downloads van één installatie.
pub fn map(paths: &Paths, id: i64) -> PathBuf {
    paths.data_dir.join("github-downloads").join(id.to_string())
}

fn opruimen(paths: &Paths, id: i64) {
    let _ = std::fs::remove_dir_all(map(paths, id));
}

/// Agent-runtime: afgewezen aanvragen bijwerken, onderbroken downloads opruimen, en wachtende downloads starten
/// (`start` krijgt het nummer; de runtime start een achtergronddraad met `uitvoeren`).
pub fn stap(conn: &Connection, paths: &Paths, start: &dyn Fn(i64)) -> Result<(), String> {
    conn.execute(
        "UPDATE github_installaties SET status = 'afgewezen', updated_at = ?1 WHERE status = 'wacht_op_goedkeuring' \
         AND approval_id IN (SELECT id FROM approvals WHERE status IN (?2, ?3))",
        params![now(), approvals::AFGEWEZEN, approvals::GEBLOKKEERD],
    )
    .map_err(err)?;
    let grens = crate::store::minutes_ago(ONDERBROKEN_MINUTEN);
    for i in lijst(conn, 500)?.into_iter().filter(|i| i.status == "downloaden" && !bezig_hier(i.id) && i.updated_at < grens) {
        opruimen(paths, i.id);
        zet(conn, i.id, "mislukt", Some("Onderbroken (ARNET werd gesloten of de verbinding viel weg); het halve bestand is opgeruimd. Vraag het opnieuw aan."))?;
        tasks::set_status(conn, i.task_id, tasks::MISLUKT, Some("Download onderbroken"))?;
        append_log(paths, "ARNET", "GitHub-download onderbroken", &format!("{} {} — {}", i.repo, i.tag, i.bestand))?;
    }
    if emergency_active(paths) {
        return Ok(());
    }
    for i in lijst(conn, 500)?.into_iter().filter(|i| i.status == "wachtrij") {
        // Eén proces claimt: alleen als hij nog in de wachtrij stond.
        let n = conn.execute("UPDATE github_installaties SET status = 'downloaden', updated_at = ?1 WHERE id = ?2 AND status = 'wachtrij'", params![now(), i.id]).map_err(err)?;
        if n == 1 {
            markeer(i.id, true);
            start(i.id);
        }
    }
    Ok(())
}

/// Start `uitvoeren` in een eigen draad met een eigen databaseverbinding (agent-runtime).
pub fn start_achtergrond(paths: &Paths, id: i64) {
    let p = paths.clone();
    std::thread::spawn(move || {
        if let Ok(conn) = crate::db::open(&p) {
            let _ = uitvoeren(&conn, &p, id, &Doelen::standaard());
        }
        markeer(id, false);
    });
}

/// Annuleren door de gebruiker: een wachtende aanvraag wordt afgewezen, een lopende download stopt bij het volgende
/// blok (het halve bestand wordt opgeruimd).
pub fn annuleren(conn: &Connection, paths: &Paths, id: i64) -> Result<Installatie, String> {
    let i = get(conn, id)?;
    match i.status.as_str() {
        "wacht_op_goedkeuring" if approvals::get(conn, i.approval_id)?.status == approvals::WACHT => {
            approvals::decide(conn, paths, i.approval_id, false, "gebruiker")?;
            zet(conn, id, "afgewezen", None)?;
        }
        // Net goedgekeurd, maar de runtime heeft hem nog niet opgepakt: niet meer starten.
        "wacht_op_goedkeuring" | "wachtrij" | "downloaden" => {
            zet(conn, id, "geannuleerd", Some("Geannuleerd door de gebruiker"))?;
            if !bezig_hier(id) {
                opruimen(paths, id);
            }
            tasks::set_status(conn, i.task_id, tasks::MISLUKT, Some(GEANNULEERD))?;
            append_log(paths, "gebruiker", "GitHub-download geannuleerd", &format!("{} {} — {}", i.repo, i.tag, i.bestand))?;
        }
        s => return Err(format!("Deze installatie is al {s}; annuleren kan niet meer")),
    }
    get(conn, id)
}

// ---------------------------------------------------------------- downloaden

/// Haalt `url` op naar `uit`, volgt zelf omleidingen (alleen naar GitHub), weigert meer dan `max` bytes en stopt
/// zodra `stop()` waar is. Geeft (bytes, SHA-256).
pub fn haal(url: &str, max: u64, stop: &dyn Fn() -> bool, voortgang: &mut dyn FnMut(u64), uit: &mut dyn Write) -> Result<(u64, String), String> {
    let http = crate::http::agent_with(|b| b.redirects(0).timeout_connect(Duration::from_secs(20)).timeout_read(Duration::from_secs(60)));
    let mut adres = url.to_string();
    for _ in 0..=MAX_OMLEIDINGEN {
        if !adres_ok(&adres) {
            return Err(format!("Omleiding naar een ander adres dan GitHub geweigerd ({})", adres.chars().take(80).collect::<String>()));
        }
        if stop() {
            return Err(GEANNULEERD.into());
        }
        // Bewust zonder sleutel: openbare releasebestanden hebben er geen nodig.
        let resp = match http.get(&adres).set("User-Agent", "ARNET-Desktop").set("Accept", "application/octet-stream").call() {
            Ok(r) => r,
            Err(ureq::Error::Status(404, _)) => return Err("GitHub: bestand niet (meer) gevonden".into()),
            Err(ureq::Error::Status(code, _)) => return Err(format!("GitHub gaf foutcode {code} bij het downloaden")),
            Err(ureq::Error::Transport(_)) => return Err("GitHub is niet bereikbaar (geen internetverbinding?)".into()),
        };
        if (300..400).contains(&resp.status()) {
            adres = resp.header("location").ok_or("Omleiding zonder adres")?.to_string();
            continue;
        }
        if let Some(n) = resp.header("content-length").and_then(|v| v.parse::<u64>().ok()) {
            if n > max {
                return Err(format!("Het bestand is groter dan aangekondigd ({}); gestopt", github_software::grootte_tekst(n as i64)));
            }
        }
        let mut lezer = resp.into_reader().take(max + 1);
        let mut h = Sha256::new();
        let mut buf = vec![0u8; 64 * 1024];
        let mut totaal: u64 = 0;
        let mut laatst = Instant::now();
        loop {
            if stop() {
                return Err(GEANNULEERD.into());
            }
            let n = lezer.read(&mut buf).map_err(|e| format!("Downloaden onderbroken: {e}"))?;
            if n == 0 {
                break;
            }
            totaal += n as u64;
            if totaal > max {
                return Err("Het bestand is groter dan aangekondigd; gestopt".into());
            }
            h.update(&buf[..n]);
            uit.write_all(&buf[..n]).map_err(|e| format!("Schrijven mislukt: {e}"))?;
            if laatst.elapsed() >= Duration::from_millis(500) {
                voortgang(totaal);
                laatst = Instant::now();
            }
        }
        voortgang(totaal);
        return Ok((totaal, hex(&h.finalize())));
    }
    Err("Te veel omleidingen".into())
}

fn hex(b: &[u8]) -> String {
    b.iter().map(|x| format!("{x:02x}")).collect()
}

pub fn sha256_bestand(p: &Path) -> Result<String, String> {
    let mut f = std::fs::File::open(p).map_err(|e| format!("Bestand niet te lezen: {e}"))?;
    let mut h = Sha256::new();
    std::io::copy(&mut f, &mut h).map_err(|e| format!("Bestand niet te lezen: {e}"))?;
    Ok(hex(&h.finalize()))
}

/// Zoekt de SHA-256 van `bestand` in een controlesombestand ("<hash>  <naam>" per regel, of alleen een hash).
pub fn zoek_som(tekst: &str, bestand: &str) -> Option<String> {
    let is_hash = |s: &str| s.len() == 64 && s.chars().all(|c| c.is_ascii_hexdigit());
    let regels: Vec<&str> = tekst.lines().map(str::trim).filter(|l| !l.is_empty()).collect();
    for l in &regels {
        let mut delen = l.split_whitespace();
        if let (Some(h), Some(n)) = (delen.next(), delen.next()) {
            if is_hash(h) && n.trim_start_matches('*').trim_start_matches("./") == bestand {
                return Some(h.to_lowercase());
            }
        }
    }
    match regels.as_slice() {
        [een] => een.split_whitespace().next().filter(|h| is_hash(h)).map(str::to_lowercase),
        _ => None,
    }
}

/// Waar ARNET een AppImage klaarzet en het menu-item maakt (Linux).
pub struct Doelen {
    pub programmas: PathBuf,
    pub menu: PathBuf,
}

impl Doelen {
    pub fn standaard() -> Self {
        let home = dirs::home_dir().unwrap_or_else(std::env::temp_dir);
        Doelen { programmas: home.join("Applications"), menu: dirs::data_dir().unwrap_or_else(|| home.join(".local/share")).join("applications") }
    }
}

fn desktop_escape(s: &str) -> String {
    s.chars().filter(|c| !c.is_control()).collect::<String>()
}

fn exec_escape(p: &str) -> String {
    format!("\"{}\"", p.replace('\\', "\\\\").replace('"', "\\\"").replace('`', "\\`").replace('$', "\\$"))
}

/// AppImage klaarzetten: kopiëren, uitvoerbaar maken en een menu-item zodat hij in Apps staat. Start niets.
fn zet_appimage_klaar(i: &Installatie, bestand: &Path, d: &Doelen) -> Result<(PathBuf, String), String> {
    std::fs::create_dir_all(&d.programmas).map_err(|e| format!("Map voor programma's niet te maken: {e}"))?;
    std::fs::create_dir_all(&d.menu).map_err(|e| format!("Menumap niet te maken: {e}"))?;
    let doel = d.programmas.join(veilige_naam(&i.bestand)?);
    std::fs::copy(bestand, &doel).map_err(|e| format!("Klaarzetten mislukt: {e}"))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&doel, std::fs::Permissions::from_mode(0o755)).map_err(|e| format!("Uitvoerbaar maken mislukt: {e}"))?;
    }
    let naam = i.repo.split('/').nth(1).unwrap_or(&i.repo).to_string();
    let slug: String = i.repo.chars().map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_lowercase() } else { '-' }).collect();
    let item = format!(
        "[Desktop Entry]\nType=Application\nName={}\nComment=Via ARNET van GitHub: {} {}\nExec={}\nTerminal=false\nCategories=Utility;\nX-ARNET-GitHub={}\n",
        desktop_escape(&naam),
        desktop_escape(&i.repo),
        desktop_escape(&i.tag),
        exec_escape(&doel.to_string_lossy()),
        desktop_escape(&i.repo)
    );
    std::fs::write(d.menu.join(format!("arnet-github-{slug}.desktop")), item).map_err(|e| format!("Menu-item maken mislukt: {e}"))?;
    Ok((doel, naam))
}

/// Downloaden, controleren en (waar ARNET dat zelf mag) klaarzetten. Draait in de achtergrond na goedkeuring.
pub fn uitvoeren(conn: &Connection, paths: &Paths, id: i64, doelen: &Doelen) -> Result<Installatie, String> {
    let i = get(conn, id)?;
    let uitkomst = (|| -> Result<(), String> {
        if i.status != "downloaden" && i.status != "wachtrij" {
            return Err(format!("Status is {}; niet (opnieuw) downloaden", i.status));
        }
        let goed: Option<String> = conn.query_row("SELECT status FROM approvals WHERE id = ?1", [i.approval_id], |r| r.get(0)).optional().map_err(err)?;
        if !matches!(goed.as_deref(), Some(approvals::GOEDGEKEURD)) {
            return Err("Niet goedgekeurd: ARNET downloadt niets".into());
        }
        veilige_naam(&i.bestand)?;
        check_download_url(&i.url, &i.repo)?;
        let stop = || emergency_active(paths) || get(conn, id).map(|x| x.status == "geannuleerd").unwrap_or(true);
        if stop() {
            return Err(GEANNULEERD.into());
        }
        let dir = map(paths, id);
        std::fs::create_dir_all(&dir).map_err(|e| format!("Downloadmap niet te maken: {e}"))?;
        let vrij = fs2::available_space(&dir).map_err(|e| format!("Vrije schijfruimte niet te lezen: {e}"))?;
        if vrij < i.grootte as u64 + MARGE {
            return Err(format!("Te weinig vrije schijfruimte: nodig {} plus marge, vrij {}", github_software::grootte_tekst(i.grootte), github_software::grootte_tekst(vrij as i64)));
        }
        conn.execute("UPDATE github_installaties SET status = 'downloaden', gedaan = 0, updated_at = ?1 WHERE id = ?2", params![now(), id]).map_err(err)?;
        append_log(paths, &i.wie, "GitHub-download gestart", &format!("{} {} — {}", i.repo, i.tag, i.bestand))?;
        let half = dir.join(format!("{}.part", i.bestand));
        let mut f = std::fs::File::create(&half).map_err(|e| format!("Bestand niet te maken: {e}"))?;
        let mut voortgang = |n: u64| {
            let _ = conn.execute("UPDATE github_installaties SET gedaan = ?1, updated_at = ?2 WHERE id = ?3", params![n as i64, now(), id]);
        };
        let (n, som) = haal(&i.url, i.grootte as u64, &stop, &mut voortgang, &mut f)?;
        f.flush().and_then(|_| f.sync_all()).map_err(|e| format!("Opslaan mislukt: {e}"))?;
        drop(f);
        if n != i.grootte as u64 {
            return Err(format!("De grootte klopt niet (verwacht {} bytes, ontvangen {n}); bestand verwijderd", i.grootte));
        }
        // Controlesom: van GitHub zelf, of uit het controlesombestand van de release.
        let verwacht = match (&i.sha256_verwacht, conn.query_row("SELECT controlesom_url FROM github_installaties WHERE id = ?1", [id], |r| r.get::<_, Option<String>>(0)).map_err(err)?) {
            (Some(h), _) => Some(h.clone()),
            (None, Some(u)) => {
                check_download_url(&u, &i.repo)?;
                let mut tekst = Vec::new();
                haal(&u, MAX_CONTROLESOM, &stop, &mut |_| {}, &mut tekst)?;
                let h = zoek_som(&String::from_utf8_lossy(&tekst), &i.bestand).ok_or("Het controlesombestand noemt dit bestand niet; ARNET installeert het niet")?;
                conn.execute("UPDATE github_installaties SET sha256_verwacht = ?1 WHERE id = ?2", params![h, id]).map_err(err)?;
                Some(h)
            }
            (None, None) => None,
        };
        let controle = match &verwacht {
            Some(h) if *h != som => return Err(format!("De controlesom klopt NIET (verwacht {}…, gekregen {}…): het bestand is onderweg veranderd of niet echt. Verwijderd, niets geïnstalleerd", &h[..12.min(h.len())], &som[..12])),
            Some(_) => "gecontroleerd",
            None => "niet_te_controleren",
        };
        let klaar = dir.join(&i.bestand);
        std::fs::rename(&half, &klaar).map_err(|e| format!("Opslaan mislukt: {e}"))?;
        conn.execute("UPDATE github_installaties SET sha256 = ?1, controle = ?2, pad = ?3, gedaan = ?4, updated_at = ?5 WHERE id = ?6", params![som, controle, klaar.to_string_lossy(), n as i64, now(), id]).map_err(err)?;
        append_log(paths, &i.wie, "GitHub-download klaar", &format!("{} {} — {} — SHA-256 {som} ({})", i.repo, i.tag, i.bestand, if controle == "gecontroleerd" { "gecontroleerd" } else { "niet te controleren: geen controlesom bij de release" }))?;
        if stop() {
            return Err(GEANNULEERD.into());
        }
        if i.soort == "appimage" && cfg!(target_os = "linux") {
            let (doel, naam) = zet_appimage_klaar(&i, &klaar, doelen)?;
            conn.execute("UPDATE github_installaties SET status = 'geinstalleerd', pad = ?1, app = ?2, fout = NULL, updated_at = ?3 WHERE id = ?4", params![doel.to_string_lossy(), naam, now(), id]).map_err(err)?;
            opruimen(paths, id);
            tasks::set_status(conn, i.task_id, tasks::KLAAR, Some(&format!("{naam} staat in Apps")))?;
            append_log(paths, &i.wie, "Van GitHub geïnstalleerd", &format!("{} {} — {} in {} (staat in Apps; niet gestart)", i.repo, i.tag, naam, doel.display()))?;
        } else {
            zet(conn, id, "gedownload", None)?;
            let wat = if INSTALLATIEPROGRAMMA.contains(&i.soort.as_str()) { "klaar om het installatieprogramma te openen" } else { "archief bewaard; niet uitgepakt en niets uitgevoerd" };
            tasks::set_status(conn, i.task_id, tasks::KLAAR, Some(wat))?;
        }
        Ok(())
    })();
    if let Err(e) = uitkomst {
        opruimen(paths, id);
        let geannuleerd = e == GEANNULEERD || get(conn, id).map(|x| x.status == "geannuleerd").unwrap_or(false);
        let (status, fout) = if geannuleerd {
            ("geannuleerd", if emergency_active(paths) { "Gestopt door de noodstop; het halve bestand is opgeruimd".to_string() } else { "Geannuleerd; het halve bestand is opgeruimd".to_string() })
        } else {
            ("mislukt", e.clone())
        };
        conn.execute("UPDATE github_installaties SET status = ?1, fout = ?2, pad = NULL, updated_at = ?3 WHERE id = ?4", params![status, fout, now(), id]).map_err(err)?;
        tasks::set_status(conn, i.task_id, tasks::MISLUKT, Some(&fout))?;
        append_log(paths, &i.wie, if geannuleerd { "GitHub-download gestopt" } else { "GitHub-installatie mislukt" }, &format!("{} {} — {}: {fout}", i.repo, i.tag, i.bestand))?;
    }
    get(conn, id)
}

// ---------------------------------------------------------------- installatieprogramma openen en controleren

/// Vlak voor de gebruiker het installatieprogramma opent: noodstop, status en opnieuw de SHA-256 over het bestand op de
/// schijf (het kan intussen veranderd zijn). Legt vast welke programma's er al waren. Geeft het pad om te openen.
pub fn voor_openen(conn: &Connection, paths: &Paths, id: i64, apps_nu: &[crate::desktop_apps::InstalledApp]) -> Result<PathBuf, String> {
    if emergency_active(paths) {
        return Err("De noodstop staat aan: ARNET opent nu niets".into());
    }
    let i = get(conn, id)?;
    if !matches!(i.status.as_str(), "gedownload" | "geopend") || !INSTALLATIEPROGRAMMA.contains(&i.soort.as_str()) {
        return Err("Dit bestand is geen installatieprogramma dat klaarstaat".into());
    }
    let pad = PathBuf::from(i.pad.clone().ok_or("Het bestand is er niet meer")?);
    if !pad.starts_with(map(paths, id)) || pad.file_name().and_then(|n| n.to_str()) != Some(i.bestand.as_str()) {
        return Err("Onverwacht pad; ARNET opent dit niet".into());
    }
    let som = sha256_bestand(&pad)?;
    if Some(&som) != i.sha256.as_ref() {
        zet(conn, id, "mislukt", Some("Het bestand is na het downloaden veranderd; ARNET opent het niet en heeft het verwijderd"))?;
        opruimen(paths, id);
        return Err("Het bestand is na het downloaden veranderd; ARNET opent het niet".into());
    }
    let voor = serde_json::to_string(&apps_nu.iter().map(|a| a.id.clone()).collect::<Vec<_>>()).unwrap_or_default();
    conn.execute("UPDATE github_installaties SET status = 'geopend', apps_voor = ?1, updated_at = ?2 WHERE id = ?3", params![voor, now(), id]).map_err(err)?;
    append_log(paths, "gebruiker", "Installatieprogramma van GitHub geopend", &format!("{} {} — {} (SHA-256 {som} opnieuw gecontroleerd)", i.repo, i.tag, i.bestand))?;
    Ok(pad)
}

/// Na het installeren: staat er een nieuw programma in Apps? Pas dan "geïnstalleerd".
pub fn controleren(conn: &Connection, paths: &Paths, id: i64, apps_nu: &[crate::desktop_apps::InstalledApp]) -> Result<Installatie, String> {
    let i = get(conn, id)?;
    if i.status != "geopend" {
        return Ok(i);
    }
    let voor: Vec<String> = conn
        .query_row("SELECT apps_voor FROM github_installaties WHERE id = ?1", [id], |r| r.get::<_, Option<String>>(0))
        .map_err(err)?
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default();
    let nieuw: Vec<&crate::desktop_apps::InstalledApp> = apps_nu.iter().filter(|a| !voor.contains(&a.id)).collect();
    match nieuw.first() {
        Some(a) => {
            conn.execute("UPDATE github_installaties SET status = 'geinstalleerd', app = ?1, fout = NULL, updated_at = ?2 WHERE id = ?3", params![a.name, now(), id]).map_err(err)?;
            append_log(paths, "ARNET", "Van GitHub geïnstalleerd (gecontroleerd in Apps)", &format!("{} {} — {}", i.repo, i.tag, a.name))?;
        }
        None => {
            conn.execute(
                "UPDATE github_installaties SET fout = ?1, updated_at = ?2 WHERE id = ?3",
                params!["Nog geen nieuw programma in Apps gevonden. Rond het installatieprogramma af en controleer opnieuw (sommige programma's verschijnen pas na opnieuw aanmelden).", now(), id],
            )
            .map_err(err)?;
        }
    }
    get(conn, id)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::youtube::tests::server;

    fn setup() -> (tempfile::TempDir, Paths, Connection) {
        let d = tempfile::tempdir().unwrap();
        let p = Paths { config_dir: d.path().join("c"), data_dir: d.path().join("d") };
        std::fs::create_dir_all(&p.config_dir).unwrap();
        std::fs::create_dir_all(&p.data_dir).unwrap();
        crate::store::set_emergency_stop(&p, false, "").unwrap();
        let conn = crate::db::open(&p).unwrap();
        (d, p, conn)
    }

    fn sha(b: &[u8]) -> String {
        hex(&Sha256::digest(b))
    }

    fn nu() -> chrono::DateTime<chrono::Utc> {
        chrono::DateTime::parse_from_rfc3339("2026-12-16T12:00:00Z").unwrap().with_timezone(&chrono::Utc)
    }

    fn repo_json() -> String {
        serde_json::json!({"full_name": "acme/tool", "stargazers_count": 5000, "license": {"spdx_id": "MIT"}, "pushed_at": "2026-12-01T00:00:00Z",
            "html_url": "https://github.com/acme/tool", "owner": {"login": "acme", "type": "Organization"}}).to_string()
    }

    /// Releaselijst met bestanden die naar de nagebootste server wijzen.
    fn releases(base: &str, files: &[(&str, i64, Option<String>)]) -> String {
        serde_json::json!([{"tag_name": "v1.0", "published_at": "2026-12-01T00:00:00Z", "assets": files.iter().map(|(n, s, d)| serde_json::json!({
            "name": n, "size": s, "digest": d.as_ref().map(|h| format!("sha256:{h}")),
            "browser_download_url": format!("{base}/acme/tool/releases/download/v1.0/{n}")
        })).collect::<Vec<_>>()}])
        .to_string()
    }

    fn zet_test(base: &str) {
        TEST_GITHUB.with(|t| *t.borrow_mut() = Some(base.to_string()));
    }

    fn vraag(conn: &Connection, p: &Paths, api: &str) -> Result<Installatie, String> {
        aanvragen(conn, p, api, &Aanvraag { repo: "acme/tool", agent_id: "assistent", wie: "gebruiker", waarom: "foto's bewerken", groot_bevestigd: false }, "linux", "x64", nu())
    }

    #[test]
    fn veilige_namen_en_adressen() {
        for ok in ["App-1.0-x64.msi", "tool_1.0_amd64.deb", "Mijn App 1.0.dmg"] {
            assert!(veilige_naam(ok).is_ok(), "{ok}");
        }
        for bad in ["../x.deb", "a/b.deb", "a\\b.exe", ".bashrc", "C:x.exe", "", " x.deb", "x\n.deb", "/etc/passwd", "a..b"] {
            assert!(veilige_naam(bad).is_err(), "{bad:?}");
        }
        assert!(adres_ok("https://github.com/a/b/releases/download/v1/x.deb"));
        assert!(adres_ok("https://release-assets.githubusercontent.com/x"));
        assert!(adres_ok("https://objects.githubusercontent.com/x"));
        for bad in ["http://github.com/a", "https://github.com.evil.nl/a", "https://evil.nl/github.com", "https://user@github.com/a", "https://github.com:8443/a", "ftp://github.com/a"] {
            assert!(!adres_ok(bad), "{bad}");
        }
        assert!(check_download_url("https://github.com/Acme/Tool/releases/download/v1/x.deb", "acme/tool").is_ok());
        assert!(check_download_url("https://github.com/andere/tool/releases/download/v1/x.deb", "acme/tool").is_err());
        assert!(check_download_url("https://github.com/acme/tool/archive/main.zip", "acme/tool").is_err());
        assert!(check_download_url("https://evil.nl/acme/tool/releases/download/v1/x.deb", "acme/tool").is_err());
        assert_eq!(zoek_som(&format!("{}  app.deb\n{} *andere.msi\n", "a".repeat(64), "b".repeat(64)), "andere.msi"), Some("b".repeat(64)));
        assert_eq!(zoek_som(&"C".repeat(64), "x.deb"), Some("c".repeat(64)));
        assert_eq!(zoek_som(&format!("{}  app.deb\n{}  b.deb", "a".repeat(64), "b".repeat(64)), "x.deb"), None);
    }

    /// Downloadserver (bestanden) + API-server (repository en releases die naar de downloadserver wijzen).
    fn servers(files: &[(&str, i64, Option<String>)], downloads: Vec<crate::youtube::tests::Response>) -> (String, crate::youtube::tests::Seen, crate::youtube::tests::Seen) {
        let (dl, dl_seen) = server(downloads);
        zet_test(&dl);
        let (api, api_seen) = server(vec![("200 OK", vec![], repo_json()), ("200 OK", vec![], releases(&dl, files))]);
        (api, api_seen, dl_seen)
    }

    fn doelen(d: &tempfile::TempDir) -> Doelen {
        Doelen { programmas: d.path().join("Applications"), menu: d.path().join("menu") }
    }

    fn goedkeuren(conn: &Connection, p: &Paths, i: &Installatie) {
        approvals::decide(conn, p, i.approval_id, true, "gebruiker").unwrap();
        let a = approvals::get(conn, i.approval_id).unwrap();
        assert!(execute(conn, p, &a).unwrap());
        let gestart = std::cell::RefCell::new(Vec::new());
        stap(conn, p, &|id| gestart.borrow_mut().push(id)).unwrap();
        assert_eq!(*gestart.borrow(), vec![i.id]);
        markeer(i.id, false);
    }

    #[test]
    fn volledige_route_appimage_met_controlesom_komt_in_apps_zonder_te_starten() {
        let (d, p, conn) = setup();
        let inhoud = "#!/bin/sh\necho niet starten\n";
        let files = [("tool-1.0-x86_64.AppImage", inhoud.len() as i64, Some(sha(inhoud.as_bytes())))];
        // De download gaat via een omleiding naar het (nagebootste) GitHub-opslagadres.
        let (api, _, dl_seen) = servers(&files, vec![("302 Found", vec![("location", "{base}/acme/tool/releases/download/v1.0/echt".into())], String::new()), ("200 OK", vec![], inhoud.into())]);
        crate::github::TEST_TOKEN.with(|t| *t.borrow_mut() = Some("ghp_GEHEIM_TOKEN_123".into()));
        let i = vraag(&conn, &p, &api).unwrap();
        assert_eq!((i.status.as_str(), i.bestand.as_str(), i.wie.as_str()), ("wacht_op_goedkeuring", "tool-1.0-x86_64.AppImage", "gebruiker"));
        let ap = approvals::get(&conn, i.approval_id).unwrap();
        assert_eq!(ap.status, approvals::WACHT, "altijd wachten op de gebruiker");
        assert!(ap.detail.contains("Controlesom: Beschikbaar") && ap.detail.contains("Waarom: foto's bewerken") && ap.detail.contains("start niet vanzelf"), "{}", ap.detail);
        // Zonder goedkeuring: niets gedownload.
        assert!(uitvoeren(&conn, &p, i.id, &doelen(&d)).is_ok());
        assert_eq!(get(&conn, i.id).unwrap().status, "mislukt");
        assert!(dl_seen.lock().unwrap().is_empty(), "geen goedkeuring = geen download");
        // Opnieuw, nu met goedkeuring.
        let (api, _, dl_seen) = servers(&files, vec![("302 Found", vec![("location", "{base}/acme/tool/releases/download/v1.0/echt".into())], String::new()), ("200 OK", vec![], inhoud.into())]);
        let i = vraag(&conn, &p, &api).unwrap();
        goedkeuren(&conn, &p, &i);
        let klaar = uitvoeren(&conn, &p, i.id, &doelen(&d)).unwrap();
        assert_eq!(klaar.status, "geinstalleerd", "{:?}", klaar.fout);
        assert_eq!((klaar.controle.as_str(), klaar.sha256.as_deref()), ("gecontroleerd", Some(sha(inhoud.as_bytes()).as_str())));
        let doel = d.path().join("Applications/tool-1.0-x86_64.AppImage");
        assert_eq!(std::fs::read_to_string(&doel).unwrap(), inhoud);
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(std::fs::metadata(&doel).unwrap().permissions().mode() & 0o111, 0o111);
        }
        // Zichtbaar in Apps (dezelfde scanner als het scherm Apps), en niet gestart.
        let apps = crate::desktop_apps::scan_linux(&[d.path().join("menu")]);
        assert!(apps.iter().any(|(a, _)| a.name == "tool"), "{:?}", apps.iter().map(|(a, _)| a.name.clone()).collect::<Vec<_>>());
        assert!(!map(&p, i.id).exists(), "downloadmap opgeruimd");
        // Geen sleutel meegestuurd en niets ervan in het logboek.
        let s = dl_seen.lock().unwrap();
        assert_eq!(s.len(), 2);
        assert!(s.iter().all(|r| !r.2.to_lowercase().contains("authorization")));
        let log = std::fs::read_to_string(p.log_file()).unwrap();
        assert!(!log.contains("ghp_GEHEIM") && log.contains("Van GitHub geïnstalleerd") && log.contains(&sha(inhoud.as_bytes())));
        crate::github::TEST_TOKEN.with(|t| *t.borrow_mut() = None);
    }

    #[test]
    fn controlesom_fout_of_uit_bestand_en_installatieprogramma_alleen_na_klik() {
        let (d, p, conn) = setup();
        let echt = "installatieprogramma";
        // Fout: GitHub zegt een andere SHA-256 dan wat binnenkomt → verwijderd, niets geïnstalleerd.
        let (api, _, _) = servers(&[("tool_1.0_amd64.deb", echt.len() as i64, Some("0".repeat(64)))], vec![("200 OK", vec![], echt.into())]);
        let i = vraag(&conn, &p, &api).unwrap();
        goedkeuren(&conn, &p, &i);
        let f = uitvoeren(&conn, &p, i.id, &doelen(&d)).unwrap();
        assert_eq!(f.status, "mislukt");
        assert!(f.fout.as_deref().unwrap().contains("controlesom klopt NIET"), "{:?}", f.fout);
        assert!(!map(&p, i.id).exists() && f.pad.is_none());
        // Goed via een SHA256SUMS-bestand van de release.
        let sums = format!("{}  tool_1.0_amd64.deb\n{}  iets-anders.msi\n", sha(echt.as_bytes()), "1".repeat(64));
        let (api, _, _) = servers(&[("tool_1.0_amd64.deb", echt.len() as i64, None), ("SHA256SUMS", sums.len() as i64, None)], vec![("200 OK", vec![], echt.into()), ("200 OK", vec![], sums)]);
        let i = vraag(&conn, &p, &api).unwrap();
        goedkeuren(&conn, &p, &i);
        let g = uitvoeren(&conn, &p, i.id, &doelen(&d)).unwrap();
        assert_eq!((g.status.as_str(), g.controle.as_str()), ("gedownload", "gecontroleerd"), "{:?}", g.fout);
        assert_eq!(g.sha256_verwacht.as_deref(), Some(sha(echt.as_bytes()).as_str()));
        // Openen alleen als installatieprogramma, met opnieuw controleren; daarna pas "geïnstalleerd" als hij in Apps staat.
        let app = |id: &str, name: &str| crate::desktop_apps::InstalledApp { id: id.into(), name: name.into(), aliases: vec![], project: vec![] };
        let voor = vec![app("linux:oud.desktop", "Oud")];
        let pad = voor_openen(&conn, &p, g.id, &voor).unwrap();
        assert!(pad.ends_with("tool_1.0_amd64.deb"));
        assert_eq!(controleren(&conn, &p, g.id, &voor).unwrap().status, "geopend", "nog niets nieuws: niet geïnstalleerd");
        let na = vec![app("linux:oud.desktop", "Oud"), app("linux:tool.desktop", "Tool")];
        let k = controleren(&conn, &p, g.id, &na).unwrap();
        assert_eq!((k.status.as_str(), k.app.as_deref()), ("geinstalleerd", Some("Tool")));
        // Veranderd bestand: niet openen.
        let (api, _, _) = servers(&[("tool_1.0_amd64.deb", echt.len() as i64, Some(sha(echt.as_bytes())))], vec![("200 OK", vec![], echt.into())]);
        let i = vraag(&conn, &p, &api).unwrap();
        goedkeuren(&conn, &p, &i);
        let g = uitvoeren(&conn, &p, i.id, &doelen(&d)).unwrap();
        std::fs::write(g.pad.as_ref().unwrap(), "ander").unwrap();
        assert!(voor_openen(&conn, &p, g.id, &voor).unwrap_err().contains("veranderd"));
    }

    #[test]
    fn zonder_controlesom_eerlijk_niet_te_controleren() {
        let (d, p, conn) = setup();
        let echt = "zip-inhoud";
        let (api, _, _) = servers(&[("tool-linux-x86_64.zip", echt.len() as i64, None)], vec![("200 OK", vec![], echt.into())]);
        let i = vraag(&conn, &p, &api).unwrap();
        assert!(approvals::get(&conn, i.approval_id).unwrap().detail.contains("pakt het niet uit"));
        goedkeuren(&conn, &p, &i);
        let g = uitvoeren(&conn, &p, i.id, &doelen(&d)).unwrap();
        assert_eq!((g.status.as_str(), g.controle.as_str()), ("gedownload", "niet_te_controleren"));
        assert!(voor_openen(&conn, &p, g.id, &[]).is_err(), "een archief opent ARNET niet");
        assert!(std::fs::read_to_string(p.log_file()).unwrap().contains("niet te controleren"));
    }

    #[test]
    fn vreemde_omleiding_te_groot_geen_internet_en_kwaadaardige_naam() {
        let (d, p, conn) = setup();
        // Omleiding naar een ander domein: geweigerd, half bestand weg.
        let (api, _, dl_seen) = servers(&[("tool_1.0_amd64.deb", 5, None)], vec![("302 Found", vec![("location", "https://evil.example/x.deb".into())], String::new())]);
        let i = vraag(&conn, &p, &api).unwrap();
        goedkeuren(&conn, &p, &i);
        let f = uitvoeren(&conn, &p, i.id, &doelen(&d)).unwrap();
        assert!(f.fout.as_deref().unwrap().contains("Omleiding naar een ander adres"), "{:?}", f.fout);
        assert_eq!(dl_seen.lock().unwrap().len(), 1);
        assert!(!map(&p, i.id).exists());
        // Meer bytes dan aangekondigd: gestopt.
        let (api, _, _) = servers(&[("tool_1.0_amd64.deb", 5, None)], vec![("200 OK", vec![], "veel te veel bytes".into())]);
        let i = vraag(&conn, &p, &api).unwrap();
        goedkeuren(&conn, &p, &i);
        let f = uitvoeren(&conn, &p, i.id, &doelen(&d)).unwrap();
        assert!(f.fout.as_deref().unwrap().contains("groter dan aangekondigd"), "{:?}", f.fout);
        assert!(!map(&p, i.id).exists());
        // Geen internet tijdens het downloaden.
        zet_test("http://127.0.0.1:9");
        let rel = releases("http://127.0.0.1:9", &[("tool_1.0_amd64.deb", 5, None)]);
        let (api, _) = server(vec![("200 OK", vec![], repo_json()), ("200 OK", vec![], rel)]);
        let i = vraag(&conn, &p, &api).unwrap();
        goedkeuren(&conn, &p, &i);
        let f = uitvoeren(&conn, &p, i.id, &doelen(&d)).unwrap();
        assert!(f.fout.as_deref().unwrap().contains("niet bereikbaar"), "{:?}", f.fout);
        // Te groot (> 2 GB), groot zonder bevestiging, en een kwaadaardige naam: geen aanvraag.
        let (api, _, _) = servers(&[("tool_1.0_amd64.deb", MAX_GROOTTE + 1, None)], vec![]);
        assert!(vraag(&conn, &p, &api).unwrap_err().contains("te groot"));
        let (api, _, _) = servers(&[("tool_1.0_amd64.deb", 600 * 1024 * 1024, None)], vec![]);
        assert!(vraag(&conn, &p, &api).unwrap_err().contains("Bevestig"));
        let (api, _, _) = servers(&[("..%2F..%2Fx_amd64.deb", 5, None), ("../x_amd64.deb", 5, None)], vec![]);
        let e = vraag(&conn, &p, &api).unwrap_err();
        assert!(e.contains("Onveilige bestandsnaam") || e.contains("geen installatiebestand"), "{e}");
        let open: i64 = conn.query_row("SELECT COUNT(*) FROM github_installaties WHERE status = 'wacht_op_goedkeuring'", [], |r| r.get(0)).unwrap();
        assert_eq!(open, 0);
    }

    #[test]
    fn annuleren_noodstop_en_afwijzen_ruimen_op() {
        let (d, p, conn) = setup();
        // Annuleren tijdens het downloaden: stopt bij het volgende blok, half bestand weg.
        let (api, _, _) = servers(&[("tool_1.0_amd64.deb", 5, None)], vec![("200 OK", vec![], "12345".into())]);
        let i = vraag(&conn, &p, &api).unwrap();
        goedkeuren(&conn, &p, &i);
        annuleren(&conn, &p, i.id).unwrap();
        let g = uitvoeren(&conn, &p, i.id, &doelen(&d)).unwrap();
        assert_eq!(g.status, "geannuleerd");
        assert!(!map(&p, i.id).exists());
        // Noodstop: niets downloaden; de runtime start niets.
        let (api, _, dl_seen) = servers(&[("tool_1.0_amd64.deb", 5, None)], vec![("200 OK", vec![], "12345".into())]);
        let i = vraag(&conn, &p, &api).unwrap();
        approvals::decide(&conn, &p, i.approval_id, true, "gebruiker").unwrap();
        crate::store::set_emergency_stop(&p, true, "test").unwrap();
        assert!(execute(&conn, &p, &approvals::get(&conn, i.approval_id).unwrap()).unwrap());
        assert_eq!(get(&conn, i.id).unwrap().status, "wacht_op_goedkeuring", "noodstop: nog niet in de wachtrij");
        conn.execute("UPDATE github_installaties SET status = 'downloaden' WHERE id = ?1", [i.id]).unwrap();
        let g = uitvoeren(&conn, &p, i.id, &doelen(&d)).unwrap();
        assert_eq!(g.status, "geannuleerd");
        assert!(g.fout.unwrap().contains("noodstop"));
        assert!(dl_seen.lock().unwrap().is_empty());
        assert!(vraag(&conn, &p, &api).unwrap_err().contains("noodstop"));
        crate::store::set_emergency_stop(&p, false, "").unwrap();
        // Afgewezen in Goedkeuringen: de runtime zet hem op afgewezen en start niets.
        let (api, _, _) = servers(&[("tool_1.0_amd64.deb", 5, None)], vec![]);
        let i = vraag(&conn, &p, &api).unwrap();
        approvals::decide(&conn, &p, i.approval_id, false, "gebruiker").unwrap();
        stap(&conn, &p, &|_| panic!("niets starten")).unwrap();
        assert_eq!(get(&conn, i.id).unwrap().status, "afgewezen");
        // Goedgekeurd en meteen geannuleerd, vóór de runtime hem oppakt: daarna start er niets.
        let (api, _, _) = servers(&[("tool_1.0_amd64.deb", 5, None)], vec![]);
        let j = vraag(&conn, &p, &api).unwrap();
        approvals::decide(&conn, &p, j.approval_id, true, "gebruiker").unwrap();
        assert_eq!(annuleren(&conn, &p, j.id).unwrap().status, "geannuleerd");
        assert!(execute(&conn, &p, &approvals::get(&conn, j.approval_id).unwrap()).unwrap());
        stap(&conn, &p, &|_| panic!("niets starten")).unwrap();
        assert_eq!(get(&conn, j.id).unwrap().status, "geannuleerd");
        // Onderbroken download (ARNET gesloten): na een paar minuten "mislukt" en opgeruimd.
        conn.execute("UPDATE github_installaties SET status = 'downloaden', updated_at = '2026-01-01T00:00:00Z' WHERE id = ?1", [i.id]).unwrap();
        std::fs::create_dir_all(map(&p, i.id)).unwrap();
        stap(&conn, &p, &|_| {}).unwrap();
        let g = get(&conn, i.id).unwrap();
        assert!(g.status == "mislukt" && g.fout.unwrap().contains("Onderbroken") && !map(&p, i.id).exists());
    }

    #[test]
    fn hooguit_drie_open_aanvragen_ook_voor_aria() {
        let (_d, p, conn) = setup();
        for n in 0..MAX_OPEN {
            let (api, _, _) = servers(&[("tool_1.0_amd64.deb", 5, None)], vec![]);
            let i = aanvragen(&conn, &p, &api, &Aanvraag { repo: "acme/tool", agent_id: "assistent", wie: "ARIA", waarom: "", groot_bevestigd: false }, "linux", "x64", nu()).unwrap();
            assert_eq!(approvals::get(&conn, i.approval_id).unwrap().status, approvals::WACHT, "{n}");
        }
        let (api, _, _) = servers(&[("tool_1.0_amd64.deb", 5, None)], vec![]);
        assert!(vraag(&conn, &p, &api).unwrap_err().contains("al 3"));
    }

    /// De echte route via de agent-runtime: na goedkeuring zet een ronde de aanvraag in de wachtrij en start de download
    /// op de achtergrond. Die draad krijgt geen testadres, dus het (lokale) adres van de nagebootste server wordt geweigerd:
    /// bewijs dat de achtergronddownload dezelfde adrescontrole doet.
    #[test]
    fn runtime_start_na_goedkeuring_de_download_met_dezelfde_adrescontrole() {
        let (_d, p, conn) = setup();
        crate::store::save_settings(&p, &crate::store::Settings { ollama_url: "http://127.0.0.1:9".into(), quiet_from: 0, quiet_until: 0, welcome_done: true, demo_mode: false, ..Default::default() }).unwrap();
        let opts = crate::runtime::Options { demo_interval_secs: 0, max_pending: 5, desktop_program: crate::notify::test_desktop_program(true), ..Default::default() };
        let (api, _, dl_seen) = servers(&[("tool_1.0_amd64.deb", 5, None)], vec![("200 OK", vec![], "12345".into())]);
        let i = vraag(&conn, &p, &api).unwrap();
        crate::runtime::tick(&conn, &p, &opts).unwrap();
        assert_eq!(get(&conn, i.id).unwrap().status, "wacht_op_goedkeuring", "zonder goedkeuring gebeurt niets");
        approvals::decide(&conn, &p, i.approval_id, true, "gebruiker").unwrap();
        crate::runtime::tick(&conn, &p, &opts).unwrap();
        let mut g = get(&conn, i.id).unwrap();
        for _ in 0..100 {
            if g.status == "mislukt" {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(50));
            g = get(&conn, i.id).unwrap();
        }
        assert_eq!(g.status, "mislukt", "{:?}", g.fout);
        assert!(g.fout.as_deref().unwrap_or("").contains("github.com"), "{:?}", g.fout);
        assert!(dl_seen.lock().unwrap().is_empty(), "niets opgehaald van een niet-toegestaan adres");
        assert!(!map(&p, i.id).exists());
    }

    /// Echt bewijs (handmatig, met internet): `ARNET_ECHT_URL=<release-download-url> ARNET_ECHT_SHA=<sha256>
    /// cargo test --lib echt_download -- --ignored --nocapture`. Downloadt alleen; opent en installeert niets.
    #[test]
    #[ignore]
    fn echt_download_van_github_met_controlesom() {
        let url = std::env::var("ARNET_ECHT_URL").unwrap();
        let verwacht = std::env::var("ARNET_ECHT_SHA").unwrap();
        let d = tempfile::tempdir().unwrap();
        let mut f = std::fs::File::create(d.path().join("bestand.part")).unwrap();
        let start = std::time::Instant::now();
        let mut stappen = 0u32;
        let (n, som) = haal(&url, MAX_GROOTTE as u64, &|| false, &mut |_| stappen += 1, &mut f).unwrap();
        println!("{n} bytes in {:.1} s, {stappen} voortgangsmeldingen, SHA-256 {som}", start.elapsed().as_secs_f64());
        assert_eq!(som, verwacht);
    }
}
