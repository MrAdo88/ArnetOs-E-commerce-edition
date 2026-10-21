//! arnet-agentd — de agent-runtime van ARNET OS.
//!
//! Draait als systemd-gebruikersdienst. Elke ronde: noodstop lezen, goedgekeurde acties
//! uitvoeren, (demo) taken uitdelen, prestaties bewaken, dagelijkse briefing maken.
//!
//!   arnet-agentd               blijvend draaien (standaard elke 15 seconden)
//!   arnet-agentd --once        één ronde en stoppen
//!   arnet-agentd --interval 5  elke 5 seconden
//!   arnet-agentd --demo-interval 10  in demo-modus elke 10 seconden een nieuwe taak (standaard 120)

use arnet_core::runtime::{self, Options, RuntimeStatus};
use arnet_core::store::{append_log, emergency_active, load_settings, now, Paths};
use arnet_core::db;
use std::thread::sleep;
use std::time::Duration;

const DEFAULT_INTERVAL: u64 = 15;

struct Args {
    once: bool,
    interval: u64,
    demo_interval: i64,
}

fn parse_args() -> Result<Args, String> {
    let mut args = Args { once: false, interval: DEFAULT_INTERVAL, demo_interval: Options::default().demo_interval_secs };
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
            "--version" => {
                println!("arnet-agentd {}", env!("CARGO_PKG_VERSION"));
                std::process::exit(0);
            }
            other => return Err(format!("Onbekende optie: {other}")),
        }
    }
    Ok(args)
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

    let mut status = RuntimeStatus {
        version: env!("CARGO_PKG_VERSION").into(),
        pid: std::process::id(),
        started_at: now(),
        tick_seconds: args.interval,
        ..Default::default()
    };
    if !args.once {
        let _ = append_log(&paths, "Agent-runtime", "Gestart", &format!("Versie {}", status.version));
    }

    // Stream-assistent: de Twitch-chat meelezen (alleen lezen) in een eigen draad; die luistert
    // zelf naar de noodstop en naar het ingestelde kanaal.
    if !args.once {
        let chat_paths = paths.clone();
        std::thread::spawn(move || arnet_core::stream::chat_supervisor(&chat_paths, arnet_core::stream::TWITCH_CHAT_URL));
    }

    let opts = Options { demo_interval_secs: args.demo_interval, ..Options::default() };
    let mut conn = None;
    let mut was_paused = false;
    loop {
        // Bij een databasefout de verbinding opnieuw openen in de volgende ronde.
        if conn.is_none() {
            conn = db::open(&paths).map_err(|e| status.last_error = Some(e)).ok();
        }
        if let Some(c) = &conn {
            match runtime::tick(c, &paths, &opts) {
                Ok(report) => {
                    status.paused = report.paused;
                    status.last_error = None;
                }
                Err(e) => {
                    eprintln!("Fout in ronde: {e}");
                    status.last_error = Some(e);
                    conn = None;
                }
            }
        }
        // Overgang naar/van pauze één keer vastleggen.
        let paused = emergency_active(&paths);
        if paused != was_paused {
            let action = if paused { "Gepauzeerd door noodstop" } else { "Hervat na noodstop" };
            let _ = append_log(&paths, "Agent-runtime", action, "");
            was_paused = paused;
        }
        status.paused = paused;
        status.demo_mode = load_settings(&paths).map(|s| s.demo_mode).unwrap_or(false);
        status.last_tick = now();
        if let Err(e) = runtime::write_status(&paths, &status) {
            eprintln!("Kan status niet schrijven: {e}");
        }
        if args.once {
            if status.last_error.is_some() {
                std::process::exit(1);
            }
            break;
        }
        sleep(Duration::from_secs(args.interval));
    }
}
