//! Exposure — Beheer, gezondheidscontrole en veilige koppeling van open-source GitHub-tools (Fase 1).
//!
//! Ondersteunde tools (cross-platform Windows, macOS en Linux):
//! - **FFmpeg** (`ffmpeg` / `ffprobe`): videomontage, 9:16 vertical crop en ondertitels inbranden.
//! - **yt-dlp** (`github.com/yt-dlp/yt-dlp`, Unlicense): openbare kanaal-/video-metadata (o.a. echte
//!   weergaven voor CPM-verificatie) en eigen video-URL's binnenhalen.
//! - **auto-editor** (`github.com/WyattBlue/auto-editor`, Unlicense): automatisch stiltes en dode
//!   momenten uit promo-video's knippen.
//! - **faster-whisper** (`github.com/SYSTRAN/faster-whisper`, MIT): lokale spraak-naar-tekst met
//!   woord-tijdstempels voor korte promo-clips.
//! - **SearXNG** (`github.com/searxng/searxng`, AGPL-3.0): privé en gratis zoeken naar clippers,
//!   accounts en communities op `127.0.0.1:8888` (`tools/searxng/`).
//! - **Postiz** (`github.com/gitroomhq/postiz-app`, AGPL-3.0): optionele zelfgehoste multi-platform
//!   social scheduler (`127.0.0.1:4007` of eigen `https://`-instantie).
//! - **n8n** & **listmonk**: hergebruikt uit `serverpakket.rs`.
//!
//! Veiligheid (`CLAUDE.md §3`):
//! - Noodstop (`emergency_active`) blokkeert alle installaties en uitvoeringen direct.
//! - Alleen vooraf goedgekeurde pakketten op de allowlist mogen worden geïnstalleerd in de eigen
//!   geïsoleerde `<data_dir>/exposure-venv`.
//! - Alle externe URL's worden gecontroleerd op SSRF (alleen openbare `https://`-adressen voor
//!   `yt-dlp`; voor lokale diensten alleen `127.0.0.1`/`localhost` of `https://`).
//! - Eerlijke statussen: een tool heet pas `"gereed"` als hij echt gevonden is of echt antwoordt.

use crate::proces;
use crate::serverpakket;
use crate::store::{append_log, emergency_active, Paths, Settings};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::net::IpAddr;
use std::path::{Path, PathBuf};
use std::time::Duration;

pub const DEFAULT_SEARXNG_URL: &str = "http://127.0.0.1:8888";
pub const DEFAULT_POSTIZ_URL: &str = "http://127.0.0.1:4007";

/// Toegestane Python-pakketten voor de geïsoleerde Exposure-venv (strikte allowlist).
pub const ALLOWED_VENV_PACKAGES: [&str; 3] = ["yt-dlp", "auto-editor", "faster-whisper"];

const INSTALL_TIMEOUT: Duration = Duration::from_secs(10 * 60);
const PROBE_TIMEOUT: Duration = Duration::from_secs(8);
const MEDIA_TIMEOUT: Duration = Duration::from_secs(45);
const EDIT_TIMEOUT: Duration = Duration::from_secs(10 * 60);

#[derive(Clone, Copy, Debug)]
pub struct ExposureToolDef {
    pub id: &'static str,
    pub name: &'static str,
    pub github_url: &'static str,
    pub license: &'static str,
    pub category: &'static str,
    pub purpose: &'static str,
    /// "systeem" | "venv" | "docker"
    pub install_method: &'static str,
    pub approx_mb: u32,
}

pub const EXPOSURE_TOOLS: [ExposureToolDef; 8] = [
    ExposureToolDef {
        id: "ffmpeg",
        name: "FFmpeg",
        github_url: "https://github.com/FFmpeg/FFmpeg",
        license: "LGPL-2.1 / GPL-2+",
        category: "video",
        purpose: "Videomontage, 9:16 vertical crop en ondertitels inbranden",
        install_method: "systeem",
        approx_mb: 120,
    },
    ExposureToolDef {
        id: "yt-dlp",
        name: "yt-dlp",
        github_url: "https://github.com/yt-dlp/yt-dlp",
        license: "Unlicense (Publiek domein)",
        category: "discovery_en_video",
        purpose: "Openbare kanaal- en clip-metadata ophalen (o.a. weergaven voor CPM-verificatie)",
        install_method: "venv",
        approx_mb: 18,
    },
    ExposureToolDef {
        id: "auto-editor",
        name: "Auto-Editor",
        github_url: "https://github.com/WyattBlue/auto-editor",
        license: "Unlicense (Publiek domein)",
        category: "video",
        purpose: "Automatisch stiltes en dode momenten uit promo-video's knippen",
        install_method: "venv",
        approx_mb: 25,
    },
    ExposureToolDef {
        id: "faster-whisper",
        name: "faster-whisper",
        github_url: "https://github.com/SYSTRAN/faster-whisper",
        license: "MIT",
        category: "ondertitels",
        purpose: "Snelle lokale spraak-naar-tekst met woord-tijdstempels voor promo-clips",
        install_method: "venv",
        approx_mb: 150,
    },
    ExposureToolDef {
        id: "searxng",
        name: "SearXNG",
        github_url: "https://github.com/searxng/searxng",
        license: "AGPL-3.0",
        category: "discovery",
        purpose: "Gratis en privé zoeken naar clippers, accounts en subreddits (127.0.0.1:8888)",
        install_method: "docker",
        approx_mb: 250,
    },
    ExposureToolDef {
        id: "postiz",
        name: "Postiz",
        github_url: "https://github.com/gitroomhq/postiz-app",
        license: "AGPL-3.0",
        category: "publiceren",
        purpose: "Optionele zelfgehoste multi-platform social scheduler (TikTok, IG, FB, YT, X, Reddit)",
        install_method: "docker",
        approx_mb: 1200,
    },
    ExposureToolDef {
        id: "n8n",
        name: "n8n",
        github_url: "https://github.com/n8n-io/n8n",
        license: "Sustainable Use License",
        category: "outreach",
        purpose: "Zelfgehoste automatiseringen en outreach-workflows (ARNET Server-pakket)",
        install_method: "docker",
        approx_mb: 600,
    },
    ExposureToolDef {
        id: "listmonk",
        name: "listmonk",
        github_url: "https://github.com/knadh/listmonk",
        license: "AGPL-3.0",
        category: "outreach",
        purpose: "Nette e-mailcampagnes en opt-out beheer (ARNET Server-pakket)",
        install_method: "docker",
        approx_mb: 160,
    },
];

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct ExposureToolStatus {
    pub id: String,
    pub name: String,
    pub github_url: String,
    pub license: String,
    pub category: String,
    pub purpose: String,
    pub install_method: String,
    pub approx_mb: u32,
    /// "gereed" | "niet_geinstalleerd" | "gestopt" | "docker_uit" | "geblokkeerd"
    pub status: String,
    pub version: String,
    pub location: String,
    pub detail: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct ExposureToolsReport {
    pub venv_path: String,
    pub python_found: bool,
    pub python_version: String,
    pub docker_found: bool,
    pub docker_running: bool,
    pub ready_count: usize,
    pub total_count: usize,
    pub tools: Vec<ExposureToolStatus>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct MediaMetadata {
    pub platform: String,
    pub id: String,
    pub title: String,
    pub uploader: String,
    pub channel_url: String,
    pub webpage_url: String,
    /// `None` = niet opgegeven door het platform (nooit verzonnen als 0).
    pub view_count: Option<u64>,
    pub like_count: Option<u64>,
    pub comment_count: Option<u64>,
    pub duration_secs: Option<f64>,
    pub description: String,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct WordTimestamp {
    pub start: f64,
    pub end: f64,
    pub word: String,
}

// --- Paden (gedeeld over workspaces, cross-platform) ---

/// Gedeelde data-map van ARNET (als `paths` een workspace-submap is, gaan we twee lagen omhoog).
pub fn shared_data_dir(paths: &Paths) -> PathBuf {
    match paths.data_dir.parent() {
        Some(parent) if parent.file_name().is_some_and(|n| n == "werkruimtes") => {
            parent.parent().map(Path::to_path_buf).unwrap_or_else(|| paths.data_dir.clone())
        }
        _ => paths.data_dir.clone(),
    }
}

pub fn exposure_venv_dir(paths: &Paths) -> PathBuf {
    let local = paths.data_dir.join("exposure-venv");
    if local.exists() {
        return local;
    }
    shared_data_dir(paths).join("exposure-venv")
}

fn venv_bin_path(venv: &Path, name: &str) -> PathBuf {
    if cfg!(windows) {
        venv.join("Scripts").join(format!("{name}.exe"))
    } else {
        venv.join("bin").join(name)
    }
}

pub fn venv_python_exe(paths: &Paths) -> PathBuf {
    venv_bin_path(&exposure_venv_dir(paths), "python")
}

pub fn venv_pip_exe(paths: &Paths) -> PathBuf {
    venv_bin_path(&exposure_venv_dir(paths), "pip")
}

/// Zoekt een tool eerst in de eigen `exposure-venv` en valt daarna terug op het systeem-PATH.
pub fn resolve_tool_exe(paths: &Paths, name: &str) -> PathBuf {
    let candidate = venv_bin_path(&exposure_venv_dir(paths), name);
    if candidate.is_file() {
        return candidate;
    }
    PathBuf::from(name)
}

// --- Validatie & SSRF-bescherming ---

fn is_loopback_host(host: &str) -> bool {
    let h = host.trim().trim_matches(|c| c == '[' || c == ']').to_ascii_lowercase();
    if h == "localhost" {
        return true;
    }
    h.parse::<IpAddr>().map(|ip| ip.is_loopback()).unwrap_or(false)
}

fn is_private_or_special_host(host: &str) -> bool {
    let h = host.trim().trim_matches(|c| c == '[' || c == ']').to_ascii_lowercase();
    if h.is_empty()
        || h == "localhost"
        || h.ends_with(".local")
        || h.ends_with(".internal")
        || h.ends_with(".localhost")
    {
        return true;
    }
    if let Ok(ip) = h.parse::<IpAddr>() {
        return match ip {
            IpAddr::V4(v4) => {
                v4.is_private()
                    || v4.is_loopback()
                    || v4.is_link_local()
                    || v4.is_broadcast()
                    || v4.is_multicast()
                    || v4.is_unspecified()
                    || v4.octets()[0] == 100 && (64..=127).contains(&v4.octets()[1])
            }
            IpAddr::V6(v6) => {
                v6.is_loopback()
                    || v6.is_unspecified()
                    || v6.is_multicast()
                    || (v6.segments()[0] & 0xfe00) == 0xfc00
                    || (v6.segments()[0] & 0xffc0) == 0xfe80
            }
        };
    }
    false
}

fn extract_host(url: &str) -> Option<String> {
    let after_scheme = url.split_once("://")?.1;
    let authority = after_scheme.split(['/', '?', '#']).next()?;
    if authority.is_empty() || authority.contains('@') {
        return None;
    }
    if authority.starts_with('[') {
        let end = authority.find(']')?;
        Some(authority[1..end].to_string())
    } else {
        Some(authority.split(':').next()?.to_string())
    }
}

/// Controleert of een openbare web-URL veilig is voor `yt-dlp` (alleen `https://`, geen privé-netwerk).
pub fn validate_public_https_url(url: &str) -> Result<String, String> {
    let trimmed = url.trim();
    if trimmed.is_empty() || trimmed.len() > 2048 {
        return Err("Vul een geldige https://-link in".into());
    }
    if trimmed.chars().any(char::is_whitespace) || trimmed.starts_with('-') {
        return Err("De link bevat ongeldige tekens".into());
    }
    if !trimmed.starts_with("https://") {
        return Err("Alleen beveiligde https://-links zijn toegestaan voor media-ophalen".into());
    }
    let host = extract_host(trimmed).ok_or("Kon het webadres niet lezen")?;
    if is_private_or_special_host(&host) || !host.contains('.') {
        return Err("Lokale of privé-netwerkadressen zijn geblokkeerd".into());
    }
    Ok(trimmed.to_string())
}

/// Controleert een adres voor een eigen lokale of beveiligde dienst (SearXNG / Postiz).
pub fn validate_service_url(url: &str) -> Result<String, String> {
    let trimmed = url.trim().trim_end_matches('/');
    if trimmed.is_empty() || trimmed.chars().any(char::is_whitespace) {
        return Err("Ongeldig service-adres".into());
    }
    if trimmed.starts_with("https://") {
        let host = extract_host(trimmed).ok_or("Kon hostnaam niet lezen")?;
        if is_private_or_special_host(&host) && !is_loopback_host(&host) {
            return Err("Privé-LAN-adressen zijn niet toegestaan zonder loopback".into());
        }
        return Ok(trimmed.to_string());
    }
    if trimmed.starts_with("http://") {
        let host = extract_host(trimmed).ok_or("Kon hostnaam niet lezen")?;
        if is_loopback_host(&host) {
            return Ok(trimmed.to_string());
        }
        return Err("HTTP is alleen toegestaan op 127.0.0.1 of localhost; gebruik anders https://".into());
    }
    Err("Gebruik http://127.0.0.1:... of https://...".into())
}

/// Controleert of een lijst met gevraagde venv-pakketten volledig binnen de allowlist valt.
pub fn validate_install_packages(packages: &[String]) -> Result<Vec<&'static str>, String> {
    if packages.is_empty() {
        return Ok(ALLOWED_VENV_PACKAGES.to_vec());
    }
    let mut out = Vec::new();
    for raw in packages {
        let p = raw.trim().to_ascii_lowercase();
        let allowed = ALLOWED_VENV_PACKAGES
            .iter()
            .copied()
            .find(|a| *a == p)
            .ok_or_else(|| {
                format!(
                    "Pakket '{}' staat niet op de goedgekeurde Exposure-lijst ({})",
                    raw.trim(),
                    ALLOWED_VENV_PACKAGES.join(", ")
                )
            })?;
        if !out.contains(&allowed) {
            out.push(allowed);
        }
    }
    Ok(out)
}

// --- Detectie & Gezondheidscontroles ---

fn first_line(bytes: &[u8]) -> String {
    String::from_utf8_lossy(bytes)
        .lines()
        .map(str::trim)
        .find(|l| !l.is_empty())
        .unwrap_or("")
        .chars()
        .take(120)
        .collect()
}

fn probe_version(program: &Path, args: &[&str]) -> Option<String> {
    let mut cmd = proces::stil(program);
    cmd.args(args);
    let out = proces::output_binnen(&mut cmd, PROBE_TIMEOUT).ok()?;
    if !out.status.success() {
        return None;
    }
    let line = first_line(&out.stdout);
    if line.is_empty() {
        Some(first_line(&out.stderr))
    } else {
        Some(line)
    }
}

pub fn find_system_python() -> Option<(String, String)> {
    let candidates: &[(&str, &[&str])] = if cfg!(windows) {
        &[("python", &["--version"]), ("py", &["-3", "--version"]), ("python3", &["--version"])]
    } else {
        &[("python3", &["--version"]), ("python", &["--version"])]
    };
    for (bin, args) in candidates {
        if let Some(ver) = probe_version(Path::new(bin), args) {
            if ver.contains("Python 3.") {
                return Some(((*bin).to_string(), ver));
            }
        }
    }
    None
}

fn docker_state() -> (bool, bool) {
    let found = probe_version(Path::new("docker"), &["--version"]).is_some();
    if !found {
        return (false, false);
    }
    let running = probe_version(Path::new("docker"), &["info", "--format", "{{.ServerVersion}}"]).is_some();
    (true, running)
}

/// Voert een echte HTTP-gezondheidscontrole uit op een lokale of beveiligde service-URL.
pub fn probe_http_service(base_url: &str, health_path: &str) -> Result<bool, String> {
    let clean = validate_service_url(base_url)?;
    let full = format!("{clean}{health_path}");
    let resp = crate::http::agent(Duration::from_secs(3)).get(&full).call();
    match resp {
        Ok(r) => Ok((200..400).contains(&r.status())),
        Err(ureq::Error::Status(code, _)) => Ok((200..400).contains(&code)),
        Err(ureq::Error::Transport(_)) => Ok(false),
    }
}

fn build_status(
    def: &ExposureToolDef,
    status: &str,
    version: String,
    location: String,
    detail: String,
) -> ExposureToolStatus {
    ExposureToolStatus {
        id: def.id.into(),
        name: def.name.into(),
        github_url: def.github_url.into(),
        license: def.license.into(),
        category: def.category.into(),
        purpose: def.purpose.into(),
        install_method: def.install_method.into(),
        approx_mb: def.approx_mb,
        status: status.into(),
        version,
        location,
        detail,
    }
}

/// Controleert alle 8 ondersteunde Exposure-tools eerlijk (echte versies & echte HTTP-checks).
pub fn check_all_tools(paths: &Paths, settings: &Settings, postiz_url_override: Option<&str>) -> ExposureToolsReport {
    let venv = exposure_venv_dir(paths);
    let (python_found, python_version) = match find_system_python() {
        Some((_, v)) => (true, v),
        None => (false, String::new()),
    };
    let (docker_found, docker_running) = docker_state();
    let sp = serverpakket::status(paths);

    let _ = settings;
    let searxng_url = std::env::var("ARNET_SEARXNG_URL")
        .ok()
        .filter(|s| !s.trim().is_empty())
        .unwrap_or_else(|| DEFAULT_SEARXNG_URL.to_string());
    let postiz_url = postiz_url_override
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(ToString::to_string)
        .or_else(|| std::env::var("ARNET_POSTIZ_URL").ok().filter(|s| !s.trim().is_empty()))
        .unwrap_or_else(|| DEFAULT_POSTIZ_URL.to_string());

    let mut tools = Vec::with_capacity(EXPOSURE_TOOLS.len());
    for def in &EXPOSURE_TOOLS {
        let entry = match def.id {
            "ffmpeg" => match probe_version(Path::new("ffmpeg"), &["-version"]) {
                Some(v) => build_status(def, "gereed", v, "PATH (ffmpeg)".into(), "Klaar voor videobewerking en 9:16 clips".into()),
                None => build_status(def, "niet_geinstalleerd", String::new(), String::new(), crate::video::ffmpeg_missing()),
            },
            "yt-dlp" => {
                let exe = resolve_tool_exe(paths, "yt-dlp");
                match probe_version(&exe, &["--version"]) {
                    Some(v) => build_status(def, "gereed", v, exe.display().to_string(), "Klaar voor media- en kanaalmetadata".into()),
                    None => build_status(def, "niet_geinstalleerd", String::new(), String::new(), "Installeer met 1 klik via Exposure-software".into()),
                }
            }
            "auto-editor" => {
                let exe = resolve_tool_exe(paths, "auto-editor");
                match probe_version(&exe, &["--version"]) {
                    Some(v) => build_status(def, "gereed", v, exe.display().to_string(), "Klaar voor automatisch stiltes wegknippen".into()),
                    None => build_status(def, "niet_geinstalleerd", String::new(), String::new(), "Installeer met 1 klik via Exposure-software".into()),
                }
            }
            "faster-whisper" => {
                let py = venv_python_exe(paths);
                let probe = if py.is_file() {
                    probe_version(&py, &["-c", "import faster_whisper; print(faster_whisper.__version__)"])
                        .map(|v| (v, py.display().to_string()))
                } else {
                    None
                };
                match probe {
                    Some((v, loc)) => build_status(def, "gereed", format!("faster-whisper {v}"), loc, "Klaar voor snelle woord-ondertiteling".into()),
                    None => build_status(def, "niet_geinstalleerd", String::new(), String::new(), "Installeer met 1 klik via Exposure-software".into()),
                }
            }
            "searxng" => {
                let ok = probe_http_service(&searxng_url, "/healthz")
                    .unwrap_or(false)
                    || probe_http_service(&searxng_url, "/").unwrap_or(false);
                if ok {
                    build_status(def, "gereed", "actief".into(), searxng_url.clone(), "SearXNG antwoordt en is klaar voor discovery".into())
                } else if docker_found && !docker_running {
                    build_status(def, "docker_uit", String::new(), searxng_url.clone(), "Docker Desktop staat uit. Start Docker Desktop om SearXNG (tools/searxng) te draaien.".into())
                } else {
                    build_status(def, "gestopt", String::new(), searxng_url.clone(), "Start tools/searxng met Docker Compose of vul een eigen SearXNG-adres in bij Instellingen.".into())
                }
            }
            "postiz" => {
                let ok = probe_http_service(&postiz_url, "/").unwrap_or(false);
                if ok {
                    build_status(def, "gereed", "actief".into(), postiz_url.clone(), "Postiz antwoordt en kan gekoppeld worden".into())
                } else if docker_found && !docker_running {
                    build_status(def, "docker_uit", String::new(), postiz_url.clone(), "Optioneel. Start Docker Desktop om Postiz lokaal te draaien.".into())
                } else {
                    build_status(def, "niet_geinstalleerd", String::new(), postiz_url.clone(), "Optioneel naast ARNET's eigen social-koppelingen (start op 127.0.0.1:4007 of vul eigen URL in).".into())
                }
            }
            "n8n" | "listmonk" => {
                let found_sp = sp.services.iter().find(|s| s.service.id == def.id);
                match found_sp {
                    Some(s) if s.state == "draait" => build_status(def, "gereed", "draait".into(), s.service.url.clone(), "Actief via ARNET Server-pakket".into()),
                    Some(s) if s.state == "gestopt" || s.state == "start_op" => build_status(def, "gestopt", s.state.clone(), s.service.url.clone(), "Start via Apps → Server-pakket".into()),
                    _ if docker_found && !docker_running => build_status(def, "docker_uit", String::new(), String::new(), "Start Docker Desktop en beheer via Apps → Server-pakket".into()),
                    _ => build_status(def, "niet_geinstalleerd", String::new(), String::new(), "Te installeren via Apps → Server-pakket".into()),
                }
            }
            _ => build_status(def, "niet_geinstalleerd", String::new(), String::new(), String::new()),
        };
        tools.push(entry);
    }

    let ready_count = tools.iter().filter(|t| t.status == "gereed").count();
    ExposureToolsReport {
        venv_path: venv.display().to_string(),
        python_found,
        python_version,
        docker_found,
        docker_running,
        ready_count,
        total_count: tools.len(),
        tools,
    }
}

// --- Veilige 1-klik installatie in geïsoleerde Python-venv ---

/// Installeert goedgekeurde Exposure-pakketten (`yt-dlp`, `auto-editor`, `faster-whisper`) in `<data_dir>/exposure-venv`.
pub fn install_venv_packages(paths: &Paths, packages: &[String]) -> Result<Vec<String>, String> {
    if emergency_active(paths) {
        return Err("De noodstop staat aan: software installeren is geblokkeerd".into());
    }
    let approved = validate_install_packages(packages)?;
    let (py_bin, _) = find_system_python()
        .ok_or("Python 3 is niet gevonden op deze computer. Installeer eerst Python 3.10+ (python.org).")?;

    let venv = exposure_venv_dir(paths);
    if !venv_python_exe(paths).is_file() {
        if let Some(parent) = venv.parent() {
            std::fs::create_dir_all(parent).map_err(|e| format!("Kon map voor Exposure-venv niet maken: {e}"))?;
        }
        let mut mk = proces::stil(&py_bin);
        if py_bin == "py" {
            mk.arg("-3");
        }
        mk.args(["-m", "venv"]).arg(&venv);
        let out = proces::output_binnen(&mut mk, Duration::from_secs(120))?;
        if !out.status.success() {
            return Err(format!("Kon geïsoleerde Python-omgeving niet aanmaken: {}", first_line(&out.stderr)));
        }
    }

    let pip = venv_pip_exe(paths);
    if !pip.is_file() {
        return Err("pip ontbreekt in de Exposure-venv; verwijder de map en probeer opnieuw".into());
    }
    let mut inst = proces::stil(&pip);
    inst.args(["install", "--upgrade"]);
    for pkg in &approved {
        inst.arg(pkg);
    }
    let out = proces::output_binnen(&mut inst, INSTALL_TIMEOUT)?;
    if !out.status.success() {
        let msg = first_line(&out.stderr);
        return Err(format!("Installatie mislukt: {}", if msg.is_empty() { first_line(&out.stdout) } else { msg }));
    }

    let list: Vec<String> = approved.iter().map(|s| (*s).to_string()).collect();
    append_log(
        paths,
        "gebruiker",
        "Exposure-software geïnstalleerd",
        &format!("pakketten: {} in {}", list.join(", "), venv.display()),
    )?;
    Ok(list)
}

/// Start of herstart een lokale SearXNG-container uitsluitend gebonden op `127.0.0.1:8888`.
/// Veilig: vaste Docker-argumenten zonder shell, nooit gebonden op `0.0.0.0`, en geblokkeerd bij noodstop.
pub fn start_searxng_docker(paths: &Paths) -> Result<String, String> {
    if emergency_active(paths) {
        return Err("De noodstop staat aan: SearXNG starten is geblokkeerd".into());
    }
    let (docker_found, docker_running) = docker_state();
    if !docker_found {
        return Err("Docker is niet geïnstalleerd op deze computer. Installeer Docker Desktop om SearXNG lokaal te draaien.".into());
    }
    if !docker_running {
        return Err("Docker Desktop draait nog niet. Start eerst Docker Desktop en probeer daarna opnieuw.".into());
    }
    if probe_http_service(DEFAULT_SEARXNG_URL, "/").unwrap_or(false) {
        return Ok("SearXNG draait al op http://127.0.0.1:8888 en is direct klaar voor discovery.".into());
    }

    // Probeer eerst een bestaande container te herstarten
    let mut start = proces::stil("docker");
    start.args(["start", "arnet-searxng"]);
    if let Ok(out) = proces::output_binnen(&mut start, Duration::from_secs(20)) {
        if out.status.success() {
            append_log(paths, "gebruiker", "SearXNG gestart (Docker)", "container arnet-searxng op 127.0.0.1:8888")?;
            return Ok("Bestaande SearXNG-container gestart op http://127.0.0.1:8888.".into());
        }
    }

    // Anders een nieuwe lokale container aanmaken (alleen localhost 127.0.0.1:8888)
    let mut run = proces::stil("docker");
    run.args([
        "run",
        "-d",
        "--name",
        "arnet-searxng",
        "--restart",
        "unless-stopped",
        "-p",
        "127.0.0.1:8888:8080",
        "-e",
        "SEARXNG_BASE_URL=http://127.0.0.1:8888/",
        "searxng/searxng:latest",
    ]);
    let out = proces::output_binnen(&mut run, Duration::from_secs(180))
        .map_err(|e| format!("Kon Docker niet uitvoeren: {e}"))?;
    if !out.status.success() {
        let msg = first_line(&out.stderr);
        return Err(format!("SearXNG starten mislukt: {}", if msg.is_empty() { first_line(&out.stdout) } else { msg }));
    }
    append_log(paths, "gebruiker", "SearXNG geïnstalleerd & gestart (Docker)", "arnet-searxng op 127.0.0.1:8888")?;
    Ok("SearXNG is lokaal gestart op http://127.0.0.1:8888. Wacht enkele seconden en klik op Opnieuw controleren.".into())
}

/// Maakt lokale `.srt`-ondertitels met `faster-whisper` uit `exposure-venv` (voor 9:16 promo-clips).
pub fn transcribe_to_srt_faster_whisper(
    paths: &Paths,
    media_path: &Path,
    output_srt: &Path,
    language: &str,
) -> Result<usize, String> {
    if emergency_active(paths) {
        return Err("De noodstop staat aan: ondertitels genereren is geblokkeerd".into());
    }
    let py = venv_python_exe(paths);
    if !py.is_file() {
        return Err("faster-whisper venv ontbreekt; installeer het basispakket onder Exposure → Software & Tools".into());
    }
    if !media_path.is_file() {
        return Err("Mediabestand voor ondertitels niet gevonden".into());
    }
    let lang = if language.eq_ignore_ascii_case("en") { "en" } else { "nl" };
    let script = r#"
import sys
from faster_whisper import WhisperModel
src, dst, lang = sys.argv[1], sys.argv[2], sys.argv[3]
model = WhisperModel("tiny", device="cpu", compute_type="int8")
segments, _ = model.transcribe(src, language=lang, vad_filter=True)
def fmt(t):
    h = int(t // 3600); m = int((t % 3600) // 60); s = int(t % 60); ms = int((t - int(t)) * 1000)
    return f"{h:02d}:{m:02d}:{s:02d},{ms:03d}"
count = 0
with open(dst, "w", encoding="utf-8") as f:
    for seg in segments:
        txt = (seg.text or "").strip()
        if not txt:
            continue
        count += 1
        f.write(f"{count}\n{fmt(seg.start)} --> {fmt(seg.end)}\n{txt}\n\n")
print(count)
"#;
    let mut cmd = proces::stil(&py);
    cmd.args(["-c", script])
        .arg(media_path)
        .arg(output_srt)
        .arg(lang);
    let out = proces::output_binnen(&mut cmd, Duration::from_secs(180))
        .map_err(|e| format!("faster-whisper kon niet draaien: {e}"))?;
    if !out.status.success() {
        return Err(format!("faster-whisper fout: {}", first_line(&out.stderr)));
    }
    let n = String::from_utf8_lossy(&out.stdout).trim().parse::<usize>().unwrap_or(0);
    Ok(n)
}

// --- Echte hulpprogramma's voor Discovery, Clipping & Verificatie ---

/// Parset een `yt-dlp --dump-single-json` antwoord zonder ooit ontbrekende cijfers te verzinnen.
pub fn parse_ytdlp_metadata(raw_json: &str) -> Result<MediaMetadata, String> {
    let v: Value = serde_json::from_str(raw_json).map_err(|_| "yt-dlp gaf geen geldige JSON-metadata terug")?;
    let extractor = v["extractor_key"]
        .as_str()
        .or_else(|| v["extractor"].as_str())
        .unwrap_or("onbekend")
        .to_ascii_lowercase();
    let platform = if extractor.contains("youtube") {
        "youtube"
    } else if extractor.contains("tiktok") {
        "tiktok"
    } else if extractor.contains("instagram") {
        "instagram"
    } else if extractor.contains("twitter") || extractor == "x" {
        "x"
    } else if extractor.contains("reddit") {
        "reddit"
    } else if extractor.contains("snapchat") {
        "snapchat"
    } else {
        "overig"
    };

    Ok(MediaMetadata {
        platform: platform.into(),
        id: v["id"].as_str().unwrap_or("").into(),
        title: v["title"].as_str().unwrap_or("").chars().take(240).collect(),
        uploader: v["uploader"]
            .as_str()
            .or_else(|| v["channel"].as_str())
            .or_else(|| v["uploader_id"].as_str())
            .unwrap_or("")
            .chars()
            .take(160)
            .collect(),
        channel_url: v["channel_url"]
            .as_str()
            .or_else(|| v["uploader_url"].as_str())
            .unwrap_or("")
            .into(),
        webpage_url: v["webpage_url"].as_str().unwrap_or("").into(),
        view_count: v["view_count"].as_u64(),
        like_count: v["like_count"].as_u64(),
        comment_count: v["comment_count"].as_u64(),
        duration_secs: v["duration"].as_f64(),
        description: v["description"].as_str().unwrap_or("").chars().take(1200).collect(),
    })
}

/// Haalt openbare media- en weergavemetadata op met `yt-dlp` (zonder het bestand te downloaden).
pub fn fetch_media_metadata(paths: &Paths, url: &str) -> Result<MediaMetadata, String> {
    if emergency_active(paths) {
        return Err("De noodstop staat aan: media-metadata ophalen geblokkeerd".into());
    }
    let safe_url = validate_public_https_url(url)?;
    let exe = resolve_tool_exe(paths, "yt-dlp");
    let mut cmd = proces::stil(&exe);
    cmd.args(["--dump-single-json", "--no-playlist", "--no-download", "--no-warnings", "--", &safe_url]);
    let out = proces::output_binnen(&mut cmd, MEDIA_TIMEOUT)
        .map_err(|e| format!("yt-dlp kon niet draaien (is yt-dlp geïnstalleerd?): {e}"))?;
    if !out.status.success() {
        let err_line = first_line(&out.stderr);
        return Err(format!("yt-dlp kon de link niet uitlezen: {err_line}"));
    }
    parse_ytdlp_metadata(&String::from_utf8_lossy(&out.stdout))
}

/// Knipt stiltes en dode momenten automatisch uit een lokale video met `auto-editor`.
pub fn auto_edit_video(paths: &Paths, input: &Path, output: &Path, margin_secs: f32) -> Result<PathBuf, String> {
    if emergency_active(paths) {
        return Err("De noodstop staat aan: videobewerking geblokkeerd".into());
    }
    if !input.is_file() {
        return Err("Invoerbestand voor auto-editor niet gevonden".into());
    }
    let ext = input.extension().and_then(|e| e.to_str()).unwrap_or("").to_ascii_lowercase();
    if !crate::video::VIDEO_EXTENSIONS.contains(&ext.as_str()) {
        return Err("Alleen gangbare videobestanden (mp4, mov, mkv, webm, avi, m4v) worden ondersteund".into());
    }
    let margin = margin_secs.clamp(0.05, 1.5);
    let exe = resolve_tool_exe(paths, "auto-editor");
    let mut cmd = proces::stil(&exe);
    cmd.arg(input)
        .args(["--margin", &format!("{margin:.2}s"), "--no-open", "--output"])
        .arg(output);
    let out = proces::output_binnen(&mut cmd, EDIT_TIMEOUT)
        .map_err(|e| format!("auto-editor kon niet draaien: {e}"))?;
    if !out.status.success() {
        return Err(format!("auto-editor gaf een fout: {}", first_line(&out.stderr)));
    }
    if !output.is_file() {
        return Err("auto-editor is gestopt zonder uitvoerbestand te maken".into());
    }
    append_log(
        paths,
        "video",
        "Video strak geknipt (auto-editor)",
        &format!("{} -> {}", input.display(), output.display()),
    )?;
    Ok(output.to_path_buf())
}

/// Transcribeert lokale spraak naar woord-tijdstempels via `faster-whisper` in de geïsoleerde venv.
pub fn transcribe_words(paths: &Paths, media: &Path, language: &str) -> Result<Vec<WordTimestamp>, String> {
    if emergency_active(paths) {
        return Err("De noodstop staat aan: spraaktranscriptie geblokkeerd".into());
    }
    if !media.is_file() {
        return Err("Mediabestand voor transcriptie niet gevonden".into());
    }
    let lang = language.trim().to_ascii_lowercase();
    if !["nl", "en", "de", "fr", "es", "auto"].contains(&lang.as_str()) {
        return Err("Kies een ondersteunde taalcode (nl, en, de, fr, es of auto)".into());
    }
    let py = venv_python_exe(paths);
    if !py.is_file() {
        return Err("faster-whisper staat nog niet in de Exposure-venv; installeer eerst de Exposure-tools".into());
    }
    const SCRIPT: &str = r#"
import json, sys
from faster_whisper import WhisperModel
path, lang = sys.argv[1], sys.argv[2]
model = WhisperModel("small", device="auto", compute_type="int8")
kw = {"word_timestamps": True}
if lang != "auto":
    kw["language"] = lang
segments, _ = model.transcribe(path, **kw)
words = []
for seg in segments:
    for w in (seg.words or []):
        words.append({"start": round(float(w.start), 3), "end": round(float(w.end), 3), "word": w.word.strip()})
print(json.dumps(words, ensure_ascii=False))
"#;
    let mut cmd = proces::stil(&py);
    cmd.args(["-c", SCRIPT]).arg(media).arg(&lang);
    let out = proces::output_binnen(&mut cmd, EDIT_TIMEOUT)
        .map_err(|e| format!("faster-whisper kon niet starten: {e}"))?;
    if !out.status.success() {
        return Err(format!("faster-whisper gaf een fout: {}", first_line(&out.stderr)));
    }
    serde_json::from_slice(&out.stdout).map_err(|_| "faster-whisper gaf ongeldige JSON terug".into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::set_emergency_stop;
    use std::io::{Read, Write};
    use std::net::TcpListener;

    fn temp_paths() -> (tempfile::TempDir, Paths) {
        let dir = tempfile::tempdir().unwrap();
        let paths = Paths { config_dir: dir.path().join("config"), data_dir: dir.path().join("data") };
        std::fs::create_dir_all(&paths.config_dir).unwrap();
        std::fs::create_dir_all(&paths.data_dir).unwrap();
        (dir, paths)
    }

    #[test]
    fn catalogus_bevat_alle_goedgekeurde_tools_en_licenties() {
        assert_eq!(EXPOSURE_TOOLS.len(), 8);
        for id in ["ffmpeg", "yt-dlp", "auto-editor", "faster-whisper", "searxng", "postiz", "n8n", "listmonk"] {
            let t = EXPOSURE_TOOLS.iter().find(|t| t.id == id).expect(id);
            assert!(t.github_url.starts_with("https://github.com/"));
            assert!(!t.license.is_empty());
        }
    }

    #[test]
    fn pakket_allowlist_blokkeert_onbekende_pakketten_en_vlaggen() {
        assert_eq!(
            validate_install_packages(&["yt-dlp".into(), "auto-editor".into()]).unwrap(),
            vec!["yt-dlp", "auto-editor"]
        );
        assert_eq!(validate_install_packages(&[]).unwrap(), ALLOWED_VENV_PACKAGES.to_vec());
        assert!(validate_install_packages(&["requests".into()]).is_err());
        assert!(validate_install_packages(&["--index-url=http://evil".into()]).is_err());
    }

    #[test]
    fn ssrf_controle_voor_publieke_links_en_lokale_services() {
        assert!(validate_public_https_url("https://www.youtube.com/watch?v=dQw4w9WgXcQ").is_ok());
        assert!(validate_public_https_url("https://www.tiktok.com/@clipper/video/123456").is_ok());
        for bad in [
            "http://www.youtube.com/watch?v=1",
            "file:///etc/passwd",
            "https://127.0.0.1/secret",
            "https://localhost/admin",
            "https://169.254.169.254/latest/meta-data",
            "https://192.168.1.10/video.mp4",
            "https://10.0.0.1/video.mp4",
            "-o evil.sh",
        ] {
            assert!(validate_public_https_url(bad).is_err(), "had geblokkeerd moeten zijn: {bad}");
        }

        assert!(validate_service_url("http://127.0.0.1:8888").is_ok());
        assert!(validate_service_url("http://localhost:4007").is_ok());
        assert!(validate_service_url("https://postiz.mijnbedrijf.nl").is_ok());
        assert!(validate_service_url("http://postiz.mijnbedrijf.nl").is_err());
        assert!(validate_service_url("http://192.168.1.5:8888").is_err());
    }

    #[test]
    fn ytdlp_parser_verzint_geen_ontbrekende_cijfers() {
        let json = r#"{
            "extractor_key": "TikTok",
            "id": "7412345",
            "title": "Test Promo Clip",
            "uploader": "ClipMasterNL",
            "uploader_url": "https://www.tiktok.com/@clipmasternl",
            "webpage_url": "https://www.tiktok.com/@clipmasternl/video/7412345",
            "view_count": 48200,
            "duration": 29.5
        }"#;
        let meta = parse_ytdlp_metadata(json).unwrap();
        assert_eq!(meta.platform, "tiktok");
        assert_eq!(meta.view_count, Some(48_200));
        assert_eq!(meta.like_count, None);
        assert_eq!(meta.comment_count, None);

        let minimal = r#"{"extractor": "youtube", "id": "abc", "title": "Zonder views"}"#;
        let meta2 = parse_ytdlp_metadata(minimal).unwrap();
        assert_eq!(meta2.platform, "youtube");
        assert_eq!(meta2.view_count, None);
    }

    #[test]
    fn http_healthcheck_tegen_lokale_testserver() {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let handle = std::thread::spawn(move || {
            if let Ok((mut stream, _)) = listener.accept() {
                let mut buf = [0u8; 512];
                let _ = stream.read(&mut buf);
                let _ = stream.write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nOK");
            }
        });
        let ok = probe_http_service(&format!("http://127.0.0.1:{port}"), "/healthz").unwrap();
        handle.join().unwrap();
        assert!(ok);

        // Ongebruikte poort → eerlijk false
        let dead = TcpListener::bind("127.0.0.1:0").unwrap();
        let dead_port = dead.local_addr().unwrap().port();
        drop(dead);
        assert!(!probe_http_service(&format!("http://127.0.0.1:{dead_port}"), "/healthz").unwrap());
    }

    #[test]
    fn noodstop_blokkeert_installatie_en_uitvoering() {
        let (_dir, paths) = temp_paths();
        set_emergency_stop(&paths, true, "test").unwrap();
        assert!(install_venv_packages(&paths, &["yt-dlp".into()]).unwrap_err().contains("noodstop"));
        assert!(fetch_media_metadata(&paths, "https://www.youtube.com/watch?v=1").unwrap_err().contains("noodstop"));
        assert!(auto_edit_video(&paths, Path::new("a.mp4"), Path::new("b.mp4"), 0.2).unwrap_err().contains("noodstop"));
        assert!(transcribe_words(&paths, Path::new("a.mp4"), "nl").unwrap_err().contains("noodstop"));
    }

    #[test]
    fn gedeelde_data_map_werkt_vanuit_workspace() {
        let paths = Paths {
            config_dir: PathBuf::from("/tmp/arnet/config/werkruimtes/winkel2"),
            data_dir: PathBuf::from("/tmp/arnet/data/werkruimtes/winkel2"),
        };
        assert_eq!(shared_data_dir(&paths), PathBuf::from("/tmp/arnet/data"));
    }
}
