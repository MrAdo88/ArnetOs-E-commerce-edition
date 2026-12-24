//! arnet-agentd — de agent-runtime van ARNET OS.
//!
//! Draait als systemd-gebruikersdienst of losse achtergronddienst. Elke ronde: noodstop lezen,
//! goedgekeurde acties uitvoeren, (demo) taken uitdelen, prestaties bewaken, dagelijkse briefing.
//!
//!   arnet-agentd                          blijvend draaien (standaard elke 15 seconden)
//!   arnet-agentd --once                   één ronde en stoppen
//!   arnet-agentd --interval 5             elke 5 seconden
//!   arnet-agentd --demo-interval 10       in demo-modus elke 10s een nieuwe taak (standaard 120)
//!   arnet-agentd --whatsapp-webhook 8766  luister ook op 127.0.0.1:8766 voor /webhooks/whatsapp
//!   arnet-agentd --webhook-only           alleen de lokale WhatsApp-webhook draaien (zonder lus)

use arnet_core::ai::Endpoints;
use arnet_core::mcp;
use arnet_core::runtime::{self, Options};
use arnet_core::secrets;
use arnet_core::store::{append_log, Paths};
use std::net::TcpListener;

const DEFAULT_INTERVAL: u64 = 15;

struct Args {
    once: bool,
    interval: u64,
    demo_interval: i64,
    whatsapp_webhook_port: Option<u16>,
    webhook_only: bool,
}

fn parse_args() -> Result<Args, String> {
    let mut args = Args {
        once: false,
        interval: DEFAULT_INTERVAL,
        demo_interval: Options::default().demo_interval_secs,
        whatsapp_webhook_port: None,
        webhook_only: false,
    };
    let mut it = std::env::args().skip(1);
    while let Some(a) = it.next() {
        match a.as_str() {
            "--once" => args.once = true,
            "--interval" => {
                args.interval = it
                    .next()
                    .and_then(|v| v.parse().ok())
                    .filter(|v| *v > 0)
                    .ok_or("--interval verwacht een aantal seconden groter dan 0")?;
            }
            "--demo-interval" => {
                args.demo_interval = it
                    .next()
                    .and_then(|v| v.parse().ok())
                    .filter(|v| *v >= 0)
                    .ok_or("--demo-interval verwacht een aantal seconden")?;
            }
            "--whatsapp-webhook" => {
                let port: u16 = it
                    .next()
                    .and_then(|v| v.parse().ok())
                    .filter(|p| *p >= 1024)
                    .ok_or("--whatsapp-webhook verwacht een poortnummer (1024–65535)")?;
                args.whatsapp_webhook_port = Some(port);
            }
            "--webhook-only" => args.webhook_only = true,
            "--version" => {
                println!("arnet-agentd {}", env!("CARGO_PKG_VERSION"));
                std::process::exit(0);
            }
            other => return Err(format!("Onbekende optie: {other}")),
        }
    }
    Ok(args)
}

fn run_webhook_server(paths: Paths, port: u16) -> Result<(), String> {
    let addr = format!("127.0.0.1:{port}");
    let listener = TcpListener::bind(&addr).map_err(|e| format!("Kan niet luisteren op {addr}: {e}"))?;
    let _ = append_log(
        &paths,
        "WhatsApp-webhook",
        "Gestart",
        &format!("http://{addr}/webhooks/whatsapp (arnet-agentd {})", env!("CARGO_PKG_VERSION")),
    );
    eprintln!("arnet-agentd WhatsApp-webhook luistert op http://{addr}/webhooks/whatsapp");
    let token_fn = || secrets::get("mcp_access_token").ok().flatten();
    mcp::serve_http(paths, Endpoints::default(), listener, &token_fn, &|| false)
}

fn main() {
    let args = match parse_args() {
        Ok(a) => a,
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(2);
        }
    };
    let paths = match Paths::for_user() {
        Ok(p) => p,
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(1);
        }
    };

    if args.webhook_only {
        let port = args.whatsapp_webhook_port.unwrap_or(8766);
        if let Err(e) = run_webhook_server(paths, port) {
            eprintln!("{e}");
            std::process::exit(1);
        }
        return;
    }

    if let Some(port) = args.whatsapp_webhook_port {
        let p = paths.clone();
        std::thread::spawn(move || {
            if let Err(e) = run_webhook_server(p, port) {
                eprintln!("WhatsApp-webhook gestopt: {e}");
            }
        });
    }

    let opts = Options { demo_interval_secs: args.demo_interval, ..Options::default() };
    if runtime::run_loop(&paths, env!("CARGO_PKG_VERSION"), args.interval, opts, args.once, false).is_err() {
        std::process::exit(1);
    }
}
