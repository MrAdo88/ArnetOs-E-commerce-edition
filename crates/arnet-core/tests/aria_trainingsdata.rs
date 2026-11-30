//! Trainingsvoorbeelden in precies de vorm van de app (B389): ARIA stelt elke voorbeeldvraag via `assistent::ask_agent`,
//! zoals in de app, aan een nagebootste Ollama die de echte opdracht (systeeminstructie + vraag, met het eerdere
//! gesprek erin) opneemt en het gegeven ideale antwoord (JSON) teruggeeft. Zo komen de trainingsvoorbeelden exact
//! overeen met wat het model in de app krijgt, en zie je of ARNET's eigen controles het ideale antwoord ongemoeid laten.
//!
//!   ARNET_ARIA_VOORBEELDEN=voorbeelden.jsonl ARNET_ARIA_TRAIN=train.jsonl \
//!   cargo test --test aria_trainingsdata -- --ignored --nocapture
//!
//! Elke regel van de invoer: {"id", "vraag", "vervolg" (bool), "ideaal": {"antwoord", "taken": [...], "onthouden": [...]}}.
//! Uitvoer per regel: {"id", "messages": [system, user, assistant]}, plus `ARNET_ARIA_TRAIN.verschillen` met de
//! voorbeelden waarvan ARNET het antwoord veranderde (die horen niet in de training tot ze zijn verbeterd).

use arnet_core::ai::Endpoints;
use arnet_core::store::{Paths, Settings};
use arnet_core::{assistent, db};
use serde_json::{json, Value};
use std::fmt::Write as _;
use std::io::{BufRead, BufReader, Read};
use std::net::TcpListener;
use std::sync::{Arc, Mutex};

/// Nagebootste Ollama: onthoudt elke /api/generate-opdracht en antwoordt met `antwoord`.
fn nep_ollama(antwoord: Arc<Mutex<String>>, opgenomen: Arc<Mutex<Vec<Value>>>) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { continue };
            let mut reader = BufReader::new(stream.try_clone().unwrap());
            let mut eerste = String::new();
            if reader.read_line(&mut eerste).is_err() {
                continue;
            }
            let mut lengte = 0usize;
            loop {
                let mut l = String::new();
                if reader.read_line(&mut l).is_err() || l == "\r\n" || l.is_empty() {
                    break;
                }
                if let Some(v) = l.to_lowercase().strip_prefix("content-length:") {
                    lengte = v.trim().parse().unwrap_or(0);
                }
            }
            let mut body = vec![0u8; lengte];
            let _ = reader.read_exact(&mut body);
            let pad = eerste.split_whitespace().nth(1).unwrap_or("").to_string();
            let reactie = if pad.starts_with("/api/generate") || pad.starts_with("/api/chat") {
                let v: Value = serde_json::from_slice(&body).unwrap_or(Value::Null);
                opgenomen.lock().unwrap().push(v);
                let tekst = antwoord.lock().unwrap().clone();
                json!({"response": tekst, "message": {"role": "assistant", "content": tekst}, "done": true, "prompt_eval_count": 10, "eval_count": 10}).to_string()
            } else if pad.starts_with("/api/version") {
                json!({"version": "0.5.0"}).to_string()
            } else if pad.starts_with("/api/tags") {
                json!({"models": [{"name": "opname:1", "size": 1, "details": {"parameter_size": "7.6B"}}]}).to_string()
            } else {
                json!({"models": []}).to_string()
            };
            let _ = std::io::Write::write_fmt(&mut stream, format_args!("HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{reactie}", reactie.len()));
        }
    });
    url
}

#[test]
#[ignore = "maakt trainingsvoorbeelden; vraagt ARNET_ARIA_VOORBEELDEN en ARNET_ARIA_TRAIN"]
fn trainingsvoorbeelden_in_de_vorm_van_de_app() {
    let (Ok(invoer), Ok(uit)) = (std::env::var("ARNET_ARIA_VOORBEELDEN"), std::env::var("ARNET_ARIA_TRAIN")) else {
        eprintln!("ARNET_ARIA_VOORBEELDEN of ARNET_ARIA_TRAIN niet gezet: overgeslagen");
        return;
    };
    let antwoord = Arc::new(Mutex::new(String::new()));
    let opgenomen = Arc::new(Mutex::new(Vec::new()));
    let url = nep_ollama(antwoord.clone(), opgenomen.clone());
    let dir = tempfile::tempdir().unwrap();
    let paths = Paths { config_dir: dir.path().join("config"), data_dir: dir.path().join("data") };
    let conn = db::open(&paths).unwrap();
    let settings = Settings { ai_provider: "ollama".into(), ai_model: "opname:1".into(), ollama_url: url, ..Settings::default() };
    let e = Endpoints::default();
    let mut train = String::new();
    let mut verschillen = String::new();
    let mut gesprek: Option<i64> = None;
    let (mut goed, mut anders) = (0, 0);
    for regel in std::fs::read_to_string(&invoer).unwrap().lines().filter(|l| !l.trim().is_empty()) {
        let v: Value = serde_json::from_str(regel).expect("geldige JSON per regel");
        let (id, vraag) = (v["id"].as_str().unwrap(), v["vraag"].as_str().unwrap());
        let ideaal = v["ideaal"].to_string();
        if !v["vervolg"].as_bool().unwrap_or(false) {
            gesprek = None;
        }
        *antwoord.lock().unwrap() = ideaal.clone();
        opgenomen.lock().unwrap().clear();
        let view = assistent::ask_agent(&conn, &paths, &settings, &e, assistent::ARIA, gesprek, vraag).expect("ARIA");
        gesprek = Some(view.conversation.id);
        let verzoeken = opgenomen.lock().unwrap().clone();
        // Het verzoek van ARIA zelf: dat met het JSON-antwoordformaat in de systeeminstructie.
        let Some(verzoek) = verzoeken.iter().find(|r| r["system"].as_str().is_some_and(|s| s.contains("\"antwoord\""))) else {
            writeln!(verschillen, "{id}: geen modelvraag (ARNET antwoordde zelf): {}", view.messages.last().map(|m| m.content.as_str()).unwrap_or("")).unwrap();
            anders += 1;
            continue;
        };
        let getoond = view.messages.last().map(|m| m.content.clone()).unwrap_or_default();
        let bedoeld = v["ideaal"]["antwoord"].as_str().unwrap_or("").trim().to_string();
        if !getoond.starts_with(&bedoeld) {
            writeln!(verschillen, "{id}: ARNET veranderde het antwoord\n  bedoeld: {bedoeld}\n  getoond: {}", getoond.replace('\n', " ")).unwrap();
            anders += 1;
            continue;
        }
        goed += 1;
        let rij = json!({"id": id, "messages": [
            {"role": "system", "content": verzoek["system"]},
            {"role": "user", "content": verzoek["prompt"]},
            {"role": "assistant", "content": ideaal}
        ]});
        train.push_str(&rij.to_string());
        train.push('\n');
    }
    std::fs::write(&uit, train).unwrap();
    std::fs::write(format!("{uit}.verschillen"), &verschillen).unwrap();
    eprintln!("ARIA-TRAIN goed={goed} anders={anders}");
}
