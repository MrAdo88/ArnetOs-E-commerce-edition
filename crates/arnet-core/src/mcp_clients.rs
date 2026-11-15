//! AI-apps op deze computer koppelen aan de MCP-brug (fase 1 van "AI-koppelingen", B120).
//!
//! Voor elke bekende AI-app maakt ARNET de kant-en-klare instelling met het pad van deze ARNET-app
//! (`<exe> --mcp`, stdio), plus korte stappen in gewone taal. De rechten blijven die van
//! Instellingen → AI Connect: een app die verbonden is, kan niet meer dan jij daar aanzet.
//!
//! `selftest` start ARNET zelf als MCP-server (precies zoals een AI-app doet), stuurt de handdruk en
//! vraagt de lijst met gereedschap op. Zo weet de gebruiker dat de koppeling echt werkt voordat hij
//! een app instelt.

use serde::Serialize;
use serde_json::{json, Value};
use std::io::{BufRead, Read, Write};
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct ClientConfig {
    /// Vaste id, bijv. "claude-app".
    pub id: &'static str,
    pub name: &'static str,
    /// "json", "toml" of "opdracht" (een regel voor de terminal).
    pub kind: &'static str,
    /// Waar het hoort, in gewone taal.
    pub place: &'static str,
    pub steps: Vec<&'static str>,
    /// De tekst om te plakken.
    pub text: String,
}

const NAME: &str = crate::mcp::SERVER_NAME;

fn pretty(v: &Value) -> String {
    serde_json::to_string_pretty(v).unwrap_or_default()
}

/// `{"mcpServers": {"arnet": {...}}}`: de vorm die de meeste apps gebruiken.
fn mcp_servers(exe: &str) -> String {
    pretty(&json!({ "mcpServers": { NAME: { "command": exe, "args": ["--mcp"] } } }))
}

/// Een TOML-tekst tussen aanhalingstekens, met de nodige escapes (Windows-paden hebben `\`).
fn toml_string(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c.is_control() => out.push_str(&format!("\\u{:04X}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// Een pad als één argument op de opdrachtregel. Dubbele aanhalingstekens werken in de Terminal
/// (macOS/Linux), PowerShell en de Opdrachtprompt (Windows); een pad bevat er zelf geen.
fn shell_arg(s: &str) -> String {
    format!("\"{}\"", s.replace('"', ""))
}

/// De instellingen voor alle bekende AI-apps, met `exe` als pad van deze ARNET-app.
pub fn client_configs(exe: &str) -> Vec<ClientConfig> {
    let servers = mcp_servers(exe);
    vec![
        ClientConfig {
            id: "claude-app",
            name: "Claude-app (Windows en Mac)",
            kind: "json",
            place: "claude_desktop_config.json",
            steps: vec!["Open de Claude-app → Instellingen → Ontwikkelaar → Configuratie bewerken.", "Plak de tekst hieronder in dat bestand (staat er al iets, voeg dan alleen het onderdeel \"arnet\" toe bij mcpServers).", "Sla op en start de Claude-app opnieuw."],
            text: servers.clone(),
        },
        ClientConfig {
            id: "claude-code",
            name: "Claude Code (terminal)",
            kind: "opdracht",
            place: "Terminal of PowerShell",
            steps: vec!["Open een terminal (Mac/Linux) of PowerShell (Windows).", "Plak de regel hieronder en druk op Enter.", "Typ in Claude Code /mcp om te zien dat \"arnet\" verbonden is."],
            text: format!("claude mcp add --scope user {NAME} -- {} --mcp", shell_arg(exe)),
        },
        ClientConfig {
            id: "cursor",
            name: "Cursor",
            kind: "json",
            place: "mcp.json in de map .cursor in je gebruikersmap",
            steps: vec!["Open Cursor → Instellingen → MCP → nieuwe MCP-server toevoegen (opent mcp.json).", "Plak de tekst hieronder (of voeg \"arnet\" toe bij mcpServers).", "Sla op; Cursor laat een groene stip zien als het werkt."],
            text: servers.clone(),
        },
        ClientConfig {
            id: "vscode",
            name: "VS Code (GitHub Copilot)",
            kind: "json",
            place: "mcp.json (gebruikersinstellingen van VS Code)",
            steps: vec!["Open VS Code → Opdrachtenpalet (Ctrl/Cmd+Shift+P) → \"MCP: Open User Configuration\".", "Plak de tekst hieronder (of voeg \"arnet\" toe bij servers).", "Sla op en kies in de Copilot-chat de modus Agent."],
            text: pretty(&json!({ "servers": { NAME: { "type": "stdio", "command": exe, "args": ["--mcp"] } } })),
        },
        ClientConfig {
            id: "windsurf",
            name: "Windsurf",
            kind: "json",
            place: "mcp_config.json (map .codeium/windsurf in je gebruikersmap)",
            steps: vec!["Open Windsurf → Instellingen → Cascade → MCP-servers → \"Bekijk ruwe configuratie\".", "Plak de tekst hieronder (of voeg \"arnet\" toe bij mcpServers).", "Sla op en vernieuw de MCP-servers."],
            text: servers.clone(),
        },
        ClientConfig {
            id: "codex",
            name: "OpenAI Codex (terminal en app)",
            kind: "toml",
            place: "config.toml in de map .codex in je gebruikersmap",
            steps: vec!["Open het bestand config.toml in de map .codex in je gebruikersmap (maak het aan als het er niet is).", "Plak de tekst hieronder onderaan het bestand.", "Start Codex opnieuw; met /mcp zie je \"arnet\"."],
            text: format!("[mcp_servers.{NAME}]\ncommand = {}\nargs = [\"--mcp\"]\n", toml_string(exe)),
        },
        ClientConfig {
            id: "gemini-cli",
            name: "Gemini CLI",
            kind: "json",
            place: "settings.json in de map .gemini in je gebruikersmap",
            steps: vec!["Open settings.json in de map .gemini in je gebruikersmap (maak het aan als het er niet is).", "Plak de tekst hieronder (of voeg \"arnet\" toe bij mcpServers).", "Start Gemini CLI opnieuw; met /mcp zie je \"arnet\"."],
            text: servers.clone(),
        },
        ClientConfig {
            id: "lm-studio",
            name: "LM Studio (lokale modellen)",
            kind: "json",
            place: "mcp.json van LM Studio",
            steps: vec!["Open LM Studio → tabblad Program → Install → Edit mcp.json.", "Plak de tekst hieronder (of voeg \"arnet\" toe bij mcpServers).", "Sla op; kies in een gesprek een model dat gereedschap kan gebruiken."],
            text: servers,
        },
    ]
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct SelfTest {
    pub ok: bool,
    /// Protocolversie uit de handdruk (leeg als die niet lukte).
    pub protocol: String,
    /// Namen van het gereedschap dat een AI-app nu ziet (volgens de rechten van dit moment).
    pub tools: Vec<String>,
    pub message: String,
}

/// Wat een AI-app als eerste stuurt: handdruk, "klaar", en de vraag welk gereedschap er is.
pub fn selftest_request() -> String {
    let msgs = [
        json!({"jsonrpc": "2.0", "id": 1, "method": "initialize", "params": {"protocolVersion": crate::mcp::PROTOCOL_VERSIONS[0], "capabilities": {}, "clientInfo": {"name": "ARNET-zelftest", "version": env!("CARGO_PKG_VERSION")}}}),
        json!({"jsonrpc": "2.0", "method": "notifications/initialized"}),
        json!({"jsonrpc": "2.0", "id": 2, "method": "tools/list"}),
    ];
    msgs.iter().map(|m| format!("{m}\n")).collect()
}

/// De antwoorden van de server beoordelen. Alleen "gelukt" als de handdruk én de lijst kloppen.
pub fn selftest_parse(output: impl BufRead) -> SelfTest {
    let mut protocol = String::new();
    let mut tools: Option<Vec<String>> = None;
    for line in output.lines().map_while(Result::ok) {
        let Ok(v) = serde_json::from_str::<Value>(&line) else { continue };
        match v["id"].as_i64() {
            Some(1) => protocol = v["result"]["protocolVersion"].as_str().unwrap_or("").to_string(),
            Some(2) => tools = v["result"]["tools"].as_array().map(|a| a.iter().filter_map(|t| t["name"].as_str().map(str::to_string)).collect()),
            _ => {}
        }
    }
    match (protocol.is_empty(), tools) {
        (false, Some(tools)) => {
            let only_stop = tools.iter().all(|t| t == "arnet_emergency_stop");
            let message = if only_stop {
                format!("De koppeling werkt (protocol {protocol}). Een AI-app ziet nu alleen de noodstop: zet hierboven de AI-koppeling en de gewenste rechten aan.")
            } else {
                format!("De koppeling werkt (protocol {protocol}). Een AI-app ziet nu {} gereedschappen, volgens de rechten hierboven.", tools.len())
            };
            SelfTest { ok: true, protocol, tools, message }
        }
        (true, _) => SelfTest { ok: false, protocol, tools: vec![], message: "ARNET gaf geen geldige MCP-handdruk.".into() },
        (false, None) => SelfTest { ok: false, protocol, tools: vec![], message: "De handdruk lukte, maar de lijst met gereedschap kwam niet.".into() },
    }
}

/// ARNET zelf starten zoals een AI-app dat doet (`<exe> --mcp`) en de koppeling echt testen.
pub fn selftest(exe: &Path, timeout: Duration) -> SelfTest {
    let fail = |m: String| SelfTest { ok: false, protocol: String::new(), tools: vec![], message: m };
    let mut child = match Command::new(exe).arg("--mcp").stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn() {
        Ok(c) => c,
        Err(e) => return fail(format!("ARNET kon zichzelf niet starten als koppeling: {e}")),
    };
    // Alles in één keer sturen en de invoer sluiten: de server antwoordt en stopt dan vanzelf.
    if let Some(mut stdin) = child.stdin.take() {
        if let Err(e) = stdin.write_all(selftest_request().as_bytes()) {
            let _ = child.kill();
            let _ = child.wait();
            return fail(format!("Versturen naar de koppeling mislukte: {e}"));
        }
    }
    let Some(mut stdout) = child.stdout.take() else {
        let _ = child.kill();
        let _ = child.wait();
        return fail("Geen uitvoer van de koppeling".into());
    };
    let (tx, rx) = std::sync::mpsc::channel();
    std::thread::spawn(move || {
        let mut buf = Vec::new();
        let _ = stdout.read_to_end(&mut buf);
        let _ = tx.send(buf);
    });
    let start = Instant::now();
    let out = rx.recv_timeout(timeout);
    // Hangt hij toch, dan stoppen we hem; anders is hij al klaar.
    if out.is_err() {
        let _ = child.kill();
    }
    let _ = child.wait();
    match out {
        Ok(buf) => selftest_parse(buf.as_slice()),
        Err(_) => fail(format!("De koppeling antwoordde niet binnen {} seconden.", start.elapsed().as_secs())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::store::{save_settings, Paths, Settings};

    const WIN: &str = r#"C:\Program Files\ARNET Desktop\arnet-command-center.exe"#;

    #[test]
    fn instellingen_voor_alle_apps_zijn_geldig_en_bevatten_het_pad() {
        let list = client_configs(WIN);
        assert_eq!(list.len(), 8);
        let mut ids: Vec<_> = list.iter().map(|c| c.id).collect();
        ids.dedup();
        assert_eq!(ids.len(), 8, "unieke id's");
        for c in &list {
            assert!(!c.steps.is_empty() && !c.place.is_empty(), "{}", c.id);
            match c.kind {
                "json" => {
                    let v: Value = serde_json::from_str(&c.text).unwrap();
                    let srv = if c.id == "vscode" { &v["servers"]["arnet"] } else { &v["mcpServers"]["arnet"] };
                    assert_eq!(srv["command"], WIN, "{}: pad exact, ook met spaties en backslashes", c.id);
                    assert_eq!(srv["args"], json!(["--mcp"]));
                }
                "toml" => {
                    assert!(c.text.contains(r#"command = "C:\\Program Files\\ARNET Desktop\\arnet-command-center.exe""#), "{}", c.text);
                    assert!(c.text.contains("args = [\"--mcp\"]"));
                }
                "opdracht" => assert_eq!(c.text, format!("claude mcp add --scope user arnet -- \"{WIN}\" --mcp")),
                other => panic!("onbekend soort {other}"),
            }
        }
        assert_eq!(serde_json::from_str::<Value>(&list.iter().find(|c| c.id == "vscode").unwrap().text).unwrap()["servers"]["arnet"]["type"], "stdio");
    }

    #[test]
    fn toml_tekst_kan_geen_extra_regels_of_sleutels_injecteren() {
        assert_eq!(toml_string("a\"b\nc\\d"), r#""a\"b\nc\\d""#);
        assert_eq!(shell_arg("/x \"y\""), "\"/x y\"");
    }

    #[test]
    fn zelftest_tegen_de_echte_server_volgt_de_rechten() {
        let d = tempfile::tempdir().unwrap();
        let p = Paths { config_dir: d.path().join("c"), data_dir: d.path().join("d") };
        let run = |p: &Paths| {
            let mut out = Vec::new();
            crate::mcp::serve(p.clone(), crate::ai::Endpoints::default(), selftest_request().as_bytes(), &mut out).unwrap();
            selftest_parse(out.as_slice())
        };
        // Standaard uit: werkt, maar alleen de noodstop.
        let t = run(&p);
        assert!(t.ok && t.protocol == crate::mcp::PROTOCOL_VERSIONS[0], "{t:?}");
        assert_eq!(t.tools, vec!["arnet_emergency_stop"]);
        assert!(t.message.contains("alleen de noodstop"));
        // Met leesrecht: meer gereedschap, nog steeds geen schrijven.
        save_settings(&p, &Settings { mcp_enabled: true, mcp_scopes: vec!["lezen".into()], ..Settings::default() }).unwrap();
        let t = run(&p);
        assert!(t.ok && t.tools.len() > 1 && t.tools.iter().any(|x| x == "arnet_list_agents"), "{t:?}");
        assert!(!t.tools.iter().any(|x| x == "arnet_assign_task"), "geen opdrachten zonder recht 'taken'");
    }

    #[test]
    fn zelftest_zegt_eerlijk_als_het_niet_lukt() {
        assert!(!selftest_parse("".as_bytes()).ok);
        assert!(!selftest_parse("{\"jsonrpc\":\"2.0\",\"id\":1,\"result\":{\"protocolVersion\":\"2025-06-18\"}}\n".as_bytes()).ok);
        let t = selftest(Path::new("/bestaat/niet/arnet"), Duration::from_secs(2));
        assert!(!t.ok && t.message.contains("niet starten"), "{t:?}");
    }
}
