//! Online zetten van de AI-koppeling via Tailscale Funnel (B121, gekozen door de founder: gratis,
//! vast https-adres). ARNET bedient alleen het programma `tailscale` dat de gebruiker zelf heeft
//! geïnstalleerd en ingelogd; ARNET maakt geen account aan, betaalt niets en downloadt niets.
//!
//! - Aan: `tailscale funnel --bg <poort>` (https://<computer>.<tailnet>.ts.net → 127.0.0.1:<poort>).
//! - Uit: `tailscale funnel --https=443 off` (alleen ons adres; andere instellingen blijven staan).
//! - Moet Funnel eerst in het Tailscale-account aan, dan geeft Tailscale een link; die tonen we.
//!
//! Werkt op Windows, macOS en Linux (eigen zoekpaden per systeem).

use serde::Serialize;
use serde_json::Value;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::Duration;

#[derive(Debug, Clone, Serialize, PartialEq, Default)]
pub struct TunnelStatus {
    /// Tailscale gevonden op deze computer.
    pub installed: bool,
    /// Ingelogd en verbonden.
    pub running: bool,
    /// Het publieke adres (https://…ts.net), als de computer een naam heeft.
    pub url: String,
    /// Funnel staat aan voor onze poort.
    pub online: bool,
    /// Uitleg of volgende stap, in gewone taal.
    pub message: String,
    /// Link om Funnel of inloggen in Tailscale aan te zetten (als Tailscale die gaf).
    pub action_url: String,
}

/// Waar `tailscale` kan staan.
pub fn candidates() -> Vec<PathBuf> {
    let mut v = Vec::new();
    if let Some(path) = std::env::var_os("PATH") {
        for dir in std::env::split_paths(&path) {
            v.push(dir.join(if cfg!(windows) { "tailscale.exe" } else { "tailscale" }));
        }
    }
    if cfg!(windows) {
        for base in ["ProgramFiles", "ProgramFiles(x86)"] {
            if let Some(p) = std::env::var_os(base) {
                v.push(PathBuf::from(p).join("Tailscale").join("tailscale.exe"));
            }
        }
    } else if cfg!(target_os = "macos") {
        v.push(PathBuf::from("/Applications/Tailscale.app/Contents/MacOS/Tailscale"));
        v.push(PathBuf::from("/usr/local/bin/tailscale"));
        v.push(PathBuf::from("/opt/homebrew/bin/tailscale"));
    } else {
        v.push(PathBuf::from("/usr/bin/tailscale"));
        v.push(PathBuf::from("/usr/local/bin/tailscale"));
    }
    v
}

pub fn find() -> Option<PathBuf> {
    candidates().into_iter().find(|p| p.is_file())
}

/// Een opdracht met tijdslimiet; geeft (gelukt, uitvoer+fouten).
fn run(exe: &std::path::Path, args: &[&str], timeout: Duration) -> Result<(bool, String), String> {
    let mut child = Command::new(exe).args(args).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().map_err(|e| format!("Tailscale starten lukte niet: {e}"))?;
    let mut out = child.stdout.take();
    let mut errp = child.stderr.take();
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        use std::io::Read;
        let mut s = String::new();
        if let Some(o) = out.as_mut() {
            let _ = o.read_to_string(&mut s);
        }
        if let Some(e) = errp.as_mut() {
            let _ = e.read_to_string(&mut s);
        }
        let _ = tx.send(s);
    });
    match rx.recv_timeout(timeout) {
        Ok(text) => {
            let ok = child.wait().map(|s| s.success()).unwrap_or(false);
            Ok((ok, text))
        }
        Err(_) => {
            // Tailscale wacht soms op een goedkeuring in de browser; dan stoppen we en tonen de link.
            let _ = child.kill();
            let _ = child.wait();
            Ok((false, String::new()))
        }
    }
}

/// Het adres uit `tailscale status --json` (Self.DNSName zonder punt op het eind).
pub fn parse_status(json: &str) -> (bool, String) {
    let Ok(v) = serde_json::from_str::<Value>(json) else { return (false, String::new()) };
    let running = v["BackendState"].as_str() == Some("Running");
    let dns = v["Self"]["DNSName"].as_str().unwrap_or("").trim_end_matches('.').to_string();
    let url = if dns.is_empty() || !crate::store::valid_public_url(&format!("https://{dns}")) { String::new() } else { format!("https://{dns}") };
    (running, url)
}

/// Staat Funnel aan op 443 en wijst hij naar onze poort? (`tailscale funnel status --json`)
pub fn parse_funnel(json: &str, url: &str, port: u16) -> bool {
    let Ok(v) = serde_json::from_str::<Value>(json) else { return false };
    let Some(host) = url.strip_prefix("https://") else { return false };
    let key = format!("{host}:443");
    let funnel = v["AllowFunnel"][&key].as_bool() == Some(true);
    let proxy = v["Web"][&key]["Handlers"]["/"]["Proxy"].as_str().unwrap_or("");
    let ours = [format!("http://127.0.0.1:{port}"), format!("http://localhost:{port}"), format!("127.0.0.1:{port}"), format!("localhost:{port}")];
    funnel && ours.iter().any(|o| proxy.trim_end_matches('/') == o)
}

/// Een https-link van Tailscale uit de uitvoer (bijv. "Funnel is not enabled… visit: https://login.tailscale.com/…").
pub fn action_link(text: &str) -> String {
    text.split_whitespace()
        .map(|w| w.trim_matches(|c: char| !c.is_ascii_graphic() || c == '.' || c == ','))
        .find(|w| w.starts_with("https://login.tailscale.com/") && w.chars().all(|c| c.is_ascii_graphic()))
        .unwrap_or("")
        .to_string()
}

pub fn status(port: u16) -> TunnelStatus {
    let Some(exe) = find() else {
        return TunnelStatus { message: "Tailscale staat niet op deze computer. Installeer de gratis app van tailscale.com, log in, en kom dan terug.".into(), ..Default::default() };
    };
    let (running, url) = match run(&exe, &["status", "--json"], Duration::from_secs(10)) {
        Ok((_, text)) => parse_status(&text),
        Err(e) => return TunnelStatus { installed: true, message: e, ..Default::default() },
    };
    if !running {
        return TunnelStatus { installed: true, message: "Tailscale is geïnstalleerd maar niet verbonden. Open de Tailscale-app en log in.".into(), ..Default::default() };
    }
    if url.is_empty() {
        return TunnelStatus { installed: true, running: true, message: "Tailscale geeft deze computer (nog) geen naam. Zet in het Tailscale-account MagicDNS en HTTPS aan.".into(), ..Default::default() };
    }
    let online = run(&exe, &["funnel", "status", "--json"], Duration::from_secs(10)).map(|(_, t)| parse_funnel(&t, &url, port)).unwrap_or(false);
    let message = if online { format!("Online op {url}. ChatGPT en Claude kunnen nu verbinden (na jouw Toestaan).") } else { "Klaar om online te zetten.".into() };
    TunnelStatus { installed: true, running: true, url, online, message, action_url: String::new() }
}

/// Online (aan) of terug naar alleen deze computer (uit).
pub fn set(port: u16, on: bool) -> TunnelStatus {
    let Some(exe) = find() else { return status(port) };
    let port_s = port.to_string();
    let args: Vec<&str> = if on { vec!["funnel", "--bg", &port_s] } else { vec!["funnel", "--https=443", "off"] };
    let result = run(&exe, &args, Duration::from_secs(20));
    let mut st = status(port);
    if let Ok((ok, text)) = result {
        let link = action_link(&text);
        if on && !st.online {
            st.action_url = link.clone();
            st.message = if !link.is_empty() {
                "Tailscale vraagt eerst om Funnel aan te zetten in je account. Open de link, keur goed, en druk daarna nog eens op Online zetten.".into()
            } else if !ok {
                format!("Online zetten lukte niet: {}", text.lines().last().unwrap_or("onbekende fout").chars().take(200).collect::<String>())
            } else {
                st.message
            };
        }
    }
    st
}

/// "Online zetten" of "Offline" vanuit ARNET: Funnel aan/uit én de instellingen bijwerken
/// (publiek adres, online-variant). Online kan alleen als de AI-koppeling zelf aan staat.
pub fn go_online(paths: &crate::store::Paths, on: bool) -> Result<TunnelStatus, String> {
    let mut s = crate::store::load_settings(paths)?;
    if on && !s.mcp_enabled {
        return Err("Zet eerst de AI-koppeling aan (en kies de rechten) voordat je hem online zet".into());
    }
    let st = set(s.mcp_http_port, on);
    if on && st.online {
        s.mcp_http_enabled = true;
        s.mcp_public_url = st.url.clone();
        crate::store::save_settings(paths, &s)?;
        crate::store::append_log(paths, "gebruiker", "AI-koppeling online gezet", &st.url)?;
    } else if !on {
        s.mcp_public_url.clear();
        crate::store::save_settings(paths, &s)?;
        crate::store::append_log(paths, "gebruiker", "AI-koppeling offline gezet", if st.online { "let op: Tailscale meldt hem nog als online" } else { "alleen op deze computer" })?;
    }
    Ok(st)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn status_en_funnel_worden_streng_gelezen() {
        let (run, url) = parse_status(r#"{"BackendState":"Running","Self":{"DNSName":"pc-van-jan.tail1234.ts.net."}}"#);
        assert!(run);
        assert_eq!(url, "https://pc-van-jan.tail1234.ts.net");
        assert_eq!(parse_status(r#"{"BackendState":"NeedsLogin","Self":{"DNSName":""}}"#), (false, String::new()));
        assert_eq!(parse_status("geen json").1, "");
        assert_eq!(parse_status(r#"{"BackendState":"Running","Self":{"DNSName":"rare/naam@x."}}"#).1, "", "geen vreemde tekens in het adres");
        let funnel = r#"{"TCP":{"443":{"HTTPS":true}},"Web":{"pc-van-jan.tail1234.ts.net:443":{"Handlers":{"/":{"Proxy":"http://127.0.0.1:8765"}}}},"AllowFunnel":{"pc-van-jan.tail1234.ts.net:443":true}}"#;
        assert!(parse_funnel(funnel, &url, 8765));
        assert!(!parse_funnel(funnel, &url, 9999), "andere poort is niet de onze");
        assert!(!parse_funnel(&funnel.replace("true}}", "false}}"), &url, 8765), "alleen binnen het eigen netwerk telt niet als online");
        assert!(!parse_funnel("{}", &url, 8765));
    }

    #[test]
    fn link_van_tailscale_wordt_gevonden_maar_geen_andere_links() {
        let t = "Funnel is not enabled on your tailnet.\nTo enable, visit:\n\n         https://login.tailscale.com/f/funnel?node=abc123\n";
        assert_eq!(action_link(t), "https://login.tailscale.com/f/funnel?node=abc123");
        assert_eq!(action_link("ga naar https://evil.example/login.tailscale.com/"), "");
    }

    #[test]
    fn zoekpaden_per_systeem() {
        let c = candidates();
        assert!(!c.is_empty());
        if cfg!(windows) {
            assert!(c.iter().any(|p| p.ends_with("Tailscale/tailscale.exe") || p.ends_with("Tailscale\\tailscale.exe")));
        }
    }
}
