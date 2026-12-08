//! Creative Studio (B65): de lokale AI-motor. Herkent de hardware, kiest de juiste versie van
//! stable-diffusion.cpp (MIT-licentie; één programma, geen Python) en installeert die alleen na
//! akkoord van de gebruiker.
//!
//! - Hardware: besturingssysteem, videokaart(en) met geheugen, werkgeheugen en vrije schijfruimte.
//!   Wat niet te meten is, blijft `None` ("onbekend"), nooit 0.
//! - Motor: een vaste, door ARNET geteste release (`ENGINE_TAG`) van leejet/stable-diffusion.cpp. Het pakket moet een
//!   sha256 (`digest`) van GitHub hebben; na het downloaden wordt die gecontroleerd, anders wordt
//!   er niets geïnstalleerd.
//! - Downloads (ook modellen, zie studio_models.rs): met voortgang, hervatten na onderbreking,
//!   annuleren en sha256-controle. Een half bestand heet `.part` en wordt nooit gebruikt.

use crate::store::Paths;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

pub const ENGINE_REPO: &str = "leejet/stable-diffusion.cpp";
pub const ENGINE_LICENSE: &str = "MIT";
/// Vaste, door ARNET geteste versie van de motor (keuze founder 30-10, "A met vaste versie"): niet
/// automatisch de nieuwste, want die verandert soms per dag en kan andere eisen hebben (bijv. een
/// nieuwere macOS). Een nieuwe versie gaat pas hierin na de workflow "Echt testen".
pub const ENGINE_TAG: &str = "master-1028-37bc88b";
const RELEASE_API: &str = "https://api.github.com/repos/leejet/stable-diffusion.cpp/releases/tags/";

// ---------------------------------------------------------------- hardware

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct Gpu {
    pub name: String,
    /// nvidia, amd, intel, apple of anders
    pub vendor: String,
    /// Videogeheugen in MB; None = onbekend.
    pub vram_mb: Option<u64>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct Hardware {
    pub os: String,
    pub arch: String,
    pub gpus: Vec<Gpu>,
    pub ram_mb: Option<u64>,
    pub free_disk_mb: Option<u64>,
    /// Apple Silicon: videokaart en werkgeheugen delen hetzelfde geheugen.
    pub unified_memory: bool,
}

/// Prestatieklasse voor de kwaliteitsvoorinstellingen.
#[derive(Clone, Copy, Debug, Serialize, PartialEq, Eq, PartialOrd, Ord)]
#[serde(rename_all = "snake_case")]
pub enum Tier {
    /// Geen bruikbare videokaart: alleen de processor (traag).
    Processor,
    /// Tot ±6 GB videogeheugen.
    Laag,
    /// ±6–12 GB.
    Midden,
    /// 12 GB of meer.
    Hoog,
}

fn vendor_of(name: &str) -> String {
    let n = name.to_lowercase();
    if n.contains("nvidia") || n.contains("geforce") || n.contains("quadro") || n.contains("rtx") || n.contains("tesla") {
        "nvidia"
    } else if n.contains("amd") || n.contains("radeon") || n.contains("advanced micro devices") {
        "amd"
    } else if n.contains("intel") {
        "intel"
    } else if n.contains("apple") {
        "apple"
    } else {
        "anders"
    }
    .into()
}

/// `nvidia-smi --query-gpu=name,memory.total --format=csv,noheader,nounits`
pub fn parse_nvidia_smi(out: &str) -> Vec<Gpu> {
    out.lines()
        .filter_map(|l| {
            let (name, mem) = l.rsplit_once(',')?;
            let name = name.trim();
            (!name.is_empty()).then(|| Gpu { name: name.into(), vendor: "nvidia".into(), vram_mb: mem.trim().parse().ok() })
        })
        .collect()
}

/// `system_profiler SPDisplaysDataType -json` (macOS).
pub fn parse_macos_displays(json: &str) -> Vec<Gpu> {
    let Ok(v) = serde_json::from_str::<serde_json::Value>(json) else { return Vec::new() };
    v["SPDisplaysDataType"]
        .as_array()
        .map(|a| {
            a.iter()
                .filter_map(|g| {
                    let name = g["sppci_model"].as_str().or_else(|| g["_name"].as_str())?.to_string();
                    let vram = g["spdisplays_vram"].as_str().or_else(|| g["spdisplays_vram_shared"].as_str()).and_then(parse_size_mb);
                    Some(Gpu { vendor: vendor_of(&name), name, vram_mb: vram })
                })
                .collect()
        })
        .unwrap_or_default()
}

/// "8 GB", "1536 MB" → MB.
fn parse_size_mb(s: &str) -> Option<u64> {
    let mut it = s.split_whitespace();
    let n: f64 = it.next()?.replace(',', ".").parse().ok()?;
    match it.next()?.to_ascii_uppercase().as_str() {
        "GB" => Some((n * 1024.0) as u64),
        "MB" => Some(n as u64),
        _ => None,
    }
}

/// PowerShell `Get-CimInstance Win32_VideoController | Select-Object Name,AdapterRAM | ConvertTo-Json`.
/// AdapterRAM is bij grote kaarten afgekapt op 4 GB; bij NVIDIA geldt nvidia-smi.
pub fn parse_windows_video(json: &str) -> Vec<Gpu> {
    let Ok(v) = serde_json::from_str::<serde_json::Value>(json) else { return Vec::new() };
    let list = if v.is_array() { v.as_array().cloned().unwrap_or_default() } else { vec![v] };
    list.iter()
        .filter_map(|g| {
            let name = g["Name"].as_str()?.trim().to_string();
            let ram = g["AdapterRAM"].as_u64().filter(|r| *r > 0).map(|r| r / (1024 * 1024));
            // Afgekapt (4095 MB) = onbekend boven 4 GB: liever onbekend dan te laag.
            let ram = ram.filter(|r| *r < 4095);
            Some(Gpu { vendor: vendor_of(&name), name, vram_mb: ram })
        })
        .filter(|g| !g.name.to_lowercase().contains("basic display") && !g.name.to_lowercase().contains("remote"))
        .collect()
}

/// `lspci -mm` (Linux): regels met VGA/3D/Display.
pub fn parse_lspci(out: &str) -> Vec<Gpu> {
    out.lines()
        .filter(|l| l.contains("VGA") || l.contains("3D controller") || l.contains("Display controller"))
        .filter_map(|l| {
            let parts: Vec<&str> = l.split('"').filter(|p| !p.trim().is_empty()).collect();
            // slot, klasse, fabrikant, apparaat, …
            let vendor = parts.get(2)?.trim();
            let device = parts.get(3).map(|d| d.trim()).unwrap_or("");
            let name = format!("{vendor} {device}").trim().to_string();
            Some(Gpu { vendor: vendor_of(&name), name, vram_mb: None })
        })
        .collect()
}

/// `/proc/meminfo` → MB.
pub fn parse_meminfo(text: &str) -> Option<u64> {
    text.lines().find(|l| l.starts_with("MemTotal:"))?.split_whitespace().nth(1)?.parse::<u64>().ok().map(|kb| kb / 1024)
}

/// `df -Pk <map>` → vrije MB.
pub fn parse_df(text: &str) -> Option<u64> {
    text.lines().nth(1)?.split_whitespace().nth(3)?.parse::<u64>().ok().map(|kb| kb / 1024)
}

/// Draait een hulpprogramma kort en zonder zichtbaar venster; None als het niet bestaat of faalt.
fn probe(program: &str, args: &[&str]) -> Option<String> {
    // PowerShell start op Windows soms traag (eerste keer, virusscanner).
    let secs = if program == "powershell" { 20 } else { 8 };
    match probe_output(program, args, Duration::from_secs(secs)) {
        Proef::Klaar(true, out) => Some(out),
        _ => None,
    }
}

/// Uitkomst van een hulpprogramma. "Bestaat niet" en "antwoordt niet" zijn voor een videokaart iets heel anders.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum Proef {
    Ontbreekt,
    GeenAntwoord,
    /// (gelukt, uitvoer); ook met een foutcode kan de uitvoer iets zeggen.
    Klaar(bool, String),
}

pub(crate) fn probe_output(program: &str, args: &[&str], max: Duration) -> Proef {
    let mut cmd = Command::new(program);
    cmd.args(args).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null());
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000);
    }
    let mut child = match cmd.spawn() {
        Ok(c) => c,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Proef::Ontbreekt,
        Err(_) => return Proef::GeenAntwoord,
    };
    let end = Instant::now() + max;
    loop {
        match child.try_wait() {
            Ok(Some(_)) => break,
            Ok(None) if Instant::now() < end => std::thread::sleep(Duration::from_millis(25)),
            _ => {
                let _ = child.kill();
                // Een programma dat in een kapot stuurprogramma hangt, stopt soms ook na `kill` niet: hier niet op wachten.
                let _ = std::thread::Builder::new().spawn(move || child.wait());
                return Proef::GeenAntwoord;
            }
        }
    }
    match child.wait_with_output() {
        Ok(out) => Proef::Klaar(out.status.success(), String::from_utf8_lossy(&out.stdout).into_owned()),
        Err(_) => Proef::GeenAntwoord,
    }
}

/// Meet de hardware van deze computer (een paar seconden).
pub fn detect(storage: &Path) -> Hardware {
    let os = std::env::consts::OS.to_string();
    let arch = std::env::consts::ARCH.to_string();
    let mut gpus = probe("nvidia-smi", &["--query-gpu=name,memory.total", "--format=csv,noheader,nounits"]).map(|o| parse_nvidia_smi(&o)).unwrap_or_default();
    let mut unified = false;
    let ram_mb = match os.as_str() {
        "macos" => {
            if gpus.is_empty() {
                gpus = probe("system_profiler", &["SPDisplaysDataType", "-json"]).map(|o| parse_macos_displays(&o)).unwrap_or_default();
            }
            unified = arch == "aarch64";
            probe("sysctl", &["-n", "hw.memsize"]).and_then(|s| s.trim().parse::<u64>().ok()).map(|b| b / (1024 * 1024))
        }
        "windows" => {
            let ram = windows_ram_mb();
            let others = probe("powershell", &["-NoProfile", "-Command", "Get-CimInstance Win32_VideoController | Select-Object Name,AdapterRAM | ConvertTo-Json"])
                .map(|o| parse_windows_video(&o))
                .unwrap_or_default();
            for g in others {
                if !(g.vendor == "nvidia" && gpus.iter().any(|n| n.vendor == "nvidia")) {
                    gpus.push(g);
                }
            }
            ram
        }
        _ => {
            let others = probe("lspci", &["-mm"]).map(|o| parse_lspci(&o)).unwrap_or_default();
            for g in others {
                if !(g.vendor == "nvidia" && gpus.iter().any(|n| n.vendor == "nvidia")) {
                    gpus.push(g);
                }
            }
            std::fs::read_to_string("/proc/meminfo").ok().and_then(|t| parse_meminfo(&t))
        }
    };
    Hardware { os, arch, gpus, ram_mb, free_disk_mb: free_disk(storage), unified_memory: unified }
}

/// Uitgebreid hardware-overzicht voor ARIA en agents (bouwt op `detect`, zonder tweede detector).
#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct HardwareReport {
    pub os: String,
    pub arch: String,
    pub cpu_name: Option<String>,
    pub cpu_cores: usize,
    pub gpus: Vec<Gpu>,
    pub ram_mb: Option<u64>,
    pub free_disk_mb: Option<u64>,
    pub unified_memory: bool,
    pub usable_vram_mb: Option<u64>,
    pub tier: Tier,
    pub summary: String,
}

/// Eerste `model name` uit `/proc/cpuinfo` (Linux).
pub fn parse_cpuinfo(text: &str) -> Option<String> {
    text.lines().find_map(|l| {
        let (k, v) = l.split_once(':')?;
        let key = k.trim().to_ascii_lowercase();
        if key == "model name" || key == "hardware" {
            let val = v.trim();
            (!val.is_empty()).then(|| val.to_string())
        } else {
            None
        }
    })
}

fn detect_cpu_name(os: &str) -> Option<String> {
    match os {
        "macos" => probe("sysctl", &["-n", "machdep.cpu.brand_string"]).map(|s| s.trim().to_string()).filter(|s| !s.is_empty()),
        "windows" => probe("powershell", &["-NoProfile", "-Command", "(Get-CimInstance Win32_Processor | Select-Object -First 1 -ExpandProperty Name)"])
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty()),
        _ => std::fs::read_to_string("/proc/cpuinfo").ok().and_then(|t| parse_cpuinfo(&t)),
    }
}

fn format_gb(mb: Option<u64>) -> String {
    match mb {
        Some(m) if m >= 1024 => format!("{:.1} GB", m as f64 / 1024.0),
        Some(m) => format!("{m} MB"),
        None => "onbekend".into(),
    }
}

/// Bouwt een leesbaar overzicht uit gemeten hardware (deterministisch, ook in tests zonder echte probes).
pub fn build_report(hw: Hardware, cpu_name: Option<String>, cpu_cores: usize) -> HardwareReport {
    let t = tier(&hw);
    let vram = usable_vram(&hw);
    let os_label = match hw.os.as_str() {
        "windows" => "Windows",
        "macos" => "macOS",
        "linux" => "Linux",
        other => other,
    };
    let cpu_line = match (&cpu_name, cpu_cores) {
        (Some(name), c) if c > 0 => format!("{name} ({c} rekenkernen)"),
        (Some(name), _) => name.clone(),
        (None, c) if c > 0 => format!("{c} rekenkernen (type onbekend)"),
        _ => "onbekend".into(),
    };
    let gpu_line = if hw.gpus.is_empty() {
        "geen aparte videokaart gevonden".into()
    } else {
        hw.gpus
            .iter()
            .map(|g| match g.vram_mb {
                Some(v) => format!("{} ({})", g.name, format_gb(Some(v))),
                None if hw.unified_memory => format!("{} (gedeeld geheugen)", g.name),
                None => g.name.clone(),
            })
            .collect::<Vec<_>>()
            .join(", ")
    };
    let tier_note = match t {
        Tier::Hoog => "geschikt voor zware lokale AI-modellen en beeld/video",
        Tier::Midden => "geschikt voor middelgrote lokale AI-modellen",
        Tier::Laag => "geschikt voor lichte lokale AI-modellen",
        Tier::Processor => "alleen processor (lokale AI werkt, maar traag bij grotere modellen)",
    };
    let summary = format!(
        "Systeem: {os_label} ({})\nProcessor: {cpu_line}\nWerkgeheugen (RAM): {}\nVideokaart (GPU): {gpu_line}\nVrije schijfruimte: {}\nAI-klasse: {tier_note}",
        hw.arch,
        format_gb(hw.ram_mb),
        format_gb(hw.free_disk_mb),
    );
    HardwareReport {
        os: hw.os,
        arch: hw.arch,
        cpu_name,
        cpu_cores,
        gpus: hw.gpus,
        ram_mb: hw.ram_mb,
        free_disk_mb: hw.free_disk_mb,
        unified_memory: hw.unified_memory,
        usable_vram_mb: vram,
        tier: t,
        summary,
    }
}

/// Meet hardware + processor en geeft het rapport voor ARIA en de takenmotor.
pub fn detect_report(storage: &Path) -> HardwareReport {
    let hw = detect(storage);
    let cpu_cores = std::thread::available_parallelism().map(|n| n.get()).unwrap_or(0);
    let cpu_name = detect_cpu_name(&hw.os);
    build_report(hw, cpu_name, cpu_cores)
}

/// Vrije schijfruimte op de plek waar modellen komen.
pub fn free_disk(path: &Path) -> Option<u64> {
    let mut p = path.to_path_buf();
    while !p.exists() {
        p = p.parent()?.to_path_buf();
    }
    if cfg!(windows) {
        windows_free_disk_mb(&p)
    } else {
        probe("df", &["-Pk", &p.to_string_lossy()]).and_then(|t| parse_df(&t))
    }
}

// Werkgeheugen en vrije ruimte op Windows rechtstreeks bij het systeem opvragen: PowerShell bleek
// op een echte Windows-computer te traag (B66, beide "onbekend").
#[cfg(windows)]
pub(crate) fn ram_total_free_mb() -> Option<(u64, u64)> {
    use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
    // SAFETY: MEMORYSTATUSEX is een gewone C-struct; dwLength moet vooraf gezet zijn.
    let mut m: MEMORYSTATUSEX = unsafe { std::mem::zeroed() };
    m.dwLength = std::mem::size_of::<MEMORYSTATUSEX>() as u32;
    (unsafe { GlobalMemoryStatusEx(&mut m) } != 0).then_some((m.ullTotalPhys / (1024 * 1024), m.ullAvailPhys / (1024 * 1024)))
}

/// (totaal, vrij) werkgeheugen in MB. Vrij = wat programma's nog kunnen krijgen, dus inclusief schijfcache.
#[cfg(not(windows))]
pub(crate) fn ram_total_free_mb() -> Option<(u64, u64)> {
    if cfg!(target_os = "macos") {
        let total = probe("sysctl", &["-n", "hw.memsize"])?.trim().parse::<u64>().ok()? / (1024 * 1024);
        return Some((total, parse_vm_stat(&probe("vm_stat", &[])?)?));
    }
    let t = std::fs::read_to_string("/proc/meminfo").ok()?;
    Some((parse_meminfo(&t)?, parse_meminfo_available(&t)?))
}

/// `vm_stat` (macOS) → vrije MB: vrije, inactieve en speculatieve pagina's.
#[cfg(any(not(windows), test))]
fn parse_vm_stat(text: &str) -> Option<u64> {
    let page: u64 = text.split("page size of ").nth(1)?.split_whitespace().next()?.parse().ok()?;
    let pages = |key: &str| text.lines().find_map(|l| l.strip_prefix(key)?.trim().trim_end_matches('.').parse::<u64>().ok());
    Some((pages("Pages free:")? + pages("Pages inactive:")? + pages("Pages speculative:").unwrap_or(0)) * page / (1024 * 1024))
}

/// `/proc/meminfo` → MB die programma's nog kunnen krijgen (`MemAvailable`).
#[cfg(any(not(windows), test))]
fn parse_meminfo_available(text: &str) -> Option<u64> {
    text.lines().find(|l| l.starts_with("MemAvailable:"))?.split_whitespace().nth(1)?.parse::<u64>().ok().map(|kb| kb / 1024)
}

fn windows_ram_mb() -> Option<u64> {
    if cfg!(windows) { ram_total_free_mb().map(|r| r.0) } else { None }
}

#[cfg(windows)]
fn windows_free_disk_mb(path: &Path) -> Option<u64> {
    use std::os::windows::ffi::OsStrExt;
    use windows_sys::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;
    let wide: Vec<u16> = path.as_os_str().encode_wide().chain(Some(0)).collect();
    let mut free = 0u64;
    // SAFETY: nul-afgesloten pad; de andere uitvoerwaarden mogen leeg zijn.
    (unsafe { GetDiskFreeSpaceExW(wide.as_ptr(), &mut free, std::ptr::null_mut(), std::ptr::null_mut()) } != 0).then_some(free / (1024 * 1024))
}

#[cfg(not(windows))]
fn windows_free_disk_mb(_path: &Path) -> Option<u64> {
    None
}

/// Bruikbaar videogeheugen in MB: de grootste kaart; bij Apple Silicon ±65% van het werkgeheugen.
pub fn usable_vram(hw: &Hardware) -> Option<u64> {
    if hw.unified_memory {
        return hw.ram_mb.map(|r| r * 65 / 100);
    }
    hw.gpus.iter().filter(|g| g.vendor != "anders").filter_map(|g| g.vram_mb).max()
}

pub fn tier(hw: &Hardware) -> Tier {
    let has_gpu = hw.unified_memory || hw.gpus.iter().any(|g| matches!(g.vendor.as_str(), "nvidia" | "amd" | "intel" | "apple"));
    if !has_gpu {
        return Tier::Processor;
    }
    match usable_vram(hw) {
        // Kaart gevonden maar geheugen onbekend (bijv. AMD op Linux): voorzichtig "laag".
        None => Tier::Laag,
        Some(v) if v >= 12 * 1024 => Tier::Hoog,
        Some(v) if v >= 6 * 1024 => Tier::Midden,
        Some(_) => Tier::Laag,
    }
}

/// Welke versie van de motor bij deze computer past.
pub fn variant(hw: &Hardware) -> &'static str {
    let nvidia = hw.gpus.iter().any(|g| g.vendor == "nvidia");
    let other_gpu = hw.gpus.iter().any(|g| matches!(g.vendor.as_str(), "amd" | "intel"));
    match hw.os.as_str() {
        "macos" => "metal",
        "windows" if nvidia => "cuda12",
        "windows" | "linux" if nvidia || other_gpu => "vulkan",
        _ => "cpu",
    }
}

// ---------------------------------------------------------------- motor (release)

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct Asset {
    pub name: String,
    pub size: u64,
    pub browser_download_url: String,
    /// "sha256:…" (GitHub)
    #[serde(default)]
    pub digest: Option<String>,
}

#[derive(Clone, Debug, Deserialize, Serialize, PartialEq)]
pub struct Release {
    pub tag_name: String,
    pub assets: Vec<Asset>,
}

/// Het motorpakket voor dit systeem en deze versie; bij CUDA ook de CUDA-bibliotheken.
/// Laagste macOS-versie waarvoor het Mac-pakket gebouwd is, uit de naam
/// (bijv. "sd-master-…-bin-Darwin-macOS-15.5-arm64.zip" → 15.5).
pub fn macos_minimum(asset_name: &str) -> Option<(u32, u32)> {
    let rest = &asset_name[asset_name.find("-macOS-")? + 7..];
    let version = rest.split('-').next()?;
    let mut parts = version.split('.');
    let major = parts.next()?.parse().ok()?;
    let minor = parts.next().and_then(|m| m.parse().ok()).unwrap_or(0);
    Some((major, minor))
}

/// macOS-versie van deze computer (`sw_vers -productVersion`); None op andere systemen of onbekend.
pub fn macos_version() -> Option<(u32, u32)> {
    if !cfg!(target_os = "macos") {
        return None;
    }
    let text = probe("sw_vers", &["-productVersion"])?;
    let mut parts = text.trim().split('.');
    Some((parts.next()?.parse().ok()?, parts.next().and_then(|m| m.parse().ok()).unwrap_or(0)))
}

/// Past het Mac-pakket op deze Mac? (B66: het pakket vraagt een nieuwere macOS dan de Mac van
/// GitHub had en startte dan niet; nu zegt de app dat vóór de download.) Onbekend = niet tegenhouden.
pub fn check_mac_package(asset_name: &str, arch: &str, current: Option<(u32, u32)>) -> Result<(), String> {
    if arch == "x86_64" && asset_name.contains("arm64") {
        return Err("De AI-motor is er voor de Mac alleen voor Apple Silicon (M1 of nieuwer); op een Intel-Mac werkt de Creative Studio (nog) niet".into());
    }
    if let (Some(min), Some(cur)) = (macos_minimum(asset_name), current) {
        if cur < min {
            return Err(format!(
                "De AI-motor vraagt macOS {}.{} of nieuwer; deze Mac heeft macOS {}.{}. Werk macOS bij via Systeeminstellingen → Algemeen → Software-update",
                min.0, min.1, cur.0, cur.1
            ));
        }
    }
    Ok(())
}

pub fn pick_assets(release: &Release, os: &str, variant: &str) -> Result<Vec<Asset>, String> {
    let zips: Vec<&Asset> = release.assets.iter().filter(|a| a.name.ends_with(".zip") && a.name.starts_with("sd-")).collect();
    let main = match (os, variant) {
        ("windows", v) => zips.iter().find(|a| a.name.ends_with(&format!("-bin-win-{v}-x64.zip"))).or_else(|| zips.iter().find(|a| a.name.ends_with("-bin-win-cpu-x64.zip"))),
        ("macos", _) => zips.iter().find(|a| a.name.contains("-bin-Darwin-")),
        ("linux", "vulkan") => zips.iter().find(|a| a.name.contains("-bin-Linux-") && a.name.ends_with("-x86_64-vulkan.zip")),
        ("linux", _) => zips.iter().find(|a| a.name.contains("-bin-Linux-") && a.name.ends_with("-x86_64.zip")),
        _ => None,
    }
    .ok_or_else(|| format!("Geen motorpakket voor {os} ({variant}) in release {}", release.tag_name))?;
    let mut out = vec![(*main).clone()];
    if os == "windows" && main.name.contains("-cuda12-") {
        let rt = release.assets.iter().find(|a| a.name.starts_with("cudart-") && a.name.ends_with(".zip")).ok_or("CUDA-bibliotheken ontbreken in deze release")?;
        out.push(rt.clone());
    }
    for a in &out {
        if sha_of_digest(a.digest.as_deref()).is_none() {
            return Err(format!("GitHub geeft geen controlegetal (sha256) voor {}; zonder controle installeert ARNET niets", a.name));
        }
    }
    Ok(out)
}

pub fn sha_of_digest(d: Option<&str>) -> Option<String> {
    let h = d?.strip_prefix("sha256:")?.to_ascii_lowercase();
    (h.len() == 64 && h.chars().all(|c| c.is_ascii_hexdigit())).then_some(h)
}

pub fn fetch_release(api: &str) -> Result<Release, String> {
    let mut req = crate::http::agent(Duration::from_secs(30)).get(api).set("Accept", "application/vnd.github+json").set("User-Agent", "ARNET-Desktop");
    // Zonder sleutel staat GitHub 60 verzoeken per uur per internetadres toe; gedeelde adressen
    // (kantoor, testcomputers) zitten daar soms aan. Een eigen GITHUB_TOKEN wordt dan gebruikt.
    if let Ok(token) = std::env::var("GITHUB_TOKEN") {
        if !token.trim().is_empty() {
            req = req.set("Authorization", &format!("Bearer {}", token.trim()));
        }
    }
    let resp = req.call().map_err(|e| match e {
        ureq::Error::Status(403 | 429, _) => "GitHub laat vanaf dit internetadres even geen verzoeken meer toe (limiet per uur). Probeer het over een uur opnieuw.".to_string(),
        e => format!("Release-informatie van GitHub niet op te halen: {e}"),
    })?;
    resp.into_json().map_err(|e| format!("Release-informatie onleesbaar: {e}"))
}

/// De vaste motorversie (ENGINE_TAG) bij GitHub opvragen; ARNET_ENGINE_TAG kan een andere tag
/// opgeven om een nieuwe versie eerst te testen.
pub fn pinned_release() -> Result<Release, String> {
    let tag = std::env::var("ARNET_ENGINE_TAG").ok().filter(|t| !t.trim().is_empty()).unwrap_or_else(|| ENGINE_TAG.to_string());
    release_by_tag(RELEASE_API, tag.trim())
}

fn release_by_tag(api: &str, tag: &str) -> Result<Release, String> {
    let release = fetch_release(&format!("{api}{tag}"))?;
    if release.tag_name != tag {
        return Err(format!("GitHub gaf motorversie {} in plaats van {tag}", release.tag_name));
    }
    Ok(release)
}

// ---------------------------------------------------------------- mappen

pub fn studio_dir(paths: &Paths) -> PathBuf {
    paths.data_dir.join("studio")
}

pub fn engine_dir(paths: &Paths) -> PathBuf {
    studio_dir(paths).join("motor")
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct EngineInfo {
    pub version: String,
    pub variant: String,
    /// Volledig pad naar sd-cli.
    pub cli: String,
    pub installed_at: String,
}

fn info_file(paths: &Paths) -> PathBuf {
    engine_dir(paths).join("motor.json")
}

/// De geïnstalleerde motor, als het programma er nog is.
pub fn installed(paths: &Paths) -> Option<EngineInfo> {
    let info: EngineInfo = serde_json::from_str(&std::fs::read_to_string(info_file(paths)).ok()?).ok()?;
    Path::new(&info.cli).is_file().then_some(info)
}

pub fn cli_name() -> &'static str {
    if cfg!(windows) { "sd-cli.exe" } else { "sd-cli" }
}

fn find_file(dir: &Path, name: &str) -> Option<PathBuf> {
    for e in std::fs::read_dir(dir).ok()?.flatten() {
        let p = e.path();
        if p.is_dir() {
            if let Some(f) = find_file(&p, name) {
                return Some(f);
            }
        } else if e.file_name() == name {
            return Some(p);
        }
    }
    None
}

/// Uitpakken; namen die buiten de doelmap zouden komen worden geweigerd.
pub fn unzip(zip_file: &Path, dest: &Path) -> Result<(), String> {
    let f = std::fs::File::open(zip_file).map_err(|e| e.to_string())?;
    let mut z = zip::ZipArchive::new(f).map_err(|e| format!("Pakket is geen geldig zip-bestand: {e}"))?;
    for i in 0..z.len() {
        let mut entry = z.by_index(i).map_err(|e| e.to_string())?;
        let Some(rel) = entry.enclosed_name() else {
            return Err(format!("Onveilige naam in pakket: {}", entry.name().unwrap_or_default()));
        };
        let out = dest.join(rel);
        if entry.is_dir() {
            std::fs::create_dir_all(&out).map_err(|e| e.to_string())?;
            continue;
        }
        if let Some(parent) = out.parent() {
            std::fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let mut w = std::fs::File::create(&out).map_err(|e| e.to_string())?;
        std::io::copy(&mut entry, &mut w).map_err(|e| e.to_string())?;
        #[cfg(unix)]
        if let Some(mode) = entry.unix_mode() {
            use std::os::unix::fs::PermissionsExt;
            let _ = std::fs::set_permissions(&out, std::fs::Permissions::from_mode(mode & 0o755));
        }
    }
    Ok(())
}

/// Installeert de motor uit gedownloade, gecontroleerde pakketten.
pub fn install_from(paths: &Paths, tag: &str, variant: &str, zips: &[PathBuf]) -> Result<EngineInfo, String> {
    let dir = engine_dir(paths).join(crate::video::slug(tag));
    if dir.exists() {
        std::fs::remove_dir_all(&dir).map_err(|e| format!("Oude motormap niet op te ruimen: {e}"))?;
    }
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    for z in zips {
        unzip(z, &dir)?;
    }
    let cli = find_file(&dir, cli_name()).ok_or_else(|| format!("{} ontbreekt in het pakket", cli_name()))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&cli, std::fs::Permissions::from_mode(0o755)).map_err(|e| e.to_string())?;
    }
    let info = EngineInfo { version: tag.into(), variant: variant.into(), cli: cli.to_string_lossy().into_owned(), installed_at: crate::store::now() };
    std::fs::write(info_file(paths), serde_json::to_string_pretty(&info).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
    for z in zips {
        let _ = std::fs::remove_file(z);
    }
    Ok(info)
}

/// De motor starten: werkmap = zijn eigen map, zodat de meegeleverde bibliotheken (DLL/.so/.dylib)
/// gevonden worden; zonder zichtbaar venster op Windows.
pub fn engine_command(cli: &str) -> Command {
    let mut cmd = Command::new(cli);
    if let Some(dir) = Path::new(cli).parent() {
        cmd.current_dir(dir);
        if cfg!(target_os = "linux") {
            cmd.env("LD_LIBRARY_PATH", dir);
        } else if cfg!(target_os = "macos") {
            cmd.env("DYLD_LIBRARY_PATH", dir);
        }
    }
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000);
    }
    cmd
}

/// Werkt de motor? (`sd-cli --version`, hooguit 20 seconden)
pub fn self_test(info: &EngineInfo) -> Result<String, String> {
    let fail = || "De motor start niet op deze computer (ontbrekende bibliotheek of stuurprogramma?)".to_string();
    let mut child = engine_command(&info.cli).arg("--version").stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().map_err(|_| fail())?;
    let end = Instant::now() + Duration::from_secs(20);
    while child.try_wait().map_err(|_| fail())?.is_none() {
        if Instant::now() > end {
            let _ = child.kill();
            return Err(fail());
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    let out = child.wait_with_output().map_err(|_| fail())?;
    if !out.status.success() {
        // De eerste foutregel van het systeem erbij (bijv. "Library not loaded" of een te oude
        // macOS-versie), zodat de gebruiker en wij zien wat er echt ontbreekt.
        return Err(match start_failure_reason(&String::from_utf8_lossy(&out.stderr)) {
            Some(r) => format!("{} Melding: {r}", fail()),
            None => fail(),
        });
    }
    let text = format!("{}{}", String::from_utf8_lossy(&out.stdout), String::from_utf8_lossy(&out.stderr));
    Ok(text.trim().chars().take(200).collect())
}

/// Eerste niet-lege regel van de foutuitvoer, ingekort.
fn start_failure_reason(stderr: &str) -> Option<String> {
    let line = stderr.lines().map(str::trim).find(|l| !l.is_empty())?;
    Some(line.chars().take(200).collect())
}

// ---------------------------------------------------------------- downloaden

/// Voortgang: (gedownload, totaal).
pub type Progress<'a> = &'a mut dyn FnMut(u64, u64);

/// Downloadt met hervatten, annuleren en sha256-controle. Pas na een kloppend controlegetal krijgt
/// het bestand zijn echte naam.
pub fn download(url: &str, dest: &Path, sha256: &str, size: u64, cancel: &AtomicBool, progress: Progress) -> Result<(), String> {
    if dest.is_file() && file_sha256(dest)? == sha256 {
        progress(size, size);
        return Ok(());
    }
    let part = dest.with_extension(format!("{}.part", dest.extension().and_then(|e| e.to_str()).unwrap_or("")));
    if let Some(parent) = dest.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("Map niet te maken: {e}"))?;
    }
    let mut have = std::fs::metadata(&part).map(|m| m.len()).unwrap_or(0);
    if size > 0 && have > size {
        let _ = std::fs::remove_file(&part);
        have = 0;
    }
    if size == 0 || have < size {
        let http = crate::http::agent_with(|b| b.timeout_connect(Duration::from_secs(30)).timeout_read(Duration::from_secs(120)));
        let mut req = http.get(url).set("User-Agent", "ARNET-Desktop");
        if have > 0 {
            req = req.set("Range", &format!("bytes={have}-"));
        }
        let resp = req.call().map_err(|e| format!("Download mislukt: {e}"))?;
        if have > 0 && resp.status() != 206 {
            have = 0; // server negeert hervatten: opnieuw beginnen
        }
        let mut file = std::fs::OpenOptions::new().create(true).write(true).append(have > 0).truncate(have == 0).open(&part).map_err(|e| e.to_string())?;
        let mut reader = resp.into_reader();
        let mut buf = vec![0u8; 1 << 16];
        let mut done = have;
        let mut last = Instant::now();
        loop {
            if cancel.load(Ordering::Relaxed) {
                return Err("Geannuleerd".into());
            }
            let n = reader.read(&mut buf).map_err(|e| format!("Download onderbroken: {e} (opnieuw starten gaat verder waar het bleef)"))?;
            if n == 0 {
                break;
            }
            file.write_all(&buf[..n]).map_err(|e| format!("Schrijven mislukt (schijf vol?): {e}"))?;
            done += n as u64;
            if last.elapsed() > Duration::from_millis(300) {
                progress(done, size);
                last = Instant::now();
            }
        }
        file.flush().map_err(|e| e.to_string())?;
        progress(done, size);
    }
    let got = file_sha256(&part)?;
    if got != sha256 {
        let _ = std::fs::remove_file(&part);
        return Err(format!("Controlegetal klopt niet (verwacht {}…, gekregen {}…); bestand verwijderd", &sha256[..12.min(sha256.len())], &got[..12]));
    }
    std::fs::rename(&part, dest).map_err(|e| e.to_string())?;
    Ok(())
}

pub fn file_sha256(path: &Path) -> Result<String, String> {
    let mut f = std::fs::File::open(path).map_err(|e| e.to_string())?;
    let mut h = Sha256::new();
    let mut buf = vec![0u8; 1 << 16];
    loop {
        let n = f.read(&mut buf).map_err(|e| e.to_string())?;
        if n == 0 {
            break;
        }
        h.update(&buf[..n]);
    }
    Ok(format!("{:x}", h.finalize()))
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    #[test]
    fn vrij_werkgeheugen_op_linux_en_macos() {
        assert_eq!(parse_meminfo_available("MemTotal: 16000000 kB\nMemFree: 100 kB\nMemAvailable:    4096000 kB\n"), Some(4000));
        let vm = "Mach Virtual Memory Statistics: (page size of 16384 bytes)\nPages free:   6400.\nPages active: 99999.\nPages inactive:  12800.\nPages speculative: 640.\n";
        assert_eq!(parse_vm_stat(vm), Some(310));
        assert_eq!(parse_vm_stat("iets anders"), None);
    }
    use crate::youtube::tests::server;

    fn hw(os: &str, gpus: Vec<Gpu>, ram: Option<u64>) -> Hardware {
        Hardware { os: os.into(), arch: if os == "macos" { "aarch64".into() } else { "x86_64".into() }, gpus, ram_mb: ram, free_disk_mb: None, unified_memory: os == "macos" }
    }

    #[test]
    fn hardware_uitvoer_lezen() {
        let n = parse_nvidia_smi("NVIDIA GeForce RTX 4070, 12282\nNVIDIA GeForce RTX 3060, 12288\n");
        assert_eq!(n[0], Gpu { name: "NVIDIA GeForce RTX 4070".into(), vendor: "nvidia".into(), vram_mb: Some(12282) });
        assert_eq!(n.len(), 2);
        let w = parse_windows_video(r#"[{"Name":"AMD Radeon RX 6600","AdapterRAM":4293918720},{"Name":"Intel(R) UHD Graphics 770","AdapterRAM":1073741824},{"Name":"Microsoft Basic Display Adapter","AdapterRAM":0}]"#);
        assert_eq!(w.len(), 2);
        assert_eq!((w[0].vendor.as_str(), w[0].vram_mb), ("amd", None), "4 GB-grens = onbekend, niet 4 GB");
        assert_eq!(w[1].vram_mb, Some(1024));
        let single = parse_windows_video(r#"{"Name":"NVIDIA GeForce GTX 1650","AdapterRAM":4294967296}"#);
        assert_eq!(single[0].vendor, "nvidia");
        let m = parse_macos_displays(r#"{"SPDisplaysDataType":[{"_name":"Apple M2","sppci_model":"Apple M2","spdisplays_vram_shared":"8 GB"}]}"#);
        assert_eq!((m[0].vendor.as_str(), m[0].vram_mb), ("apple", Some(8192)));
        let l = parse_lspci("00:02.0 \"VGA compatible controller\" \"Intel Corporation\" \"Alder Lake-P GT2\" -r0c\n01:00.0 \"3D controller\" \"NVIDIA Corporation\" \"GA107M [GeForce RTX 3050 Mobile]\"\n00:1f.3 \"Audio device\" \"Intel\" \"x\"");
        assert_eq!(l.iter().map(|g| g.vendor.as_str()).collect::<Vec<_>>(), vec!["intel", "nvidia"]);
        assert_eq!(parse_meminfo("MemTotal:       16303448 kB\nMemFree: 1 kB"), Some(15921));
        assert_eq!(parse_df("Filesystem 1024-blocks Used Available Capacity Mounted\n/dev/sda1 100 50 2097152 50% /"), Some(2048));
        assert_eq!(parse_meminfo("x"), None, "onbekend blijft onbekend");
    }

    #[test]
    fn klasse_en_motorversie_per_computer() {
        let nv = |mb| vec![Gpu { name: "NVIDIA RTX".into(), vendor: "nvidia".into(), vram_mb: Some(mb) }];
        assert_eq!(tier(&hw("windows", nv(4096), Some(16000))), Tier::Laag);
        assert_eq!(tier(&hw("windows", nv(8192), Some(16000))), Tier::Midden);
        assert_eq!(tier(&hw("linux", nv(24576), Some(64000))), Tier::Hoog);
        assert_eq!(tier(&hw("linux", vec![], Some(16000))), Tier::Processor);
        assert_eq!(tier(&hw("linux", vec![Gpu { name: "AMD".into(), vendor: "amd".into(), vram_mb: None }], None)), Tier::Laag, "onbekend geheugen: voorzichtig");
        assert_eq!(tier(&hw("macos", vec![], Some(16384))), Tier::Midden, "Apple M met 16 GB gedeeld");
        assert_eq!(tier(&hw("macos", vec![], Some(32768))), Tier::Hoog);
        assert_eq!(variant(&hw("windows", nv(8192), None)), "cuda12");
        assert_eq!(variant(&hw("windows", vec![Gpu { name: "AMD".into(), vendor: "amd".into(), vram_mb: None }], None)), "vulkan");
        assert_eq!(variant(&hw("linux", nv(8192), None)), "vulkan");
        assert_eq!(variant(&hw("linux", vec![], None)), "cpu");
        assert_eq!(variant(&hw("macos", vec![], None)), "metal");
    }

    fn release() -> Release {
        let a = |name: &str, digest: Option<&str>| Asset { name: name.into(), size: 10, browser_download_url: format!("https://example.org/{name}"), digest: digest.map(String::from) };
        let d = Some("sha256:aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa");
        Release {
            tag_name: "master-600-abc1234".into(),
            assets: vec![
                a("sd-master-abc1234-bin-win-cpu-x64.zip", d),
                a("sd-master-abc1234-bin-win-cuda12-x64.zip", d),
                a("sd-master-abc1234-bin-win-vulkan-x64.zip", d),
                a("cudart-sd-bin-win-cu12-x64.zip", d),
                a("sd-master-abc1234-bin-Linux-Ubuntu-24.04-x86_64.zip", d),
                a("sd-master-abc1234-bin-Linux-Ubuntu-24.04-x86_64-vulkan.zip", d),
                a("sd-master-abc1234-bin-Linux-Ubuntu-24.04-x86_64-rocm-6.4.zip", d),
                a("sd-master-abc1234-bin-Darwin-macOS-15.5-arm64.zip", d),
            ],
        }
    }

    #[test]
    fn juiste_pakket_en_altijd_met_controlegetal() {
        let r = release();
        let names = |v: Vec<Asset>| v.into_iter().map(|a| a.name).collect::<Vec<_>>();
        assert_eq!(names(pick_assets(&r, "windows", "cuda12").unwrap()), vec!["sd-master-abc1234-bin-win-cuda12-x64.zip", "cudart-sd-bin-win-cu12-x64.zip"]);
        assert_eq!(names(pick_assets(&r, "windows", "vulkan").unwrap()), vec!["sd-master-abc1234-bin-win-vulkan-x64.zip"]);
        assert_eq!(names(pick_assets(&r, "linux", "vulkan").unwrap()), vec!["sd-master-abc1234-bin-Linux-Ubuntu-24.04-x86_64-vulkan.zip"]);
        assert_eq!(names(pick_assets(&r, "linux", "cpu").unwrap()), vec!["sd-master-abc1234-bin-Linux-Ubuntu-24.04-x86_64.zip"]);
        assert_eq!(names(pick_assets(&r, "macos", "metal").unwrap()), vec!["sd-master-abc1234-bin-Darwin-macOS-15.5-arm64.zip"]);
        let mut no_digest = r.clone();
        no_digest.assets[1].digest = None;
        assert!(pick_assets(&no_digest, "windows", "cuda12").unwrap_err().contains("controlegetal"));
        assert!(pick_assets(&r, "freebsd", "cpu").is_err());
    }

    #[test]
    fn mac_pakket_past_alleen_op_een_nieuwe_genoeg_apple_silicon_mac() {
        let name = "sd-master-abc1234-bin-Darwin-macOS-15.5-arm64.zip";
        assert_eq!(macos_minimum(name), Some((15, 5)));
        assert_eq!(macos_minimum("sd-master-x-bin-Darwin-macOS-14-arm64.zip"), Some((14, 0)));
        assert_eq!(macos_minimum("sd-master-x-bin-win-cpu-x64.zip"), None);
        assert!(check_mac_package(name, "aarch64", Some((15, 6))).is_ok());
        assert!(check_mac_package(name, "aarch64", Some((26, 0))).is_ok());
        assert!(check_mac_package(name, "aarch64", None).is_ok(), "onbekend houdt niet tegen");
        let e = check_mac_package(name, "aarch64", Some((14, 7))).unwrap_err();
        assert!(e.contains("macOS 15.5 of nieuwer") && e.contains("macOS 14.7"), "{e}");
        assert!(check_mac_package(name, "x86_64", Some((15, 6))).unwrap_err().contains("Intel-Mac"));
    }

    #[test]
    fn release_ophalen_bij_nagebootste_github() {
        let body = serde_json::to_string(&release()).unwrap();
        let (url, seen) = server(vec![("200 OK", vec![("Content-Type", "application/json".to_string())], body.clone())]);
        let r = fetch_release(&format!("{url}/repos/x/releases/latest")).unwrap();
        assert_eq!(r.tag_name, "master-600-abc1234");
        assert!(seen.lock().unwrap()[0].1.contains("/releases/latest"));
        // Vaste versie: precies die tag, en een andere versie in het antwoord wordt geweigerd.
        let (url, seen) = server(vec![("200 OK", vec![("Content-Type", "application/json".to_string())], body.clone())]);
        assert_eq!(release_by_tag(&format!("{url}/repos/x/releases/tags/"), "master-600-abc1234").unwrap().tag_name, "master-600-abc1234");
        assert!(seen.lock().unwrap()[0].1.contains("/releases/tags/master-600-abc1234"));
        let (url, _) = server(vec![("200 OK", vec![("Content-Type", "application/json".to_string())], body)]);
        assert!(release_by_tag(&format!("{url}/repos/x/releases/tags/"), "master-700-def").unwrap_err().contains("in plaats van master-700-def"));
        assert!(ENGINE_TAG.starts_with("master-"));
        // Limiet van GitHub bereikt: een uitleg, geen technische foutcode.
        let (url, _) = server(vec![("403 Forbidden", vec![], "{\"message\":\"API rate limit exceeded\"}".into())]);
        assert!(fetch_release(&format!("{url}/repos/x/releases/latest")).unwrap_err().starts_with("GitHub laat vanaf dit internetadres even geen verzoeken"));
    }

    #[test]
    fn download_controleert_en_hervat() {
        let d = tempfile::tempdir().unwrap();
        let data = b"hallo wereld, dit is een model".to_vec();
        let sha = format!("{:x}", Sha256::digest(&data));
        let (url, _) = server(vec![("200 OK", vec![("Content-Type", "application/octet-stream".to_string())], String::from_utf8(data.clone()).unwrap())]);
        let dest = d.path().join("m/model.gguf");
        let mut seen = (0, 0);
        download(&format!("{url}/model"), &dest, &sha, data.len() as u64, &AtomicBool::new(false), &mut |a, b| seen = (a, b)).unwrap();
        assert_eq!(std::fs::read(&dest).unwrap(), data);
        assert_eq!(seen, (data.len() as u64, data.len() as u64));
        // Verkeerd controlegetal: niets bewaard
        let (url2, _) = server(vec![("200 OK", vec![], "anders".to_string())]);
        let bad = d.path().join("m/ander.gguf");
        let err = download(&format!("{url2}/x"), &bad, &sha, 6, &AtomicBool::new(false), &mut |_, _| {}).unwrap_err();
        assert!(err.contains("Controlegetal klopt niet"), "{err}");
        assert!(!bad.exists() && !d.path().join("m/ander.gguf.part").exists());
        // Hervatten: de helft staat er al; de server geeft 206 met de rest
        let half = d.path().join("m/hervat.gguf.part");
        std::fs::write(&half, &data[..10]).unwrap();
        let (url3, seen3) = server(vec![("206 Partial Content", vec![], String::from_utf8(data[10..].to_vec()).unwrap())]);
        download(&format!("{url3}/x"), &d.path().join("m/hervat.gguf"), &sha, data.len() as u64, &AtomicBool::new(false), &mut |_, _| {}).unwrap();
        assert!(seen3.lock().unwrap()[0].2.to_lowercase().contains("range: bytes=10-"));
        assert_eq!(std::fs::read(d.path().join("m/hervat.gguf")).unwrap(), data);
        // Annuleren
        let (url4, _) = server(vec![("200 OK", vec![], "abc".to_string())]);
        assert_eq!(download(&format!("{url4}/x"), &d.path().join("m/c.gguf"), &sha, 3, &AtomicBool::new(true), &mut |_, _| {}).unwrap_err(), "Geannuleerd");
    }

    #[test]
    fn installeren_uit_zip_en_onveilige_namen_geweigerd() {
        let d = tempfile::tempdir().unwrap();
        let p = Paths { config_dir: d.path().join("c"), data_dir: d.path().join("d") };
        let zpath = d.path().join("motor.zip");
        {
            let mut z = zip::ZipWriter::new(std::fs::File::create(&zpath).unwrap());
            let o = zip::write::SimpleFileOptions::default().unix_permissions(0o755);
            z.start_file(format!("build/bin/{}", cli_name()), o).unwrap();
            z.write_all(b"#!/bin/sh\necho 'stable-diffusion.cpp version test'\n").unwrap();
            z.start_file("build/bin/libstable-diffusion.so", o).unwrap();
            z.write_all(b"lib").unwrap();
            z.finish().unwrap();
        }
        let info = install_from(&p, "master-600-abc1234", "cpu", std::slice::from_ref(&zpath)).unwrap();
        assert!(info.cli.ends_with(cli_name()));
        assert_eq!(installed(&p).unwrap().version, "master-600-abc1234");
        assert!(!zpath.exists(), "pakket opgeruimd");
        #[cfg(unix)]
        assert!(self_test(&info).unwrap().contains("version test"));
        // Start de motor niet, dan staat de echte melding van het systeem in de fout.
        #[cfg(unix)]
        {
            std::fs::write(&info.cli, "#!/bin/sh\necho\necho 'dyld: Library not loaded: libfoo.dylib' >&2\nexit 1\n").unwrap();
            let e = self_test(&info).unwrap_err();
            assert!(e.starts_with("De motor start niet op deze computer"), "{e}");
            assert!(e.ends_with("Melding: dyld: Library not loaded: libfoo.dylib"), "{e}");
        }

        let evil = d.path().join("evil.zip");
        {
            let mut z = zip::ZipWriter::new(std::fs::File::create(&evil).unwrap());
            z.start_file("../../buiten.txt", zip::write::SimpleFileOptions::default()).unwrap();
            z.write_all(b"x").unwrap();
            z.finish().unwrap();
        }
        assert!(unzip(&evil, &d.path().join("doel")).unwrap_err().contains("Onveilige naam"));
        assert!(!d.path().join("buiten.txt").exists());
    }

    #[test]
    fn hardware_rapport_voor_aria_bevat_cpu_gpu_ram_en_schijf() {
        assert_eq!(parse_cpuinfo("processor\t: 0\nmodel name\t: AMD Ryzen 9 7950X\n"), Some("AMD Ryzen 9 7950X".into()));
        assert_eq!(parse_cpuinfo("processor : 0\n"), None);
        let h = Hardware {
            os: "windows".into(),
            arch: "x86_64".into(),
            gpus: vec![Gpu { name: "NVIDIA RTX 4080".into(), vendor: "nvidia".into(), vram_mb: Some(16_384) }],
            ram_mb: Some(32_768),
            free_disk_mb: Some(204_800),
            unified_memory: false,
        };
        let r = build_report(h, Some("AMD Ryzen 9 7950X".into()), 16);
        assert_eq!(r.tier, Tier::Hoog);
        assert_eq!(r.usable_vram_mb, Some(16_384));
        assert!(r.summary.contains("Windows (x86_64)"));
        assert!(r.summary.contains("AMD Ryzen 9 7950X (16 rekenkernen)"));
        assert!(r.summary.contains("32.0 GB"));
        assert!(r.summary.contains("NVIDIA RTX 4080 (16.0 GB)"));
        assert!(r.summary.contains("200.0 GB"));
    }
}
