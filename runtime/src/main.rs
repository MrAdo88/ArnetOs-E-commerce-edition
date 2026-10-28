//! arnet-agentd — de agent-runtime van ARNET OS.
//!
//! Draait als systemd-gebruikersdienst. Elke ronde: noodstop lezen, goedgekeurde acties
//! uitvoeren, (demo) taken uitdelen, prestaties bewaken, dagelijkse briefing maken.
//!
//!   arnet-agentd               blijvend draaien (standaard elke 15 seconden)
//!   arnet-agentd --once        één ronde en stoppen
//!   arnet-agentd --interval 5  elke 5 seconden
//!   arnet-agentd --demo-interval 10  in demo-modus elke 10 seconden een nieuwe taak (standaard 120)

use arnet_core::runtime::{self, Options};
use arnet_core::store::Paths;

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

    let opts = Options { demo_interval_secs: args.demo_interval, ..Options::default() };
    if runtime::run_loop(&paths, env!("CARGO_PKG_VERSION"), args.interval, opts, args.once, false).is_err() {
        std::process::exit(1);
    }
}
