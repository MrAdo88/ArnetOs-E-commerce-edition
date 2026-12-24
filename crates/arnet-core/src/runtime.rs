//! Eén ronde ("tick") van de agent-runtime, plus de hartslag die het Command Center leest.
//!
//! Vóór ELKE actie wordt de noodstop opnieuw gelezen. Staat die aan, dan stopt de ronde
//! direct en doet geen enkele agent nog iets.

use crate::ai::Endpoints;
use crate::approvals::{self, Request, ACTIE, UITGAVE};
use crate::boekhouding;
use crate::ceo::{self, CEO};
use crate::db::err;
use crate::demo::{self, Outcome};
use crate::dropshipping;
use crate::facturatie;
use crate::growth;
use crate::growth_content;
use crate::growth_auto;
use crate::growth_channels;
use crate::ad_actions;
use crate::measure;
use crate::klantenservice;
use crate::marketing;
use crate::finance;
use crate::notify;
use crate::shopify;
use crate::stream;
use crate::store::{append_log, emergency_active, load_settings, Paths, Settings};
use crate::tasks;
use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use std::fs;

pub const DEMO_RESULT: &str = "Demo: uitgevoerd — er is niets echt veranderd";

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct RuntimeStatus {
    pub version: String,
    pub pid: u32,
    pub started_at: String,
    pub last_tick: String,
    pub tick_seconds: u64,
    pub paused: bool,
    pub demo_mode: bool,
    pub last_error: Option<String>,
    /// Laatste periode waarin geen runtime draaide (B91): app dicht, slaapstand of computer uit.
    /// Planningen in die periode volgen het inhaalbeleid van de planner.
    #[serde(default)]
    pub last_gap_from: Option<String>,
    #[serde(default)]
    pub last_gap_to: Option<String>,
}

/// Hoe lang zonder hartslag telt als "ARNET draaide niet" (B91).
pub const GAP_SECONDS: i64 = 180;

/// Was er een onderbreking tussen de vorige hartslag en nu? Geeft (van, tot) in UTC.
pub fn gap_since(previous_tick: &str, now: chrono::DateTime<chrono::Utc>, tick_seconds: u64) -> Option<(String, String)> {
    let prev = chrono::DateTime::parse_from_rfc3339(previous_tick).ok()?.with_timezone(&chrono::Utc);
    let limit = GAP_SECONDS.max(3 * tick_seconds as i64);
    ((now - prev).num_seconds() > limit).then(|| (previous_tick.to_string(), now.to_rfc3339_opts(chrono::SecondsFormat::Secs, true)))
}

pub fn write_status(paths: &Paths, status: &RuntimeStatus) -> Result<(), String> {
    fs::create_dir_all(&paths.data_dir).map_err(|e| e.to_string())?;
    let tmp = paths.runtime_file().with_extension("tmp");
    fs::write(&tmp, serde_json::to_string_pretty(status).map_err(|e| e.to_string())?).map_err(|e| e.to_string())?;
    fs::rename(&tmp, paths.runtime_file()).map_err(|e| e.to_string())
}

pub fn read_status(paths: &Paths) -> Option<RuntimeStatus> {
    serde_json::from_str(&fs::read_to_string(paths.runtime_file()).ok()?).ok()
}

/// Draait de runtime? Ja als de laatste hartslag recent genoeg is (3 rondes).
pub fn is_alive(status: &RuntimeStatus) -> bool {
    chrono::DateTime::parse_from_rfc3339(&status.last_tick)
        .map(|t| (chrono::Utc::now() - t.with_timezone(&chrono::Utc)).num_seconds() <= 3 * status.tick_seconds.max(1) as i64)
        .unwrap_or(false)
}

/// Draait er al een andere runtime (ander proces, recente hartslag)?
pub fn other_alive(paths: &Paths) -> bool {
    read_status(paths).is_some_and(|s| s.pid != std::process::id() && is_alive(&s))
}

/// De vaste lus van de agent-runtime: elke `interval` seconden één ronde, met hartslag
/// (`runtime.json`) en de overgangen van de noodstop in het logboek. Gebruikt door `arnet-agentd`
/// (Linux, systemd-dienst) en door de app zelf als er geen dienst draait (Windows, macOS, of Linux
/// zonder ARNET OS; B52). Met `yield_to_other` slaat deze lus rondes over zolang een andere runtime
/// leeft, zodat nooit twee runtimes tegelijk werken. `once`: één ronde; dan `Err` bij een fout.
pub fn run_loop(paths: &Paths, version: &str, interval: u64, opts: Options, once: bool, yield_to_other: bool) -> Result<(), String> {
    let interval = interval.max(1);
    let mut status = RuntimeStatus {
        version: version.into(),
        pid: std::process::id(),
        started_at: crate::store::now(),
        tick_seconds: interval,
        ..Default::default()
    };
    if !once {
        let _ = append_log(paths, "Agent-runtime", "Gestart", &format!("Versie {}", status.version));
        // Stream-assistent: de Twitch-chat meelezen (alleen lezen) in een eigen draad; die luistert
        // zelf naar de noodstop en naar het ingestelde kanaal.
        let chat_paths = paths.clone();
        std::thread::spawn(move || stream::chat_supervisor(&chat_paths, stream::TWITCH_CHAT_URL));
    }
    // Vorige hartslag (van welke runtime dan ook): lag die lang geleden, dan draaide ARNET niet.
    let mut previous_tick = read_status(paths).map(|s| {
        status.last_gap_from = s.last_gap_from.clone();
        status.last_gap_to = s.last_gap_to.clone();
        s.last_tick
    });
    let mut conn = None;
    let mut was_paused = false;
    loop {
        if yield_to_other && other_alive(paths) {
            // De andere runtime houdt de hartslag bij; geen valse onderbreking als wij overnemen.
            previous_tick = read_status(paths).map(|s| s.last_tick);
            if once {
                return Ok(());
            }
            std::thread::sleep(std::time::Duration::from_secs(interval));
            continue;
        }
        // Proxy uit Instellingen (bedrijfsnetwerk) voor alle internetverbindingen van deze ronde.
        if let Ok(s) = load_settings(paths) {
            crate::http::set_proxy(&s.proxy_url);
        }
        // Bij een databasefout de verbinding opnieuw openen in de volgende ronde.
        if conn.is_none() {
            conn = crate::db::open(paths).map_err(|e| status.last_error = Some(e)).ok();
        }
        // Onderbreking vastleggen (één keer, met van/tot), vóór de ronde: de planner haalt in.
        if let Some(prev) = previous_tick.take().filter(|p| !p.is_empty()) {
            if let Some((from, to)) = gap_since(&prev, chrono::Utc::now(), interval) {
                let _ = append_log(paths, "Agent-runtime", "ARNET draaide niet", &format!("van {from} tot {to} (app dicht, slaapstand of computer uit); gemiste planningen volgen het inhaalbeleid"));
                status.last_gap_from = Some(from);
                status.last_gap_to = Some(to);
            }
        }
        if let Some(c) = &conn {
            match tick(c, paths, &opts) {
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
        let paused = emergency_active(paths);
        if paused != was_paused {
            let action = if paused { "Gepauzeerd door noodstop" } else { "Hervat na noodstop" };
            let _ = append_log(paths, "Agent-runtime", action, "");
            was_paused = paused;
        }
        status.paused = paused;
        status.demo_mode = load_settings(paths).map(|s| s.demo_mode).unwrap_or(false);
        status.last_tick = crate::store::now();
        previous_tick = Some(status.last_tick.clone());
        if let Err(e) = write_status(paths, &status) {
            eprintln!("Kan status niet schrijven: {e}");
        }
        if once {
            return status.last_error.map_or(Ok(()), Err);
        }
        std::thread::sleep(std::time::Duration::from_secs(interval));
    }
}

#[derive(Debug, Default, PartialEq)]
pub struct Report {
    pub paused: bool,
    /// Aantal werkstromen dat de takenmotor in deze ronde bewerkte.
    pub work: usize,
    /// Aantal geplande uitvoeringen (planner, B89) dat in deze ronde startte.
    pub automations: usize,
    /// Acties van de verbeterlus (B63): voorstellen, testen, terugdraaien.
    pub improvements: usize,
    pub executed: usize,
    /// Shopify gesynchroniseerd in deze ronde: Some(Ok) gelukt, Some(Err) mislukt.
    pub shopify: Option<Result<(), String>>,
    /// bol.com/WooCommerce die in deze ronde opnieuw zijn gelezen (B212).
    pub channels: Vec<&'static str>,
    /// Voorraad gelijk houden (B212): uitkomst als er in deze ronde vergeleken is.
    pub stock_sync: Option<Result<crate::voorraadsync::Outcome, String>>,
    /// Verkopen elders van de leidende voorraad afhalen (B349): uitkomst als de optie aan staat.
    pub stock_deduct: Option<Result<crate::voorraadsync::Outcome, String>>,
    /// Werkstromen die een gebeurtenis (lage voorraad, B331) in deze ronde startte.
    pub events: usize,
    pub demo_task: Option<i64>,
    pub signals: usize,
    /// Nieuwe veilige interne onderzoeken uit geverifieerde echte agentfouten.
    pub proactive_tasks: usize,
    /// Afgeronde lokale, verifieerbare interne onderzoeken uit echte gegevens.
    pub researched_tasks: usize,
    /// Aantal proactieve onderzoeken dat via duurzame specialistische werkstappen is afgerond.
    pub delegated_research: usize,
    pub briefing: bool,
    /// Financieel dagoverzicht gemaakt in deze ronde.
    pub finance_report: bool,
    /// Aantal nieuwe boekingen van de Boekhouding-agent.
    pub booked: usize,
    /// Klantmails gelezen in deze ronde: Some(Ok(nieuw)) of Some(Err).
    pub support: Option<Result<usize, String>>,
    /// Dagelijkse Dropshipping-controle gedaan in deze ronde.
    pub dropship_check: bool,
    /// OBS gelezen in deze ronde: Some(Ok) of Some(Err) (alleen als OBS-meelezen aanstaat).
    pub obs: Option<Result<(), String>>,
    /// Advertentiecijfers gelezen in deze ronde: Some(Ok(aantal adviezen)) of Some(Err).
    pub marketing: Option<Result<usize, String>>,
    /// B350: cijfers van TikTok/Instagram in deze ronde gelezen (één keer per dag, alleen als gekoppeld).
    pub social_stats: bool,
    /// Aantal meldingen dat de Executive Assistant verstuurd heeft.
    pub notified: usize,
    /// Growth Commander: geplande analyse gedaan in deze ronde (stand Geassisteerd of Autopilot).
    pub growth_scheduled: Option<Result<growth_auto::Scheduled, String>>,
    /// Growth Commander: video's die de autopilot in deze ronde goedkeurde.
    pub autopilot_approved: usize,
}

pub struct Options {
    /// Minimale tijd tussen twee demotaken.
    pub demo_interval_secs: i64,
    /// Geen nieuwe demotaken zolang er zoveel goedkeuringen wachten.
    pub max_pending: i64,
    /// Elke zoveel minuten de winkelgegevens uit Shopify lezen.
    pub shopify_interval_mins: i64,
    pub endpoints: Endpoints,
    /// Programma voor bureaubladmeldingen.
    pub desktop_program: String,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            demo_interval_secs: 120,
            max_pending: 5,
            shopify_interval_mins: 15,
            endpoints: Endpoints::default(),
            desktop_program: notify::DESKTOP_PROGRAM.into(),
        }
    }
}

struct Paused;

fn guard(paths: &Paths) -> Result<(), Paused> {
    if emergency_active(paths) {
        Err(Paused)
    } else {
        Ok(())
    }
}

/// Eén ronde. Fouten in één onderdeel stoppen de rest niet; de eerste fout wordt teruggegeven.
pub fn tick(conn: &Connection, paths: &Paths, opts: &Options) -> Result<Report, String> {
    let mut report = Report::default();
    // FastPath fase 4: alles in een ronde is achtergrondwerk.
    match crate::fastpath_lokaal::als_achtergrond(|| run(conn, paths, opts, &mut report)) {
        Ok(()) => Ok(report),
        Err(Step::Paused) => {
            report.paused = true;
            Ok(report)
        }
        Err(Step::Failed(e)) => Err(e),
    }
}

enum Step {
    Paused,
    Failed(String),
}

impl From<Paused> for Step {
    fn from(_: Paused) -> Self {
        Step::Paused
    }
}

impl From<String> for Step {
    fn from(e: String) -> Self {
        Step::Failed(e)
    }
}

/// B517: zo vaak (minuten) leest ARNET de winkelrechten opnieuw zolang er een actie op een recht wacht.
const RECHTEN_OPNIEUW_MINUTEN: i64 = 2;

fn run(conn: &Connection, paths: &Paths, opts: &Options, report: &mut Report) -> Result<(), Step> {
    guard(paths)?;
    let settings = load_settings(paths)?;

    // 1. Goedgekeurde acties uitvoeren (demo: niets echt doen, wel vastleggen).
    for a in approvals::to_execute(conn)? {
        guard(paths)?;
        let task = tasks::get(conn, a.task_id)?;
        if !task.demo {
            // App-koppelingen (B71): mail, afspraken, posts, Notion, webhooks (ongeacht de agent).
            if crate::apps::execute(conn, paths, &a, &|app| crate::apps_gebruik::performer(&settings, &opts.endpoints, app))? {
                report.executed += 1;
                continue;
            }
            // Echte uitvoering: per agent. Facturatie verstuurt goedgekeurde facturen en herinneringen.
            let send = |m: &facturatie::Mail| send_mail(&settings, m);
            let done = match a.agent_id.as_str() {
                facturatie::AGENT_ID => facturatie::execute(conn, paths, &settings, &a, &send)?,
                klantenservice::AGENT_ID => klantenservice::execute(conn, paths, &a, &send)?,
                growth::AGENT_ID => {
                    growth_content::execute(conn, paths, &a, &|| {
                        growth_content::youtube_client(&settings, &opts.endpoints).map(|c| Box::new(c) as Box<dyn growth_content::Publisher>)
                    })? || growth_channels::execute(
                        conn,
                        paths,
                        &a,
                        &|| growth_channels::tiktok_client(&settings, &opts.endpoints).map(|c| Box::new(c) as Box<dyn growth_channels::TikTokApi>),
                        &|| growth_channels::pinterest_client(conn, &settings, &opts.endpoints).map(|c| Box::new(c) as Box<dyn growth_channels::PinterestApi>),
                    )? || ad_actions::execute(conn, paths, &a, &|| ad_actions::meta_writer(&opts.endpoints).map(|w| Box::new(w) as Box<dyn ad_actions::AdWriter>))?
                }
                _ => false,
            };
            report.executed += done as usize;
            continue;
        }
        approvals::mark_executed(conn, a.id)?;
        tasks::set_status(conn, task.id, tasks::KLAAR, Some(DEMO_RESULT))?;
        append_log(paths, &a.agent_name, "Actie uitgevoerd (demo)", &format!("{} — er is niets echt veranderd", a.title))?;
        report.executed += 1;
    }

    // 1a. Growth Commander: afgewezen plaatsingen bijwerken, afgebroken uploads als "onzeker" markeren.
    guard(paths)?;
    growth_content::step(conn)?;
    ad_actions::step(conn)?;
    crate::apps::step(conn, paths)?;
    // B517: acties die op een winkelrecht wachten. Hooguit elke paar minuten de rechten opnieuw lezen (alleen lezen);
    // is het recht er nu, dan gaan ze vanzelf door.
    if !crate::apps::waiting_for_rights(conn)?.is_empty() {
        guard(paths)?;
        let last = crate::winkelrechten::laatst_gecontroleerd(conn)?.unwrap_or_default();
        if last < crate::store::minutes_ago(RECHTEN_OPNIEUW_MINUTEN) {
            let _ = crate::winkelrechten::check(conn, &settings);
        }
        report.executed += crate::apps::resume_waiting(conn, paths, &|app| crate::apps_gebruik::performer(&settings, &opts.endpoints, app))?;
    }
    // TikTok verwerkt video's na het uploaden; elke paar minuten navragen of ze geplaatst zijn.
    if growth_channels::poll_due(conn)? {
        guard(paths)?;
        if let Ok(c) = growth_channels::tiktok_client(&settings, &opts.endpoints) {
            growth_channels::poll_tiktok(conn, paths, &c)?;
        }
    }

    // 1a1. Planner (B89): geplande en terugkerende taken worden werkstromen (zelfde regels).
    guard(paths)?;
    report.automations = crate::planner::tick(conn, paths, chrono::Utc::now())?;

    // 1a1b. Als-Dan Bedrijfsregels: reageert op echte lokale gebeurtenissen (altijd achter noodstop en cooldown).
    guard(paths)?;
    let _ = crate::regels::tick(conn, paths)?;

    // 1a1c. Terugkerende Facturen (Retainers): maakt alleen conceptfacturen aan op de geplande datum, verstuurt nooit zelf.
    guard(paths)?;
    let _ = crate::retainers::generate_due(conn, paths)?;

    // 1a2. Takenmotor (B61): werkstromen die agents zelf plannen en uitvoeren.
    // Neural FastPath fase 1: in de geheugennoodstand wacht werk dat een lokaal model moet laden (instelling,
    // standaard uit). Het blijft in de wachtrij en gaat verder zodra er weer ruimte is. Goedgekeurde acties gaan door.
    guard(paths)?;
    // FastPath fase 4: hetzelfde als de gebruiker nu op een lokaal antwoord wacht (hooguit twee minuten).
    let ai_wacht = crate::resourcemonitor::achtergrond_wacht(conn, paths, &settings) || crate::fastpath_lokaal::gebruiker_gaat_voor(&settings);
    report.work = crate::werk::ronde(conn, paths, &settings, &opts.endpoints, !ai_wacht)?;

    // 1a2b. Assistent (B80): klaar werk van het team als één antwoord in het gesprek zetten.
    guard(paths)?;
    crate::assistent::follow_up(conn, paths, &settings, &opts.endpoints)?;

    // 1a2c. ARIA kijkt concepten na (ronde 3, optie B): aangemelde tekstconcepten bij Goedkeuringen krijgen één
    // AI-nakijkronde. Niet blokkerend voor de gebruiker (de kaart toont intussen "ARIA kijkt dit na…"); wacht net als
    // ander AI-werk in de geheugennoodstand. Een fout hier mag de rest van de ronde niet tegenhouden.
    guard(paths)?;
    if !ai_wacht {
        if let Err(e) = crate::nakijken::ronde(conn, paths, &settings, &opts.endpoints) {
            append_log(paths, "ARIA", "Concepten nakijken mislukt", &e)?;
        }
    }

    // 1a3. Verbeterlus (B63): alleen voor agents waarvoor de gebruiker het beleid aanzette.
    guard(paths)?;
    if !ai_wacht {
        report.improvements = crate::verbetering::tick(conn, paths, &settings, &opts.endpoints)?;
    }

    // 1b. Facturatie-agent: afgewezen verzendingen terug naar concept, herinneringen aanvragen.
    guard(paths)?;
    facturatie::step(conn, paths)?;

    // 1c. Klantenservice-agent: nieuwe klantmails lezen (alleen lezen) en concepten schrijven.
    guard(paths)?;
    klantenservice::revert_rejected(conn)?;
    // Met AI-concepten wacht ook dit in de geheugennoodstand: de mails blijven op de server en komen daarna.
    let mail_wacht = ai_wacht && settings.support_ai;
    if !mail_wacht && klantenservice::is_configured(&settings) && klantenservice::check_due(conn)? {
        report.support = Some(support_step(conn, paths, &settings, &opts.endpoints));
    }

    // 2. Shopify-agent: winkelgegevens lezen (echt, alleen lezen).
    if shopify::is_configured(&settings) && shopify::sync_due(conn, opts.shopify_interval_mins)? {
        guard(paths)?;
        report.shopify = Some(shopify_step(conn, paths, &settings));
    }

    // 2a. bol.com en WooCommerce lezen (B212, elk kwartier als gekoppeld), daarna voorraad gelijk houden:
    // alleen als de gebruiker het aanzette en er een nieuwe momentopname is. Zet klaar via de gewone regels.
    guard(paths)?;
    report.channels = crate::voorraadsync::refresh_channels(conn, paths, opts.shopify_interval_mins)?;
    let cfg = crate::voorraadsync::config(conn)?;
    if crate::voorraadsync::triggered(cfg.enabled, matches!(report.shopify, Some(Ok(()))), &report.channels) {
        guard(paths)?;
        report.stock_sync = Some(crate::voorraadsync::run(conn, paths, &settings, crate::shopify_schrijven::AGENT_ID, &cfg.master));
    }
    // 2a1. Twee richtingen (B349): alleen als de gebruiker de optie aanzette. Nieuwe verkoopregels in andere winkels
    // (elk één keer) per SKU van de leidende voorraad afhalen; via de gewone regels (goedkeuring of routine).
    if crate::voorraadsync::aftrek_config(conn)?.enabled {
        guard(paths)?;
        report.stock_deduct = Some(crate::voorraadsync::aftrek_run(conn, paths, &settings, crate::shopify_schrijven::AGENT_ID, &cfg.master));
    }
    // 2a2. Gebeurtenis (B331): na nieuwe Shopify-gegevens het team inzetten voor producten die bijna op zijn,
    // alleen als de gebruiker dat aanzette (nooit dubbel, met daglimiet). Het werk loopt daarna via de takenmotor.
    if matches!(report.shopify, Some(Ok(()))) {
        guard(paths)?;
        // Een fout hier mag de rest van de ronde (Finance, boekhouding, marketing) niet tegenhouden.
        report.events = match crate::gebeurtenissen::check_low_stock(conn, paths) {
            Ok(r) => r.iter().filter(|r| r.root_id > 0).count(),
            Err(e) => {
                append_log(paths, "Gebeurtenis", "Lage voorraad controleren mislukt", &e)?;
                0
            }
        };
    }

    // 2a3. Zakelijke gebeurtenissen (B348): factuur betaald, offerte geaccepteerd, nieuwe klant. Alleen wat de gebruiker
    // aanzette; er wordt een conceptopdracht klaargezet, nooit iets verstuurd.
    guard(paths)?;
    match crate::gebeurtenissen::check_business(conn, paths) {
        Ok(r) => report.events += r.iter().filter(|r| r.root_id > 0).count(),
        Err(e) => append_log(paths, "Gebeurtenis", "Gebeurtenissen controleren mislukt", &e)?,
    }

    // 2b. Finance-agent: één keer per dag het financiële overzicht (rekent alleen, betaalt niets).
    guard(paths)?;
    report.finance_report = finance::daily_report(conn, paths)?.is_some();

    // 2c. Boekhouding-agent: nieuwe verkopen en goedgekeurde uitgaven boeken (dient nooit iets in).
    guard(paths)?;
    report.booked = boekhouding::book(conn, paths)?;

    // 2c2. Dropshipping-agent: dagelijkse controle van bestellingen en marges (bestelt nooit iets).
    guard(paths)?;
    report.dropship_check = dropshipping::daily_check(conn, paths, &settings)?;

    // 2d. Marketing-agent: advertentiecijfers lezen (alleen lezen) en advies geven (verandert niets).
    if marketing::is_configured(&settings) && marketing::sync_due(conn)? {
        guard(paths)?;
        report.marketing = Some(marketing_step(conn, paths, &settings, &opts.endpoints.meta));
        // Stop-loss op de verse cijfers (goedkeuring vragen, of pauzeren als dat vooraf is toegestaan).
        if settings.stop_loss_cents > 0 {
            guard(paths)?;
            ad_actions::stop_loss(conn, paths, &settings, &|| ad_actions::meta_writer(&opts.endpoints).map(|w| Box::new(w) as Box<dyn ad_actions::AdWriter>))?;
        }
    }

    // 2d2. Growth Commander: GA4 en Search Console lezen (alleen lezen), elke paar uur.
    if measure::is_configured(&settings) && measure::connected(conn)? && measure::sync_due(conn)? {
        guard(paths)?;
        measure::mark_attempt(conn)?;
        if let Err(e) = measure::access_token(&settings, &opts.endpoints).and_then(|t| measure::sync(conn, paths, &settings, &opts.endpoints, &t)) {
            let _ = conn.execute("INSERT INTO ga_sync (id, last_error) VALUES (1, ?1) ON CONFLICT(id) DO UPDATE SET last_error = ?1", [&e]);
        }
    }

    // 2d2b. B350: cijfers van TikTok en Instagram lezen (alleen lezen), één keer per dag per gekoppeld kanaal.
    // Een fout per kanaal staat in het bestand met de stand; alleen een schrijffout komt in het logboek.
    guard(paths)?;
    report.social_stats = match crate::sociale_cijfers::dagelijks(conn, paths, &settings, &opts.endpoints) {
        Ok(done) => done,
        Err(e) => {
            // Hooguit eens per ±2 uur (sociale_cijfers onthoudt het); een volle schijf mag de rest van de ronde niet stoppen.
            let _ = append_log(paths, crate::growth::AGENT_ID, "Cijfers van sociale media bewaren mislukt", &e);
            false
        }
    };

    // 2d3. Growth Commander: dagelijkse analyse en experimenten beoordelen (Geassisteerd en Autopilot),
    // en de autopilot (geplande video's privé naar YouTube, binnen de daglimiet; nooit iets dat geld kost).
    if settings.growth_mode != "adviseur" && growth_auto::analysis_due(conn)? {
        guard(paths)?;
        report.growth_scheduled = Some(growth_auto::scheduled(conn, paths, &settings));
    }
    if settings.growth_mode == "autopilot" && growth_auto::autopilot_due(conn)? {
        guard(paths)?;
        report.autopilot_approved = growth_auto::autopilot(conn, paths, &settings, &crate::db::today())?.approved;
    }

    // 2e. Stream-assistent: OBS-status lezen (alleen Get…-verzoeken, nooit starten of stoppen).
    if settings.obs_enabled {
        guard(paths)?;
        let password = crate::secrets::get("obs_password").ok().flatten();
        report.obs = Some(stream::poll_obs(conn, &settings, password.as_deref()).map(|_| ()));
    }

    // 2g. Exposure (Fase 5, B256): actieve, door de gebruiker goedgekeurde Groot Exposure-Plannen
    // autonoom één stap verder brengen (met noodstop-check en altijd goedkeuring voor externe acties).
    guard(paths)?;
    if let Ok(active_plans) = conn
        .prepare("SELECT id FROM exposure_plans WHERE status = 'actief' ORDER BY id ASC LIMIT 3")
        .and_then(|mut s| s.query_map([], |r| r.get::<_, i64>(0))?.collect::<Result<Vec<_>, _>>())
    {
        for pid in active_plans {
            guard(paths)?;
            let _ = crate::exposure_plan::run_plan_tick(conn, paths, &settings, &opts.endpoints, pid);
        }
    }

    // 3. Demo: de CEO-agent deelt een nieuwe taak uit.
    if demo_work_allowed(settings.demo_mode, settings.welcome_done, crate::onboarding::load(paths).finished) && demo_due(conn, opts)? && approvals::pending_count(conn)? < opts.max_pending {
        guard(paths)?;
        report.demo_task = Some(demo_step(conn, paths)?);
    }

    // 4. CEO-agent: prestaties bewaken en de dagelijkse briefing.
    guard(paths)?;
    report.signals = ceo::evaluate(conn, paths)?.len();
    // Nieuwe proactieve voorstellen zijn interne taken, geen externe uitvoeringen.
    // Gebruik alleen echte gegevens en respecteer de centrale noodstop.
    guard(paths)?;
    #[cfg(not(test))]
    let (woo_configured, bol_configured) = (crate::woo::is_configured(), crate::bol::is_configured());
    #[cfg(test)]
    let (woo_configured, bol_configured) = (false, false);
    report.proactive_tasks = crate::proactive::tick_with_channels(
        conn, paths, !settings.demo_mode, shopify::is_configured(&settings), woo_configured, bol_configured,
    )?;
    guard(paths)?;
    // Fase 2B: meerdere specialistische, uitsluitend lokale en leesbare gegevenscontroles.
    // Geen model/extern netwerk en geen zelfstandige ingrepen in het bedrijf.
    guard(paths)?;
    report.delegated_research = crate::research_delegation::tick(conn, paths, !settings.demo_mode)?;
    guard(paths)?;
    if !ai_wacht {
        report.briefing = ceo::daily_briefing(conn, paths, &settings, &opts.endpoints)?.is_some();
    }

    // 4b. B415: uitgestelde nacontrole (na ≥ 5 min) en eind-van-de-dagcontrole voor winkelroutines (alleen lezen, nooit opnieuw schrijven).
    guard(paths)?;
    let _ = crate::bedrijfsacties::recheck_if_due(conn, paths, &settings, &opts.endpoints);

    // 5. Executive Assistant: meldingen verzamelen en (gebundeld) versturen.
    let channels = notify::channels(&settings, &opts.endpoints.callmebot, &opts.desktop_program)?;
    if channels.any() {
        guard(paths)?;
        notify::collect(conn, &settings)?;
        guard(paths)?;
        report.notified = notify::deliver(conn, paths, &settings, &channels)?.sent;
    }

    // 6. FastPath fase 5: is er rust en ruimte, dan het overzicht van één recent gesprek klaarzetten. Bijzaak: een fout telt niet.
    guard(paths)?;
    let _ = crate::fastpath::bereid_voor(conn, paths);
    Ok(())
}

/// E-mail via de eigen e-mailserver; het wachtwoord komt uit de keyring (niet nodig voor localhost).
fn send_mail(settings: &Settings, mail: &facturatie::Mail) -> Result<(), String> {
    let local = settings.smtp_host == "127.0.0.1" || settings.smtp_host == "localhost";
    let password = if local { None } else { crate::secrets::get("smtp_password")? };
    if !local && password.is_none() {
        return Err("Sla eerst het wachtwoord van je e-mail op (Instellingen → Facturen)".into());
    }
    facturatie::smtp_send(&facturatie::Smtp::from_settings(settings, password.as_deref()), mail)
}

/// Eén leesronde van de Klantenservice-agent. Een fout stopt de runtime niet.
fn support_step(conn: &Connection, paths: &Paths, settings: &Settings, endpoints: &crate::ai::Endpoints) -> Result<usize, String> {
    let local = settings.imap_host == "127.0.0.1" || settings.imap_host == "localhost";
    let result = (|| {
        let password = if local { None } else { crate::secrets::get("smtp_password")? };
        let (uidvalidity, last_uid) = conn
            .query_row("SELECT uidvalidity, last_uid FROM support_state WHERE id = 1", [], |r| Ok((r.get(0)?, r.get(1)?)))
            .unwrap_or((None, 0));
        let (validity, raw) = klantenservice::fetch_new(settings, password.as_deref(), uidvalidity, last_uid)?;
        klantenservice::store_new(conn, settings, endpoints, validity, &raw)
    })();
    match result {
        Ok(0) => Ok(0),
        Ok(n) => {
            let task = tasks::create(conn, klantenservice::AGENT_ID, "Klantmails lezen", "Nieuwe klantvragen met een conceptantwoord", false)?;
            let text = format!("{n} nieuwe klantvraag/vragen, conceptantwoorden klaar om te controleren");
            tasks::set_status(conn, task.id, tasks::KLAAR, Some(&text))?;
            append_log(paths, &task.agent_name, "Klantmails gelezen", &text)?;
            Ok(n)
        }
        Err(e) => {
            klantenservice::record_error(conn, &e)?;
            append_log(paths, "Klantenservice", "Klantmails lezen mislukt", &e)?;
            Err(e)
        }
    }
}

/// Eén leesronde van de Marketing-agent (alleen GET-verzoeken). Een fout stopt de runtime niet.
fn marketing_step(conn: &Connection, paths: &Paths, settings: &Settings, base: &str) -> Result<usize, String> {
    marketing::mark_attempt(conn)?;
    let result = crate::secrets::get("meta_access_token")
        .and_then(|t| t.ok_or_else(|| "Sla eerst de Meta-toegangssleutel op (Instellingen → Marketing)".to_string()))
        .and_then(|token| marketing::sync(conn, base, &marketing::normalize_account(&settings.meta_ad_account_id).unwrap_or_default(), &token));
    match result {
        Ok(_) => marketing::advise(conn, paths),
        Err(e) => {
            marketing::record_error(conn, &e)?;
            append_log(paths, "Marketing", "Advertentiecijfers lezen mislukt", &e)?;
            Err(e)
        }
    }
}

/// Eén leesronde van de Shopify-agent. Een fout stopt de runtime niet: de taak mislukt,
/// de fout wordt bewaard en over een kwartier wordt het opnieuw geprobeerd.
fn shopify_step(conn: &Connection, paths: &Paths, settings: &Settings) -> Result<(), String> {
    shopify::mark_attempt(conn)?;
    let task = tasks::create(conn, "shopify", "Winkelgegevens ophalen (alleen lezen)", "Producten, voorraad en bestellingen van de laatste 30 dagen", false)?;
    tasks::set_status(conn, task.id, tasks::BEZIG, None)?;
    let result = shopify::access_token(settings).and_then(|token| shopify::sync(conn, &shopify::shop_url(settings)?, &token));
    match result {
        Ok(r) => {
            let mut text = format!("{}: {} producten, {} bestellingen (30 dagen) gelezen", r.shop.name, r.products, r.orders);
            if !r.low_stock.is_empty() {
                text.push_str(&format!(". Bijna uitverkocht: {}", r.low_stock.join(", ")));
            }
            tasks::set_status(conn, task.id, tasks::KLAAR, Some(&text))?;
            append_log(paths, &task.agent_name, "Winkelgegevens gelezen", &text)?;
            Ok(())
        }
        Err(e) => {
            shopify::record_error(conn, &e)?;
            tasks::set_status(conn, task.id, tasks::MISLUKT, Some(&e))?;
            append_log(paths, &task.agent_name, "Winkelgegevens lezen mislukt", &e)?;
            Err(e)
        }
    }
}

/// Mag de CEO-agent nog voorbeeldtaken en voorbeeldvoorstellen uitdelen? Alleen in demo-modus én zolang de
/// gebruiker de welkomstwizard niet heeft afgerond. Daarna heeft hij een eigen team: voorbeeldwerk ("3
/// producten bijna uitverkocht: Bamboe telefoonhoes …", "12 facturen versturen") staat dan tussen zijn echte
/// werk en lijkt op echt werk (klanttest UX-007, akkoord founder 21-11). De voorbeeldcijfers op het
/// dashboard blijven, met het label "Voorbeeld".
///
/// Ook niet zolang de wizard nog openstaat (`welcome_seen` is dan nog onwaar): anders staat er na de wizard
/// toch een voorbeeldtaak die tijdens het invullen is aangemaakt. Voorbeeldwerk is er dus alleen voor wie de
/// wizard heeft overgeslagen en ARNET eerst wil bekijken.
pub fn demo_work_allowed(demo_mode: bool, welcome_seen: bool, wizard_finished: bool) -> bool {
    demo_mode && welcome_seen && !wizard_finished
}

fn demo_due(conn: &Connection, opts: &Options) -> Result<bool, String> {
    let Some(last) = tasks::last_demo_created(conn)? else { return Ok(true) };
    let last = chrono::DateTime::parse_from_rfc3339(&last).map_err(|e| e.to_string())?;
    Ok((chrono::Utc::now() - last.with_timezone(&chrono::Utc)).num_seconds() >= opts.demo_interval_secs)
}

fn demo_step(conn: &Connection, paths: &Paths) -> Result<i64, String> {
    let step = demo::step(&crate::edition::current().id, tasks::demo_count(conn)?);
    let task = tasks::create(conn, step.agent, step.task, "Voorbeeldtaak (demo-modus)", true)?;
    append_log(paths, CEO, "Taak toegewezen (demo)", &format!("{} → {}", task.agent_name, task.title))?;
    tasks::set_status(conn, task.id, tasks::BEZIG, None)?;
    match &step.outcome {
        Outcome::Done(result) => {
            tasks::set_status(conn, task.id, tasks::KLAAR, Some(result))?;
            append_log(paths, &task.agent_name, "Taak afgerond (demo)", &format!("{}: {result}", task.title))?;
        }
        Outcome::Fail(why) => {
            tasks::set_status(conn, task.id, tasks::MISLUKT, Some(why))?;
            append_log(paths, &task.agent_name, "Taak mislukt (demo)", &format!("{}: {why}", task.title))?;
        }
        Outcome::Spend { title, detail, cents, platform } => {
            let req = Request { task_id: task.id, agent_id: step.agent, kind: UITGAVE, title, detail, amount_cents: Some(*cents), platform: Some(platform) };
            approvals::request(conn, paths, req)?;
        }
        Outcome::Action { title, detail, cents } => {
            let req = Request { task_id: task.id, agent_id: step.agent, kind: ACTIE, title, detail, amount_cents: *cents, platform: None };
            approvals::request(conn, paths, req)?;
        }
    }
    Ok(task.id)
}

/// Verwijdert uitsluitend demotaken en hun goedkeuringen.
/// CEO-signalen kunnen op echte winkelgegevens berusten en hebben geen demo-vlag:
/// deze gegevens mogen daarom nooit ongezien mee gewist worden.
pub fn clear_demo(conn: &Connection, paths: &Paths) -> Result<(), String> {
    conn.execute_batch(
        "BEGIN;
         DELETE FROM approvals WHERE task_id IN (SELECT id FROM tasks WHERE demo = 1);
         DELETE FROM tasks WHERE demo = 1;
         COMMIT;",
    )
    .map_err(err)?;
    append_log(paths, "gebruiker", "Demogegevens gewist", "")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::approvals::{GEBLOKKEERD, WACHT};
    use crate::db::open_in_memory;
    use crate::store::{now, read_log, save_settings, set_emergency_stop, Settings};

    fn setup() -> (tempfile::TempDir, Paths, Connection, Options) {
        let d = tempfile::tempdir().unwrap();
        let p = Paths { config_dir: d.path().join("c"), data_dir: d.path().join("d") };
        // Geen AI bereikbaar in tests: de briefing gebruikt de vaste tekst.
        // Bureaubladmeldingen via `true`: lukt altijd, zonder echt scherm.
        // welcome_done: de wizard is gezien (overgeslagen); alleen dan deelt de CEO-agent voorbeeldwerk uit (UX-007).
        save_settings(&p, &Settings { ollama_url: "http://127.0.0.1:9".into(), quiet_from: 0, quiet_until: 0, welcome_done: true, ..Settings::default() }).unwrap();
        let opts = Options { demo_interval_secs: 0, max_pending: 5, desktop_program: notify::test_desktop_program(true), ..Options::default() };
        (d, p, open_in_memory().unwrap(), opts)
    }

    /// ARIA kijkt concepten na: de runtime doet de nakijkronde (niet de plek die het concept klaarzette). Eerst staat de
    /// goedkeuring er met "bezig", na een ronde met de uitkomst; met de noodstop gebeurt er niets.
    #[test]
    fn nakijkronde_loopt_in_de_runtime() {
        let (_d, p, conn, opts) = setup();
        save_settings(&p, &Settings { demo_mode: false, ..load_settings(&p).unwrap() }).unwrap();
        tick(&conn, &p, &opts).unwrap(); // eenmalig werk van de dag (briefing e.d.) zonder bereikbare AI
        let antwoord = serde_json::json!({"ok": true, "punten": [], "verbeterd": ""}).to_string();
        let (url, h) = crate::ai::tests::serve(vec![(
            "200 OK",
            serde_json::json!({"choices": [{"message": {"content": antwoord}}], "usage": {"prompt_tokens": 10, "completion_tokens": 5}}).to_string(),
        )]);
        let s = Settings { aria_nakijken: true, ai_provider: "compatibel".into(), ai_model: "test".into(), ai_compat_url: url, ..load_settings(&p).unwrap() };
        save_settings(&p, &s).unwrap();
        let payload = serde_json::json!({"to": "klant@voorbeeld.nl", "subject": "Hoi", "body": "Beste klant, je pakket is onderweg."});
        let act = crate::apps::propose(&conn, &p, "assistent", "google", "mail_versturen", "Mail versturen aan klant@voorbeeld.nl", "x", &payload, None).unwrap();
        assert_eq!(approvals::get(&conn, act.approval_id).unwrap().nakijk.unwrap().status, crate::nakijken::BEZIG);
        crate::store::set_emergency_stop(&p, true, "test").unwrap();
        assert!(tick(&conn, &p, &opts).unwrap().paused);
        assert_eq!(approvals::get(&conn, act.approval_id).unwrap().nakijk.unwrap().status, crate::nakijken::BEZIG, "noodstop: geen ronde");
        crate::store::set_emergency_stop(&p, false, "").unwrap();
        tick(&conn, &p, &opts).unwrap();
        assert_eq!(h.join().unwrap().len(), 1);
        let a = approvals::get(&conn, act.approval_id).unwrap();
        assert_eq!((a.nakijk.unwrap().status.as_str(), a.status.as_str()), (crate::nakijken::OK, approvals::WACHT));
    }

    /// Neural FastPath fase 1: in de geheugennoodstand blijft werk onaangeroerd in de wachtrij; daarna gaat het verder.
    #[test]
    fn geheugennood_laat_achtergrondwerk_wachten_en_herstelt() {
        use crate::resourcemonitor::tests::NEP_RAM;
        let (_d, p, conn, opts) = setup();
        let mut s = load_settings(&p).unwrap();
        s.demo_mode = false;
        s.geheugen_bescherming = true;
        save_settings(&p, &s).unwrap();
        let w = crate::werk::create(&conn, &p, &crate::werk::NewWork { agent_id: "marketing".into(), title: "Proef".into(), description: "Proef".into(), required_outputs: String::new(), acceptance_criteria: String::new(), priority: 2 }).unwrap();
        NEP_RAM.with(|r| r.set(Some(Some((16_000, 300)))));
        // Onderbroken werk: het herstel (en dus ook goedgekeurde acties) gaat in de noodstand wel door.
        let o = crate::werk::create(&conn, &p, &crate::werk::NewWork { agent_id: "marketing".into(), title: "Onderbroken".into(), description: "Proef".into(), required_outputs: String::new(), acceptance_criteria: String::new(), priority: 2 }).unwrap();
        conn.execute("UPDATE work_items SET state = ?1, lease_until = NULL WHERE id = ?2", rusqlite::params![crate::werk::RUNNING, o.id]).unwrap();
        let r = tick(&conn, &p, &opts).unwrap();
        assert_eq!((r.work, r.briefing), (0, false), "ook de briefing laadt nu geen model");
        let nu = crate::werk::get(&conn, w.id).unwrap();
        assert_eq!((nu.state.as_str(), nu.attempts), (crate::werk::QUEUED, 0), "wachten kost geen poging");
        assert_eq!(crate::werk::get(&conn, o.id).unwrap().state, crate::werk::QUEUED, "herstel ging door");
        NEP_RAM.with(|r| r.set(Some(Some((16_000, 9_000)))));
        let r = tick(&conn, &p, &opts).unwrap();
        assert!(r.work >= 1 && r.briefing, "daarna haalt ARNET het in");
    }

    #[test]
    fn run_loop_once_writes_a_heartbeat_and_yields_to_another_runtime() {
        let (_d, p, _conn, opts) = setup();
        // Eén ronde: hartslag met dit proces en de opgegeven versie.
        run_loop(&p, "test 1", 15, opts, true, true).unwrap();
        let s = read_status(&p).unwrap();
        assert_eq!((s.pid, s.version.as_str(), s.tick_seconds), (std::process::id(), "test 1", 15));
        assert!(is_alive(&s) && !other_alive(&p), "eigen hartslag telt niet als 'een andere runtime'");

        // Een andere runtime (ander proces) leeft: de app-lus wijkt en schrijft niets.
        let other = RuntimeStatus { pid: std::process::id() + 1, last_tick: crate::store::now(), tick_seconds: 15, version: "dienst".into(), ..Default::default() };
        write_status(&p, &other).unwrap();
        assert!(other_alive(&p));
        let opts = Options { demo_interval_secs: 0, desktop_program: notify::test_desktop_program(true), ..Options::default() };
        run_loop(&p, "test 2", 15, opts, true, true).unwrap();
        assert_eq!(read_status(&p).unwrap(), other, "geen tweede runtime tegelijk");

        // Zonder wijken (de systemd-dienst) werkt de lus wel.
        let opts = Options { demo_interval_secs: 0, desktop_program: notify::test_desktop_program(true), ..Options::default() };
        run_loop(&p, "dienst 2", 15, opts, true, false).unwrap();
        assert_eq!(read_status(&p).unwrap().version, "dienst 2");
    }

    #[test]
    fn emergency_stop_means_nothing_happens() {
        let (_d, p, conn, opts) = setup();
        set_emergency_stop(&p, true, "test").unwrap();
        let before = read_log(&p, 100).unwrap().len();
        let r = tick(&conn, &p, &opts).unwrap();
        assert!(r.paused);
        assert_eq!(tasks::demo_count(&conn).unwrap(), 0);
        assert_eq!(read_log(&p, 100).unwrap().len(), before, "geen enkele actie gelogd");
    }

    #[test]
    fn demo_runs_scenario_with_approvals_and_limits() {
        let (_d, p, conn, mut opts) = setup();
        opts.max_pending = 10;
        let mut reports = Vec::new();
        for _ in 0..demo::SCENARIO.len() {
            reports.push(tick(&conn, &p, &opts).unwrap());
        }
        assert!(reports[0].briefing, "eerste ronde maakt de briefing");
        assert_eq!(tasks::demo_count(&conn).unwrap(), demo::SCENARIO.len() as i64);
        let all = approvals::list(&conn, None, 100).unwrap();
        // Meta €30 (wacht), facturen (wacht), prijs (wacht), proefbestelling €18,50
        // (dropshipping hard €25 → wacht), Google €80 (wacht: marketing €100, niets goedgekeurd).
        assert_eq!(all.len(), 5);
        assert!(all.iter().all(|a| a.status == WACHT));
        // Dropshipping: 3 demotaken mislukt — die tellen niet als echte cijfers en geven geen signaal.
        let drop = crate::agents::get(&conn, "dropshipping").unwrap();
        assert_eq!((drop.kpi.failed, drop.kpi.demo_tasks), (0, 4));
        assert!(drop.signal.is_none());
        assert!(all.iter().all(|a| a.demo), "alle goedkeuringen komen uit de demo");
    }

    #[test]
    fn approved_demo_action_is_executed_once_and_logged() {
        let (_d, p, conn, opts) = setup();
        tick(&conn, &p, &opts).unwrap(); // voorraad
        tick(&conn, &p, &opts).unwrap(); // Meta Ads €30 → wacht
        let a = approvals::list(&conn, Some(WACHT), 10).unwrap().remove(0);
        approvals::decide(&conn, &p, a.id, true, "gebruiker").unwrap();
        let r = tick(&conn, &p, &opts).unwrap();
        assert_eq!(r.executed, 1);
        let t = tasks::get(&conn, a.task_id).unwrap();
        assert_eq!((t.status.as_str(), t.result.as_deref()), (tasks::KLAAR, Some(DEMO_RESULT)));
        assert_eq!(tick(&conn, &p, &opts).unwrap().executed, 0, "niet nog een keer");
        assert!(read_log(&p, 100).unwrap().iter().any(|e| e.action == "Actie uitgevoerd (demo)"));
    }

    #[test]
    fn stop_between_approval_and_execution_blocks_execution() {
        let (_d, p, conn, opts) = setup();
        tick(&conn, &p, &opts).unwrap();
        tick(&conn, &p, &opts).unwrap();
        let a = approvals::list(&conn, Some(WACHT), 10).unwrap().remove(0);
        approvals::decide(&conn, &p, a.id, true, "gebruiker").unwrap();
        set_emergency_stop(&p, true, "toch niet").unwrap();
        assert!(tick(&conn, &p, &opts).unwrap().paused);
        assert_eq!(approvals::to_execute(&conn).unwrap().len(), 1, "wacht tot de noodstop eraf is");
        set_emergency_stop(&p, false, "").unwrap();
        assert_eq!(tick(&conn, &p, &opts).unwrap().executed, 1);
    }

    #[test]
    fn demo_pauses_when_too_many_approvals_wait() {
        let (_d, p, conn, mut opts) = setup();
        opts.max_pending = 1;
        tick(&conn, &p, &opts).unwrap(); // voorraad
        tick(&conn, &p, &opts).unwrap(); // Meta → wacht (1)
        assert!(tick(&conn, &p, &opts).unwrap().demo_task.is_none());
    }

    #[test]
    fn blocked_spending_in_demo() {
        let (_d, p, conn, opts) = setup();
        crate::agents::set_limits(&conn, &p, "marketing", 0, Some(1_000)).unwrap();
        tick(&conn, &p, &opts).unwrap();
        tick(&conn, &p, &opts).unwrap(); // €30 > €10 → geblokkeerd
        let a = approvals::list(&conn, None, 1).unwrap().remove(0);
        assert_eq!(a.status, GEBLOKKEERD);
    }

    #[test]
    fn demo_off_creates_no_tasks() {
        let (_d, p, conn, opts) = setup();
        let s = Settings { demo_mode: false, ..load_settings(&p).unwrap() };
        save_settings(&p, &s).unwrap();
        tick(&conn, &p, &opts).unwrap();
        assert_eq!(tasks::demo_count(&conn).unwrap(), 0);
    }

    #[test]
    fn status_file_and_liveness() {
        let (_d, p, _conn, _opts) = setup();
        let mut s = RuntimeStatus { tick_seconds: 10, last_tick: now(), ..Default::default() };
        write_status(&p, &s).unwrap();
        assert!(is_alive(&read_status(&p).unwrap()));
        s.last_tick = "2020-01-01T00:00:00Z".into();
        assert!(!is_alive(&s));
    }

    #[test]
    fn shopify_agent_reads_store_and_retries_later() {
        let (_d, p, conn, opts) = setup();
        let (url, h) = crate::ai::tests::serve(vec![
            ("200 OK", crate::shopify::tests::shop_body()),
            ("200 OK", crate::shopify::tests::products_body()),
            ("200 OK", crate::shopify::tests::orders_body()),
        ]);
        let s = Settings { shopify_shop: url, demo_mode: false, ..load_settings(&p).unwrap() };
        save_settings(&p, &s).unwrap();
        // Zonder opgeslagen sleutel mislukt de leesronde netjes (taak 'mislukt', geen crash).
        let token_missing = tick(&conn, &p, &opts).unwrap();
        assert!(matches!(token_missing.shopify, Some(Err(_))), "zonder sleutel mislukt de taak netjes");
        let t = tasks::list(&conn, 1).unwrap().remove(0);
        assert_eq!((t.agent_id.as_str(), t.status.as_str(), t.demo), ("shopify", tasks::MISLUKT, false));
        assert!(tick(&conn, &p, &opts).unwrap().shopify.is_none(), "niet elke ronde opnieuw");

        // Met een geldige sleutel: momentopname + samenvatting.
        let r = shopify::sync(&conn, &shopify::shop_url(&s).unwrap(), "tok").unwrap();
        h.join().unwrap();
        assert_eq!(r.low_stock, vec!["Bamboe telefoonhoes"]);
        assert_eq!(shopify::summary(&conn).unwrap().orders_today, 1);
    }

    #[test]
    fn voorraad_gelijk_houden_alleen_na_nieuwe_gegevens() {
        let (_d, p, conn, opts) = setup();
        save_settings(&p, &Settings { demo_mode: false, ..load_settings(&p).unwrap() }).unwrap();
        crate::voorraadsync::set_config(&conn, &p, true, "shopify").unwrap();
        let r = tick(&conn, &p, &opts).unwrap();
        assert!(r.channels.is_empty() && r.stock_sync.is_none(), "geen gekoppelde winkels of nieuwe gegevens: niets klaargezet");
        assert!(r.stock_deduct.is_none(), "B349: verkopen elders afhalen staat standaard uit");
        assert_eq!(crate::approvals::pending_count(&conn).unwrap(), 0);
    }

    /// B349: met de optie aan haalt de runtime een nieuwe WooCommerce-verkoop één keer van de bol.com-voorraad af.
    #[test]
    fn b349_runtime_haalt_verkoop_elders_een_keer_af() {
        let (_d, p, conn, opts) = setup();
        save_settings(&p, &Settings { demo_mode: false, ..load_settings(&p).unwrap() }).unwrap();
        conn.execute("INSERT INTO bol_offers (offer_id, ean, reference, price_cents, tiered, stock, corrected_stock, on_hold) VALUES ('b1', '871', 'HOES-1', 2495, 0, 5, 5, 0)", []).unwrap();
        crate::voorraadsync::set_config(&conn, &p, false, "bol").unwrap();
        crate::voorraadsync::set_aftrek(&conn, &p, true).unwrap();
        conn.execute("INSERT INTO channel_sales (channel, line_id, order_id, at, day, sku, ean, quantity, seen_at) VALUES ('woo', 'L1', 'O1', ?1, '2099-01-01', 'hoes-1', '', 2, ?1)", ["2099-01-01T00:00:00Z"]).unwrap();
        let r = tick(&conn, &p, &opts).unwrap();
        let o = r.stock_deduct.expect("optie aan: aftrek gedraaid").unwrap();
        assert_eq!((o.routine, o.waiting), (0, 1), "{o:?}");
        assert_eq!(crate::approvals::pending_count(&conn).unwrap(), 1);
        let o2 = tick(&conn, &p, &opts).unwrap().stock_deduct.unwrap().unwrap();
        assert_eq!((o2.routine, o2.waiting), (0, 0), "nooit dubbel");
    }

    #[test]
    fn bookkeeping_books_real_spending_once() {
        let (_d, p, conn, opts) = setup();
        let s = Settings { demo_mode: false, ..load_settings(&p).unwrap() };
        save_settings(&p, &s).unwrap();
        let t = tasks::create(&conn, "marketing", "Campagne", "", false).unwrap();
        crate::agents::set_limits(&conn, &p, "marketing", 5_000, Some(10_000)).unwrap();
        let req = Request { task_id: t.id, agent_id: "marketing", kind: UITGAVE, title: "Meta Ads", detail: "", amount_cents: Some(3_000), platform: Some("meta_ads") };
        approvals::request(&conn, &p, req).unwrap(); // automatisch goedgekeurd
        assert_eq!(tick(&conn, &p, &opts).unwrap().booked, 1);
        assert_eq!(tick(&conn, &p, &opts).unwrap().booked, 0, "niet dubbel");
        let t = tasks::list(&conn, 5).unwrap().into_iter().find(|t| t.agent_id == "boekhouding").unwrap();
        assert_eq!((t.status.as_str(), t.demo), (tasks::KLAAR, false));
    }

    #[test]
    fn approved_invoice_is_sent_by_the_runtime_but_not_during_emergency_stop() {
        let (_d, p, conn, opts) = setup();
        let (port, h) = crate::facturatie::tests::smtp_server(1);
        let s = Settings { revision: load_settings(&p).unwrap().revision, demo_mode: false, smtp_port: port, ..crate::facturatie::tests::company() };
        save_settings(&p, &Settings { ollama_url: "http://127.0.0.1:9".into(), quiet_from: 0, quiet_until: 0, ..s.clone() }).unwrap();
        let line = facturatie::Line { description: "Advies".into(), quantity: 1, unit_cents: 10_000, vat_code: "hoog".into() };
        let new = facturatie::NewInvoice { customer_vat_id: String::new(), customer_name: "Klant".into(), customer_email: "klant@example.nl".into(), customer_address: String::new(), notes: String::new(), lines: vec![line] };
        let inv = facturatie::create_concept(&conn, &p, &new).unwrap();
        let a = facturatie::request_send(&conn, &p, &s, false, inv.id).unwrap();
        assert_eq!(tick(&conn, &p, &opts).unwrap().executed, 0, "zonder goedkeuring gebeurt er niets");
        approvals::decide(&conn, &p, a.id, true, "gebruiker").unwrap();
        set_emergency_stop(&p, true, "test").unwrap();
        assert!(tick(&conn, &p, &opts).unwrap().paused);
        assert_eq!(facturatie::get(&conn, inv.id).unwrap().status, facturatie::WACHT_OP_GOEDKEURING);
        set_emergency_stop(&p, false, "").unwrap();
        assert_eq!(tick(&conn, &p, &opts).unwrap().executed, 1);
        assert!(h.join().unwrap()[0].contains("To: klant@example.nl"));
        assert_eq!(facturatie::get(&conn, inv.id).unwrap().status, facturatie::VERSTUURD);
    }

    #[test]
    fn support_mail_is_read_and_reply_sent_only_after_approval() {
        let (_d, p, conn, opts) = setup();
        let raw = vec![(3, klantenservice::tests::mail("Jan <jan@klant.nl>", "Waar is #1001?", "Hoi", ""))];
        let (imap_port, _log) = klantenservice::tests::imap_server(raw);
        let (smtp_port, smtp) = crate::facturatie::tests::smtp_server(1);
        let s = Settings {
            revision: load_settings(&p).unwrap().revision,
            demo_mode: false,
            support_enabled: true,
            imap_host: "127.0.0.1".into(),
            imap_port,
            smtp_port,
            ollama_url: "http://127.0.0.1:9".into(),
            quiet_from: 0,
            quiet_until: 0,
            notify_desktop: false,
            ..crate::facturatie::tests::company()
        };
        save_settings(&p, &s).unwrap();
        let r = tick(&conn, &p, &opts).unwrap();
        assert_eq!(r.support, Some(Ok(1)));
        let m = klantenservice::list(&conn, 1).unwrap().remove(0);
        assert_eq!(m.status, klantenservice::CONCEPT);
        assert!(tick(&conn, &p, &opts).unwrap().support.is_none(), "pas over 5 minuten weer");

        let a = klantenservice::request_reply(&conn, &p, &s, false, m.id, "Beste Jan,\n\nWe zoeken het uit.").unwrap();
        assert_eq!(tick(&conn, &p, &opts).unwrap().executed, 0, "niets zonder goedkeuring");
        approvals::decide(&conn, &p, a.id, true, "gebruiker").unwrap();
        assert_eq!(tick(&conn, &p, &opts).unwrap().executed, 1);
        let sent = smtp.join().unwrap().remove(0);
        assert!(sent.contains("To: jan@klant.nl") && sent.contains("Subject: Re: Waar is #1001?") && sent.contains("In-Reply-To: <abc-"), "{sent}");
        assert_eq!(klantenservice::get(&conn, m.id).unwrap().status, klantenservice::BEANTWOORD);
    }

    #[test]
    fn shopify_is_skipped_during_emergency_stop() {
        let (_d, p, conn, opts) = setup();
        let s = Settings { shopify_shop: "http://127.0.0.1:9".into(), ..load_settings(&p).unwrap() };
        save_settings(&p, &s).unwrap();
        set_emergency_stop(&p, true, "test").unwrap();
        let r = tick(&conn, &p, &opts).unwrap();
        assert!(r.paused && r.shopify.is_none());
    }

    #[test]
    fn assistant_notifies_waiting_approval_and_pauses_with_emergency_stop() {
        let (_d, p, conn, opts) = setup();
        let r1 = tick(&conn, &p, &opts).unwrap(); // voorraad + briefing
        assert_eq!(r1.notified, 1, "briefing gemeld");
        tick(&conn, &p, &opts).unwrap(); // Meta Ads €30 → wacht; nog geen 10 min na vorige melding
        let queued = notify::list(&conn, 10).unwrap();
        assert!(queued.iter().any(|n| n.status == "wacht" && n.text.starts_with("Goedkeuring nodig — Marketing")), "{queued:?}");
        // Noodstop: de assistent verstuurt niets.
        set_emergency_stop(&p, true, "test").unwrap();
        assert_eq!(tick(&conn, &p, &opts).unwrap().notified, 0);
    }

    #[test]
    fn assistant_without_channels_does_nothing() {
        let (_d, p, conn, opts) = setup();
        let s = Settings { notify_desktop: false, ..load_settings(&p).unwrap() };
        save_settings(&p, &s).unwrap();
        tick(&conn, &p, &opts).unwrap();
        assert!(notify::list(&conn, 10).unwrap().is_empty());
    }

    #[test]
    fn clear_demo_bewaart_echte_taken_goedkeuringen_en_signalen() {
        let (_d, p, conn, _opts) = setup();
        let real = tasks::create(&conn, "assistent", "Echte taak", "", false).unwrap();
        let demo = tasks::create(&conn, "assistent", "Voorbeeldtaak", "", true).unwrap();
        for task_id in [real.id, demo.id] {
            approvals::request(
                &conn,
                &p,
                Request {
                    task_id,
                    agent_id: "assistent",
                    kind: ACTIE,
                    title: "Voorstel",
                    detail: "Test",
                    amount_cents: None,
                    platform: None,
                },
            ).unwrap();
        }
        conn.execute(
            "INSERT INTO signals (agent_id, day, message, created_at) VALUES (?1, ?2, ?3, ?4)",
            rusqlite::params!["ceo", "2026-10-31", "Echt verkoopsignaal", now()],
        ).unwrap();

        clear_demo(&conn, &p).unwrap();

        assert!(tasks::get(&conn, real.id).is_ok(), "echte taak blijft bestaan");
        assert!(tasks::get(&conn, demo.id).is_err(), "demotaak wordt gewist");
        assert_eq!(approvals::pending_count(&conn).unwrap(), 1, "echte goedkeuring blijft bestaan");
        let n: i64 = conn.query_row("SELECT COUNT(*) FROM signals WHERE message = 'Echt verkoopsignaal'", [], |r| r.get(0)).unwrap();
        assert_eq!(n, 1, "echte CEO-signalen mogen niet verdwijnen");
    }

    #[test]
    fn clear_demo_removes_demo_data() {
        let (_d, p, conn, opts) = setup();
        for _ in 0..3 {
            tick(&conn, &p, &opts).unwrap();
        }
        clear_demo(&conn, &p).unwrap();
        assert_eq!(tasks::demo_count(&conn).unwrap(), 0);
        assert_eq!(approvals::pending_count(&conn).unwrap(), 0);
    }
}

