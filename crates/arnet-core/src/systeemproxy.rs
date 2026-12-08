//! De proxy-instelling van het besturingssysteem zelf lezen (B58), zodat ARNET op een
//! bedrijfsnetwerk werkt zonder dat de gebruiker iets hoeft in te vullen.
//!
//! - **Windows**: Internetopties (register `HKCU\…\Internet Settings`): `ProxyEnable`,
//!   `ProxyServer` (één adres of per protocol `http=…;https=…`), `ProxyOverride` (uitzonderingen,
//!   `<local>` = namen zonder punt) en `AutoConfigURL` (PAC-bestand).
//! - **macOS**: Systeeminstellingen → Netwerk → Proxy's (`scutil --proxy`): HTTP/HTTPS-proxy,
//!   uitzonderingen en PAC.
//! - **Linux**: de omgevingsvariabelen (`HTTPS_PROXY` enz.); die regelt `http.rs` al.
//!
//! Een PAC-bestand (automatische configuratie) voert ARNET niet uit: dat is JavaScript. Dan meldt
//! de app dat eerlijk en kan de gebruiker het adres bij Instellingen invullen.

use std::sync::Mutex;
use std::time::{Duration, Instant};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SystemProxy {
    /// Proxy voor gewone (http) adressen.
    pub http: Option<String>,
    /// Proxy voor beveiligde (https) adressen.
    pub https: Option<String>,
    /// Uitzonderingen: hosts of `*.domein`; `<local>` = namen zonder punt.
    pub bypass: Vec<String>,
    /// Adres van een PAC-bestand (wordt niet uitgevoerd).
    pub pac: Option<String>,
}

impl SystemProxy {
    /// Proxy voor dit adres (https of http), met `http://` ervoor.
    pub fn for_scheme(&self, https: bool) -> Option<String> {
        let p = if https { self.https.as_ref().or(self.http.as_ref()) } else { self.http.as_ref() };
        p.map(|p| if p.contains("://") { p.clone() } else { format!("http://{p}") })
    }

    /// Valt deze host onder de uitzonderingen van het systeem?
    pub fn bypassed(&self, host: &str) -> bool {
        let host = host.to_ascii_lowercase();
        self.bypass.iter().map(|b| b.trim().to_ascii_lowercase()).filter(|b| !b.is_empty()).any(|b| {
            if b == "<local>" {
                !host.contains('.') && !host.contains(':')
            } else if let Some(suffix) = b.strip_prefix("*.") {
                host == suffix || host.ends_with(&format!(".{suffix}"))
            } else if let Some(prefix) = b.strip_suffix('*') {
                host.starts_with(prefix)
            } else {
                host == b
            }
        })
    }
}

/// Uitvoer van `reg query "HKCU\Software\Microsoft\Windows\CurrentVersion\Internet Settings"`.
pub fn parse_windows(reg_output: &str) -> SystemProxy {
    let value = |name: &str| {
        reg_output.lines().find_map(|l| {
            let mut parts = l.split_whitespace();
            if !parts.next()?.eq_ignore_ascii_case(name) {
                return None;
            }
            let _kind = parts.next()?;
            Some(parts.collect::<Vec<_>>().join(" "))
        })
    };
    let enabled = value("ProxyEnable").is_some_and(|v| v.trim() == "0x1" || v.trim() == "1");
    let mut out = SystemProxy { pac: value("AutoConfigURL").filter(|v| !v.trim().is_empty()), ..Default::default() };
    if enabled {
        if let Some(server) = value("ProxyServer").filter(|v| !v.trim().is_empty()) {
            if server.contains('=') {
                for part in server.split(';') {
                    if let Some((proto, addr)) = part.split_once('=') {
                        match proto.trim().to_ascii_lowercase().as_str() {
                            "http" => out.http = Some(addr.trim().to_string()),
                            "https" => out.https = Some(addr.trim().to_string()),
                            _ => {}
                        }
                    }
                }
            } else {
                out.http = Some(server.trim().to_string());
                out.https = out.http.clone();
            }
        }
        out.bypass = value("ProxyOverride").map(|v| v.split(';').map(|s| s.trim().to_string()).filter(|s| !s.is_empty()).collect()).unwrap_or_default();
    }
    out
}

/// Uitvoer van `scutil --proxy` (macOS).
pub fn parse_macos(scutil_output: &str) -> SystemProxy {
    let mut fields = std::collections::HashMap::new();
    let mut exceptions = Vec::new();
    let mut in_exceptions = false;
    for line in scutil_output.lines() {
        let line = line.trim();
        if in_exceptions {
            if line.starts_with('}') {
                in_exceptions = false;
            } else if let Some((_, v)) = line.split_once(" : ") {
                exceptions.push(v.trim().to_string());
            }
            continue;
        }
        if let Some((k, v)) = line.split_once(" : ") {
            if k.trim() == "ExceptionsList" {
                in_exceptions = true;
            } else {
                fields.insert(k.trim().to_string(), v.trim().to_string());
            }
        }
    }
    let on = |k: &str| fields.get(k).is_some_and(|v| v == "1");
    let addr = |host: &str, port: &str| {
        fields.get(host).filter(|h| !h.is_empty()).map(|h| match fields.get(port) {
            Some(p) if !p.is_empty() => format!("{h}:{p}"),
            _ => h.clone(),
        })
    };
    let local = on("ExcludeSimpleHostnames");
    SystemProxy {
        http: on("HTTPEnable").then(|| addr("HTTPProxy", "HTTPPort")).flatten(),
        https: on("HTTPSEnable").then(|| addr("HTTPSProxy", "HTTPSPort")).flatten(),
        bypass: exceptions.into_iter().chain(local.then(|| "<local>".to_string())).collect(),
        pac: on("ProxyAutoConfigEnable").then(|| fields.get("ProxyAutoConfigURLString").cloned()).flatten(),
    }
}

/// Leest de systeeminstelling van Windows rechtstreeks uit het register. Eerder via een apart
/// `reg query`-proces; dat duurde op een drukke pc 1–5 seconden. De waarden gaan door dezelfde
/// `parse_windows`, dus de uitkomst is gelijk.
#[cfg(target_os = "windows")]
fn read() -> SystemProxy {
    parse_windows(&windows_values())
}

/// De vier waarden van Internetopties in het formaat van `reg query` (één regel per waarde).
#[cfg(target_os = "windows")]
fn windows_values() -> String {
    use std::ptr::null_mut;
    use windows_sys::Win32::System::Registry::{RegGetValueW, HKEY_CURRENT_USER, RRF_RT_REG_DWORD, RRF_RT_REG_SZ};
    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }
    let key = wide(r"Software\Microsoft\Windows\CurrentVersion\Internet Settings");
    let dword = |name: &str| -> Option<u32> {
        let name = wide(name);
        let (mut value, mut size) = (0u32, 4u32);
        // SAFETY: geldige, met 0 afgesloten namen; `value` is 4 bytes, zoals `size` zegt.
        let r = unsafe { RegGetValueW(HKEY_CURRENT_USER, key.as_ptr(), name.as_ptr(), RRF_RT_REG_DWORD, null_mut(), (&mut value as *mut u32).cast(), &mut size) };
        (r == 0).then_some(value)
    };
    let string = |name: &str| -> Option<String> {
        let name = wide(name);
        let mut size = 0u32;
        // SAFETY: eerst alleen de benodigde grootte opvragen (geen buffer).
        if unsafe { RegGetValueW(HKEY_CURRENT_USER, key.as_ptr(), name.as_ptr(), RRF_RT_REG_SZ, null_mut(), null_mut(), &mut size) } != 0 {
            return None;
        }
        let mut buf = vec![0u16; size as usize / 2 + 1];
        let mut size = (buf.len() * 2) as u32;
        // SAFETY: `buf` is `size` bytes groot.
        let r = unsafe { RegGetValueW(HKEY_CURRENT_USER, key.as_ptr(), name.as_ptr(), RRF_RT_REG_SZ, null_mut(), buf.as_mut_ptr().cast(), &mut size) };
        if r != 0 {
            return None;
        }
        let len = buf.iter().position(|&c| c == 0).unwrap_or(buf.len());
        Some(String::from_utf16_lossy(&buf[..len]))
    };
    let mut out = String::new();
    if let Some(v) = dword("ProxyEnable") {
        out.push_str(&format!("    ProxyEnable    REG_DWORD    0x{v:x}\n"));
    }
    for name in ["ProxyServer", "ProxyOverride", "AutoConfigURL"] {
        if let Some(v) = string(name) {
            out.push_str(&format!("    {name}    REG_SZ    {v}\n"));
        }
    }
    out
}

/// Leest de systeeminstelling van macOS.
#[cfg(target_os = "macos")]
fn read() -> SystemProxy {
    std::process::Command::new("scutil")
        .arg("--proxy")
        .output()
        .map(|o| parse_macos(&String::from_utf8_lossy(&o.stdout)))
        .unwrap_or_default()
}

/// Linux: de omgevingsvariabelen gelden al (`http.rs`).
#[cfg(not(any(target_os = "windows", target_os = "macos")))]
fn read() -> SystemProxy {
    SystemProxy::default()
}

/// De systeeminstelling, hooguit één keer per minuut opnieuw gelezen (een wijziging in Windows of
/// macOS werkt dus binnen een minuut, zonder elke aanvraag een programma te starten).
pub fn current() -> SystemProxy {
    static CACHE: Mutex<Option<(Instant, SystemProxy)>> = Mutex::new(None);
    let mut c = CACHE.lock().unwrap_or_else(|e| e.into_inner());
    match &*c {
        Some((at, p)) if at.elapsed() < Duration::from_secs(60) => p.clone(),
        _ => {
            let p = read();
            *c = Some((Instant::now(), p.clone()));
            p
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// De directe registerlezing geeft hetzelfde als de oude route via `reg query`, en is snel.
    #[cfg(target_os = "windows")]
    #[test]
    fn register_direct_gelijk_aan_reg_query() {
        let oud = std::process::Command::new("reg")
            .args(["query", r"HKCU\Software\Microsoft\Windows\CurrentVersion\Internet Settings"])
            .output()
            .map(|o| parse_windows(&String::from_utf8_lossy(&o.stdout)))
            .unwrap();
        let start = Instant::now();
        let nieuw = read();
        let duur = start.elapsed();
        assert_eq!(nieuw, oud);
        assert!(duur < Duration::from_millis(200), "duurde {duur:?}");
    }

    #[cfg(target_os = "windows")]
    #[test]
    fn register_waarden_in_reg_query_formaat() {
        // Het formaat moet `parse_windows` laten werken: naam, soort, waarde per regel.
        let tekst = windows_values();
        for regel in tekst.lines() {
            let delen: Vec<&str> = regel.split_whitespace().collect();
            assert!(delen.len() >= 2 && delen[1].starts_with("REG_"), "{regel:?}");
        }
    }

    const WINDOWS: &str = r"
HKEY_CURRENT_USER\Software\Microsoft\Windows\CurrentVersion\Internet Settings
    CertificateRevocation    REG_DWORD    0x1
    ProxyEnable    REG_DWORD    0x1
    ProxyServer    REG_SZ    proxy.bedrijf.nl:8080
    ProxyOverride    REG_SZ    *.intern.bedrijf.nl;10.*;<local>
";

    #[test]
    fn windows_een_proxy_voor_alles_met_uitzonderingen() {
        let p = parse_windows(WINDOWS);
        assert_eq!(p.for_scheme(true).as_deref(), Some("http://proxy.bedrijf.nl:8080"));
        assert_eq!(p.for_scheme(false).as_deref(), Some("http://proxy.bedrijf.nl:8080"));
        assert!(p.bypassed("wiki.intern.bedrijf.nl") && p.bypassed("intern.bedrijf.nl"));
        assert!(p.bypassed("10.0.0.5") && p.bypassed("printer"), "<local> = naam zonder punt");
        assert!(!p.bypassed("api.shopify.com"));
        assert_eq!(p.pac, None);
    }

    #[test]
    fn windows_per_protocol_uit_of_met_pac() {
        let per = parse_windows("    ProxyEnable    REG_DWORD    0x1\n    ProxyServer    REG_SZ    http=web:80;https=veilig:443;ftp=f:21\n");
        assert_eq!(per.for_scheme(true).as_deref(), Some("http://veilig:443"));
        assert_eq!(per.for_scheme(false).as_deref(), Some("http://web:80"));
        let off = parse_windows("    ProxyEnable    REG_DWORD    0x0\n    ProxyServer    REG_SZ    oud:8080\n");
        assert_eq!(off, SystemProxy::default(), "uitgezet = geen proxy");
        let pac = parse_windows("    ProxyEnable    REG_DWORD    0x0\n    AutoConfigURL    REG_SZ    http://wpad/proxy.pac\n");
        assert_eq!((pac.for_scheme(true), pac.pac.as_deref()), (None, Some("http://wpad/proxy.pac")));
    }

    const MACOS: &str = "<dictionary> {
  ExceptionsList : <array> {
    0 : *.local
    1 : 169.254/16
    2 : intranet.bedrijf.nl
  }
  ExcludeSimpleHostnames : 1
  FTPPassive : 1
  HTTPEnable : 1
  HTTPPort : 3128
  HTTPProxy : proxy.bedrijf.nl
  HTTPSEnable : 1
  HTTPSPort : 3129
  HTTPSProxy : proxy.bedrijf.nl
  ProxyAutoConfigEnable : 0
}";

    #[test]
    fn macos_http_en_https_met_uitzonderingen() {
        let p = parse_macos(MACOS);
        assert_eq!(p.for_scheme(true).as_deref(), Some("http://proxy.bedrijf.nl:3129"));
        assert_eq!(p.for_scheme(false).as_deref(), Some("http://proxy.bedrijf.nl:3128"));
        assert!(p.bypassed("intranet.bedrijf.nl") && p.bypassed("printer.local") && p.bypassed("nas"));
        assert!(!p.bypassed("api.supabase.co"));
        assert_eq!(p.pac, None);
    }

    #[test]
    fn macos_zonder_proxy_of_alleen_pac() {
        assert_eq!(parse_macos("<dictionary> {\n  HTTPEnable : 0\n  HTTPSEnable : 0\n}"), SystemProxy::default());
        let pac = parse_macos("<dictionary> {\n  ProxyAutoConfigEnable : 1\n  ProxyAutoConfigURLString : http://wpad.bedrijf.nl/wpad.dat\n}");
        assert_eq!((pac.for_scheme(true), pac.pac.as_deref()), (None, Some("http://wpad.bedrijf.nl/wpad.dat")));
    }

    #[test]
    fn op_deze_testmachine_geeft_lezen_geen_fout() {
        // Linux: altijd leeg (daar gelden de omgevingsvariabelen); Windows/macOS: wat er is ingesteld.
        let _ = current();
        if cfg!(target_os = "linux") {
            assert_eq!(current(), SystemProxy::default());
        }
    }
}
