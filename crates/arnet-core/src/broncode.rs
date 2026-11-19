//! Broncode downloaden (ARIA Autonome ontwikkelaar, fase 3, B168): een **openbare** GitHub-repository
//! als archief (`tar.gz` van de standaardtak) ophalen en veilig uitpakken in een eigen map
//! `gh-<eigenaar>-<repo>-<versie>` in de map Projecten. Daar kunnen de engineering-agents hem lezen,
//! doorzoeken en (na goedkeuring) testen met het bestaande projectgereedschap.
//!
//! Waarom een archief en geen `git clone`: geen git-hooks, geen submodules, geen git-instellingen van
//! buiten; alleen bestanden.
//!
//! Controles:
//! - adres: alleen de GitHub-API en `codeload.github.com`; elke doorverwijzing wordt vooraf gecontroleerd
//!   (geen sprong naar het eigen netwerk);
//! - grootte: archief max. 50 MB, uitgepakt max. 200 MB en 20.000 bestanden, alle `gh-`-mappen samen
//!   max. 1 GB;
//! - paden: een pad met `..` of een absoluut pad = het hele archief geweigerd; symbolische links,
//!   harde links en apparaatbestanden worden overgeslagen; sleutelbestanden ook;
//! - **nooit uitvoeren**: bestanden worden zonder uitvoerrecht geschreven en er wordt niets gestart.
//!   Tests draaien in zo'n map (`project.testen`) voert code van buiten uit en vraagt altijd goedkeuring;
//! - nooit overschrijven: bestaat de map al met dezelfde inhoud, dan "al aanwezig"; bestaat er een map
//!   met die naam zonder ARNET-herkomst, dan wordt hij niet aangeraakt;
//! - herkomst: bron, versie, licentie, SHA-256 van het archief, grootte en tijd in
//!   `.arnet/herkomst.json` (die map is onzichtbaar voor het projectgereedschap);
//! - alles of niets: uitpakken gebeurt in een verborgen tijdelijke map die pas aan het eind wordt
//!   hernoemd; bij een fout wordt hij verwijderd.

use crate::engineering::is_secret_file;
use crate::github::{check_repo, repo};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::io::Read;
use std::path::{Component, Path, PathBuf};
use std::time::Duration;

pub const MAX_ARCHIVE: u64 = 50 * 1024 * 1024;
pub const MAX_UNPACKED: u64 = 200 * 1024 * 1024;
pub const MAX_FILES: usize = 20_000;
pub const QUOTA: u64 = 1024 * 1024 * 1024;
pub const PREFIX: &str = "gh-";
const CODELOAD: &str = "codeload.github.com";

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Herkomst {
    pub bron: String,
    pub repo: String,
    /// Mapnaam van GitHub: `<eigenaar>-<repo>-<korte commit>`.
    pub versie: String,
    pub tak: String,
    /// SPDX-code; leeg = geen of onbekende licentie.
    pub licentie: String,
    pub gearchiveerd: bool,
    pub sha256: String,
    pub archief_bytes: u64,
    pub uitgepakt_bytes: u64,
    pub bestanden: usize,
    pub overgeslagen: usize,
    pub opgehaald: String,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Uitkomst {
    /// Mapnaam in Projecten (bruikbaar als `project` in het projectgereedschap).
    pub project: String,
    pub herkomst: Herkomst,
    pub al_aanwezig: bool,
}

/// Mag het archief van dit adres komen? Alleen de API zelf of GitHub's downloadserver.
fn allowed(url: &str, api: &str) -> bool {
    let host = crate::http::host_of(url);
    (url.starts_with("https://") || url.starts_with("http://")) && (host == crate::http::host_of(api) || host == CODELOAD)
}

/// Voortgang en annuleren van een download (B182). `bestand`: hier komt de voortgang (JSON) zolang de download
/// loopt, zodat ook een ander proces (de app naast de agent-dienst) hem kan tonen. `annuleren`: wordt elke MB
/// gevraagd (noodstop, gestopte werkstroom); `true` = direct stoppen, niets bewaren.
pub struct Voortgang<'a> {
    pub bestand: Option<PathBuf>,
    pub annuleren: &'a dyn Fn() -> bool,
}

impl Voortgang<'_> {
    pub fn geen() -> Voortgang<'static> {
        Voortgang { bestand: None, annuleren: &|| false }
    }
}

/// Een lopende download (uit het voortgangsbestand).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Bezig {
    pub repo: String,
    pub ontvangen: u64,
    /// 0 = onbekend (GitHub gaf geen grootte).
    pub totaal: u64,
    pub sinds: String,
}

/// De downloads die nu lopen (voortgangsbestanden in `dir`); oude resten (> 10 min. niet bijgewerkt) tellen niet.
pub fn bezig(dir: &Path) -> Vec<Bezig> {
    let Ok(rd) = std::fs::read_dir(dir) else { return Vec::new() };
    rd.flatten()
        .filter(|e| e.metadata().and_then(|m| m.modified()).ok().and_then(|t| t.elapsed().ok()).is_some_and(|age| age < Duration::from_secs(600)))
        .filter_map(|e| serde_json::from_str(&std::fs::read_to_string(e.path()).ok()?).ok())
        .collect()
}

/// Het archief ophalen (max. `MAX_ARCHIVE`), doorverwijzingen zelf volgen en vooraf controleren.
fn fetch(api: &str, path: &str, repo_name: &str, v: &Voortgang) -> Result<Vec<u8>, String> {
    let result = fetch_inner(api, path, repo_name, v);
    if let Some(f) = &v.bestand {
        let _ = std::fs::remove_file(f);
    }
    result
}

fn fetch_inner(api: &str, path: &str, repo_name: &str, v: &Voortgang) -> Result<Vec<u8>, String> {
    let client = crate::http::agent_with(|b| b.timeout(Duration::from_secs(120)).redirects(0));
    let mut url = format!("{}{path}", api.trim_end_matches('/'));
    for _ in 0..4 {
        if !allowed(&url, api) {
            return Err("GitHub verwees naar een adres buiten GitHub; download geweigerd".into());
        }
        let mut req = client.get(&url).set("User-Agent", "ARNET-Desktop").set("Accept", "application/vnd.github+json");
        // De sleutel (voor privé-repo's) alleen naar de API zelf; de downloadserver krijgt een eigen tijdelijke link.
        if crate::http::host_of(&url) == crate::http::host_of(api) {
            if let Some(t) = crate::github::token() {
                req = req.set("Authorization", &format!("Bearer {}", t.trim()));
            }
        }
        let resp = req.call().map_err(crate::github::error)?;
        if (300..400).contains(&resp.status()) {
            let loc = resp.header("location").ok_or("GitHub gaf een doorverwijzing zonder adres")?;
            url = if loc.starts_with('/') {
                let (scheme, rest) = url.split_once("://").unwrap_or(("https", ""));
                format!("{scheme}://{}{loc}", rest.split('/').next().unwrap_or(""))
            } else {
                loc.to_string()
            };
            continue;
        }
        if resp.header("content-length").and_then(|v| v.parse::<u64>().ok()).is_some_and(|n| n > MAX_ARCHIVE) {
            return Err(format!("Archief is groter dan {} MB; niet gedownload", MAX_ARCHIVE / 1024 / 1024));
        }
        let totaal = resp.header("content-length").and_then(|v| v.parse::<u64>().ok()).unwrap_or(0);
        let sinds = crate::store::now();
        let schrijf = |ontvangen: u64| {
            if let Some(f) = &v.bestand {
                if let Some(dir) = f.parent() {
                    let _ = std::fs::create_dir_all(dir);
                }
                let _ = std::fs::write(f, serde_json::to_string(&Bezig { repo: repo_name.into(), ontvangen, totaal, sinds: sinds.clone() }).unwrap_or_default());
            }
        };
        schrijf(0);
        let mut reader = resp.into_reader().take(MAX_ARCHIVE + 1);
        let mut buf = Vec::new();
        let mut chunk = vec![0u8; 64 * 1024];
        let mut next_check = 0u64;
        loop {
            let n = reader.read(&mut chunk).map_err(|_| "Download afgebroken (verbinding verbroken)".to_string())?;
            if n == 0 {
                break;
            }
            buf.extend_from_slice(&chunk[..n]);
            if buf.len() as u64 > MAX_ARCHIVE {
                return Err(format!("Archief is groter dan {} MB; niet gedownload", MAX_ARCHIVE / 1024 / 1024));
            }
            if buf.len() as u64 >= next_check {
                if (v.annuleren)() {
                    return Err("Download geannuleerd (gestopt of noodstop); er is niets bewaard".into());
                }
                schrijf(buf.len() as u64);
                next_check = buf.len() as u64 + 1024 * 1024;
            }
        }
        if (v.annuleren)() {
            return Err("Download geannuleerd (gestopt of noodstop); er is niets bewaard".into());
        }
        return Ok(buf);
    }
    Err("Te veel doorverwijzingen".into())
}

fn safe_name(s: &str) -> bool {
    !s.is_empty() && s.len() <= 200 && s != "." && s != ".." && s.chars().all(|c| c.is_ascii_alphanumeric() || "._-".contains(c))
}

/// Mapnaam: kleine letters, en een lange commitcode aan het eind ingekort tot 7 tekens.
fn short_name(top: &str) -> String {
    let t = top.to_lowercase();
    match t.rsplit_once('-') {
        Some((head, sha)) if sha.len() > 7 && sha.chars().all(|c| c.is_ascii_hexdigit()) => format!("{head}-{}", &sha[..7]),
        _ => t,
    }
}

#[derive(Debug, PartialEq)]
pub struct Uitgepakt {
    pub top: String,
    pub bestanden: usize,
    pub bytes: u64,
    pub overgeslagen: usize,
}

/// Een `tar.gz` veilig uitpakken in `into` (moet leeg zijn). De bovenste map van het archief valt weg.
pub fn unpack(archive: &[u8], into: &Path) -> Result<Uitgepakt, String> {
    std::fs::create_dir_all(into).map_err(|e| format!("Map niet te maken: {e}"))?;
    let mut tar = tar::Archive::new(flate2::read::GzDecoder::new(archive));
    tar.set_preserve_permissions(false);
    let mut top: Option<String> = None;
    let (mut files, mut bytes, mut skipped) = (0usize, 0u64, 0usize);
    let entries = tar.entries().map_err(|_| "Archief is beschadigd of geen tar.gz".to_string())?;
    for entry in entries {
        let mut entry = entry.map_err(|_| "Archief is beschadigd of geen tar.gz".to_string())?;
        let kind = entry.header().entry_type();
        if kind.is_pax_global_extensions() || kind.is_pax_local_extensions() || kind.is_gnu_longname() || kind.is_gnu_longlink() {
            continue;
        }
        let raw = entry.path().map_err(|_| "Archief bevat een onleesbaar pad".to_string())?.into_owned();
        if raw.components().any(|c| !matches!(c, Component::Normal(_) | Component::CurDir)) {
            return Err(format!("Archief geweigerd: onveilig pad {}", raw.display()));
        }
        let mut parts = raw.components().filter(|c| matches!(c, Component::Normal(_)));
        let first = parts.next().map(|c| c.as_os_str().to_string_lossy().into_owned()).unwrap_or_default();
        match &top {
            None if safe_name(&first) => top = Some(first.clone()),
            Some(t) if *t == first => {}
            _ => return Err("Archief geweigerd: geen enkele bovenste map (zoals GitHub die maakt)".into()),
        }
        let rel: PathBuf = parts.collect();
        if rel.as_os_str().is_empty() {
            continue;
        }
        if kind.is_dir() {
            std::fs::create_dir_all(into.join(&rel)).map_err(|e| format!("Uitpakken mislukt: {e}"))?;
            continue;
        }
        // Links, apparaten en sleutelbestanden: overslaan (niets kan zo buiten de map wijzen).
        if !kind.is_file() || is_secret_file(&rel) {
            skipped += 1;
            continue;
        }
        files += 1;
        if files > MAX_FILES {
            return Err(format!("Archief heeft meer dan {MAX_FILES} bestanden; geweigerd"));
        }
        let out = into.join(&rel);
        if let Some(parent) = out.parent() {
            std::fs::create_dir_all(parent).map_err(|e| format!("Uitpakken mislukt: {e}"))?;
        }
        let mut f = std::fs::File::create(&out).map_err(|e| format!("Uitpakken mislukt: {e}"))?;
        let left = MAX_UNPACKED - bytes;
        let n = std::io::copy(&mut (&mut entry).take(left + 1), &mut f).map_err(|_| "Archief is beschadigd (bestand onvolledig)".to_string())?;
        bytes += n;
        if bytes > MAX_UNPACKED {
            return Err(format!("Uitgepakt groter dan {} MB; geweigerd", MAX_UNPACKED / 1024 / 1024));
        }
    }
    let top = top.ok_or("Archief is leeg")?;
    Ok(Uitgepakt { top, bestanden: files, bytes, overgeslagen: skipped })
}

fn dir_size(dir: &Path) -> u64 {
    let Ok(rd) = std::fs::read_dir(dir) else { return 0 };
    rd.flatten()
        .map(|e| match e.file_type() {
            Ok(t) if t.is_dir() => dir_size(&e.path()),
            Ok(t) if t.is_file() => e.metadata().map(|m| m.len()).unwrap_or(0),
            _ => 0,
        })
        .sum()
}

/// Ruimte die alle eerder gedownloade `gh-`-mappen samen gebruiken.
pub fn used(base: &Path) -> u64 {
    let Ok(rd) = std::fs::read_dir(base) else { return 0 };
    rd.flatten().filter(|e| e.file_name().to_string_lossy().starts_with(PREFIX)).map(|e| dir_size(&e.path())).sum()
}

pub fn herkomst(dir: &Path) -> Option<Herkomst> {
    serde_json::from_str(&std::fs::read_to_string(dir.join(".arnet").join("herkomst.json")).ok()?).ok()
}

/// Een openbare repository downloaden naar `<base>/gh-<versie>`. Voert niets uit.
pub fn download(api: &str, base: &Path, name: &str) -> Result<Uitkomst, String> {
    download_met(api, base, name, &Voortgang::geen())
}

/// Zoals `download`, met voortgang en annuleren.
pub fn download_met(api: &str, base: &Path, name: &str, v: &Voortgang) -> Result<Uitkomst, String> {
    let (o, r) = check_repo(name)?;
    let info = repo(api, name)?;
    let branch = if info.default_branch.is_empty() { "HEAD".to_string() } else { info.default_branch.clone() };
    let archive = fetch(api, &format!("/repos/{o}/{r}/tarball/{branch}"), &format!("{o}/{r}"), v)?;
    let sha256 = Sha256::digest(&archive).iter().map(|b| format!("{b:02x}")).collect::<String>();
    std::fs::create_dir_all(base).map_err(|e| format!("Map Projecten niet te maken: {e}"))?;
    if used(base) + archive.len() as u64 > QUOTA {
        return Err(format!("Opslaglimiet voor downloads ({} MB) bereikt; verwijder eerst oude gh-mappen in Projecten", QUOTA / 1024 / 1024));
    }
    let staging = base.join(format!(".arnet-download-{}", &sha256[..12]));
    let _ = std::fs::remove_dir_all(&staging);
    let result = (|| {
        let u = unpack(&archive, &staging)?;
        let project = format!("{PREFIX}{}", short_name(&u.top));
        let target = base.join(&project);
        let h = Herkomst {
            bron: format!("https://github.com/{o}/{r}"),
            repo: info.full_name.clone(),
            versie: u.top.clone(),
            tak: branch.clone(),
            licentie: info.license.clone(),
            gearchiveerd: info.archived,
            sha256: sha256.clone(),
            archief_bytes: archive.len() as u64,
            uitgepakt_bytes: u.bytes,
            bestanden: u.bestanden,
            overgeslagen: u.overgeslagen,
            opgehaald: crate::store::now(),
        };
        if target.exists() {
            return match herkomst(&target) {
                Some(old) if old.sha256 == sha256 => Ok(Uitkomst { project, herkomst: old, al_aanwezig: true }),
                Some(_) => Err(format!("{project} bestaat al met andere inhoud; niet overschreven")),
                None => Err(format!("Er staat al een eigen map {project} in Projecten; niet overschreven")),
            };
        }
        let meta = staging.join(".arnet");
        std::fs::create_dir_all(&meta).map_err(|e| e.to_string())?;
        std::fs::write(meta.join("herkomst.json"), serde_json::to_string_pretty(&h).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
        std::fs::rename(&staging, &target).map_err(|e| format!("Map niet op zijn plek te zetten: {e}"))?;
        Ok(Uitkomst { project, herkomst: h, al_aanwezig: false })
    })();
    let _ = std::fs::remove_dir_all(&staging);
    result
}

/// Uitkomst als tekst voor de agents (werk.rs).
pub fn download_text(api: &str, base: &Path, name: &str) -> Result<String, String> {
    download_text_met(api, base, name, &Voortgang::geen())
}

pub fn download_text_met(api: &str, base: &Path, name: &str, v: &Voortgang) -> Result<String, String> {
    let u = download_met(api, base, name, v)?;
    let h = &u.herkomst;
    let licence = if h.licentie.is_empty() {
        "GEEN licentie gevonden: de code mag je niet zomaar hergebruiken".to_string()
    } else {
        format!("licentie {}", h.licentie)
    };
    Ok(format!(
        "{} {} als project \"{}\" ({} bestanden, {} KB uitgepakt, {} overgeslagen; {licence}{}; SHA-256 {}). Er is niets uitgevoerd. Gebruik project.bestanden/lezen/zoeken met project \"{}\"; testen voert code van buiten uit en vraagt goedkeuring.",
        if u.al_aanwezig { "Al aanwezig:" } else { "Gedownload:" },
        h.repo,
        u.project,
        h.bestanden,
        h.uitgepakt_bytes / 1024,
        h.overgeslagen,
        if h.gearchiveerd { "; repository is GEARCHIVEERD" } else { "" },
        &h.sha256[..16],
        u.project
    ))
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use std::io::Write;

    /// Een tar.gz zoals GitHub die maakt; `extra` = (pad, soort, inhoud) met ruwe paden (ook onveilige).
    pub fn targz(top: &str, files: &[(&str, &str)], extra: &[(&str, tar::EntryType, &str)]) -> Vec<u8> {
        let mut b = tar::Builder::new(flate2::write::GzEncoder::new(Vec::new(), flate2::Compression::fast()));
        let mut dir = tar::Header::new_gnu();
        dir.set_entry_type(tar::EntryType::Directory);
        dir.set_path(format!("{top}/")).unwrap();
        dir.set_size(0);
        dir.set_mode(0o755);
        dir.set_cksum();
        b.append(&dir, std::io::empty()).unwrap();
        for (p, body) in files {
            let mut h = tar::Header::new_gnu();
            h.set_path(format!("{top}/{p}")).unwrap();
            h.set_size(body.len() as u64);
            h.set_mode(0o755);
            h.set_cksum();
            b.append(&h, body.as_bytes()).unwrap();
        }
        for (p, kind, body) in extra {
            let mut h = tar::Header::new_gnu();
            let name = &mut h.as_gnu_mut().unwrap().name;
            name[..p.len()].copy_from_slice(p.as_bytes());
            h.set_entry_type(*kind);
            if kind.is_symlink() {
                h.set_link_name(body).unwrap();
                h.set_size(0);
            } else {
                h.set_size(body.len() as u64);
            }
            h.set_mode(0o644);
            h.set_cksum();
            b.append(&h, if kind.is_symlink() { "".as_bytes() } else { body.as_bytes() }).unwrap();
        }
        b.into_inner().unwrap().finish().unwrap()
    }

    pub type Seen = std::sync::Arc<std::sync::Mutex<Vec<String>>>;

    /// Testserver die ook binaire antwoorden geeft: (status, headers, body); `{base}` in headers wordt
    /// het eigen adres. Een eigen Content-Length in de headers vervangt de echte.
    /// (status, headers, body)
    pub type Antwoord = (&'static str, Vec<(&'static str, String)>, Vec<u8>);

    pub fn server(responses: Vec<Antwoord>) -> (String, Seen) {
        use std::io::{BufRead, BufReader};
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let base = format!("http://{}", listener.local_addr().unwrap());
        let seen: Seen = Default::default();
        let (log, b2) = (seen.clone(), base.clone());
        std::thread::spawn(move || {
            for (status, headers, body) in responses {
                let Ok((mut stream, _)) = listener.accept() else { return };
                let mut r = BufReader::new(stream.try_clone().unwrap());
                let mut first = String::new();
                r.read_line(&mut first).unwrap();
                loop {
                    let mut l = String::new();
                    if r.read_line(&mut l).unwrap() == 0 || l == "\r\n" {
                        break;
                    }
                }
                log.lock().unwrap().push(first.split_whitespace().nth(1).unwrap_or("").to_string());
                let own_len = headers.iter().any(|(k, _)| k.eq_ignore_ascii_case("content-length"));
                let mut head = format!("HTTP/1.1 {status}\r\nConnection: close\r\n");
                for (k, v) in &headers {
                    head.push_str(&format!("{k}: {}\r\n", v.replace("{base}", &b2)));
                }
                if !own_len {
                    head.push_str(&format!("Content-Length: {}\r\n", body.len()));
                }
                head.push_str("\r\n");
                let _ = stream.write_all(head.as_bytes());
                let _ = stream.write_all(&body);
            }
        });
        (base, seen)
    }

    fn repo_json() -> Vec<u8> {
        serde_json::json!({"full_name": "a/rekenen", "license": {"spdx_id": "MIT"}, "default_branch": "main", "archived": false}).to_string().into_bytes()
    }

    #[test]
    fn uitpakken_weigert_onveilige_paden_en_slaat_links_over() {
        let d = tempfile::tempdir().unwrap();
        let good = targz("a-rekenen-abc1234", &[("src/lib.rs", "pub fn x() {}"), (".env", "KEY=1")], &[("a-rekenen-abc1234/link", tar::EntryType::Symlink, "/etc/passwd")]);
        let u = unpack(&good, &d.path().join("ok")).unwrap();
        assert_eq!(u, Uitgepakt { top: "a-rekenen-abc1234".into(), bestanden: 1, bytes: 13, overgeslagen: 2 });
        assert!(d.path().join("ok/src/lib.rs").is_file());
        assert!(!d.path().join("ok/link").exists() && !d.path().join("ok/.env").exists());
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let mode = std::fs::metadata(d.path().join("ok/src/lib.rs")).unwrap().permissions().mode();
            assert_eq!(mode & 0o111, 0, "nooit uitvoerbaar");
        }
        for bad in ["a-rekenen-abc1234/../../buiten.txt", "/tmp/arnet-abs.txt"] {
            let evil = targz("a-rekenen-abc1234", &[("ok.txt", "x")], &[(bad, tar::EntryType::Regular, "kwaad")]);
            assert!(unpack(&evil, &d.path().join("kwaad")).unwrap_err().contains("onveilig pad"), "{bad}");
        }
        assert!(!d.path().join("buiten.txt").exists());
        let two_tops = targz("a", &[("x", "1")], &[("b/y", tar::EntryType::Regular, "2")]);
        assert!(unpack(&two_tops, &d.path().join("twee")).unwrap_err().contains("bovenste map"));
        assert!(unpack(b"dit is geen archief", &d.path().join("stuk")).unwrap_err().contains("beschadigd"));
        // Afgekapt archief (download onderbroken)
        assert!(unpack(&good[..good.len() / 2], &d.path().join("half")).is_err());
    }

    #[test]
    fn download_met_herkomst_dubbel_en_nooit_overschrijven() {
        let d = tempfile::tempdir().unwrap();
        let base = d.path().join("Projecten");
        let archive = targz("a-rekenen-abc1234", &[("Cargo.toml", "[package]"), ("src/lib.rs", "pub fn som() {}")], &[]);
        let (url, seen) = server(vec![
            ("200 OK", vec![], repo_json()),
            ("302 Found", vec![("Location", "{base}/codeload/a/rekenen/legacy.tar.gz/main".into())], Vec::new()),
            ("200 OK", vec![("Content-Type", "application/gzip".into())], archive.clone()),
            ("200 OK", vec![], repo_json()),
            ("200 OK", vec![], archive.clone()),
        ]);
        let out = download_text(&url, &base, "a/rekenen").unwrap();
        assert!(out.starts_with("Gedownload: a/rekenen als project \"gh-a-rekenen-abc1234\"") && out.contains("licentie MIT") && out.contains("niets uitgevoerd"), "{out}");
        let dir = base.join("gh-a-rekenen-abc1234");
        assert_eq!(std::fs::read_to_string(dir.join("src/lib.rs")).unwrap(), "pub fn som() {}");
        let h = herkomst(&dir).unwrap();
        assert_eq!((h.repo.as_str(), h.licentie.as_str(), h.bestanden), ("a/rekenen", "MIT", 2));
        assert_eq!(h.sha256, Sha256::digest(&archive).iter().map(|b| format!("{b:02x}")).collect::<String>());
        // Projectgereedschap ziet de code, niet de herkomstmap
        let files = crate::engineering::list_files(&base, "gh-a-rekenen-abc1234", "").unwrap();
        assert!(files.contains("src/lib.rs") && !files.contains("herkomst"));
        assert_eq!(seen.lock().unwrap()[1..3], ["/repos/a/rekenen/tarball/main".to_string(), "/codeload/a/rekenen/legacy.tar.gz/main".to_string()]);
        // Tweede keer: al aanwezig, niets dubbel
        assert!(download_text(&url, &base, "a/rekenen").unwrap().starts_with("Al aanwezig:"));
        let names: Vec<String> = std::fs::read_dir(&base).unwrap().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect();
        assert_eq!(names, vec!["gh-a-rekenen-abc1234".to_string()], "tijdelijke map opgeruimd");
    }

    #[test]
    fn eigen_map_wordt_niet_overschreven_en_kapot_archief_laat_niets_achter() {
        let d = tempfile::tempdir().unwrap();
        let base = d.path().join("Projecten");
        std::fs::create_dir_all(base.join("gh-a-rekenen-abc1234")).unwrap();
        std::fs::write(base.join("gh-a-rekenen-abc1234/mijn.txt"), "eigen werk").unwrap();
        let archive = targz("a-rekenen-abc1234", &[("x.rs", "1")], &[]);
        let (url, _) = server(vec![("200 OK", vec![], repo_json()), ("200 OK", vec![], archive), ("200 OK", vec![], repo_json()), ("200 OK", vec![], b"kapot".to_vec())]);
        assert!(download(&url, &base, "a/rekenen").unwrap_err().contains("niet overschreven"));
        assert_eq!(std::fs::read_to_string(base.join("gh-a-rekenen-abc1234/mijn.txt")).unwrap(), "eigen werk");
        assert!(download(&url, &base, "a/rekenen").unwrap_err().contains("beschadigd"));
        let names: Vec<String> = std::fs::read_dir(&base).unwrap().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect();
        assert_eq!(names, vec!["gh-a-rekenen-abc1234".to_string()], "geen halve of tijdelijke mappen");
    }

    #[test]
    fn doorverwijzing_buiten_github_en_te_groot_worden_geweigerd() {
        let d = tempfile::tempdir().unwrap();
        let base = d.path().join("Projecten");
        let (url, seen) = server(vec![
            ("302 Found", vec![("Location", "http://192.168.1.1/router".into())], Vec::new()),
            ("200 OK", vec![("Content-Length", (MAX_ARCHIVE + 1).to_string())], Vec::new()),
        ]);
        assert!(fetch(&url, "/repos/a/rekenen/tarball/main", "a/rekenen", &Voortgang::geen()).unwrap_err().contains("buiten GitHub"));
        assert!(fetch(&url, "/repos/a/rekenen/tarball/main", "a/rekenen", &Voortgang::geen()).unwrap_err().contains("groter dan 50 MB"));
        assert_eq!(seen.lock().unwrap().len(), 2, "router nooit benaderd");
        assert_eq!(short_name("Owner-Repo-6c256e7449724f4be5fba56de5577c479de3f9c6"), "owner-repo-6c256e7");
        assert_eq!(short_name("a-rekenen-abc1234"), "a-rekenen-abc1234");
        let api = crate::github::API_URL;
        assert!(allowed("https://codeload.github.com/a/b", api) && allowed("https://api.github.com/x", api));
        assert!(!allowed("https://evil.example/a", api) && !allowed("file:///etc/passwd", api));
        // Ongeldige naam: niets opgehaald, geen map gemaakt
        assert!(download(&url, &base, "../etc").is_err());
        assert!(!base.exists());
    }

    /// Echt: een kleine openbare repository downloaden (niet in CI). Draaien met
    /// `ARNET_ECHT_REPO=eigenaar/naam cargo test --lib broncode::tests::echt -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn echt_downloaden() {
        let d = tempfile::tempdir().unwrap();
        let name = std::env::var("ARNET_ECHT_REPO").unwrap_or_else(|_| "octocat/Hello-World".into());
        let out = download_text(crate::github::API_URL, d.path(), &name).unwrap();
        println!("{out}");
        assert!(out.starts_with("Gedownload:"));
    }

    /// B182: annuleren tijdens de download laat niets achter; de voortgang staat in een bestand zolang hij loopt.
    #[test]
    fn annuleren_en_voortgang() {
        let d = tempfile::tempdir().unwrap();
        let base = d.path().join("Projecten");
        let big: Vec<u8> = (0..3_000_000u32).map(|i| (i % 251) as u8).collect();
        let (url, _) = server(vec![("200 OK", vec![], repo_json()), ("200 OK", vec![], big.clone())]);
        let progress = d.path().join("bezig/7.json");
        let seen = std::cell::RefCell::new(Vec::new());
        let calls = std::cell::Cell::new(0);
        let annuleren = || {
            calls.set(calls.get() + 1);
            if let Some(b) = bezig(&d.path().join("bezig")).first() {
                seen.borrow_mut().push(b.ontvangen);
            }
            calls.get() >= 2
        };
        let v = Voortgang { bestand: Some(progress.clone()), annuleren: &annuleren };
        let e = download_met(&url, &base, "a/rekenen", &v).unwrap_err();
        assert!(e.contains("geannuleerd") && e.contains("niets bewaard"), "{e}");
        assert!(!progress.exists(), "voortgangsbestand opgeruimd");
        assert!(!base.exists() || std::fs::read_dir(&base).unwrap().count() == 0, "niets bewaard");
        assert!(seen.borrow().iter().any(|n| *n > 0), "voortgang zichtbaar tijdens de download: {:?}", seen.borrow());
        let b = Bezig { repo: "a/b".into(), ontvangen: 5, totaal: 10, sinds: "x".into() };
        std::fs::write(d.path().join("bezig/9.json"), serde_json::to_string(&b).unwrap()).unwrap();
        assert_eq!(bezig(&d.path().join("bezig")), vec![b]);
    }
}
