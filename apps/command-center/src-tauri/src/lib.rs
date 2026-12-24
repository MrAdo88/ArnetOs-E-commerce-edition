//! ARNET Command Center — Tauri-opdrachten die de interface mag aanroepen.

mod achtergrond;
mod bediening_invoer;
#[cfg(target_os = "macos")]
mod bediening_macos;
#[cfg(target_os = "linux")]
mod bediening_linux;
#[cfg(target_os = "windows")]
mod bediening_windows;
mod creative;
mod aria;
mod broncodemap;
mod teams;
mod werkplek;
mod snel;
mod contentkalender;
mod onderzoek;
mod apps;
mod n8n_bridge;
mod aiconnect;
mod browser;
mod leren;
mod groei;
mod exposure;
mod spraak;
mod openen;
mod updates;
mod net;

use arnet_core::account;
use arnet_core::agentconfig;
use arnet_core::finops_reconcile;
use arnet_core::finops_account;
use arnet_core::finops_audit;
use arnet_core::werk;
use arnet_core::evaluatie;
use arnet_core::geheugen;
use arnet_core::verbetering;
use arnet_core::agents::{self, Agent, Platform};
use arnet_core::backup::{self, BackupInfo};
use arnet_core::approvals::{self, Approval};
use arnet_core::auditfile;
use arnet_core::btwaangifte::{self, VatReturn};
use arnet_core::cashflow::{self, CashflowOverview, NewRecurringItem, RecurringItem, WhatIfInput, WhatIfResult};
use arnet_core::concurrent::{self, CompetitorSnapshot, CompetitorWatch, NewCompetitorWatch};
use arnet_core::herinneringen::{self, ReminderChainOverview};
use arnet_core::klant_rfm::{self, CustomerRadarOverview};
use arnet_core::regels::{self, EventRule, EventRuleRun, NewEventRule, RuleEvalReport};
use arnet_core::retainers::{self, NewRetainer, Retainer};
use arnet_core::scorecard::{self, CeoScorecard};
use arnet_core::bank::{self, BankTx, ImportReport, Summary as BankSummary};
use arnet_core::grootboek::{self, BalanceSheet, BankCheck, Card, Entry as LedgerEntry, NewJournal, ProfitLoss};
use arnet_core::boekhouding::{self, Manual, Transaction, VatOverview};
use arnet_core::ceo::{self, Briefing};
use arnet_core::ai::Endpoints;
use arnet_core::db::{self, Cents};
use arnet_core::dropshipping::{self, OpenOrder, ProductCheck, PurchaseList, Supplier};
use arnet_core::aanbevolen::{self, RecommendedApp};
use arnet_core::designtools::{self, StudioOverview, WebExport};
use arnet_core::edutools::{self, LessonsOverview, Made};
use arnet_core::mediatools::{self, MediaOverview, Podcast};
use arnet_core::devtools::{self, DevOverview};
use arnet_core::edition::{self, Edition};
use arnet_core::opdracht::{self, Outcome as CommandOutcome, Plan as CommandPlan, Proposal as CommandProposal};
use arnet_core::facturatie::{self, Invoice, NewInvoice};
use arnet_core::finance::{self, Overview, Report};
use arnet_core::klantenservice::{self, SupportMessage};
use arnet_core::marketing::{self, Concept, SeoIssue};
use arnet_core::notify::{self, BriefingSendReport, ChannelResult, Notification, SignalCheckReport};
use arnet_core::runtime::{self, RuntimeStatus};
use arnet_core::secrets;
use arnet_core::shopify::{self, Order, Product, ShopInfo, Summary};
use arnet_core::store::{self, EmergencyStop, LogEntry, Paths, Settings};
use arnet_core::subtitles::{self, ModelStatus, SubtitleResult};
use arnet_core::utm::{self, NewLink, Link as UtmLink};
use arnet_core::offertes::{self, NewQuote, Quote};
use arnet_core::relaties::{self, Relation, RelationInput};
use arnet_core::inkoop::{self, NewPurchase, Purchase, Suggestion as PurchaseSuggestion, Summary as PurchaseSummary};
use arnet_core::uren::{self, Entry as TimeEntry, InvoiceHours, NewEntry, Summary as HoursSummary, Timer, TimerStart};
use arnet_core::stream::{self, Chat, NewStream, ObsStatus, PlannedStream, Session};
use arnet_core::tasks::{self, Task};
use arnet_core::video::{self, VideoFile, VideoResult};
use tauri_plugin_dialog::DialogExt;
use rusqlite::Connection;
use serde::Serialize;

fn paths() -> Result<Paths, String> {
    Paths::for_user()
}

fn conn() -> Result<Connection, String> {
    db::open(&paths()?)
}

/// Voert blokkerend werk (netwerk, keyring) uit buiten de hoofdthread,
/// zodat het venster blijft reageren.
pub(crate) async fn blocking_task<T: Send + 'static>(f: impl FnOnce() -> Result<T, String> + Send + 'static) -> Result<T, String> {
    blocking(f).await
}

async fn blocking<T: Send + 'static>(f: impl FnOnce() -> Result<T, String> + Send + 'static) -> Result<T, String> {
    tauri::async_runtime::spawn_blocking(f)
        .await
        .map_err(|e| format!("Interne fout: {e}"))?
}

#[tauri::command(async)]
fn weergave_get() -> Result<arnet_core::weergave::Weergave, String> {
    Ok(arnet_core::weergave::load(&paths()?))
}

#[tauri::command(async)]
fn weergave_save(weergave: arnet_core::weergave::Weergave) -> Result<arnet_core::weergave::Weergave, String> {
    arnet_core::weergave::save(&paths()?, &weergave)
}

#[tauri::command(async)]
fn get_settings() -> Result<Settings, String> {
    store::load_settings(&paths()?)
}

#[tauri::command(async)]
fn save_settings(settings: Settings) -> Result<Vec<String>, String> {
    store::save_settings(&paths()?, &settings)
}

#[tauri::command(async)]
fn patch_settings(patch: serde_json::Map<String, serde_json::Value>) -> Result<Vec<String>, String> {
    if !patch.contains_key("revision") { return Err("Laad de instellingen opnieuw voordat je wijzigingen opslaat.".into()); }
    store::patch_settings(&paths()?, &patch)
}

#[tauri::command]
async fn secret_status() -> Result<Vec<secrets::SecretStatus>, String> {
    blocking(secrets::status).await
}

/// Na het wijzigen van een AI-sleutel (B208): vergeten wat het modelregister over die aanbieder wist
/// (bijvoorbeeld "sleutel geweigerd"), zodat de nieuwe sleutel meteen een eerlijke kans krijgt. Lukt dit
/// niet, dan blijft het opslaan van de sleutel gewoon geslaagd; de oude toestand verloopt vanzelf.
///
/// Fase 4: daarna wordt die aanbieder meteen gratis opnieuw gecontroleerd (alleen de lijst met modellen),
/// zodat het scherm en de agents direct weten of de koppeling werkt. Is de sleutel verwijderd, dan wordt
/// de dienst niet benaderd en staat hij als "niet gekoppeld".
async fn forget_ai_status(secret: String) {
    if let Some(provider) = arnet_core::modelregister::provider_for_secret(&secret) {
        let _ = blocking(move || {
            let conn = db::open(&paths()?)?;
            arnet_core::modelregister::forget(&conn, provider)?;
            arnet_core::modelregister::verify(&conn, &store::load_settings(&paths()?)?, &Endpoints::default(), provider).map(|_| ())
        })
        .await;
    }
}

/// Bij het opstarten (fase 4): alles wat gekoppeld is één keer gratis controleren, op de achtergrond.
/// Mislukt het (geen internet), dan start de app gewoon; de toestand staat dan eerlijk in het register.
fn refresh_ai_register() {
    std::thread::spawn(|| {
        let _ = (|| -> Result<(), String> {
            let p = paths()?;
            let conn = db::open(&p)?;
            let settings = store::load_settings(&p)?;
            let mut stand = arnet_core::modelregister::refresh(&conn, &settings, &Endpoints::default(), 30);
            // Ollama start vaak tegelijk met Windows op en is er dan nog net niet: een paar keer opnieuw
            // kijken (gratis, lokaal), zodat er niet de hele sessie "niet bereikbaar" blijft staan.
            for _ in 0..4 {
                let offline = stand.iter().any(|e| e.provider == "ollama" && e.status == arnet_core::modelregister::Status::Offline);
                if !offline {
                    break;
                }
                std::thread::sleep(std::time::Duration::from_secs(15));
                if let Ok(e) = arnet_core::modelregister::verify(&conn, &store::load_settings(&p)?, &Endpoints::default(), "ollama") {
                    stand = vec![e];
                }
            }
            // B414: gekoppelde diensten (winkels, Meta Ads, Notion, Google, Microsoft) hooguit eens per 6 uur
            // alleen-lezen controleren bij opstarten; meldt eenmalig als een eerder werkende koppeling stuk ging.
            let _ = arnet_core::koppelingcheck::check_if_stale(&conn, &p, &settings, &Endpoints::default(), 6 * 3600);
            Ok(())
        })();
    });
}

#[tauri::command]
async fn set_secret(name: String, value: String) -> Result<(), String> {
    let label = secrets::label(&name)?;
    let secret = name.clone();
    blocking(move || secrets::set(&name, &value)).await?;
    forget_ai_status(secret).await;
    store::append_log(&paths()?, "gebruiker", "Sleutel opgeslagen in keyring", label)
}

#[tauri::command]
async fn delete_secret(name: String) -> Result<(), String> {
    let label = secrets::label(&name)?;
    let secret = name.clone();
    blocking(move || secrets::delete(&name)).await?;
    forget_ai_status(secret).await;
    store::append_log(&paths()?, "gebruiker", "Sleutel verwijderd uit keyring", label)
}

#[tauri::command(async)]
fn get_emergency_stop() -> Result<EmergencyStop, String> {
    store::load_emergency_stop(&paths()?)
}

#[tauri::command(async)]
fn set_emergency_stop(active: bool, reason: String) -> Result<EmergencyStop, String> {
    store::set_emergency_stop(&paths()?, active, &reason)
}

#[tauri::command(async)]
fn read_log(limit: usize) -> Result<Vec<LogEntry>, String> {
    store::read_log(&paths()?, limit.min(1000))
}

#[tauri::command]
async fn check_ollama() -> Result<net::CheckResult, String> {
    let settings = store::load_settings(&paths()?)?;
    blocking(move || {
        let r = net::check_ollama(&settings.ollama_url);
        // Ook het AI-register bijwerken: anders bleef daar een oude "niet bereikbaar" staan (bijv. van
        // het opstarten, toen Ollama zelf nog opstartte), terwijl deze controle net slaagde.
        if let Ok(conn) = db::open(&paths()?) {
            let _ = arnet_core::modelregister::record_ollama_check(&conn, &settings, r.ok, &r.message, &r.models);
        }
        Ok(r)
    })
    .await
}

/// Verbinding met een betaalde of eigen AI testen: alleen de modellenlijst ophalen (kost niets).
#[tauri::command]
async fn check_ai(provider: String) -> Result<net::CheckResult, String> {
    let settings = store::load_settings(&paths()?)?;
    blocking(move || {
        Ok(match arnet_core::ai::check(&settings, &Endpoints::default(), &provider) {
            Ok((message, models)) => net::CheckResult { ok: true, message, models },
            Err(message) => net::CheckResult { ok: false, message, models: Vec::new() },
        })
    })
    .await
}

#[tauri::command]
async fn test_supabase() -> Result<net::CheckResult, String> {
    let url = store::load_settings(&paths()?)?.supabase_url;
    blocking(move || {
        let key = secrets::get("supabase_anon_key")?;
        Ok(net::test_supabase(&url, key.as_deref()))
    })
    .await
}

// --- ARNET-account (B52, batch 4): inloggen bij Supabase, zoals Business OS ---

/// Supabase-adres en anon-sleutel uit Instellingen en keyring.
pub(crate) fn account_project() -> Result<(String, String), String> {
    let url = store::load_settings(&paths()?)?.supabase_url;
    let key = secrets::get("supabase_anon_key")?;
    match (url.is_empty(), key) {
        (false, Some(key)) => Ok((url, key)),
        _ => Err("Vul eerst bij Instellingen het Supabase-adres in en sla de Supabase anon-sleutel op".into()),
    }
}

#[tauri::command]
async fn account_status() -> Result<account::AccountStatus, String> {
    let p = paths()?;
    blocking(move || {
        if account::load_account(&p).is_none() {
            return Ok(account::AccountStatus::default());
        }
        let (url, key) = account_project()?;
        account::status(&p, &account::Project { url: &url, anon_key: &key }, &account::Keyring)
    })
    .await
}

#[tauri::command]
async fn account_sign_in(email: String, password: String) -> Result<account::AccountStatus, String> {
    let p = paths()?;
    blocking(move || {
        let (url, key) = account_project()?;
        account::sign_in(&p, &account::Project { url: &url, anon_key: &key }, &account::Keyring, &email, &password)
    })
    .await
}

#[tauri::command]
async fn account_sign_out() -> Result<(), String> {
    let p = paths()?;
    blocking(move || {
        // Ook zonder Supabase-instellingen lokaal uitloggen.
        let (url, key) = account_project().unwrap_or_default();
        account::sign_out(&p, &account::Project { url: &url, anon_key: &key }, &account::Keyring)
    })
    .await
}

// --- Agents, taken en goedkeuringen (Fase 3) ---

#[tauri::command(async)]
fn list_agents() -> Result<Vec<Agent>, String> {
    let edition = edition::current();
    Ok(agents::list(&conn()?)?.into_iter().filter(|a| edition.lists(a)).collect())
}

#[tauri::command]
fn get_edition() -> Edition {
    edition::current()
}

#[derive(Serialize)]
struct EditionChoice {
    id: &'static str,
    name: &'static str,
}

#[derive(Serialize)]
struct EditionOptions {
    /// Niet op ARNET OS: daar hoort de editie bij de installatie.
    choosable: bool,
    choices: Vec<EditionChoice>,
}

#[tauri::command]
fn edition_options() -> EditionOptions {
    EditionOptions {
        choosable: edition::choosable(),
        choices: edition::CHOICES.iter().map(|(id, name)| EditionChoice { id, name }).collect(),
    }
}

#[tauri::command]
fn edition_choose(id: String) -> Result<Edition, String> {
    edition::choose(&paths()?, &id)
}

/// Aanbevolen apps (Flathub) voor deze editie, met of ze al geïnstalleerd zijn.
#[tauri::command]
async fn recommended_apps() -> Result<Vec<RecommendedApp>, String> {
    blocking(|| Ok(aanbevolen::overview(&edition::current().id))).await
}

/// Opent de pagina van een aanbevolen app in Ontdekken; installeren gebeurt daar (met wachtwoord).
#[tauri::command]
fn recommended_open(id: String) -> Result<(), String> {
    if !aanbevolen::is_recommended(&edition::current().id, &id) {
        return Err("Deze app staat niet in de lijst van jouw editie".into());
    }
    crate::openen::open(aanbevolen::discover_url(&id)).map_err(|_| "Ontdekken kon niet geopend worden".to_string())?;
    store::append_log(&paths()?, "gebruiker", "Aanbevolen app geopend in Ontdekken", &id)
}

/// Developer Edition: tools, projecten en databases (alleen lezen).
#[tauri::command]
async fn dev_overview() -> Result<DevOverview, String> {
    blocking(|| Ok(devtools::overview())).await
}

/// AI-codeerhulp (B180): wat er is en wat nodig is (alleen controleren, niets installeren).
#[tauri::command]
async fn codeerhulp_overzicht() -> Result<Vec<arnet_core::codeerhulp::Status>, String> {
    blocking(|| Ok(arnet_core::codeerhulp::overzicht(&arnet_core::codeerhulp::real_run))).await
}

/// Eén codeerhulp installeren met de vaste opdracht, alleen na een klik en bevestiging van de gebruiker; met logboek.
#[tauri::command]
async fn codeerhulp_installeren(id: String) -> Result<String, String> {
    blocking(move || {
        let p = paths()?;
        store::append_log(&p, "gebruiker", "Codeerhulp installeren gestart", &id)?;
        let r = arnet_core::codeerhulp::installeren(&arnet_core::codeerhulp::real_run, &id);
        let _ = store::append_log(&p, "gebruiker", if r.is_ok() { "Codeerhulp geïnstalleerd" } else { "Codeerhulp installeren mislukt" }, &format!("{id}: {}", r.as_ref().map_or_else(|e| e.as_str(), |o| o.as_str())));
        r
    })
    .await
}

/// AI-proef (B189): proefproject met één fout klaarzetten en de QA-agent de reparatie laten doen in een werkkopie.
#[tauri::command]
async fn ai_proef_starten() -> Result<werk::WorkItem, String> {
    blocking(move || {
        let p = paths()?;
        let settings = store::load_settings(&p)?;
        arnet_core::ontwikkeling::proef_starten(&conn()?, &p, &settings)
    })
    .await
}

/// Design Edition: ontwerpprogramma's en recente ontwerpen in ~/Ontwerpen (alleen lezen).
#[tauri::command]
async fn studio_overview() -> Result<StudioOverview, String> {
    blocking(|| Ok(designtools::overview())).await
}

/// Opent een ontwerp in het bijbehorende programma; alleen bestanden binnen ~/Ontwerpen.
#[tauri::command]
fn studio_open_file(path: String) -> Result<(), String> {
    let base = designtools::design_dir().ok_or("Persoonlijke map niet gevonden")?;
    let target = designtools::inside(&base, &path)?;
    if !target.is_file() {
        return Err("Bestand niet gevonden".into());
    }
    crate::openen::open(&target).map_err(|_| "Geen programma gevonden om dit te openen".to_string())?;
    Ok(())
}

/// "Klaar voor web": lichte WebP- en JPG-versie in ~/Ontwerpen/Klaar-voor-web.
#[tauri::command]
async fn studio_web_export(path: String, max_px: u32) -> Result<WebExport, String> {
    let p = paths()?;
    blocking(move || {
        let base = designtools::design_dir().ok_or("Persoonlijke map niet gevonden")?;
        designtools::export_for_web(&p, &base, &path, max_px)
    })
    .await
}

/// Education Edition: lesprogramma's en recent lesmateriaal in ~/Lessen (alleen lezen).
#[tauri::command]
async fn lessons_overview() -> Result<LessonsOverview, String> {
    blocking(|| Ok(edutools::overview())).await
}

/// Opent lesmateriaal in het bijbehorende programma; alleen bestanden binnen ~/Lessen.
#[tauri::command]
fn lessons_open_file(path: String) -> Result<(), String> {
    let base = edutools::lessons_dir().ok_or("Persoonlijke map niet gevonden")?;
    let target = edutools::inside(&base, &path)?;
    if !target.is_file() {
        return Err("Bestand niet gevonden".into());
    }
    crate::openen::open(&target).map_err(|_| "Geen programma gevonden om dit te openen".to_string())?;
    Ok(())
}

/// Hand-out (PDF) van een presentatie of document in ~/Lessen/Hand-outs.
#[tauri::command]
async fn lessons_handout(path: String) -> Result<Made, String> {
    let p = paths()?;
    blocking(move || {
        let base = edutools::lessons_dir().ok_or("Persoonlijke map niet gevonden")?;
        edutools::handout(&p, &base, &path)
    })
    .await
}

/// QR-code (SVG) voor een link, in ~/Lessen/Hand-outs.
#[tauri::command]
async fn lessons_qr(url: String) -> Result<Made, String> {
    let p = paths()?;
    blocking(move || {
        let base = edutools::lessons_dir().ok_or("Persoonlijke map niet gevonden")?;
        std::fs::create_dir_all(&base).map_err(|e| e.to_string())?;
        edutools::qr_code(&p, &base, &url)
    })
    .await
}

/// Media Edition: audio- en videoprogramma's en recente producties in ~/Producties (alleen lezen).
#[tauri::command]
async fn media_overview() -> Result<MediaOverview, String> {
    blocking(|| Ok(mediatools::overview())).await
}

/// Opent een productie in het bijbehorende programma; alleen bestanden binnen ~/Producties.
#[tauri::command]
fn media_open_file(path: String) -> Result<(), String> {
    let base = mediatools::media_dir().ok_or("Persoonlijke map niet gevonden")?;
    let target = mediatools::inside(&base, &path)?;
    if !target.is_file() {
        return Err("Bestand niet gevonden".into());
    }
    crate::openen::open(&target).map_err(|_| "Geen programma gevonden om dit te openen".to_string())?;
    Ok(())
}

/// "Podcast klaar": MP3 op −16 LUFS in ~/Producties/Klaar.
#[tauri::command]
async fn media_podcast(path: String) -> Result<Podcast, String> {
    let p = paths()?;
    blocking(move || {
        let base = mediatools::media_dir().ok_or("Persoonlijke map niet gevonden")?;
        mediatools::podcast_ready(&p, &base, &path)
    })
    .await
}

/// Opent een project uit ~/Projecten in VSCodium. Alleen mappen binnen ~/Projecten.
#[tauri::command]
fn dev_open_project(path: String) -> Result<(), String> {
    let base = devtools::projects_dir().ok_or("Persoonlijke map niet gevonden")?;
    let base = base.canonicalize().map_err(|_| "De map Projecten bestaat niet".to_string())?;
    let target = std::path::Path::new(&path).canonicalize().map_err(|_| "Project niet gevonden".to_string())?;
    if !target.starts_with(&base) || target == base || !target.is_dir() {
        return Err("Alleen projecten uit je map Projecten kunnen geopend worden.".into());
    }
    let mut child = std::process::Command::new("codium")
        .arg(&target)
        .spawn()
        .map_err(|_| "VSCodium is niet gevonden".to_string())?;
    // Niet blijven wachten; wel opruimen zodra VSCodium het overneemt (geen zombieproces)
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    Ok(())
}

#[tauri::command]
fn set_agent_limits(agent_id: String, auto_limit_cents: Cents, hard_limit_cents: Option<Cents>) -> Result<Agent, String> {
    let p = paths()?;
    let c = conn()?;
    let old = agents::get(&c, &agent_id)?;
    let updated = agents::set_limits(&c, &p, &agent_id, auto_limit_cents, hard_limit_cents)?;
    if old.auto_limit_cents != updated.auto_limit_cents || old.hard_limit_cents != updated.hard_limit_cents {
        let fmt_lim = |v: Option<Cents>| v.map(arnet_core::db::euro).unwrap_or_else(|| "geen".into());
        let detail = format!(
            "automatisch {} → {}, hard {} → {} per dag",
            arnet_core::db::euro(old.auto_limit_cents),
            arnet_core::db::euro(updated.auto_limit_cents),
            fmt_lim(old.hard_limit_cents),
            fmt_lim(updated.hard_limit_cents)
        );
        if let Ok(settings) = store::load_settings(&p) {
            let _ = notify::record_budget_change(&c, &settings, &updated.name, &detail);
        }
    }
    Ok(updated)
}

// --- Instellingen per agent (B60): model, instructies, autonomie, rechten, budget ---

#[derive(Serialize)]
struct Choice {
    id: &'static str,
    label: &'static str,
}

#[derive(Serialize)]
struct AgentSettingsBundle {
    stored: agentconfig::StoredConfig,
    versions: Vec<agentconfig::Version>,
    usage: agentconfig::Usage,
    autonomy_levels: Vec<(u8, &'static str, &'static str)>,
    tools: Vec<Choice>,
    ops: Vec<Choice>,
    /// Welke modelinstellingen elke aanbieder echt gebruikt (de rest verbergt het scherm).
    capabilities: std::collections::BTreeMap<&'static str, arnet_core::ai::Capabilities>,
    /// De AI uit Instellingen, voor "standaard".
    default_provider: String,
}


#[tauri::command]
fn finops_policy() -> Result<agentconfig::FinopsPolicy, String> {
    agentconfig::finops_policy(&conn()?)
}

#[tauri::command]
fn finops_policy_save(policy: agentconfig::FinopsPolicy) -> Result<agentconfig::FinopsPolicy, String> {
    agentconfig::save_finops_policy(&conn()?, &paths()?, &policy, agentconfig::USER)
}

#[tauri::command]
fn finops_pending() -> Result<Vec<agentconfig::FinopsReservation>, String> {
    agentconfig::finops_outstanding(&conn()?)
}

#[tauri::command]
async fn finops_openrouter_price(model: String) -> Result<arnet_core::ai::PublicPriceReference, String> {
    blocking(move || arnet_core::ai::openrouter_public_price(&model)).await
}

/// P2 stap 2 (B77): openbare prijs en kenmerken voor het model van een agent (alleen lezen,
/// zonder sleutel of prompt). Een voorstel; de gebruiker neemt het over en slaat zelf op.
#[tauri::command]
async fn agent_model_reference(provider: String, model: String, eur_per_usd: f64) -> Result<arnet_core::ai::ModelReference, String> {
    blocking(move || arnet_core::ai::model_reference(&provider, &model, eur_per_usd)).await
}


#[tauri::command]
fn finops_reconcile_candidates() -> Result<Vec<finops_reconcile::ReconcileCandidate>, String> {
    finops_reconcile::candidates(&conn()?)
}

/// Only called after the user chooses a row: one authenticated read-only provider request.
#[tauri::command]
async fn finops_verify_openrouter(reservation_id: i64) -> Result<finops_reconcile::VerifiedReceipt, String> {
    let p = paths()?;
    blocking(move || finops_reconcile::verify_openrouter(&db::open(&p)?, reservation_id)).await
}

/// No agent permission path. User must provide an inspected EUR/USD rate and source/date.
#[tauri::command]
fn finops_approve_eur_conversion(
    reservation_id: i64, fx_eur_per_usd_ppm: i64, fx_source: String,
) -> Result<finops_reconcile::VerifiedReceipt, String> {
    finops_reconcile::approve_eur_conversion(
        &conn()?, &paths()?, reservation_id, fx_eur_per_usd_ppm,
        &fx_source, agentconfig::USER,
    )
}


#[tauri::command]
fn finops_account_snapshots() -> Result<Vec<finops_account::AccountCostSnapshot>, String> {
    finops_account::latest(&conn()?)
}

/// Explicit per-day, read-only provider usage query; the admin key never enters
/// the renderer, API result logs or the on-device SQLite ledger.
#[tauri::command]
async fn finops_capture_account_day(
    provider: String, utc_day: String,
) -> Result<finops_account::AccountCostCapture, String> {
    let p = paths()?;
    blocking(move || finops_account::capture(&db::open(&p)?, &provider, &utc_day)).await
}

/// Entirely local and read-only: no API keys, paid inference or budget modifications.
#[tauri::command]
fn finops_integrity_audit() -> Result<finops_audit::FinopsAuditReport, String> {
    finops_audit::audit(&conn()?)
}

#[tauri::command]
fn agent_settings(agent_id: String) -> Result<AgentSettingsBundle, String> {
    let c = conn()?;
    let settings = store::load_settings(&paths()?)?;
    Ok(AgentSettingsBundle {
        stored: agentconfig::get(&c, &agent_id)?,
        versions: agentconfig::versions(&c, &agent_id)?,
        usage: agentconfig::usage(&c, &agent_id)?,
        autonomy_levels: agentconfig::AUTONOMY_LEVELS.to_vec(),
        tools: agentconfig::TOOLS.iter().map(|(id, label)| Choice { id, label }).collect(),
        ops: agentconfig::OPS.iter().map(|(id, label)| Choice { id, label }).collect(),
        capabilities: ["standaard", "ollama", "openai", "anthropic"]
            .into_iter()
            .map(|p| (p, arnet_core::ai::capabilities(if p == "standaard" { settings.ai_provider.as_str() } else { p })))
            .collect(),
        default_provider: settings.ai_provider,
    })
}

#[tauri::command]
fn agent_settings_save(agent_id: String, config: agentconfig::AgentConfig, note: String) -> Result<agentconfig::StoredConfig, String> {
    agentconfig::save(&conn()?, &paths()?, &agent_id, &config, agentconfig::USER, &note)
}

#[tauri::command]
fn agent_settings_restore(agent_id: String, version: i64) -> Result<agentconfig::StoredConfig, String> {
    agentconfig::restore(&conn()?, &paths()?, &agent_id, version, agentconfig::USER)
}

#[tauri::command]
fn agent_settings_reset(agent_id: String) -> Result<agentconfig::StoredConfig, String> {
    agentconfig::reset(&conn()?, &paths()?, &agent_id, agentconfig::USER)
}

// B211: agentbeheer in één scherm.
#[tauri::command]
fn agents_overview() -> Result<Vec<arnet_core::agentbeheer::AgentLine>, String> {
    arnet_core::agentbeheer::overview(&conn()?)
}

#[tauri::command]
fn agent_presets(agent_id: String) -> Result<arnet_core::agentbeheer::Presets, String> {
    arnet_core::agentbeheer::presets(&conn()?, &agent_id)
}

#[tauri::command]
fn agent_apply_preset(agent_id: Option<String>, preset: String) -> Result<arnet_core::agentbeheer::BulkResult, String> {
    let (c, p) = (conn()?, paths()?);
    match agent_id {
        Some(id) => {
            let name = arnet_core::agents::get(&c, &id)?.name;
            let changed = arnet_core::agentbeheer::apply_preset(&c, &p, &id, &preset, agentconfig::USER)?;
            Ok(if changed {
                arnet_core::agentbeheer::BulkResult { changed: vec![name], ..Default::default() }
            } else {
                arnet_core::agentbeheer::BulkResult { unchanged: vec![name], ..Default::default() }
            })
        }
        None => arnet_core::agentbeheer::apply_preset_all(&c, &p, &preset, agentconfig::USER),
    }
}

/// B517: een agent instellen vanuit de chat met ARIA. Zonder `confirmed` alleen laten zien wat er verandert; met
/// `confirmed` (de knop Bevestigen) via dezelfde route als het scherm Agents (nieuwe versie, terug te zetten).
#[tauri::command]
fn aria_agent_wijzigen(agent: String, change: arnet_core::aria_instellingen::Wijziging, confirmed: bool) -> Result<arnet_core::aria_instellingen::Uitkomst, String> {
    let c = conn()?;
    if confirmed {
        arnet_core::aria_instellingen::toepassen(&c, &paths()?, &agent, &change)
    } else {
        arnet_core::aria_instellingen::plan(&c, &agent, &change)
    }
}

/// B557: ARIA als cockpit voor alle instellingen (`instellingen_cockpit`). De echte waarden als tabel.
#[tauri::command]
fn aria_instellingen_tonen(onderwerp: String) -> Result<arnet_core::instellingen_cockpit::Overzicht, String> {
    arnet_core::instellingen_cockpit::overzicht(&conn()?, &paths()?, &onderwerp)
}

/// B557: een wijziging voorstellen (nu → straks, gevolg). Verandert niets; `door` is "ARIA" of "gebruiker" (schakelaar).
#[tauri::command]
fn aria_instelling_voorstellen(sleutel: String, waarde: String, door: String) -> Result<arnet_core::instellingen_cockpit::Wijziging, String> {
    arnet_core::instellingen_cockpit::voorstellen(&conn()?, &paths()?, &sleutel, &waarde, &door)
}

/// B557: alleen de knop Bevestigen (of een door de gebruiker zelf getypt "ja") roept dit aan; nooit ARIA's antwoord.
#[tauri::command]
fn aria_instelling_bevestigen(id: i64) -> Result<arnet_core::instellingen_cockpit::Wijziging, String> {
    arnet_core::instellingen_cockpit::bevestigen(&conn()?, &paths()?, id)
}

#[tauri::command]
fn aria_instelling_afwijzen(id: i64) -> Result<arnet_core::instellingen_cockpit::Wijziging, String> {
    arnet_core::instellingen_cockpit::afwijzen(&conn()?, id)
}

#[tauri::command]
fn aria_instellingen_geschiedenis(periode: String, filter: Option<String>) -> Result<Vec<arnet_core::instellingen_cockpit::Wijziging>, String> {
    arnet_core::instellingen_cockpit::geschiedenis(&conn()?, &periode, filter.as_deref(), 50)
}

/// B557: een eerdere wijziging terugzetten = een nieuw voorstel met de oude waarde (weer met Bevestigen).
#[tauri::command]
fn aria_instelling_terugzetten(id: i64, door: String) -> Result<arnet_core::instellingen_cockpit::Wijziging, String> {
    arnet_core::instellingen_cockpit::terugzetten(&conn()?, &paths()?, id, &door)
}

/// B545: opgeslagen logins (zonder geheimen). Wachtwoord en authenticatorsleutel gaan alleen de sleutelkluis in.
#[tauri::command]
fn inlog_lijst() -> Result<Vec<arnet_core::inloggegevens::Inlog>, String> {
    arnet_core::inloggegevens::lijst(&paths()?)
}

#[tauri::command]
async fn inlog_opslaan(inlog: arnet_core::inloggegevens::NieuweInlog) -> Result<arnet_core::inloggegevens::Inlog, String> {
    let p = paths()?;
    blocking(move || arnet_core::inloggegevens::opslaan(&p, &inlog)).await
}

#[tauri::command]
async fn inlog_verwijderen(id: String) -> Result<(), String> {
    let p = paths()?;
    blocking(move || arnet_core::inloggegevens::verwijderen(&p, &id)).await
}

/// B517 stap 3: de opdracht om ontbrekende Shopify-rechten aan te zetten (maakt nog geen werk; dat doet de app via
/// `work_create`, zoals bij elke opdracht van ARIA aan een agent).
#[tauri::command]
fn aria_shopify_recht_opdracht(rechten: Vec<String>) -> Result<arnet_core::winkelrechten::RechtOpdracht, String> {
    let p = paths()?;
    arnet_core::winkelrechten::shopify_recht_opdracht(&conn()?, &store::load_settings(&p)?, &rechten)
}

#[tauri::command]
fn agents_use_default_model(replace_overrides: bool) -> Result<arnet_core::agentbeheer::BulkResult, String> {
    arnet_core::agentbeheer::use_default_model_for_all(&conn()?, &paths()?, &store::load_settings(&paths()?)?, replace_overrides, agentconfig::USER)
}

/// Modelregister (B208): wat ARNET nu van elke AI-aanbieder weet. Doet geen netwerkverzoek.
#[tauri::command(async)]
fn ai_register_overview() -> Result<Vec<arnet_core::modelregister::Entry>, String> {
    Ok(arnet_core::modelregister::overview(&conn()?, &store::load_settings(&paths()?)?))
}

/// Eén aanbieder echt controleren (gratis: alleen de lijst met modellen, er wordt geen tekst geschreven).
#[tauri::command]
async fn ai_register_verify(provider: String) -> Result<arnet_core::modelregister::Entry, String> {
    blocking(move || arnet_core::modelregister::verify(&conn()?, &store::load_settings(&paths()?)?, &Endpoints::default(), &provider)).await
}

/// Agents met een AI die niet gekoppeld is, met het voorstel waar ze naartoe kunnen (B208 fase 2).
#[tauri::command]
async fn agents_invalid_models() -> Result<Vec<arnet_core::agentbeheer::Reassignment>, String> {
    blocking(|| arnet_core::agentbeheer::invalid_assignments(&conn()?, &store::load_settings(&paths()?)?)).await
}

/// Dat voorstel uitvoeren: alleen op verzoek van de gebruiker, elke wijziging is terug te zetten.
#[tauri::command]
async fn agents_repair_models() -> Result<Vec<arnet_core::agentbeheer::Reassignment>, String> {
    blocking(|| arnet_core::agentbeheer::repair_assignments(&conn()?, &paths()?, &store::load_settings(&paths()?)?, agentconfig::USER)).await
}

#[tauri::command]
fn agent_set_model(agent_id: String, provider: String, model: String) -> Result<(), String> {
    arnet_core::agentbeheer::set_model(&conn()?, &paths()?, &agent_id, &provider, &model, agentconfig::USER)
}

#[tauri::command]
fn agent_settings_export(agent_id: String) -> Result<String, String> {
    agentconfig::export(&conn()?, &agent_id)
}

#[tauri::command]
fn agent_settings_import(agent_id: String, text: String) -> Result<agentconfig::StoredConfig, String> {
    agentconfig::import(&conn()?, &paths()?, &agent_id, &text, agentconfig::USER)
}

/// Een (nog niet opgeslagen) instelling uitproberen; er verandert niets.
#[tauri::command]
async fn agent_settings_test(agent_id: String, config: agentconfig::AgentConfig, prompt: String) -> Result<agentconfig::TestResult, String> {
    let p = paths()?;
    let settings = store::load_settings(&p)?;
    blocking(move || agentconfig::test_run(&db::open(&p)?, &p, &settings, &Endpoints::default(), &agent_id, &config, &prompt)).await
}

// ARNET Brain V61: read-only general knowledge lookup, offline, no model credits.
#[tauri::command]
fn brain_search(query: String, language: Option<String>) -> Result<Vec<arnet_core::brain::KnowledgeHit>, String> {
    arnet_core::brain::search_public_knowledge_localized(
        &conn()?, &query, language.as_deref().unwrap_or("en")
    )
}

// V64: offline, non-generative answer from a pre-existing public item.
// No model, browser, external service, or private memories are invoked.
#[tauri::command]
fn brain_answer(query: String, language: Option<String>) -> Result<Option<arnet_core::brain::KnowledgeHit>, String> {
    arnet_core::brain::answer_public_question(
        &conn()?, &query, language.as_deref().unwrap_or("nl")
    )
}

// V65: pure offline general-knowledge practice; no SQLite, providers, or user memory.
#[tauri::command]
fn brain_practice(language: Option<String>, category: Option<String>) -> Result<Vec<arnet_core::brain_practice::PracticeQuestion>, String> {
    arnet_core::brain_practice::public_practice_questions(
        language.as_deref().unwrap_or("nl"), category.as_deref(),
    )
}

// --- Geheugen en evaluaties (B62) ---

#[tauri::command]
fn memory_list(agent_id: Option<String>) -> Result<Vec<geheugen::Memory>, String> {
    geheugen::list(&conn()?, agent_id.as_deref())
}

#[tauri::command]
fn memory_add(memory: geheugen::NewMemory) -> Result<geheugen::Memory, String> {
    geheugen::add(&conn()?, &paths()?, &memory)
}

#[tauri::command]
fn memory_update(id: i64, memory: geheugen::NewMemory) -> Result<geheugen::Memory, String> {
    geheugen::update(&conn()?, &paths()?, id, &memory)
}

/// ARNET-modellen fase 5: de bron van een regel is opnieuw nagekeken en de regel klopt nog.
#[tauri::command]
fn memory_mark_checked(id: i64) -> Result<geheugen::Memory, String> {
    geheugen::mark_checked(&conn()?, &paths()?, id)
}

/// ARNET-modellen fase 5: de meegeleverde startset regels als voorstel klaarzetten (niets telt mee tot de
/// gebruiker een regel goedkeurt). Geeft (voorgesteld, overgeslagen).
#[tauri::command]
fn memory_propose_startset() -> Result<(usize, usize), String> {
    geheugen::propose_startset(&conn()?, &paths()?)
}

#[tauri::command]
fn memory_approve(id: i64) -> Result<geheugen::Memory, String> {
    geheugen::approve(&conn()?, &paths()?, id)
}

#[tauri::command]
fn memory_delete(id: i64) -> Result<(), String> {
    geheugen::delete(&conn()?, &paths()?, id)
}

/// B341: voorkeuren per koppeling (opgeslagen in het bestaande geheugen als soort `voorkeur`).
#[tauri::command]
fn connector_preferences_list(connector: Option<String>) -> Result<Vec<geheugen::Memory>, String> {
    geheugen::list_connector_preferences(&conn()?, connector.as_deref())
}

#[tauri::command]
fn connector_preference_save(connector: String, title: String, content: String) -> Result<geheugen::Memory, String> {
    geheugen::save_connector_preference(&conn()?, &paths()?, &connector, &title, &content, true, "gebruiker")
}

/// B151: hoeveel kennis per agent (één scherm).
#[tauri::command]
fn memory_overview() -> Result<Vec<geheugen::Telling>, String> {
    geheugen::overzicht(&conn()?)
}

#[derive(Serialize)]
struct MemoryExport {
    path: String,
    count: usize,
}

/// B151: kennis exporteren naar Documenten/ARNET (alles, of van één agent).
#[tauri::command]
async fn memory_export(agent: Option<String>) -> Result<MemoryExport, String> {
    blocking(move || {
        let (path, count) = geheugen::exporteer(&conn()?, &paths()?, &arnet_core::boekhouding::default_export_dir(), agent.as_deref())?;
        Ok(MemoryExport { path, count })
    })
    .await
}

/// B151: kennis wissen van één agent of alles.
#[tauri::command]
fn memory_wipe(agent: Option<String>) -> Result<usize, String> {
    geheugen::wis(&conn()?, &paths()?, agent.as_deref())
}

#[derive(Serialize)]
struct EvalBundle {
    cases: Vec<evaluatie::EvalCase>,
    runs: Vec<evaluatie::EvalRun>,
    regression: Option<String>,
}

#[tauri::command]
fn eval_overview(agent_id: String) -> Result<EvalBundle, String> {
    let c = conn()?;
    Ok(EvalBundle { cases: evaluatie::list_cases(&c, &agent_id)?, runs: evaluatie::runs(&c, &agent_id)?, regression: evaluatie::regression(&c, &agent_id)? })
}

#[tauri::command]
fn eval_add_case(agent_id: String, name: String, prompt: String, expected: String, method: String, mode: Option<String>, tools: Option<String>) -> Result<evaluatie::EvalCase, String> {
    // Fase A (agentbenchmark): een werkstroomgeval doet de opdracht echt, met lees-gereedschap.
    match mode.as_deref() {
        Some(evaluatie::WERKSTROOM) => {
            return evaluatie::add_workflow_case(&conn()?, &paths()?, &agent_id, &name, &prompt, &expected, &method, tools.as_deref().unwrap_or(""));
        }
        // Fase B: vindt ARNET bij de vraag de juiste kennis terug (zonder AI)?
        Some(evaluatie::KENNIS) => return evaluatie::add_knowledge_case(&conn()?, &paths()?, &agent_id, &name, &prompt, &expected),
        None | Some(evaluatie::ANTWOORD) => {}
        Some(_) => return Err("Soort is 'antwoord' of 'werkstroom'".into()),
    }
    evaluatie::add_case(&conn()?, &paths()?, &agent_id, &name, &prompt, &expected, &method)
}

#[tauri::command]
fn eval_delete_case(id: i64) -> Result<(), String> {
    evaluatie::delete_case(&conn()?, &paths()?, id)
}

#[tauri::command]
fn eval_add_starter(agent_id: String) -> Result<usize, String> {
    arnet_core::engineering::add_starter(&conn()?, &paths()?, &agent_id)
}

#[tauri::command]
fn eval_results(run_id: i64) -> Result<Vec<evaluatie::EvalResult>, String> {
    evaluatie::results(&conn()?, run_id)
}

/// Testronde: de opgeslagen instelling, of een concept (`config`) dat nog niet is opgeslagen.
#[tauri::command]
async fn eval_run(agent_id: String, config: Option<agentconfig::AgentConfig>) -> Result<evaluatie::EvalRun, String> {
    let p = paths()?;
    let settings = store::load_settings(&p)?;
    blocking(move || evaluatie::run(&db::open(&p)?, &p, &settings, &Endpoints::default(), &agent_id, config.as_ref())).await
}

/// B427: team-overzicht van alle agents, hun evaluatiescores en eventuele achteruitgangen (alleen lezen).
#[tauri::command]
fn eval_team_overview() -> Result<Vec<evaluatie::AgentEvalSummary>, String> {
    arnet_core::brain_core::evaluatie_overzicht(&conn()?)
}

/// B427: eerlijke A/B-vergelijking van het opgeslagen model van een agent tegen een ander model, zonder opslaan.
#[tauri::command]
async fn eval_compare_models(agent_id: String, provider: String, model: String) -> Result<evaluatie::ModelCompareReport, String> {
    let p = paths()?;
    let settings = store::load_settings(&p)?;
    blocking(move || evaluatie::compare_models(&db::open(&p)?, &p, &settings, &Endpoints::default(), &agent_id, &provider, &model)).await
}

// --- Verbeterlus (B63) ---

#[derive(Serialize)]
struct ImproveBundle {
    items: Vec<verbetering::Improvement>,
    policy: String,
    modes: Vec<Choice>,
    failures: Vec<String>,
}

#[tauri::command]
fn improve_overview(agent_id: String) -> Result<ImproveBundle, String> {
    let c = conn()?;
    Ok(ImproveBundle {
        items: verbetering::list(&c, &agent_id)?,
        policy: verbetering::policy(&c, &agent_id)?,
        modes: verbetering::MODES.iter().map(|(id, label)| Choice { id, label }).collect(),
        failures: verbetering::failures(&c, &agent_id)?,
    })
}

#[tauri::command]
fn improve_set_policy(agent_id: String, mode: String) -> Result<String, String> {
    verbetering::set_policy(&conn()?, &paths()?, &agent_id, &mode, agentconfig::USER)
}

#[tauri::command]
async fn improve_propose(agent_id: String) -> Result<verbetering::Improvement, String> {
    let p = paths()?;
    let settings = store::load_settings(&p)?;
    blocking(move || verbetering::propose(&db::open(&p)?, &p, &settings, &Endpoints::default(), &agent_id)).await
}

#[tauri::command]
async fn improve_test(id: i64) -> Result<verbetering::Improvement, String> {
    let p = paths()?;
    let settings = store::load_settings(&p)?;
    blocking(move || verbetering::test(&db::open(&p)?, &p, &settings, &Endpoints::default(), id)).await
}

#[tauri::command]
fn improve_activate(id: i64) -> Result<verbetering::Improvement, String> {
    verbetering::activate(&conn()?, &paths()?, id)
}

#[tauri::command]
fn improve_reject(id: i64) -> Result<verbetering::Improvement, String> {
    verbetering::reject(&conn()?, &paths()?, id)
}

#[tauri::command]
fn improve_roll_back(id: i64) -> Result<verbetering::Improvement, String> {
    verbetering::roll_back(&conn()?, &paths()?, id, "Teruggedraaid door de gebruiker")
}

#[derive(Serialize)]
struct Dataset {
    text: String,
    count: usize,
}

#[tauri::command]
fn improve_dataset(agent_id: String) -> Result<Dataset, String> {
    let (text, count) = verbetering::dataset(&conn()?, &agent_id)?;
    Ok(Dataset { text, count })
}

// --- Takenmotor (B61): werkstromen ---

#[derive(Serialize)]
struct WorkTool {
    id: &'static str,
    category: &'static str,
    op: &'static str,
    description: &'static str,
}

#[tauri::command(async)]
fn work_list() -> Result<Vec<werk::WorkItem>, String> {
    werk::list(&conn()?, 100)
}

/// Werk dat stilstaat tot de gebruiker zelf iets doet (B296), voor de melding in de rechterkolom.
#[tauri::command(async)]
fn work_needs_user() -> Result<Vec<werk::WorkItem>, String> {
    werk::needs_user(&conn()?, 20)
}

// --- ARNET Server-pakket (B176): alleen op een knop van de gebruiker ---

#[tauri::command]
async fn serverpakket_status() -> Result<arnet_core::serverpakket::Status, String> {
    let p = paths()?;
    blocking(move || Ok(arnet_core::serverpakket::status(&p))).await
}

/// Installeren of starten; de eerste keer wordt er gedownload (kan minuten duren).
#[tauri::command]
async fn serverpakket_start(id: String) -> Result<(), String> {
    let p = paths()?;
    blocking(move || arnet_core::serverpakket::start(&p, &id)).await
}

#[tauri::command]
async fn serverpakket_stop(id: String) -> Result<(), String> {
    let p = paths()?;
    blocking(move || arnet_core::serverpakket::stop(&p, &id)).await
}

#[tauri::command]
async fn serverpakket_remove(id: String, data: bool) -> Result<(), String> {
    let p = paths()?;
    blocking(move || arnet_core::serverpakket::remove(&p, &id, data)).await
}

// --- Universal Software Connector (B165) ---

#[tauri::command]
fn connectors_list() -> Result<Vec<arnet_core::connector::Server>, String> {
    arnet_core::connector::servers(&conn()?)
}

#[tauri::command]
fn connector_add(server: arnet_core::connector::NewServer) -> Result<arnet_core::connector::Server, String> {
    arnet_core::connector::add_server(&conn()?, &paths()?, &server)
}

#[tauri::command]
fn connector_delete(id: i64) -> Result<(), String> {
    arnet_core::connector::delete_server(&conn()?, &paths()?, id)
}

/// Verbinden en de tools ophalen (kan even duren: een programma start of een server antwoordt).
#[tauri::command]
async fn connector_refresh(id: i64) -> Result<arnet_core::connector::Server, String> {
    blocking(move || arnet_core::connector::refresh(&conn()?, &paths()?, id)).await
}

#[tauri::command]
fn connector_permission(id: i64, tool: String, permission: String) -> Result<arnet_core::connector::Server, String> {
    arnet_core::connector::set_permission(&conn()?, &paths()?, id, &tool, &permission)
}

// --- Task Commander, Skill Engine en Workflow Library (B164) ---

/// Plan voorstellen met de gekozen AI (of direct antwoord via `intentie::route`, B245). Voert niets uit; de gebruiker past het plan aan en start het zelf.
#[tauri::command]
async fn commander_propose(text: String) -> Result<arnet_core::commander::Proposal, String> {
    let p = paths()?;
    let settings = store::load_settings(&p)?;
    blocking(move || arnet_core::commander::propose(&db::open(&p)?, &p, &settings, &Endpoints::default(), &text)).await
}

/// Een door de gebruiker goedgekeurd plan starten als werk (hoofdopdracht met deelstappen).
#[tauri::command]
fn commander_start(plan: arnet_core::commander::Plan) -> Result<arnet_core::commander::Started, String> {
    arnet_core::commander::start(&conn()?, &paths()?, &plan)
}

#[tauri::command]
fn skills_list() -> Result<Vec<arnet_core::commander::Skill>, String> {
    arnet_core::commander::skills(&conn()?)
}

#[tauri::command]
fn skill_save(skill: arnet_core::commander::Skill) -> Result<arnet_core::commander::Skill, String> {
    arnet_core::commander::save_skill(&conn()?, &paths()?, &skill)
}

#[tauri::command]
fn skill_delete(id: i64) -> Result<(), String> {
    arnet_core::commander::delete_skill(&conn()?, &paths()?, id)
}

#[tauri::command]
fn skill_run(id: i64, values: std::collections::BTreeMap<String, String>) -> Result<werk::WorkItem, String> {
    arnet_core::commander::run_skill(&conn()?, &paths()?, id, &values)
}

#[tauri::command]
fn workflows_list() -> Result<Vec<arnet_core::commander::Workflow>, String> {
    arnet_core::commander::workflows(&conn()?)
}

#[tauri::command]
fn workflow_save(name: String, description: String, plan: arnet_core::commander::Plan) -> Result<arnet_core::commander::Workflow, String> {
    arnet_core::commander::save_workflow(&conn()?, &paths()?, &name, &description, &plan)
}

#[tauri::command]
fn workflow_delete(id: String) -> Result<(), String> {
    arnet_core::commander::delete_workflow(&conn()?, &paths()?, &id)
}

#[tauri::command]
fn workflow_start(id: String, values: std::collections::BTreeMap<String, String>) -> Result<arnet_core::commander::Started, String> {
    arnet_core::commander::start_workflow(&conn()?, &paths()?, &id, &values)
}

/// Softwareregister (B161): alle software die ARNET kent, met de echte stand. Alleen lezen: het
/// register installeert of koppelt niets. Leest alleen óf een sleutel bestaat, nooit de waarde.
#[tauri::command]
async fn software_registry() -> Result<arnet_core::software::Registry, String> {
    blocking(|| {
        let p = paths()?;
        let settings = store::load_settings(&p)?;
        let c = conn()?;
        let accounts = arnet_core::apps::accounts(&c).map(|l| l.into_iter().map(|a| a.app).collect()).unwrap_or_default();
        let has = |n: &str| arnet_core::secrets::get(n).ok().flatten().is_some();
        let capabilities = arnet_core::capabilities::registry(&arnet_core::capabilities::Inputs { settings: &settings, emergency: store::emergency_active(&p), has_secret: &has, accounts });
        let ed = edition::current();
        let mut agents = Vec::new();
        for a in arnet_core::agents::list(&c)?.into_iter().filter(|a| ed.lists(a)) {
            let tools = arnet_core::agentconfig::get(&c, &a.id)?.config.tools;
            agents.push((a.id, a.name, tools));
        }
        Ok(arnet_core::software::build(&arnet_core::software::Inputs {
            capabilities,
            installed: arnet_core::desktop_apps::installed(),
            flatpak: aanbevolen::flatpak_installed(),
            edition: ed.id,
            agents,
            connectors: arnet_core::connector::servers(&c)?,
        }))
    })
    .await
}

/// Live Shell (B159): wat ARNET nu doet, alleen-lezen, al afgeschermd en schoongemaakt in de kern.
/// De echte sleutels uit de keyring (om ook die af te schermen) houden we een minuut vast, zodat de
/// keyring niet bij elke verversing wordt gelezen.
#[tauri::command(async)]
fn live_shell(limit: usize) -> Result<Vec<arnet_core::liveshell::ShellLine>, String> {
    use std::sync::Mutex;
    use std::time::{Duration, Instant};
    static SLEUTELS: Mutex<Option<(Instant, Vec<String>)>> = Mutex::new(None);
    let sleutels = {
        let mut cache = SLEUTELS.lock().unwrap_or_else(|e| e.into_inner());
        match cache.as_ref() {
            Some((t, v)) if t.elapsed() < Duration::from_secs(60) => v.clone(),
            _ => {
                let v = arnet_core::gevoelig::sleutels();
                *cache = Some((Instant::now(), v.clone()));
                v
            }
        }
    };
    arnet_core::liveshell::feed(&conn()?, &paths()?, limit, &sleutels)
}

#[tauri::command]
fn work_steps(id: i64) -> Result<Vec<werk::WorkStep>, String> {
    werk::steps(&conn()?, id)
}

/// ARNET-modellen fase 3: het werkverslag van één opdracht als bestand in de gegevensmap (afgeschermd;
/// blijft op deze computer). Geeft het pad terug.
#[tauri::command]
fn work_report_export(id: i64) -> Result<String, String> {
    let p = paths()?;
    arnet_core::werkverslag::export(&conn()?, &p, &store::load_settings(&p)?, id).map(|f| f.to_string_lossy().into_owned())
}

/// Brain Core fase 5: het overzicht van één opdracht (doorlooptijd, werktijd, tokens, kosten, modellen, stappen).
/// Alleen lezen; vragen naar een deelopdracht geeft het overzicht van de hele opdracht.
#[tauri::command]
fn work_overview(id: i64) -> Result<arnet_core::brain_core::Verbruik, String> {
    arnet_core::brain_core::verbruik(&conn()?, id)
}

/// ARNET-modellen fase 3: alle afgeronde opdrachten als trainingsbestand; alleen met toestemming bij Instellingen.
#[tauri::command]
fn work_training_export() -> Result<(String, usize), String> {
    let p = paths()?;
    arnet_core::werkverslag::export_training(&conn()?, &p, &store::load_settings(&p)?).map(|(f, n)| (f.to_string_lossy().into_owned(), n))
}

/// Leerlogboek (B287): het oordeel van de gebruiker over een afgeronde hoofdopdracht. Blijft op deze computer.
#[tauri::command]
fn work_rate(id: i64, rating: i64, feedback: String) -> Result<arnet_core::werk::Rating, String> {
    arnet_core::werk::rate(&conn()?, &paths()?, id, rating, &feedback)
}

#[tauri::command]
fn work_rating(id: i64) -> Result<Option<arnet_core::werk::Rating>, String> {
    arnet_core::werk::rating(&conn()?, id)
}

/// Leerbank deel B stap 1 (B290): toestemming en opschonen, alleen op deze computer. Er wordt niets verstuurd.
#[tauri::command]
fn leerbank_overzicht() -> Result<arnet_core::leerbank::Overzicht, String> {
    let p = paths()?;
    arnet_core::leerbank::overzicht(&conn()?, &store::load_settings(&p)?)
}

#[tauri::command]
fn leerbank_klaarzetten() -> Result<(usize, usize), String> {
    let p = paths()?;
    arnet_core::leerbank::klaarzetten(&conn()?, &p, &store::load_settings(&p)?)
}

#[tauri::command]
fn leerbank_weghouden(id: i64) -> Result<(), String> {
    arnet_core::leerbank::weghouden(&conn()?, &paths()?, id)
}

/// Alles wissen. Wat (mogelijk) verstuurd is gaat eerst weg bij de leerbank en pas daarna hier (B291).
#[tauri::command]
async fn leerbank_wissen() -> Result<usize, String> {
    let p = paths()?;
    blocking(move || {
        let project = account_project().ok();
        let project = project.as_ref().map(|(url, key)| account::Project { url, anon_key: key });
        arnet_core::leerbank_versturen::alles_wissen(&conn()?, &p, project.as_ref(), &account::Keyring)
    })
    .await
}

/// Leerbank: versturen (B291). Alleen op verzoek van de gebruiker, per bijdrage; er is geen achtergrondtaak.
#[tauri::command]
async fn leerbank_versturen(id: i64) -> Result<(), String> {
    let p = paths()?;
    blocking(move || {
        let (url, key) = account_project()?;
        let project = account::Project { url: &url, anon_key: &key };
        arnet_core::leerbank_versturen::verstuur(&conn()?, &p, &store::load_settings(&p)?, &project, &account::Keyring, env!("CARGO_PKG_VERSION"), id)
    })
    .await
}

/// Een verstuurde bijdrage intrekken: eerst wissen bij de leerbank, dan hier.
#[tauri::command]
async fn leerbank_intrekken(id: i64) -> Result<(), String> {
    let p = paths()?;
    blocking(move || {
        let (url, key) = account_project()?;
        arnet_core::leerbank_versturen::intrekken(&conn()?, &p, &account::Project { url: &url, anon_key: &key }, &account::Keyring, id)
    })
    .await
}

/// B234: één register van al het gereedschap (agents, AI-koppeling, connectors).
#[tauri::command]
fn tool_registry() -> Result<Vec<arnet_core::capabilities::ToolEntry>, String> {
    arnet_core::capabilities::tool_registry(&conn()?, &store::load_settings(&paths()?)?)
}

/// B230: echte duur per gereedschap (P50/P95, laatste 200 keer).
#[tauri::command]
fn tool_latency() -> Result<Vec<werk::ToolLatency>, String> {
    werk::tool_latency(&conn()?)
}

/// B433 (Harness 2.0): echte duur per stap van de spraakketen (P50/P95, laatste 200 keer).
#[tauri::command]
fn speech_latency() -> Result<Vec<werk::ToolLatency>, String> {
    werk::speech_latency(&conn()?)
}

/// B433 (Harness 2.0): leg een spraakketen-meting vast vanuit de app (alleen vaste `SPRAAK_STAPPEN`, nooit spraaktekst).
#[tauri::command]
fn record_speech_chain_timing(step: String, ms: i64, ok: bool) -> Result<(), String> {
    werk::record_speech_timing(&conn()?, &step, ms, ok)
}

/// Teambord (B111) van een hoofdopdracht; de gebruiker mag alle borden zien.
#[tauri::command]
fn work_board(root_id: i64) -> Result<Vec<arnet_core::teambord::BoardEntry>, String> {
    arnet_core::teambord::read(&conn()?, root_id)
}

/// Werk dat te lang stil staat (B112); alleen melden, niets veranderen.
#[tauri::command]
fn work_stalled() -> Result<Vec<werk::Stalled>, String> {
    werk::stalled_now(&conn()?)
}

/// Ontwikkelactiviteit (B167): echte ontwikkelstappen, werkkopieën, downloads en vaardigheden. Alleen lezen.
#[tauri::command(async)]
fn dev_activity() -> Result<arnet_core::ontwikkeling::Overzicht, String> {
    let p = paths()?;
    let settings = store::load_settings(&p)?;
    arnet_core::ontwikkeling::overzicht(&conn()?, &p, &arnet_core::engineering::projects_dir(&settings))
}

/// Een vaardigheid uitzetten (B166) door de gebruiker; met logboek.
#[tauri::command(async)]
fn skill_deactivate(naam: String) -> Result<String, String> {
    arnet_core::vaardigheden::deactivate(&conn()?, &paths()?, "gebruiker", &naam)
}

/// B536: een geslaagd getest onderzoeksrecept van ARIA aanzetten door de gebruiker (één klik = de goedkeuring); met
/// logboek. Alleen recepten (`onderzoek-…`): andere vaardigheden gaan zoals altijd via Goedkeuringen.
#[tauri::command(async)]
fn skill_activate(naam: String) -> Result<String, String> {
    if !naam.trim().starts_with(arnet_core::brain_core::recepten::VOORVOEGSEL) {
        return Err("Hier kun je alleen een onderzoeksaanpak van ARIA aanzetten".into());
    }
    arnet_core::vaardigheden::activate(&conn()?, &paths()?, "gebruiker", &naam, None)
}

/// Wat het team vandaag deed (B126), voor ARIA ("wat hebben mijn agents vandaag gedaan?").
#[tauri::command(async)]
fn work_today() -> Result<werk::Today, String> {
    werk::today(&conn()?)
}

#[tauri::command]
fn work_tools() -> Vec<WorkTool> {
    werk::TOOLS.iter().map(|t| WorkTool { id: t.id, category: t.category, op: t.op, description: t.description }).collect()
}

#[tauri::command]
fn work_create(work: werk::NewWork) -> Result<werk::WorkItem, String> {
    werk::create(&conn()?, &paths()?, &work)
}

#[tauri::command]
fn work_cancel(id: i64) -> Result<werk::WorkItem, String> {
    werk::cancel(&conn()?, &paths()?, id)
}

// Planner (B89): geplande en terugkerende taken.
#[tauri::command]
fn automations_list() -> Result<Vec<arnet_core::planner::Automation>, String> {
    arnet_core::planner::list(&conn()?)
}

#[tauri::command]
fn automation_runs(id: i64) -> Result<Vec<arnet_core::planner::Run>, String> {
    arnet_core::planner::runs(&conn()?, id, 30)
}

#[tauri::command]
fn automation_create(automation: arnet_core::planner::NewAutomation, request_key: Option<String>) -> Result<arnet_core::planner::Automation, String> {
    arnet_core::planner::create(&conn()?, &paths()?, &automation, request_key.as_deref(), arnet_core::planner::utc_now())
}

#[tauri::command]
fn automation_update(id: i64, automation: arnet_core::planner::NewAutomation) -> Result<arnet_core::planner::Automation, String> {
    arnet_core::planner::update(&conn()?, &paths()?, id, &automation, arnet_core::planner::utc_now())
}

#[tauri::command]
fn automation_set_status(id: i64, status: String) -> Result<(), String> {
    arnet_core::planner::set_status(&conn()?, &paths()?, id, &status, arnet_core::planner::utc_now())
}

#[tauri::command]
fn automation_run_now(id: i64) -> Result<arnet_core::planner::Run, String> {
    arnet_core::planner::run_now(&conn()?, &paths()?, id, arnet_core::planner::utc_now())
}

#[tauri::command]
fn automation_timezone() -> String {
    arnet_core::planner::local_timezone()
}

/// B341: proactieve voorstellen op basis van echt herhaalde afgeronde hoofdopdrachten.
#[tauri::command]
fn automation_suggestions() -> Result<Vec<arnet_core::planner::WorkflowSuggestion>, String> {
    let tz = arnet_core::planner::local_timezone();
    arnet_core::planner::suggest_automations(&conn()?, &paths()?, &tz, arnet_core::planner::utc_now())
}

#[tauri::command]
fn automation_suggestion_dismiss(key: String) -> Result<(), String> {
    arnet_core::planner::dismiss_suggestion(&paths()?, &key)
}

#[tauri::command]
fn work_retry(id: i64) -> Result<werk::WorkItem, String> {
    werk::retry(&conn()?, &paths()?, id)
}

/// B508: het inlogvenster van een wachtende opdracht naar voren halen.
#[tauri::command]
fn work_inlogvenster_tonen(id: i64) -> Result<String, String> {
    werk::inlogvenster_tonen(&conn()?, id)
}

/// Meteen een ronde draaien (anders pakt de agent-runtime het binnen een minuut op).
#[tauri::command]
async fn work_run_now() -> Result<usize, String> {
    let p = paths()?;
    let settings = store::load_settings(&p)?;
    blocking(move || werk::step(&db::open(&p)?, &p, &settings, &Endpoints::default())).await
}

#[tauri::command]
fn list_platforms() -> Result<Vec<Platform>, String> {
    agents::platforms(&conn()?)
}

#[tauri::command]
fn set_platform_limit(platform: String, hard_limit_cents: Option<Cents>) -> Result<(), String> {
    let p = paths()?;
    let c = conn()?;
    let prev = agents::platforms(&c)?.into_iter().find(|pl| pl.platform == platform);
    agents::set_platform_limit(&c, &p, &platform, hard_limit_cents)?;
    if let Some(old) = prev {
        if old.hard_limit_cents != hard_limit_cents {
            let fmt_lim = |v: Option<Cents>| v.map(arnet_core::db::euro).unwrap_or_else(|| "geen".into());
            let detail = format!("hard {} → {} per dag", fmt_lim(old.hard_limit_cents), fmt_lim(hard_limit_cents));
            if let Ok(settings) = store::load_settings(&p) {
                let _ = notify::record_budget_change(&c, &settings, &old.label, &detail);
            }
        }
    }
    Ok(())
}

/// Expliciet gebruikersverzoek: maximaal één lokaal, gecontroleerd conceptadvies.
/// De lokale modelaanroep draait buiten de Tauri-UI-thread.
#[tauri::command]
async fn business_reasoning_preview(task_id: i64) -> Result<arnet_core::local_reasoning::AnalysisPreview, String> {
    let p = paths()?;
    blocking(move || arnet_core::local_reasoning::preview(&db::open(&p)?, &p, &arnet_core::ai::Endpoints::default(), task_id)).await
}

#[tauri::command]
async fn local_reasoning_analyze(task_id: i64, consent: arnet_core::local_reasoning::AnalysisPreview) -> Result<arnet_core::local_reasoning::LocalAdvice, String> {
    let p = paths()?;
    blocking(move || arnet_core::local_reasoning::analyze_task(&db::open(&p)?, &p, &arnet_core::ai::Endpoints::default(), task_id, &consent)).await
}

#[tauri::command(async)]
fn list_tasks(limit: usize) -> Result<Vec<Task>, String> {
    tasks::list(&conn()?, limit.min(1000))
}

#[tauri::command(async)]
fn list_approvals(status: Option<String>, limit: usize) -> Result<Vec<Approval>, String> {
    approvals::list(&conn()?, status.as_deref(), limit.min(1000))
}

/// Beslissen over een goedkeuring. Bij afwijzen mag een reden mee (ARIA leert van afwijzen): een vaste code
/// (`te_streng`, `te_lang`, `te_kort`, `klopt_niet`, `niet_nu`, `anders`) en bij "Anders…" een korte toelichting.
/// Beide zijn optioneel, zodat oudere aanroepen zonder reden blijven werken.
#[tauri::command]
fn decide_approval(id: i64, approve: bool, reason: Option<String>, note: Option<String>, only_step: Option<bool>) -> Result<Approval, String> {
    let (c, p) = (conn()?, paths()?);
    // B478: op dit moment staat ARNET zelf voor, dus nu mag het goedgekeurde programma naar voren. Lukt het niet, dan
    // probeert de goedgekeurde stap het zelf en wacht die op het venster.
    let programma = if approve { arnet_core::werk::programma_bij_goedkeuring(&c, id) } else { None };
    // Werk op de computer: één "ja" geldt voor de hele opdracht, tenzij de gebruiker "Alleen deze stap" kiest.
    let a = arnet_core::werk::beslis(&c, &p, id, approve, reason.as_deref(), note.as_deref(), only_step.unwrap_or(false))?;
    if let Some(app) = programma.filter(|_| a.status == approvals::GOEDGEKEURD) {
        std::thread::spawn(move || {
            let _ = arnet_core::bediening::naar_voren_bij_goedkeuring(&p, &app);
        });
    }
    Ok(a)
}

/// ARIA kijkt concepten na: de verbeterde versie in het concept zetten. Keurt niet goed en verstuurt niets.
#[tauri::command]
fn concept_use_improved(id: i64) -> Result<Approval, String> {
    arnet_core::nakijken::gebruik_verbeterd(&conn()?, &paths()?, id, "gebruiker")
}

/// ARIA kijkt concepten na: terug naar het oorspronkelijke concept.
#[tauri::command]
fn concept_restore_original(id: i64) -> Result<Approval, String> {
    arnet_core::nakijken::zet_origineel_terug(&conn()?, &paths()?, id, "gebruiker")
}

#[derive(Serialize)]
struct RuntimeInfo {
    alive: bool,
    status: Option<RuntimeStatus>,
}

#[tauri::command(async)]
fn runtime_status() -> Result<RuntimeInfo, String> {
    let status = runtime::read_status(&paths()?);
    Ok(RuntimeInfo { alive: status.as_ref().is_some_and(runtime::is_alive), status })
}

#[tauri::command]
fn latest_briefing() -> Result<Option<Briefing>, String> {
    ceo::latest_briefing(&conn()?)
}

#[tauri::command]
fn clear_demo() -> Result<(), String> {
    runtime::clear_demo(&conn()?, &paths()?)
}

// --- Shopify (Fase 4, alleen lezen) ---

#[tauri::command]
async fn shopify_test() -> Result<ShopInfo, String> {
    let settings = store::load_settings(&paths()?)?;
    blocking(move || shopify::test_connection(&settings)).await
}

/// Nu meteen de winkelgegevens lezen (normaal doet de Shopify-agent dit elk kwartier).
#[tauri::command]
async fn shopify_sync_now() -> Result<Summary, String> {
    let p = paths()?;
    let settings = store::load_settings(&p)?;
    blocking(move || {
        let c = db::open(&p)?;
        shopify::mark_attempt(&c)?;
        let result = shopify::access_token(&settings).and_then(|t| shopify::sync(&c, &shopify::shop_url(&settings)?, &t));
        match result {
            Ok(r) => {
                let text = format!("{}: {} producten, {} bestellingen (30 dagen) gelezen", r.shop.name, r.products, r.orders);
                store::append_log(&p, "gebruiker", "Winkelgegevens gelezen (handmatig)", &text)?;
                shopify::summary(&c)
            }
            Err(e) => {
                shopify::record_error(&c, &e)?;
                Err(e)
            }
        }
    })
    .await
}

#[tauri::command(async)]
fn shopify_summary() -> Result<Summary, String> {
    shopify::summary(&conn()?)
}

#[tauri::command]
fn shopify_products() -> Result<Vec<Product>, String> {
    shopify::products(&conn()?)
}

#[tauri::command]
async fn shop_product_image(product_key: String, remote_url: Option<String>) -> Result<Option<String>, String> {
    let p = paths()?;
    blocking(move || {
        let c = db::open(&p)?;
        arnet_core::product_images::resolve_data_url(&c, &p, &product_key, remote_url.as_deref())
    })
    .await
}

#[tauri::command]
async fn shop_product_image_pick(app: tauri::AppHandle, product_key: String) -> Result<Option<String>, String> {
    use tauri_plugin_dialog::DialogExt;
    let p = paths()?;
    blocking(move || {
        let picked = app
            .dialog()
            .file()
            .set_title("Kies een productafbeelding (PNG, JPG, WebP of GIF)")
            .add_filter("Afbeelding", &["png", "jpg", "jpeg", "webp", "gif"])
            .blocking_pick_file();
        let Some(file) = picked.and_then(|f| f.into_path().ok()) else {
            return Ok(None);
        };
        let c = db::open(&p)?;
        arnet_core::product_images::save_local_image(&c, &p, &product_key, &file).map(Some)
    })
    .await
}

#[tauri::command]
async fn shop_product_image_remove(product_key: String) -> Result<(), String> {
    let p = paths()?;
    blocking(move || {
        let c = db::open(&p)?;
        arnet_core::product_images::remove_local_image(&c, &p, &product_key)
    })
    .await
}

#[tauri::command]
fn shopify_orders(limit: usize) -> Result<Vec<Order>, String> {
    shopify::orders(&conn()?, limit.min(500))
}

// --- Executive Assistant (Fase 5) ---

#[tauri::command(async)]
fn list_notifications(limit: usize) -> Result<Vec<Notification>, String> {
    notify::list(&conn()?, limit.min(500))
}

/// Stuurt meteen een testbericht via de ingestelde kanalen (ook tijdens stille uren).
#[tauri::command]
async fn send_test_notification() -> Result<Vec<ChannelResult>, String> {
    let p = paths()?;
    let settings = store::load_settings(&p)?;
    blocking(move || {
        let ch = notify::channels(&settings, &Endpoints::default().callmebot, notify::DESKTOP_PROGRAM)?;
        notify::send_test(&p, &ch)
    })
    .await
}

/// B398: controleert direct alle belangrijke signalen en verstuurt wat mag volgens stille uren en daglimiet.
#[tauri::command]
async fn notifications_check_now() -> Result<SignalCheckReport, String> {
    let p = paths()?;
    let settings = store::load_settings(&p)?;
    blocking(move || {
        let c = db::open(&p)?;
        let ch = notify::channels(&settings, &Endpoints::default().callmebot, notify::DESKTOP_PROGRAM)?;
        notify::check_and_deliver(&c, &p, &settings, &ch)
    })
    .await
}

/// B398: maakt op verzoek direct een actuele briefing op basis van de laatste echte feiten.
#[tauri::command]
async fn briefing_refresh_now() -> Result<Briefing, String> {
    let p = paths()?;
    let settings = store::load_settings(&p)?;
    blocking(move || {
        let c = db::open(&p)?;
        ceo::refresh_briefing(&c, &p, &settings, &Endpoints::default())
    })
    .await
}

/// B398: vernieuwt de briefing en verstuurt deze direct via de ingestelde kanalen (WhatsApp / bureaublad).
#[tauri::command]
async fn briefing_send_now() -> Result<BriefingSendReport, String> {
    let p = paths()?;
    let settings = store::load_settings(&p)?;
    blocking(move || {
        let c = db::open(&p)?;
        let endpoints = Endpoints::default();
        let ch = notify::channels(&settings, &endpoints.callmebot, notify::DESKTOP_PROGRAM)?;
        notify::send_briefing_now(&c, &p, &settings, &endpoints, &ch)
    })
    .await
}

// --- Finance-agent (Fase 6) ---

#[tauri::command]
fn finance_overview() -> Result<Overview, String> {
    finance::overview(&conn()?)
}

#[tauri::command]
fn finance_set_cost(product_id: String, cost_cents: Option<Cents>) -> Result<(), String> {
    finance::set_cost(&conn()?, &paths()?, &product_id, cost_cents)
}

#[tauri::command]
fn finance_latest_report() -> Result<Option<Report>, String> {
    finance::latest_report(&conn()?)
}

// --- Cashflow & Liquiditeitsradar ---

#[tauri::command]
fn cashflow_overview(horizon_days: i64) -> Result<CashflowOverview, String> {
    cashflow::overview(&conn()?, horizon_days)
}

#[tauri::command]
fn cashflow_simulate(input: WhatIfInput) -> Result<WhatIfResult, String> {
    cashflow::simulate(&conn()?, &input)
}

#[tauri::command]
fn cashflow_create_recurring(item: NewRecurringItem) -> Result<RecurringItem, String> {
    cashflow::create_recurring(&conn()?, &paths()?, &item)
}

#[tauri::command]
fn cashflow_toggle_recurring(id: i64, active: bool) -> Result<RecurringItem, String> {
    cashflow::toggle_recurring(&conn()?, &paths()?, id, active)
}

#[tauri::command]
fn cashflow_delete_recurring(id: i64) -> Result<(), String> {
    cashflow::delete_recurring(&conn()?, &paths()?, id)
}

// --- Als-Dan Bedrijfsregels (Event-Triggers) ---

#[tauri::command]
fn event_rules_list() -> Result<Vec<EventRule>, String> {
    regels::list(&conn()?)
}

#[tauri::command]
fn event_rules_runs(limit: Option<usize>) -> Result<Vec<EventRuleRun>, String> {
    regels::list_runs(&conn()?, limit.unwrap_or(50))
}

#[tauri::command]
fn event_rule_create(rule: NewEventRule) -> Result<EventRule, String> {
    regels::create(&conn()?, &paths()?, &rule)
}

#[tauri::command]
fn event_rule_toggle(id: i64, active: bool) -> Result<EventRule, String> {
    regels::toggle(&conn()?, &paths()?, id, active)
}

#[tauri::command]
fn event_rule_delete(id: i64) -> Result<(), String> {
    regels::delete(&conn()?, &paths()?, id)
}

#[tauri::command]
fn event_rules_evaluate() -> Result<RuleEvalReport, String> {
    regels::tick(&conn()?, &paths()?)
}

// --- Klant-RFM & Win-Back Radar ---

#[tauri::command]
fn customer_rfm_overview() -> Result<CustomerRadarOverview, String> {
    klant_rfm::overview(&conn()?)
}

#[tauri::command]
fn customer_rfm_propose(customer_name: String, segment: String, note: Option<String>) -> Result<Approval, String> {
    klant_rfm::propose_action(&conn()?, &paths()?, &customer_name, &segment, note.as_deref().unwrap_or(""))
}

// --- Concurrentie- & Prijsbewaker (Markt-radar) ---

#[tauri::command]
fn competitor_list() -> Result<Vec<CompetitorWatch>, String> {
    concurrent::list(&conn()?)
}

#[tauri::command]
fn competitor_create(watch: NewCompetitorWatch) -> Result<CompetitorWatch, String> {
    concurrent::create(&conn()?, &paths()?, &watch)
}

#[tauri::command]
fn competitor_delete(id: i64) -> Result<(), String> {
    concurrent::delete(&conn()?, &paths()?, id)
}

#[tauri::command]
async fn competitor_check(id: i64) -> Result<CompetitorWatch, String> {
    blocking(move || concurrent::check_now(&conn()?, &paths()?, id)).await
}

#[tauri::command]
fn competitor_snapshots(watch_id: i64, limit: Option<usize>) -> Result<Vec<CompetitorSnapshot>, String> {
    concurrent::snapshots(&conn()?, watch_id, limit.unwrap_or(15))
}

#[tauri::command]
fn competitor_propose(id: i64, note: Option<String>) -> Result<Approval, String> {
    concurrent::propose_counter_action(&conn()?, &paths()?, id, note.as_deref().unwrap_or(""))
}

// --- Slimme Betalingsherinneringen-keten ---

#[tauri::command]
fn reminder_chain_overview() -> Result<ReminderChainOverview, String> {
    herinneringen::overview(&conn()?)
}

#[tauri::command]
fn reminder_chain_propose(invoice_id: i64, stage: i64) -> Result<Approval, String> {
    herinneringen::propose_stage(&conn()?, &paths()?, invoice_id, stage)
}

// --- Wekelijkse CEO-Scorecard & Gezondheidsscore ---

#[tauri::command]
fn ceo_scorecard_get() -> Result<CeoScorecard, String> {
    scorecard::build(&conn()?)
}

#[tauri::command]
fn ceo_scorecard_notify() -> Result<CeoScorecard, String> {
    scorecard::enqueue_notification(&conn()?, &paths()?)
}

// --- Terugkerende Facturen / Abonnementen (Retainers) ---

#[tauri::command]
fn retainers_list() -> Result<Vec<Retainer>, String> {
    retainers::list(&conn()?)
}

#[tauri::command]
fn retainer_create(retainer: NewRetainer) -> Result<Retainer, String> {
    retainers::create(&conn()?, &paths()?, &retainer)
}

#[tauri::command]
fn retainer_toggle(id: i64, active: bool) -> Result<Retainer, String> {
    retainers::toggle(&conn()?, &paths()?, id, active)
}

#[tauri::command]
fn retainer_delete(id: i64) -> Result<(), String> {
    retainers::delete(&conn()?, &paths()?, id)
}

#[tauri::command]
fn retainer_generate_now(id: i64) -> Result<(Retainer, Invoice), String> {
    retainers::generate_now(&conn()?, &paths()?, id)
}

#[tauri::command]
fn retainers_generate_due() -> Result<usize, String> {
    retainers::generate_due(&conn()?, &paths()?)
}

// --- Boekhouding-agent (Fase 6) ---

#[derive(Serialize)]
struct BookkeepingMeta {
    quarters: Vec<String>,
    categories: Vec<&'static str>,
}

#[tauri::command]
fn bookkeeping_meta() -> BookkeepingMeta {
    BookkeepingMeta { quarters: boekhouding::recent_quarters(), categories: boekhouding::CATEGORIES.to_vec() }
}

#[tauri::command]
fn bookkeeping_overview(quarter: String) -> Result<VatOverview, String> {
    boekhouding::vat_overview(&conn()?, &quarter)
}

#[tauri::command]
fn bookkeeping_transactions(quarter: String) -> Result<Vec<Transaction>, String> {
    boekhouding::transactions(&conn()?, &quarter)
}

#[tauri::command]
fn bookkeeping_add(entry: Manual) -> Result<(), String> {
    boekhouding::add_manual(&conn()?, &paths()?, &entry)
}

#[tauri::command]
fn bookkeeping_delete(id: i64) -> Result<(), String> {
    boekhouding::delete_manual(&conn()?, &paths()?, id)
}

#[tauri::command]
fn bookkeeping_set_category(id: i64, category: String) -> Result<(), String> {
    boekhouding::set_category(&conn()?, &paths()?, id, &category)
}

/// Schrijft het kwartaaloverzicht als CSV naar ~/Documenten/ARNET en geeft het pad terug.
#[tauri::command]
fn bookkeeping_export(quarter: String) -> Result<String, String> {
    let path = boekhouding::export_csv(&conn()?, &paths()?, &quarter, &boekhouding::default_export_dir())?;
    Ok(path.display().to_string())
}

/// Btw-aangifte per rubriek (ARNET Administratie fase 5). ARNET dient nooit zelf in.
#[tauri::command]
fn vat_return(quarter: String) -> Result<VatReturn, String> {
    btwaangifte::get_today(&conn()?, &quarter)
}

/// De gebruiker heeft de aangifte zelf ingediend bij de Belastingdienst.
#[tauri::command]
fn vat_return_filed(quarter: String) -> Result<VatReturn, String> {
    btwaangifte::mark_filed_today(&conn()?, &paths()?, &quarter)
}

#[tauri::command]
fn vat_return_unfile(quarter: String) -> Result<(), String> {
    btwaangifte::unmark_filed(&conn()?, &paths()?, &quarter)
}

/// Auditfile (XAF 3.2) van een boekjaar naar ~/Documenten/ARNET; geeft het pad terug.
#[tauri::command]
async fn auditfile_export(year: i32) -> Result<String, String> {
    let p = paths()?;
    blocking(move || {
        let settings = store::load_settings(&p)?;
        auditfile::export(&conn()?, &p, &settings, year, &auditfile::default_dir()).map(|f| f.display().to_string())
    })
    .await
}

#[tauri::command]
fn bookkeeping_suggest(description: String, kind: String) -> &'static str {
    boekhouding::suggest_category(&description, &kind)
}

// --- Facturatie-agent (Fase 6) ---

#[tauri::command(async)]
fn invoices_list() -> Result<Vec<Invoice>, String> {
    facturatie::list(&conn()?, 200)
}

#[tauri::command]
fn invoice_create(invoice: NewInvoice) -> Result<Invoice, String> {
    facturatie::create_concept(&conn()?, &paths()?, &invoice)
}

#[tauri::command]
fn invoice_delete(id: i64) -> Result<(), String> {
    facturatie::delete_concept(&conn()?, &paths()?, id)
}

#[tauri::command]
fn invoice_mark_paid(id: i64) -> Result<(), String> {
    facturatie::mark_paid(&conn()?, &paths()?, id)
}

/// Vraagt goedkeuring om te versturen; de agent-runtime verstuurt pas na "Goedkeuren".
#[tauri::command]
async fn invoice_request_send(id: i64) -> Result<Approval, String> {
    let p = paths()?;
    let settings = store::load_settings(&p)?;
    blocking(move || {
        let stored = secrets::get("smtp_password")?.is_some();
        facturatie::request_send(&db::open(&p)?, &p, &settings, stored, id)
    })
    .await
}

/// Wat ontbreekt er nog bij Instellingen om facturen te kunnen versturen?
#[tauri::command]
async fn invoice_missing_settings() -> Result<Vec<&'static str>, String> {
    let settings = store::load_settings(&paths()?)?;
    blocking(move || Ok(facturatie::missing_settings(&settings, secrets::get("smtp_password")?.is_some()))).await
}

/// Een bewaarde PDF, en of het openen in het standaard PDF-programma gestart is.
#[derive(Serialize)]
struct SavedPdf {
    path: String,
    opened: bool,
}

/// Opent een net bewaarde PDF met het standaard PDF-programma (Windows, macOS en Linux).
fn open_saved(path: std::path::PathBuf) -> SavedPdf {
    let opened = crate::openen::open(&path).is_ok();
    SavedPdf { path: path.display().to_string(), opened }
}

/// Factuur als PDF in Documenten/ARNET/facturen, daarna openen.
#[tauri::command]
fn invoice_preview(id: i64) -> Result<SavedPdf, String> {
    let settings = store::load_settings(&paths()?)?;
    let dir = boekhouding::default_export_dir().join("facturen");
    Ok(open_saved(facturatie::save_pdf(&conn()?, &settings, id, &dir)?))
}

/// Testmail naar het eigen bedrijfsadres, om de e-mailinstellingen te controleren.
#[tauri::command]
async fn smtp_test() -> Result<String, String> {
    let p = paths()?;
    let settings = store::load_settings(&p)?;
    blocking(move || {
        let password = secrets::get("smtp_password")?;
        let mail = facturatie::Mail {
            to: settings.company_email.clone(),
            subject: "Testbericht van ARNET OS".into(),
            body: "Je e-mailinstellingen werken: ARNET OS kan facturen versturen.\n".into(),
            in_reply_to: None,
            attachment_name: String::new(),
            attachment: Vec::new(),
        };
        facturatie::smtp_send(&facturatie::Smtp::from_settings(&settings, password.as_deref()), &mail)?;
        store::append_log(&p, "gebruiker", "Test-e-mail verstuurd", &settings.company_email)?;
        Ok(format!("Testbericht verstuurd naar {}", settings.company_email))
    })
    .await
}

// --- Klantenservice-agent (Fase 6) ---

#[derive(Serialize)]
struct SupportStatus {
    configured: bool,
    last_error: Option<String>,
}

#[tauri::command]
fn support_list() -> Result<Vec<SupportMessage>, String> {
    klantenservice::list(&conn()?, 200)
}

#[tauri::command]
fn support_status() -> Result<SupportStatus, String> {
    let settings = store::load_settings(&paths()?)?;
    Ok(SupportStatus { configured: klantenservice::is_configured(&settings), last_error: klantenservice::last_error(&conn()?)? })
}

/// Nu meteen de inbox bekijken (alleen lezen); normaal doet de agent dit elke 5 minuten.
#[tauri::command]
async fn support_check_now() -> Result<usize, String> {
    let p = paths()?;
    let settings = store::load_settings(&p)?;
    if !klantenservice::is_configured(&settings) {
        return Err("Zet Klantenservice aan en vul de server voor inkomende e-mail in bij Instellingen".into());
    }
    blocking(move || {
        let c = db::open(&p)?;
        let (validity, last_uid) = c
            .query_row("SELECT uidvalidity, last_uid FROM support_state WHERE id = 1", [], |r| Ok((r.get(0)?, r.get(1)?)))
            .unwrap_or((None, 0));
        let password = secrets::get("smtp_password")?;
        let result = klantenservice::fetch_new(&settings, password.as_deref(), validity, last_uid)
            .and_then(|(v, raw)| klantenservice::store_new(&c, &settings, &Endpoints::default(), v, &raw));
        match result {
            Ok(n) => {
                store::append_log(&p, "gebruiker", "Klantmails gelezen (handmatig)", &format!("{n} nieuw"))?;
                Ok(n)
            }
            Err(e) => {
                klantenservice::record_error(&c, &e)?;
                Err(e)
            }
        }
    })
    .await
}

#[tauri::command]
fn support_save_draft(id: i64, text: String) -> Result<(), String> {
    klantenservice::save_draft(&conn()?, id, &text)
}

#[tauri::command]
fn support_ignore(id: i64) -> Result<(), String> {
    klantenservice::ignore(&conn()?, &paths()?, id)
}

/// Onzeker verstuurd antwoord (B93): de gebruiker zegt of het is aangekomen.
#[tauri::command]
fn support_resolve_uncertain(id: i64, sent: bool) -> Result<klantenservice::SupportMessage, String> {
    klantenservice::resolve_uncertain(&conn()?, &paths()?, id, sent)
}

/// Vraagt goedkeuring om het antwoord te versturen; de agent-runtime verstuurt pas na "Goedkeuren".
#[tauri::command]
async fn support_request_reply(id: i64, text: String) -> Result<Approval, String> {
    let p = paths()?;
    let settings = store::load_settings(&p)?;
    blocking(move || {
        let stored = secrets::get("smtp_password")?.is_some();
        klantenservice::request_reply(&db::open(&p)?, &p, &settings, stored, id, &text)
    })
    .await
}

#[tauri::command]
fn marketing_overview() -> Result<marketing::Overview, String> {
    marketing::overview(&conn()?)
}

/// Bankafschrift inlezen (CAMT.053, ING- of Rabobank-CSV), ARNET Administratie fase 2. ARNET heeft
/// geen verbinding met de bank en kan dus nooit geld overmaken.
#[tauri::command]
async fn bank_import(data: String) -> Result<ImportReport, String> {
    let p = paths()?;
    blocking(move || bank::import_base64(&conn()?, &p, &data)).await
}

#[tauri::command]
fn bank_list(all: bool) -> Result<Vec<BankTx>, String> {
    bank::list(&conn()?, all)
}

#[tauri::command]
fn bank_summary() -> Result<BankSummary, String> {
    bank::summary(&conn()?)
}

#[tauri::command]
fn bank_suggestions(id: i64) -> Result<Vec<arnet_core::facturatie::Invoice>, String> {
    bank::suggestions(&conn()?, id)
}

#[tauri::command]
fn bank_link(id: i64, invoice_id: i64) -> Result<(), String> {
    bank::link(&conn()?, &paths()?, id, invoice_id)
}

#[tauri::command]
fn bank_unlink(id: i64) -> Result<(), String> {
    bank::unlink(&conn()?, &paths()?, id)
}

#[tauri::command]
fn bank_book(id: i64, vat_code: String, category: String, description: String) -> Result<(), String> {
    bank::book(&conn()?, &paths()?, id, &vat_code, &category, &description)
}

#[tauri::command]
fn bank_book_account(id: i64, account: String, description: String) -> Result<(), String> {
    bank::book_to_account(&conn()?, &paths()?, id, &account, &description)
}

#[tauri::command]
fn bank_purchase_suggestions(id: i64) -> Result<Vec<Purchase>, String> {
    bank::purchase_suggestions(&conn()?, id)
}

#[tauri::command]
fn bank_link_purchase(id: i64, purchase_id: i64) -> Result<(), String> {
    bank::link_purchase(&conn()?, &paths()?, id, purchase_id)
}

/// Inkoopfacturen en crediteuren (ARNET Administratie fase 4). ARNET betaalt nooit zelf: je zet
/// een factuur op betaald, of het bankafschrift koppelt de betaling.
#[tauri::command]
fn purchases_list(open_only: bool) -> Result<Vec<Purchase>, String> {
    inkoop::list(&conn()?, open_only)
}

#[tauri::command]
fn purchases_summary() -> Result<PurchaseSummary, String> {
    inkoop::summary_today(&conn()?)
}

#[tauri::command]
async fn purchase_create(purchase: NewPurchase) -> Result<Purchase, String> {
    let p = paths()?;
    blocking(move || inkoop::create(&conn()?, &p, &purchase)).await
}

#[tauri::command]
fn purchase_delete(id: i64) -> Result<(), String> {
    inkoop::delete(&conn()?, &paths()?, id)
}

#[tauri::command]
fn purchase_paid(id: i64, day: String) -> Result<(), String> {
    inkoop::mark_paid(&conn()?, &paths()?, id, &day)
}

#[tauri::command]
fn purchase_unpaid(id: i64) -> Result<(), String> {
    inkoop::mark_unpaid(&conn()?, &paths()?, id)
}

/// Leest een PDF van een leverancier en stelt nummer, datums, totaal en leverancier voor.
#[tauri::command]
async fn purchase_read_pdf(data: String) -> Result<PurchaseSuggestion, String> {
    blocking(move || inkoop::suggest_from_pdf(&conn()?, &data)).await
}

/// Opent de bewaarde PDF in de standaard PDF-lezer.
#[tauri::command]
fn purchase_open_attachment(id: i64) -> Result<(), String> {
    let file = inkoop::attachment(&conn()?, id)?.ok_or("Bij deze factuur is geen PDF bewaard")?;
    let dir = inkoop::attachment_dir(&paths()?).canonicalize().map_err(|e| e.to_string())?;
    let file = std::path::Path::new(&file).canonicalize().map_err(|_| "De PDF is niet meer gevonden".to_string())?;
    if !file.starts_with(&dir) {
        return Err("Deze PDF staat niet in de ARNET-map".into());
    }
    crate::openen::open(&file).map_err(|_| "Geen PDF-lezer gevonden".to_string())?;
    Ok(())
}

/// Grootboek (ARNET Administratie fase 3): rekeningschema als (nummer, naam, soort).
#[tauri::command]
fn ledger_accounts() -> Vec<(String, String, String)> {
    grootboek::ACCOUNTS.iter().map(|(c, n, k)| (c.to_string(), n.to_string(), k.to_string())).collect()
}

#[tauri::command]
fn ledger_profit_loss(from: String, until: String) -> Result<ProfitLoss, String> {
    grootboek::profit_loss(&conn()?, &from, &until)
}

#[tauri::command]
fn ledger_balance(at: String) -> Result<BalanceSheet, String> {
    grootboek::balance_sheet(&conn()?, &at)
}

#[tauri::command]
fn ledger_card(account: String, from: String, until: String) -> Result<Card, String> {
    grootboek::card(&conn()?, &account, &from, &until)
}

#[tauri::command]
fn ledger_journals() -> Result<Vec<LedgerEntry>, String> {
    grootboek::journals(&conn()?)
}

/// Memoriaalboeking (of beginbalans) toevoegen; moet in balans zijn.
#[tauri::command]
fn ledger_add_journal(journal: NewJournal, opening: bool) -> Result<i64, String> {
    grootboek::add_journal(&conn()?, &paths()?, &journal, if opening { "beginbalans" } else { "memoriaal" }, None)
}

#[tauri::command]
fn ledger_delete_journal(id: i64) -> Result<(), String> {
    grootboek::delete_journal(&conn()?, &paths()?, id)
}

#[tauri::command]
fn ledger_bank_check() -> Result<BankCheck, String> {
    grootboek::bank_check(&conn()?)
}

/// Relaties (klanten en leveranciers), ARNET Administratie fase 1.
#[tauri::command]
fn relations_list(include_archived: bool) -> Result<Vec<Relation>, String> {
    relaties::list(&conn()?, include_archived)
}

#[tauri::command]
fn relation_create(relation: RelationInput) -> Result<Relation, String> {
    relaties::create(&conn()?, &paths()?, &relation)
}

#[tauri::command]
fn relation_update(id: i64, relation: RelationInput) -> Result<Relation, String> {
    relaties::update(&conn()?, &paths()?, id, &relation)
}

#[tauri::command]
fn relation_archive(id: i64, archived: bool) -> Result<(), String> {
    relaties::set_archived(&conn()?, &paths()?, id, archived)
}

/// Klanten van bestaande facturen als relatie overnemen; geeft het aantal nieuwe.
#[tauri::command]
fn relations_import() -> Result<usize, String> {
    relaties::import_from_invoices(&conn()?, &paths()?)
}

#[tauri::command]
fn quotes_list() -> Result<Vec<Quote>, String> {
    offertes::list(&conn()?)
}

#[tauri::command]
fn quote_create(quote: NewQuote) -> Result<Quote, String> {
    offertes::create(&conn()?, &paths()?, &quote)
}

#[tauri::command]
fn quote_update(id: i64, quote: NewQuote) -> Result<Quote, String> {
    offertes::update(&conn()?, &paths()?, id, &quote)
}

#[tauri::command]
fn quote_delete(id: i64) -> Result<(), String> {
    offertes::delete_concept(&conn()?, &paths()?, id)
}

#[tauri::command]
fn quote_status(id: i64, status: String) -> Result<Quote, String> {
    offertes::set_status(&conn()?, &paths()?, id, &status)
}

/// Geaccepteerde offerte → conceptfactuur (versturen gaat via Facturen, met goedkeuring).
#[tauri::command]
fn quote_invoice(id: i64) -> Result<arnet_core::facturatie::Invoice, String> {
    offertes::to_invoice(&conn()?, &paths()?, id)
}

/// Offerte als PDF in Documenten/ARNET/offertes, daarna openen.
#[tauri::command]
fn quote_pdf(id: i64) -> Result<SavedPdf, String> {
    let settings = store::load_settings(&paths()?)?;
    let dir = boekhouding::default_export_dir().join("offertes");
    Ok(open_saved(offertes::save_pdf(&conn()?, &settings, id, &dir)?))
}

/// Urenregistratie (Business Edition): registraties vanaf een dag (JJJJ-MM-DD), nieuwste eerst.
#[tauri::command]
fn hours_list(from_day: String) -> Result<Vec<TimeEntry>, String> {
    uren::list(&conn()?, &from_day)
}

#[tauri::command]
fn hours_add(entry: NewEntry) -> Result<TimeEntry, String> {
    uren::add(&conn()?, &entry)
}

#[tauri::command]
fn hours_delete(id: i64) -> Result<(), String> {
    uren::delete(&conn()?, id)
}

#[tauri::command]
fn hours_summary() -> Result<HoursSummary, String> {
    uren::summary_today(&conn()?)
}

#[tauri::command]
fn hours_timer_start(timer: TimerStart) -> Result<Timer, String> {
    uren::timer_start(&conn()?, &timer)
}

#[tauri::command]
fn hours_timer_stop() -> Result<TimeEntry, String> {
    uren::timer_stop(&conn()?)
}

#[tauri::command]
fn hours_timer_cancel() -> Result<(), String> {
    uren::timer_cancel(&conn()?)
}

/// Conceptfactuur van de open uren van een klant (versturen gaat via Facturen, met goedkeuring).
#[tauri::command]
fn hours_invoice(request: InvoiceHours) -> Result<arnet_core::facturatie::Invoice, String> {
    uren::invoice_hours(&conn()?, &paths()?, &request)
}

/// Campagnelink met UTM-codes maken en lokaal bewaren (verstuurt niets).
#[tauri::command]
fn utm_create(link: NewLink) -> Result<UtmLink, String> {
    utm::create(&conn()?, &link)
}

#[tauri::command]
fn utm_recent() -> Result<Vec<UtmLink>, String> {
    utm::recent(&conn()?, 50)
}

#[tauri::command]
fn utm_delete(id: i64) -> Result<(), String> {
    utm::delete(&conn()?, id)
}

#[tauri::command]
fn marketing_seo() -> Result<Vec<SeoIssue>, String> {
    marketing::seo_issues(&conn()?)
}

/// Nu meteen de advertentiecijfers lezen (alleen lezen); normaal doet de agent dit elk uur.
#[tauri::command]
async fn marketing_sync_now() -> Result<marketing::Overview, String> {
    let p = paths()?;
    let settings = store::load_settings(&p)?;
    let account = marketing::normalize_account(&settings.meta_ad_account_id)
        .ok_or("Vul eerst het Meta-advertentieaccount in bij Instellingen → Marketing")?;
    blocking(move || {
        let c = db::open(&p)?;
        let token = secrets::get("meta_access_token")?.ok_or("Sla eerst de Meta-toegangssleutel op bij Instellingen → Marketing")?;
        marketing::mark_attempt(&c)?;
        match marketing::sync(&c, &Endpoints::default().meta, &account, &token) {
            Ok(r) => {
                store::append_log(&p, "gebruiker", "Advertentiecijfers gelezen (handmatig)", &format!("{}: {} campagnes", r.account_name, r.campaigns))?;
                marketing::advise(&c, &p)?;
                marketing::overview(&c)
            }
            Err(e) => {
                marketing::record_error(&c, &e)?;
                Err(e)
            }
        }
    })
    .await
}


/// Meta (B128): de advertentieaccounts waar de opgeslagen sleutel bij kan, om uit te kiezen. Alleen lezen.
#[tauri::command]
async fn marketing_accounts() -> Result<Vec<marketing::AdAccountChoice>, String> {
    blocking(|| {
        let token = secrets::get("meta_access_token")?.ok_or("Sla eerst je Meta-toegangssleutel op")?;
        marketing::ad_accounts(&Endpoints::default().meta, &token)
    })
    .await
}

/// Meta (B128): van wie is de sleutel, en mag hij advertenties lezen? Alleen lezen.
#[tauri::command]
async fn marketing_check_token() -> Result<marketing::TokenCheck, String> {
    blocking(|| {
        let token = secrets::get("meta_access_token")?.ok_or("Sla eerst je Meta-toegangssleutel op")?;
        let c = marketing::check_token(&Endpoints::default().meta, &token)?;
        store::append_log(&paths()?, "gebruiker", "Meta-sleutel gecontroleerd", &format!("{}; ads_read: {}", c.user, if c.ads_read { "ja" } else { "nee" }))?;
        Ok(c)
    })
    .await
}

/// Concepttekst voor een product; de gebruiker plaatst of verstuurt die zelf.
#[tauri::command]
async fn marketing_concept(product_id: String, kind: String) -> Result<Concept, String> {
    let p = paths()?;
    let settings = store::load_settings(&p)?;
    blocking(move || marketing::concept(&db::open(&p)?, &p, &settings, &Endpoints::default(), &product_id, &kind)).await
}

/// Welke proxy ARNET nu gebruikt: Instellingen, omgeving of de instelling van Windows/macOS.
#[tauri::command]
async fn proxy_status() -> Result<arnet_core::http::ProxyStatus, String> {
    blocking(|| Ok(arnet_core::http::status())).await
}

/// Assistent (B80): een bericht in het gesprek; zo nodig zet de assistent specialisten aan het werk.
/// Neuraal web (B166): seintje naar het scherm zodra de database wijzigt, ook door `arnet-agentd`.
/// Eén wachter tegelijk: een nieuwe aanroep (bijv. na herladen van het scherm) laat de vorige stoppen.
static DB_WATCH_GEN: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

#[tauri::command]
fn db_watch(on_change: tauri::ipc::Channel<u64>) -> Result<(), String> {
    use std::sync::atomic::Ordering;
    let mut wachter = arnet_core::wijzigingen::Wachter::open(&paths()?)?;
    let mine = DB_WATCH_GEN.fetch_add(1, Ordering::SeqCst) + 1;
    std::thread::spawn(move || {
        let mut n: u64 = 0;
        while DB_WATCH_GEN.load(Ordering::SeqCst) == mine {
            std::thread::sleep(std::time::Duration::from_millis(300));
            match wachter.gewijzigd() {
                Ok(true) => {
                    n += 1;
                    if on_change.send(n).is_err() {
                        break;
                    }
                }
                Ok(false) => {}
                Err(e) => {
                    // Het scherm peilt dan gewoon zelf verder (trager); niet stoppen.
                    eprintln!("{e}");
                    std::thread::sleep(std::time::Duration::from_secs(5));
                }
            }
        }
    });
    Ok(())
}

#[tauri::command]
async fn assistant_ask(
    agent: Option<String>,
    conversation_id: Option<i64>,
    text: String,
    attachments: Option<Vec<i64>>,
    turn: Option<u64>,
    on_text: tauri::ipc::Channel<String>,
    on_stage: tauri::ipc::Channel<(String, String)>,
) -> Result<arnet_core::assistent::ConversationView, String> {
    let p = paths()?;
    let settings = store::load_settings(&p)?;
    let agent = agent.unwrap_or_else(|| arnet_core::assistent::ARIA.to_string());
    blocking(move || {
        let conn = db::open(&p)?;
        // Streaming (B90): alleen hele, gecontroleerde zinnen gaan naar het scherm.
        let attachments = attachments.unwrap_or_default();
        // B263: met een beurtnummer kan de app dit antwoord stoppen (`assistant_stop`).
        // B263: echte werkstappen (verbinden, schrijven, redenering, …) naar het scherm.
        arnet_core::ai::with_stages(
            move |kind, detail| {
                let _ = on_stage.send((kind.to_string(), detail.to_string()));
            },
            || {
                arnet_core::ai::with_turn(turn.unwrap_or(0), || {
                    arnet_core::assistent::ask_agent_streaming_with(&conn, &p, &settings, &Endpoints::default(), &agent, conversation_id, &text, &attachments, Box::new(move |t| {
                        let _ = on_text.send(t.to_string());
                    }))
                })
            },
        )
    })
    .await
}

#[tauri::command]
async fn assistant_conversations(agent: Option<String>) -> Result<Vec<arnet_core::assistent::Conversation>, String> {
    let p = paths()?;
    blocking(move || arnet_core::assistent::list(&db::open(&p)?, agent.as_deref())).await
}

#[tauri::command]
async fn assistant_view(id: i64) -> Result<arnet_core::assistent::ConversationView, String> {
    let p = paths()?;
    blocking(move || arnet_core::assistent::view(&db::open(&p)?, id)).await
}

#[tauri::command]
async fn assistant_delete(id: i64) -> Result<(), String> {
    let p = paths()?;
    blocking(move || arnet_core::assistent::delete(&db::open(&p)?, &p, id)).await
}

// Sessiebeheer (B263, Universal Agent Workspace): bestaande gesprekken als sessies.
#[tauri::command]
async fn assistant_search(agent: Option<String>, query: String, archived: bool) -> Result<Vec<arnet_core::assistent::Conversation>, String> {
    let p = paths()?;
    blocking(move || arnet_core::assistent::search(&db::open(&p)?, agent.as_deref(), &query, archived)).await
}

#[tauri::command]
async fn assistant_rename(id: i64, title: String) -> Result<arnet_core::assistent::Conversation, String> {
    let p = paths()?;
    blocking(move || arnet_core::assistent::rename(&db::open(&p)?, &p, id, &title)).await
}

#[tauri::command]
async fn assistant_set_pinned(id: i64, pinned: bool) -> Result<arnet_core::assistent::Conversation, String> {
    let p = paths()?;
    blocking(move || arnet_core::assistent::set_pinned(&db::open(&p)?, id, pinned)).await
}

#[tauri::command]
async fn assistant_set_archived(id: i64, archived: bool) -> Result<arnet_core::assistent::Conversation, String> {
    let p = paths()?;
    blocking(move || arnet_core::assistent::set_archived(&db::open(&p)?, &p, id, archived)).await
}

#[tauri::command]
async fn assistant_duplicate(id: i64) -> Result<arnet_core::assistent::ConversationView, String> {
    let p = paths()?;
    blocking(move || arnet_core::assistent::duplicate(&db::open(&p)?, &p, id)).await
}

/// Eigen AI-model voor één sessie (B263); leeg = het model van de agent.
#[tauri::command]
async fn assistant_set_model(id: i64, provider: String, model: String) -> Result<arnet_core::assistent::Conversation, String> {
    let p = paths()?;
    let settings = store::load_settings(&p)?;
    blocking(move || arnet_core::assistent::set_model(&db::open(&p)?, &p, &settings, id, &provider, &model)).await
}

/// B420: een nieuwe lokale sessie met ARIA: in een bestaande map (`map`) of in een nieuwe map onder
/// Documenten/ARNET Werk (`nieuw` = naam).
#[tauri::command]
async fn assistant_new_local(map: Option<String>, nieuw: Option<String>) -> Result<arnet_core::assistent::ConversationView, String> {
    let p = paths()?;
    blocking(move || {
        let dir = match (map.as_deref().map(str::trim).filter(|m| !m.is_empty()), nieuw.as_deref().map(str::trim).filter(|n| !n.is_empty())) {
            (Some(m), _) => arnet_core::werkmap::kies(&p, m)?,
            (None, Some(n)) => arnet_core::werkmap::maak(&p, n)?,
            (None, None) => return Err("Kies een map of geef een naam voor een nieuwe map".into()),
        };
        arnet_core::assistent::new_local(&db::open(&p)?, &p, &dir)
    })
    .await
}

/// B420: een werkmap aan een sessie koppelen (`map` leeg = loskoppelen).
#[tauri::command]
async fn assistant_set_werkmap(id: i64, map: String) -> Result<arnet_core::assistent::Conversation, String> {
    let p = paths()?;
    blocking(move || {
        let dir = if map.trim().is_empty() { None } else { Some(arnet_core::werkmap::kies(&p, &map)?) };
        arnet_core::assistent::set_werkmap(&db::open(&p)?, &p, id, dir.as_deref())
    })
    .await
}

/// B514: de status van alle sessies (stipjes in de linkerkolom: bezig, wacht op klik, ongelezen).
#[tauri::command]
async fn sessie_statussen() -> Result<Vec<arnet_core::sessiegeheugen::SessieStatus>, String> {
    let p = paths()?;
    blocking(move || arnet_core::sessiegeheugen::statussen(&db::open(&p)?)).await
}

/// B514: het scherm meldt wat het voor een sessie doet (nog stappen uitvoeren, wachten op jouw klik).
#[tauri::command]
async fn sessie_melden(id: i64, bezig: bool, wacht: String) -> Result<arnet_core::sessiegeheugen::SessieStatus, String> {
    let p = paths()?;
    blocking(move || arnet_core::sessiegeheugen::melden(&db::open(&p)?, id, bezig, &wacht)).await
}

/// B514: je hebt de sessie open: het nieuwe antwoord is gelezen.
#[tauri::command]
async fn sessie_gelezen(id: i64) -> Result<arnet_core::sessiegeheugen::SessieStatus, String> {
    let p = paths()?;
    blocking(move || arnet_core::sessiegeheugen::gelezen(&db::open(&p)?, id)).await
}

/// B514: het gedeelde sessiegeheugen van de andere sessies (titel, waar ze mee bezig zijn, laatste stap, status).
#[tauri::command]
async fn sessie_geheugen_overzicht(behalve: Option<i64>) -> Result<Vec<arnet_core::sessiegeheugen::SessieGeheugen>, String> {
    let p = paths()?;
    blocking(move || arnet_core::sessiegeheugen::overzicht(&db::open(&p)?, behalve, 20)).await
}

/// B514: ARIA leest het verloop van een andere sessie (handeling `sessie_lezen`). Alleen lezen, met een regel in het logboek.
#[tauri::command]
async fn sessie_lezen(id: i64, eigen: Option<i64>) -> Result<String, String> {
    let p = paths()?;
    blocking(move || {
        arnet_core::aria_acties::check(&p, &store::load_settings(&p)?, "lezen")?;
        let tekst = arnet_core::sessiegeheugen::lees(&db::open(&p)?, id, eigen)?;
        let _ = arnet_core::aria_acties::record(&p, "lezen", &format!("andere sessie {id} (alleen lezen)"), "gelukt", "");
        Ok(tekst)
    })
    .await
}

/// B420: een bestaande map kiezen voor een lokale sessie (het systeemvenster; er wordt nog niets gekoppeld).
#[tauri::command]
async fn werkmap_kiezen(app: tauri::AppHandle) -> Result<Option<String>, String> {
    use tauri_plugin_dialog::DialogExt;
    blocking(move || Ok(app.dialog().file().set_title("Kies de map voor deze lokale sessie").blocking_pick_folder().and_then(|f| f.into_path().ok()).map(|p| p.to_string_lossy().into_owned()))).await
}

/// B420: de werkmap van een sessie openen in Verkenner/Finder.
#[tauri::command]
async fn werkmap_openen(conversation: i64) -> Result<(), String> {
    let p = paths()?;
    blocking(move || {
        let map = arnet_core::werkmap::vereist(&db::open(&p)?, conversation)?;
        crate::openen::open(&map).map_err(|e| format!("Openen lukte niet: {e}"))
    })
    .await
}

/// B420: waar nieuwe werkmappen komen (Documenten/ARNET Werk).
#[tauri::command]
fn werkmap_basis() -> String {
    arnet_core::arnet_broncode::toonpad(&arnet_core::werkmap::basis())
}

/// B420: in de werkmap van een lokale sessie: bekijken, lezen, zoeken (alleen lezen).
#[tauri::command]
async fn werkmap_bekijken(conversation: i64, sub: String) -> Result<String, String> {
    let p = paths()?;
    blocking(move || {
        arnet_core::aria_acties::check(&p, &store::load_settings(&p)?, "lezen")?;
        let map = arnet_core::werkmap::vereist(&db::open(&p)?, conversation)?;
        let r = arnet_core::werkmap::lijst(&map, &sub);
        let _ = arnet_core::aria_acties::record(&p, "lezen", &format!("Werkmap: {}", if sub.is_empty() { "." } else { &sub }), if r.is_ok() { "gelukt" } else { "mislukt" }, r.as_ref().err().map(String::as_str).unwrap_or(""));
        r
    })
    .await
}

#[tauri::command]
async fn werkmap_lezen(conversation: i64, path: String, from: usize, to: usize) -> Result<String, String> {
    let p = paths()?;
    blocking(move || {
        arnet_core::aria_acties::check(&p, &store::load_settings(&p)?, "lezen")?;
        let map = arnet_core::werkmap::vereist(&db::open(&p)?, conversation)?;
        let r = arnet_core::werkmap::lees(&map, &path, from, to);
        let _ = arnet_core::aria_acties::record(&p, "lezen", &format!("Werkmap: {path}"), if r.is_ok() { "gelukt" } else { "mislukt" }, r.as_ref().err().map(String::as_str).unwrap_or(""));
        r
    })
    .await
}

#[tauri::command]
async fn werkmap_zoeken(conversation: i64, query: String) -> Result<String, String> {
    let p = paths()?;
    blocking(move || {
        arnet_core::aria_acties::check(&p, &store::load_settings(&p)?, "lezen")?;
        let map = arnet_core::werkmap::vereist(&db::open(&p)?, conversation)?;
        let r = arnet_core::werkmap::zoek(&map, &query);
        let _ = arnet_core::aria_acties::record(&p, "zoeken", &format!("Werkmap: {query}"), if r.is_ok() { "gelukt" } else { "mislukt" }, r.as_ref().err().map(String::as_str).unwrap_or(""));
        r
    })
    .await
}

/// B420: een bestand in de werkmap maken of aanpassen. Zonder `confirmed` alleen de diff; met `confirmed` (na de klik
/// op Toepassen) back-up en schrijven. Zoals een codewijziging: alleen als ARIA mag wijzigen ("beheren").
#[tauri::command]
async fn werkmap_wijzigen(
    conversation: i64,
    path: String,
    old_text: Option<String>,
    new_text: String,
    reason: String,
    confirmed: bool,
) -> Result<arnet_core::arnet_broncode::EditReport, String> {
    let p = paths()?;
    blocking(move || {
        arnet_core::aria_acties::check(&p, &store::load_settings(&p)?, "beheren")?;
        let map = arnet_core::werkmap::vereist(&db::open(&p)?, conversation)?;
        Ok(arnet_core::werkmap::wijzig(&p, &map, &path, old_text.as_deref(), &new_text, &reason, confirmed))
    })
    .await
}

/// B420: een wijziging in de werkmap terugzetten (alleen een back-up van déze werkmap).
#[tauri::command]
async fn werkmap_terugzetten(conversation: i64, backup_id: String) -> Result<String, String> {
    let p = paths()?;
    blocking(move || {
        arnet_core::aria_acties::check(&p, &store::load_settings(&p)?, "beheren")?;
        let map = arnet_core::werkmap::vereist(&db::open(&p)?, conversation)?;
        arnet_core::werkmap::terugzetten(&p, &map, &backup_id)
    })
    .await
}

/// Een lopend antwoord stoppen (B263).
#[tauri::command]
fn assistant_stop(turn: u64) {
    arnet_core::ai::request_stop(turn);
}

/// Een bestand als bijlage klaarzetten (B263): de app stuurt de inhoud (base64), de kern leest de tekst.
#[tauri::command]
async fn assistant_attach(name: String, data: String) -> Result<arnet_core::assistent::Attachment, String> {
    use base64::Engine as _;
    let bytes = base64::engine::general_purpose::STANDARD.decode(data.as_bytes()).map_err(|_| "Bijlage kon niet worden gelezen".to_string())?;
    let p = paths()?;
    blocking(move || arnet_core::assistent::attach(&db::open(&p)?, &p, &name, &bytes)).await
}

/// B311: een uitgevoerde ARIA-opdracht met uitkomst in het gesprek bewaren (voor vervolgvragen).
#[tauri::command]
async fn assistant_record_action(agent: String, conversation_id: Option<i64>, command: Option<String>, outcome: String) -> Result<arnet_core::assistent::ConversationView, String> {
    let p = paths()?;
    blocking(move || arnet_core::assistent::record_action(&db::open(&p)?, &p, &agent, conversation_id, command.as_deref(), &outcome)).await
}

#[tauri::command]
async fn assistant_rewind(id: i64, message_id: i64) -> Result<String, String> {
    let p = paths()?;
    blocking(move || arnet_core::assistent::rewind(&db::open(&p)?, &p, id, message_id)).await
}

/// FastPath fase 2: het overzicht van een sessie (leeg als het sessiegeheugen uit staat).
#[tauri::command]
async fn sessie_overzicht(id: i64) -> Result<Option<arnet_core::fastpath::Overzicht>, String> {
    let p = paths()?;
    blocking(move || arnet_core::fastpath::sessie(&db::open(&p)?, &p, &store::load_settings(&p)?, id)).await
}

/// FastPath fase 2: de laatst gevonden bestanden en links bij een sessie bewaren.
#[tauri::command]
async fn sessie_verwijzingen(id: i64, verwijzingen: arnet_core::fastpath::Verwijzingen) -> Result<(), String> {
    let p = paths()?;
    blocking(move || arnet_core::fastpath::bewaar_verwijzingen(&db::open(&p)?, &p, &store::load_settings(&p)?, id, &verwijzingen)).await
}

/// FastPath fase 2: alle bewaarde antwoorden wissen; geeft het aantal terug.
#[tauri::command]
async fn antwoordcache_legen() -> Result<usize, String> {
    let p = paths()?;
    blocking(move || arnet_core::fastpath::leeg_antwoorden(&p)).await
}

/// Opdrachtbalk, stap 1: de AI laten begrijpen wat er moet gebeuren (verandert niets).
#[tauri::command]
async fn command_interpret(text: String) -> Result<CommandProposal, String> {
    let p = paths()?;
    let settings = store::load_settings(&p)?;
    blocking(move || opdracht::interpret(&db::open(&p)?, &p, &settings, &Endpoints::default(), &text)).await
}

/// Opdrachtbalk, stap 2: na "Uitvoeren" het concept maken (verstuurt niets).
#[tauri::command]
async fn command_execute(plan: CommandPlan) -> Result<CommandOutcome, String> {
    let p = paths()?;
    let settings = store::load_settings(&p)?;
    blocking(move || opdracht::execute(&db::open(&p)?, &p, &settings, &Endpoints::default(), &plan)).await
}

#[tauri::command]
fn dropship_products() -> Result<Vec<ProductCheck>, String> {
    dropshipping::product_checks(&conn()?, &store::load_settings(&paths()?)?)
}

#[derive(Serialize)]
struct DropshipOrders {
    orders: Vec<OpenOrder>,
    purchase_lists: Vec<PurchaseList>,
}

#[tauri::command]
fn dropship_orders() -> Result<DropshipOrders, String> {
    let orders = dropshipping::open_orders(&conn()?, &store::load_settings(&paths()?)?)?;
    Ok(DropshipOrders { purchase_lists: dropshipping::purchase_lists(&orders), orders })
}

#[tauri::command]
fn dropship_set_supplier(product_id: String, supplier: Option<Supplier>) -> Result<(), String> {
    dropshipping::set_supplier(&conn()?, &paths()?, &product_id, supplier)
}

/// Alleen een aantekening: de gebruiker bestelt zelf bij de leverancier.
#[tauri::command]
fn dropship_mark_ordered(order_id: String, ordered: bool, note: String) -> Result<(), String> {
    dropshipping::mark_ordered(&conn()?, &paths()?, &order_id, ordered, &note)
}

#[derive(Serialize)]
struct VideoStatus {
    ffmpeg: bool,
    folder: String,
}

#[tauri::command]
fn video_status() -> VideoStatus {
    let ffmpeg = arnet_core::proces::stil(video::FFMPEG).arg("-version").output().is_ok_and(|o| o.status.success());
    VideoStatus { ffmpeg, folder: video::default_output_dir().to_string_lossy().into() }
}

#[tauri::command]
fn video_list() -> Vec<VideoFile> {
    video::list(&video::default_output_dir(), 30)
}

/// Bestandskiezer van het systeem; geeft het gekozen videobestand (of niets).
#[tauri::command]
async fn video_pick_file(app: tauri::AppHandle) -> Result<Option<String>, String> {
    blocking(move || {
        let picked = app.dialog().file().set_title("Kies een video").add_filter("Video", &video::VIDEO_EXTENSIONS).blocking_pick_file();
        Ok(picked.and_then(|f| f.into_path().ok()).map(|p| p.to_string_lossy().into_owned()))
    })
    .await
}

#[tauri::command]
async fn video_product(product_id: String) -> Result<VideoResult, String> {
    let p = paths()?;
    let settings = store::load_settings(&p)?;
    blocking(move || video::product_video(&db::open(&p)?, &p, &settings, video::FFMPEG, &product_id, &video::default_output_dir())).await
}

#[tauri::command]
async fn video_remove_silences(path: String) -> Result<VideoResult, String> {
    let p = paths()?;
    blocking(move || video::remove_silences(&db::open(&p)?, &p, video::FFMPEG, std::path::Path::new(&path), &video::default_output_dir())).await
}

#[tauri::command]
async fn video_shorts(path: String) -> Result<Vec<VideoResult>, String> {
    let p = paths()?;
    blocking(move || video::make_shorts(&db::open(&p)?, &p, video::FFMPEG, std::path::Path::new(&path), &video::default_output_dir())).await
}

/// Opent de map met video's (of een video) in het standaardprogramma van het systeem.
#[tauri::command]
fn video_open(path: Option<String>) -> Result<(), String> {
    let folder = video::default_output_dir();
    let target = match path {
        // Alleen echte bestanden binnen de videomap (".." of een symlink naar elders telt niet).
        Some(p) if std::fs::canonicalize(&p).ok().zip(std::fs::canonicalize(&folder).ok()).is_some_and(|(f, d)| f.starts_with(d)) => {
            std::path::PathBuf::from(p)
        }
        Some(_) => return Err("Alleen bestanden in de ARNET-videomap kunnen hier geopend worden".into()),
        None => {
            std::fs::create_dir_all(&folder).map_err(|e| e.to_string())?;
            folder
        }
    };
    crate::openen::open(&target).map_err(|e| format!("Openen lukte niet: {e}"))?;
    Ok(())
}

#[derive(Serialize)]
struct StreamOverview {
    obs: ObsStatus,
    upcoming: Vec<PlannedStream>,
    sessions: Vec<Session>,
    chat: Chat,
}

#[tauri::command]
fn stream_overview() -> Result<StreamOverview, String> {
    let c = conn()?;
    let settings = store::load_settings(&paths()?)?;
    Ok(StreamOverview {
        obs: stream::stored_obs(&c, &settings)?,
        upcoming: stream::upcoming(&c)?,
        sessions: stream::sessions(&c, 10)?,
        chat: stream::chat(&c, 100)?,
    })
}

#[tauri::command]
fn stream_plan(stream: NewStream) -> Result<PlannedStream, String> {
    stream::plan(&conn()?, &paths()?, &stream)
}

#[tauri::command]
fn stream_set_check(id: i64, index: usize, done: bool) -> Result<(), String> {
    stream::set_check(&conn()?, id, index, done)
}

#[tauri::command]
fn stream_delete(id: i64) -> Result<(), String> {
    stream::delete(&conn()?, &paths()?, id)
}

/// Concepttitel en -beschrijving, met het best verkochte product van de laatste 30 dagen.
#[tauri::command]
fn stream_concept(id: i64) -> Result<(String, String), String> {
    let c = conn()?;
    let s = stream::upcoming(&c)?.into_iter().find(|s| s.id == id).ok_or("Onbekende stream")?;
    let top: Option<(String, Option<Cents>)> = c
        .query_row(
            "SELECT l.title, p.price_cents FROM shopify_order_lines l LEFT JOIN shopify_products p ON p.id = l.product_id
             WHERE l.product_id IS NOT NULL GROUP BY l.product_id ORDER BY SUM(l.quantity) DESC LIMIT 1",
            [],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .ok();
    Ok(stream::concept(&s, &store::load_settings(&paths()?)?, top.as_ref().map(|(t, p)| (t.as_str(), *p))))
}

/// OBS nu meteen lezen (zelfde als de runtime doet).
#[tauri::command]
async fn stream_obs_check() -> Result<ObsStatus, String> {
    let p = paths()?;
    let settings = store::load_settings(&p)?;
    blocking(move || {
        let password = secrets::get("obs_password")?;
        stream::poll_obs(&db::open(&p)?, &settings, password.as_deref())
    })
    .await
}

/// Zet de WebSocket-server van OBS aan (met wachtwoord) en koppelt de Stream-assistent: het wachtwoord
/// gaat rechtstreeks naar de keyring, de gebruiker hoeft niets over te typen.
#[tauri::command]
async fn stream_obs_autoconnect() -> Result<String, String> {
    let p = paths()?;
    blocking(move || {
        let dir = stream::obs_config_dir().ok_or("Persoonlijke map niet gevonden")?;
        let setup = stream::obs_websocket_setup(&dir, stream::obs_running())?;
        secrets::set("obs_password", &setup.password)?;
        let mut settings = store::load_settings(&p)?;
        settings.obs_enabled = true;
        settings.obs_url = format!("ws://127.0.0.1:{}", setup.port);
        store::save_settings(&p, &settings)?;
        let how = if setup.new_password { "nieuw wachtwoord gemaakt" } else { "bestaand OBS-wachtwoord overgenomen" };
        store::append_log(&p, "gebruiker", "OBS automatisch gekoppeld", &format!("WebSocket-server aan op poort {}, {how}, wachtwoord in de keyring", setup.port))?;
        Ok(format!("OBS is gekoppeld ({how}). Open OBS: de Stream-assistent leest vanaf nu mee."))
    })
    .await
}

/// Markeert het huidige moment in de lopende OBS-opname.
#[tauri::command]
async fn stream_mark(label: String) -> Result<stream::Marker, String> {
    let p = paths()?;
    let settings = store::load_settings(&p)?;
    if !settings.obs_enabled {
        return Err("Zet eerst OBS meelezen aan bij Instellingen → Livestream".into());
    }
    blocking(move || {
        let c = db::open(&p)?;
        let password = secrets::get("obs_password")?;
        let status = stream::poll_obs(&c, &settings, password.as_deref())?;
        stream::add_marker(&c, &p, &status, &label)
    })
    .await
}

/// Clips van de gemarkeerde momenten. Zonder pad zoekt ARNET de opname in de OBS-opnamemap.
#[tauri::command]
async fn stream_make_clips(session: String, path: Option<String>) -> Result<Vec<VideoResult>, String> {
    let p = paths()?;
    let settings = store::load_settings(&p)?;
    blocking(move || {
        let c = db::open(&p)?;
        let recording = match path {
            Some(path) => std::path::PathBuf::from(path),
            None => stream::stored_obs(&c, &settings)?
                .record_dir
                .and_then(|d| stream::find_recording(std::path::Path::new(&d), &session))
                .ok_or("De opname is niet gevonden — kies het bestand zelf")?,
        };
        stream::make_clips(&c, &p, video::FFMPEG, &session, &recording, &video::default_output_dir())
    })
    .await
}

#[derive(Serialize)]
struct SubtitleStatus {
    models: Vec<ModelStatus>,
    chosen: String,
    program: bool,
}

#[tauri::command]
fn subtitles_status() -> Result<SubtitleStatus, String> {
    let p = paths()?;
    Ok(SubtitleStatus {
        models: subtitles::status(&p),
        chosen: store::load_settings(&p)?.subtitle_model,
        program: subtitles::whisper_bin(&subtitles::whisper_dir()).is_ok(),
    })
}

/// Eenmalig het taalmodel downloaden (gecontroleerd met een SHA-256-som).
#[tauri::command]
async fn subtitles_download(model: String) -> Result<(), String> {
    let p = paths()?;
    blocking(move || subtitles::download_model(&p, &model)).await
}

#[tauri::command]
async fn subtitles_make(path: String, burn: bool) -> Result<SubtitleResult, String> {
    let p = paths()?;
    let settings = store::load_settings(&p)?;
    blocking(move || {
        let model = subtitles::chosen_model(&p, &settings)?;
        let whisper = subtitles::whisper_bin(&subtitles::whisper_dir())?;
        subtitles::make(&db::open(&p)?, &p, video::FFMPEG, &whisper, &model, "nl", std::path::Path::new(&path), &video::default_output_dir(), burn)
    })
    .await
}

/// Back-up maken: de gebruiker kiest waar het bestand komt (bijv. een USB-stick).
#[tauri::command]
async fn backup_create(app: tauri::AppHandle, password: String) -> Result<Option<BackupInfo>, String> {
    let p = paths()?;
    blocking(move || {
        let name = format!("arnet-backup-{}.{}", db::today(), backup::EXTENSION);
        let picked = app.dialog().file().set_title("Back-up opslaan").set_file_name(&name).add_filter("ARNET-back-up", &[backup::EXTENSION]).blocking_save_file();
        let Some(dest) = picked.and_then(|f| f.into_path().ok()) else { return Ok(None) };
        let dest = if dest.extension().is_some_and(|e| e == backup::EXTENSION) { dest } else { dest.with_extension(backup::EXTENSION) };
        backup::create(&db::open(&p)?, &p, &password, &dest).map(Some)
    })
    .await
}

/// Back-up terugzetten (alleen met de noodstop aan). Geeft de datum van de back-up.
#[tauri::command]
async fn backup_restore(app: tauri::AppHandle, password: String) -> Result<Option<String>, String> {
    let p = paths()?;
    blocking(move || {
        let picked = app.dialog().file().set_title("Back-up kiezen").add_filter("ARNET-back-up", &[backup::EXTENSION]).blocking_pick_file();
        let Some(file) = picked.and_then(|f| f.into_path().ok()) else { return Ok(None) };
        backup::restore(&mut db::open(&p)?, &p, &password, &file).map(Some)
    })
    .await
}

/// Opent een webadres/// Opent een webadres (bijv. de productpagina van een leverancier) in de standaardbrowser,
/// nooit binnen het Command Center zelf. Alleen https/http.
#[tauri::command]
fn open_link(url: String) -> Result<(), String> {
    let ok = (url.starts_with("https://") || url.starts_with("http://")) && !url.chars().any(|c| c.is_whitespace() || c.is_control());
    if !ok {
        return Err("Alleen webadressen (https://…) kunnen geopend worden".into());
    }
    crate::openen::open(&url).map_err(|e| format!("Openen lukte niet: {e}"))?;
    Ok(())
}

/// Agent-runtime in de app zelf (B52). Op ARNET OS draait `arnet-agentd` als systemd-dienst;
/// op Windows, macOS en gewone Linux-systemen niet. Daarom start de app altijd een eigen lus die
/// wijkt zolang een andere runtime leeft: zo werken de agents zolang de app open is, en nooit
/// twee runtimes tegelijk.
fn start_runtime_in_app() {
    let Ok(p) = paths() else { return };
    // Proxy uit Instellingen meteen bij het starten, vóór de eerste verbinding.
    if let Ok(s) = store::load_settings(&p) {
        arnet_core::http::set_proxy(&s.proxy_url);
    }
    std::thread::spawn(move || {
        let version = concat!("app ", env!("CARGO_PKG_VERSION"));
        let _ = runtime::run_loop(&p, version, 15, runtime::Options::default(), false, true);
    });
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
/// AI-koppeling (MCP) via stdin/stdout, zonder venster en zonder agent-runtime. Geeft de exitcode.
pub fn run_mcp() -> i32 {
    let result = paths().and_then(|p| {
        arnet_core::http::set_proxy(&store::load_settings(&p).map(|s| s.proxy_url).unwrap_or_default());
        arnet_core::mcp::serve(p, Endpoints::default(), std::io::stdin().lock(), std::io::stdout().lock())
    });
    match result {
        Ok(()) => 0,
        Err(e) => {
            eprintln!("ARNET AI-koppeling: {e}");
            1
        }
    }
}

#[derive(serde::Serialize)]
struct McpInfo {
    /// Pad van deze app, voor de configuratie van de Claude-app.
    exe: String,
    /// Kant-en-klare inhoud voor claude_desktop_config.json.
    config: String,
    /// Instellingen en stappen voor alle bekende AI-apps op deze computer (B120).
    clients: Vec<arnet_core::mcp_clients::ClientConfig>,
}

#[tauri::command]
fn mcp_info() -> Result<McpInfo, String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?.display().to_string();
    let config = serde_json::to_string_pretty(&arnet_core::mcp::claude_config(&exe)).map_err(|e| e.to_string())?;
    let clients = arnet_core::mcp_clients::client_configs(&exe);
    Ok(McpInfo { exe, config, clients })
}

/// "Test verbinding": ARNET start zichzelf met `--mcp`, zoals een AI-app, en controleert de handdruk
/// en de lijst met gereedschap (B120).
#[tauri::command]
async fn mcp_selftest() -> Result<arnet_core::mcp_clients::SelfTest, String> {
    blocking(|| {
        let exe = std::env::current_exe().map_err(|e| e.to_string())?;
        let t = arnet_core::mcp_clients::selftest(&exe, std::time::Duration::from_secs(15));
        store::append_log(&paths()?, "gebruiker", "AI-koppeling getest", &t.message)?;
        Ok(t)
    })
    .await
}

/// Online koppeling (B121): staat de Tailscale-tunnel aan, en wat is het adres?
#[tauri::command]
async fn mcp_tunnel_status() -> Result<arnet_core::tunnel::TunnelStatus, String> {
    blocking(|| Ok(arnet_core::tunnel::status(store::load_settings(&paths()?)?.mcp_http_port))).await
}

/// "Online zetten" / "Offline".
#[tauri::command]
async fn mcp_tunnel_set(on: bool) -> Result<arnet_core::tunnel::TunnelStatus, String> {
    blocking(move || arnet_core::tunnel::go_online(&paths()?, on)).await
}

/// Inlogverzoeken van AI-apps die op Toestaan wachten.
#[tauri::command(async)]
fn mcp_oauth_pending() -> Result<Vec<arnet_core::mcp_oauth::Pending>, String> {
    arnet_core::mcp_oauth::pending(&conn()?)
}

/// Toestaan of weigeren; kan alleen hier in ARNET, niet via internet.
#[tauri::command(async)]
fn mcp_oauth_decide(id: String, allow: bool) -> Result<(), String> {
    arnet_core::mcp_oauth::decide(&conn()?, &paths()?, &id, allow)
}

/// Gekoppelde AI-apps (online).
#[tauri::command(async)]
fn mcp_oauth_clients() -> Result<Vec<arnet_core::mcp_oauth::Client>, String> {
    arnet_core::mcp_oauth::clients(&conn()?)
}

#[tauri::command(async)]
fn mcp_oauth_revoke(id: String) -> Result<(), String> {
    arnet_core::mcp_oauth::revoke(&conn()?, &paths()?, &id)
}

/// Nieuwe toegangssleutel voor de online-variant van de AI-koppeling: in de keyring, en één keer
/// getoond zodat de gebruiker hem in de assistent kan invullen. De oude sleutel werkt meteen niet meer.
#[tauri::command]
fn mcp_new_token() -> Result<String, String> {
    let t = arnet_core::mcp::new_token();
    secrets::set(arnet_core::mcp::TOKEN_SECRET, &t)?;
    store::append_log(&paths()?, "gebruiker", "Nieuwe toegangssleutel AI-koppeling", "de vorige werkt niet meer")?;
    Ok(t)
}

/// Het hoofdvenster met de ARNET-webweergave als kind die de hele ruimte vult.
/// Ingebouwde browsertabbladen worden als afzonderlijke webweergaven geplaatst.
fn main_window(app: &mut tauri::App) -> Result<(), Box<dyn std::error::Error>> {
    // Studio-venster (B256): geen standaard titelbalk; de app tekent een eigen titelbalk van 36 px met
    // eigen knoppen (Windows, Linux). Op de Mac blijven de eigen knoppen van macOS, over de titelbalk heen.
    // Scherpte bij 125%/150% schaal: de webweergave tekent zelf op de echte schaal van het scherm (DPI-bewust).
    let builder = tauri::window::WindowBuilder::new(app, "main")
        .title("ARNET Command Center")
        .inner_size(1280.0, 800.0)
        .min_inner_size(960.0, 600.0)
        .maximized(true)
        .visible(!achtergrond::start_hidden());
    #[cfg(target_os = "macos")]
    let builder = builder.title_bar_style(tauri::TitleBarStyle::Overlay).hidden_title(true);
    #[cfg(not(target_os = "macos"))]
    let builder = builder.decorations(false);
    let window = builder.build()?;
    let size = window.inner_size()?.to_logical::<f64>(window.scale_factor()?);
    // Microfoon (B83): alleen deze eigen webweergave (geen websites) mag hem gebruiken, en de app
    // zet hem alleen aan zolang je de spraakknop ingedrukt houdt.
    let webview = window.add_child(
        tauri::webview::WebviewBuilder::new("main", tauri::WebviewUrl::App(Default::default()))
            .auto_resize()
            .on_permission_request(|_, kind| match kind {
                tauri::webview::PermissionKind::Microphone => tauri::webview::PermissionResponse::Allow,
                _ => tauri::webview::PermissionResponse::Default,
            }),
        tauri::LogicalPosition::new(0.0, 0.0),
        size,
    )?;
    // WebKitGTK (Linux) zet microfoontoegang standaard uit; alleen voor deze webweergave aan.
    #[cfg(target_os = "linux")]
    webview.with_webview(|w| {
        use webkit2gtk::{SettingsExt, WebViewExt};
        if let Some(settings) = WebViewExt::settings(&w.inner()) {
            settings.set_enable_media_stream(true);
        }
    })?;
    #[cfg(not(target_os = "linux"))]
    let _ = webview;
    Ok(())
}

pub fn run() {
    if let Ok(p) = paths() {
        std::thread::spawn(move || arnet_core::mcp::http_supervisor(p));
    }
    // B227 (keuze A van de founder): tests van code van buiten krijgen op Windows geen internet
    // (tijdelijke firewallregel, één toestemmingsvraag van Windows per testrun).
    arnet_core::engineering::set_windows_firewall(true);
    start_runtime_in_app();
    creative::start_workers();
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        // Starten bij inloggen (B91): alleen aan als de gebruiker het aanzet; dan zonder venster.
        .plugin(tauri_plugin_autostart::init(tauri_plugin_autostart::MacosLauncher::LaunchAgent, Some(vec![achtergrond::HIDDEN_ARG])))
        .setup(|app| {
            // Bediening met muis en toetsenbord (B268): het echte bureaublad aansluiten waar dat kan. Of het
            // gebruikt mag worden bepalen de instellingen en de goedkeuringen, niet deze regel.
            let _ = aria::computer_control_support();
            // Meegeleverde whisper.cpp (ARNET Desktop): spraak, ondertitels en Learning Studio.
            if let Ok(dir) = tauri::Manager::path(app).resource_dir() {
                arnet_core::subtitles::set_bundled_dir(dir.join("whisper"));
            }
            main_window(app)?;
            achtergrond::setup(app)?;
            updates::setup(app)?;
            refresh_ai_register();
            // `--browser <adres>`: dat adres meteen in ARNET Browser openen (bijv. vanaf een snelkoppeling).
            let args: Vec<String> = std::env::args().collect();
            if let Some(url) = args.iter().position(|a| a == "--browser").and_then(|i| args.get(i + 1)) {
                if let Err(e) = browser::open_from_start(app.handle(), url) {
                    eprintln!("ARNET Browser: {e}");
                }
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            aria::aria_targets,
            aria::aria_open_folder,
            aria::aria_destination,
            aria::aria_page_state,
            aria::aria_check,
            aria::aria_log,
            aria::aria_search_files,
            aria::aria_open_file,
            aria::aria_open_app,
            aria::aria_launch_app,
            aria::aria_allow_app,
            aria::aria_full_access,
            aria::aria_set_full_access,
            aria::computer_overview,
            aria::computer_grant,
            aria::computer_revoke,
            aria::computer_program,
            aria::computer_control,
            aria::computer_backups,
            aria::computer_restore,
            aria::aria_latest_files,
            aria::aria_open_with,
            aria::aria_organize,
            aria::aria_undo_move,
            aria::aria_rename,
            aria::aria_close_app,
            aria::aria_focus_app,
            aria::aria_running_apps,
            aria::aria_read_page,
            aria::aria_favicon,
            aria::aria_image,
            aria::aria_terminal_run,
            aria::aria_terminal_taak,
            aria::aria_terminal_zelf_mag,
            aria::aria_terminal_zelf,
            aria::aria_form_fill,
            aria::aria_form_submit,
            aria::aria_capabilities,
            aria::licenses,
            aria::aria_summarize_document,
            aria::aria_weather,
            aria::aria_news,
            aria::aria_web_search,
            aria::aria_web_research,
            aria::aria_search_conversations,
            aria::ai_usage_by_model,
            aria::aria_revoke,
            aria::aria_model_choices,
            aria::aria_agent_experience,
            aria::aria_history,
            aria::aria_read_document,
            aria::aria_hardware,
            aria::aria_programs,
            aria::aria_create_file,
            aria::aria_website,
            aria::aria_open_url,
            aria::aria_arnet_source_status,
            broncodemap::aria_arnet_source_pick,
            broncodemap::aria_arnet_source_set,
            aria::aria_arnet_source_files,
            aria::aria_arnet_source_read,
            aria::aria_arnet_source_search,
            aria::aria_arnet_source_diff,
            aria::aria_arnet_source_edit,
            aria::aria_arnet_source_restore,
            aria::aria_arnet_source_backups,
            aria::aria_arnet_source_test,
            teams::account_options,
            teams::account_sign_up,
            teams::account_resend,
            teams::account_recover,
            teams::account_reset_password,
            teams::account_oauth,
            teams::team_templates,
            teams::team_all,
            teams::team_add,
            teams::team_update,
            teams::team_set_status,
            teams::team_duplicate,
            teams::team_open_work,
            teams::onboarding_load,
            teams::onboarding_save,
            teams::onboarding_ideas,
            teams::onboarding_automations,
            teams::onboarding_finish,
            updates::update_check,
            updates::update_install,
            werkplek::dashboard_kpis,
            werkplek::todos_list,
            werkplek::todo_add,
            werkplek::todo_done,
            werkplek::todo_delete,
            werkplek::files_list,
            werkplek::files_open,
            werkplek::files_save_report,
            werkplek::workspaces_overview,
            werkplek::workspace_create,
            werkplek::workspace_choose,
            achtergrond::background_status,
            achtergrond::background_save,
            get_edition,
            weergave_get,
            weergave_save,
            edition_options,
            edition_choose,
            recommended_apps,
            snel::quick_tasks,
            snel::quick_run,
            snel::quick_benchmark,
            contentkalender::content_make,
            contentkalender::content_week,
            contentkalender::content_weeks,
            contentkalender::content_update,
            contentkalender::content_status,
            contentkalender::content_delete_week,
            brain_search,
            brain_answer,
            brain_practice,
            onderzoek::research_search,
            onderzoek::research_answer,
            onderzoek::research_cards,
            onderzoek::research_save_bibtex,
            onderzoek::research_save_anki,
            apps::apps_overview,
            apps::apps_connect,
            apps::apps_disconnect,
            apps::apps_inbox,
            apps::apps_mail_draft,
            apps::apps_mail_summary,
            apps::apps_propose_mail,
            apps::apps_agenda,
            apps::apps_propose_event,
            apps::apps_files,
            apps::apps_import_file,
            apps::apps_notion_search,
            apps::apps_notion_import,
            apps::apps_notion_propose,
            apps::shopify_product_propose,
            apps::business_overview,
            apps::business_rule_set,
            apps::business_pause,
            apps::shopify_variants,
            apps::shopify_change,
            apps::bol_status,
            apps::bol_sync_now,
            apps::bol_offers,
            apps::bol_change,
            apps::woo_status,
            apps::woo_sync_now,
            apps::woo_items,
            apps::woo_change,
            apps::amazon_status,
            apps::amazon_sync_now,
            apps::amazon_items,
            apps::amazon_change,
            apps::shop_rights,
            apps::shop_context,
            apps::event_config,
            apps::proof_status,
            apps::proof_start,
            apps::proof_revert,
            apps::proof_product,
            apps::event_config_set,
            apps::event_runs,
            apps::event_kinds,
            apps::event_kind_set,
            apps::self_done_today,
            apps::event_suggestions,
            apps::event_mail_propose_bundle,
            apps::event_mail_work,
            apps::event_mail_concept,
            apps::event_mail_propose,
            apps::shop_rights_check,
            apps::connections_check_now,
            apps::business_recheck_now,
            apps::stock_sync_get,
            apps::restock_suggestions,
            apps::stock_sync_set,
            apps::stock_deduct_get,
            apps::stock_deduct_set,
            apps::stock_sync_plan,
            apps::stock_sync_run,
            apps::apps_meta_propose,
            apps::apps_webhook_set,
            apps::apps_webhook_delete,
            apps::apps_webhook_propose,
            n8n_bridge::n8n_status,
            n8n_bridge::n8n_workflows,
            n8n_bridge::n8n_executions,
            n8n_bridge::n8n_inspect,
            n8n_bridge::n8n_set_active,
            n8n_bridge::n8n_create_draft,
            spraak::voice_status,
            spraak::voice_install_stt,
            spraak::voice_words,
            spraak::voice_words_add,
            spraak::voice_words_remove,
            spraak::voice_words_options,
            spraak::voice_live_begin,
            spraak::voice_live_push,
            spraak::voice_live_end,
            spraak::voice_barge_begin,
            spraak::voice_barge_push,
            spraak::voice_barge_end,
            spraak::voice_install_engine,
            spraak::voice_install_voice,
            spraak::voice_install_custom,
            spraak::voice_remove_voice,
            spraak::voice_download_progress,
            spraak::voice_transcribe,
            spraak::voice_transcribe_timed,
            spraak::voice_speak_stream,
            spraak::voice_library,
            spraak::voice_design,
            spraak::voice_design_save,
            spraak::voice_speak_cancel,
            spraak::elevenlabs_usage,
            spraak::voice_online_usage,
            spraak::voice_speak,
            spraak::voice_save,
            leren::learn_overview,
            leren::learn_add,
            leren::learn_analyze,
            leren::learn_set_active,
            leren::learn_delete,
            leren::learn_lesson,
            leren::learn_skill,
            leren::learn_set_enabled,
            leren::learn_embed_model,
            leren::learn_search,
            leren::learn_export,
            leren::learn_pick_file,
            creative::creative_overview,
            creative::creative_pick_file,
            creative::creative_download,
            creative::creative_model_remove,
            creative::creative_create,
            creative::creative_montage,
            creative::creative_jobs,
            creative::creative_cancel,
            creative::creative_assets,
            creative::creative_preview,
            creative::creative_open,
            creative::creative_open_folder,
            creative::creative_projects,
            creative::creative_project_create,
            creative::creative_project_delete,
            creative::creative_scenes,
            creative::creative_scenes_save,
            creative::creative_storyboard,
            creative::creative_improve_prompt,
            creative::creative_publication,
            groei::growth_products,
            groei::growth_save_product,
            groei::growth_delete_product,
            groei::growth_import_shopify,
            groei::growth_channels,
            groei::growth_overview,
            groei::growth_analyze,
            groei::growth_make_plan,
            groei::growth_plan_status,
            groei::growth_update_plan_item,
            groei::growth_make_video,
            groei::growth_open_asset,
            groei::growth_propose_youtube,
            groei::growth_calendar,
            groei::growth_youtube_state,
            groei::growth_youtube_connect,
            groei::growth_youtube_disconnect,
            groei::growth_youtube_stats,
            groei::growth_measure_overview,
            groei::growth_measure_connect,
            groei::growth_measure_disconnect,
            groei::growth_measure_sync,
            groei::growth_ad_actions,
            groei::growth_stop_loss_hits,
            groei::growth_propose_pause,
            groei::growth_experiments,
            groei::growth_experiment_create,
            groei::growth_experiment_manual,
            groei::growth_experiment_evaluate,
            groei::growth_experiment_stop,
            groei::growth_trends,
            groei::growth_playbooks,
            groei::growth_tiktok_state,
            groei::growth_tiktok_connect,
            groei::growth_tiktok_disconnect,
            groei::growth_propose_tiktok,
            groei::growth_social_stats,
            groei::growth_social_stats_fetch,
            groei::growth_pinterest_state,
            groei::growth_pinterest_connect,
            groei::growth_pinterest_disconnect,
            groei::growth_pinterest_boards,
            groei::growth_pinterest_set_board,
            groei::growth_propose_pinterest,
            groei::growth_memory,
            groei::growth_lesson_add,
            groei::growth_lesson_delete,
            recommended_open,
            dev_overview,
            dev_open_project,
            studio_overview,
            studio_open_file,
            studio_web_export,
            lessons_overview,
            lessons_open_file,
            lessons_handout,
            lessons_qr,
            media_overview,
            media_open_file,
            media_podcast,
            utm_create,
            hours_list,
            relations_list,
            bank_import,
            bank_list,
            bank_summary,
            bank_suggestions,
            bank_link,
            bank_unlink,
            bank_book,
            bank_book_account,
            bank_purchase_suggestions,
            vat_return,
            vat_return_filed,
            vat_return_unfile,
            auditfile_export,
            bank_link_purchase,
            purchases_list,
            purchases_summary,
            purchase_create,
            purchase_delete,
            purchase_paid,
            purchase_unpaid,
            purchase_read_pdf,
            purchase_open_attachment,
            ledger_accounts,
            ledger_profit_loss,
            ledger_balance,
            ledger_card,
            ledger_journals,
            ledger_add_journal,
            ledger_delete_journal,
            ledger_bank_check,
            relation_create,
            relation_update,
            relation_archive,
            relations_import,
            quotes_list,
            quote_create,
            quote_update,
            quote_delete,
            quote_status,
            quote_invoice,
            quote_pdf,
            hours_add,
            hours_delete,
            hours_summary,
            hours_timer_start,
            hours_timer_stop,
            hours_timer_cancel,
            hours_invoice,
            utm_recent,
            utm_delete,
            get_settings,
            save_settings,
            patch_settings,
            secret_status,
            set_secret,
            delete_secret,
            get_emergency_stop,
            set_emergency_stop,
            read_log,
            check_ollama,
            check_ai,
            mcp_info,
            mcp_selftest,
            mcp_tunnel_status,
            mcp_tunnel_set,
            mcp_oauth_pending,
            mcp_oauth_decide,
            mcp_oauth_clients,
            mcp_oauth_revoke,
            mcp_new_token,
            aiconnect::aiconnect_overview,
            aiconnect::resource_monitor,
            aiconnect::arnet_llm_models,
            aiconnect::arnet_llm_import,
            aiconnect::arnet_llm_runtime_status,
            aiconnect::arnet_llm_plan,
            aiconnect::arnet_llm_preview,
            aiconnect::arnet_llm_agent_preview,
            aiconnect::arnet_llm_agent_task,
            aiconnect::arnet_llm_runtime_install,
            aiconnect::arnet_llm_release_open,
            aiconnect::arnet_llm_catalog,
            aiconnect::arnet_llm_catalog_download,
            aiconnect::arnet_llm_catalog_progress,
            aiconnect::arnet_llm_catalog_cancel,
            aiconnect::ollama_pull,
            aiconnect::dunky_toevoegen,
            aiconnect::ollama_pull_progress,
            aiconnect::ollama_delete,
            aiconnect::ollama_unload,
            aiconnect::ollama_benchmark,
            aiconnect::ollama_open_download,
            browser::browser_open,
            browser::browser_external_open,
            browser::browser_tabs,
            browser::browser_downloads,
            browser::browser_download_open,
            browser::browser_go,
            browser::browser_action,
            browser::browser_bookmarks,
            browser::browser_add_bookmark,
            browser::browser_delete_bookmark,
            browser::browser_history,
            browser::browser_clear_history,
            browser::browser_workspaces,
            browser::browser_save_workspace,
            browser::browser_delete_workspace,
            browser::browser_open_workspace,
            browser::browser_ask,
            browser::browser_assign,
            browser::browser_embed_open,
            browser::browser_embed_mode,
            browser::browser_embed_tabs,
            browser::browser_embed_show,
            browser::browser_embed_go,
            browser::browser_embed_action,
            test_supabase,
            account_status,
            account_sign_in,
            account_sign_out,
            list_agents,
            set_agent_limits,
            agent_settings,
            finops_policy,
            finops_policy_save,
            finops_pending,
            finops_openrouter_price,
            agent_model_reference,
            finops_reconcile_candidates,
            finops_verify_openrouter,
            finops_approve_eur_conversion,
            finops_account_snapshots,
            finops_capture_account_day,
            finops_integrity_audit,
            memory_list,
            memory_add,
            memory_update,
            memory_approve,
            memory_mark_checked,
            memory_propose_startset,
            memory_delete,
            memory_overview,
            memory_export,
            memory_wipe,
            eval_overview,
            eval_add_case,
            eval_delete_case,
            eval_results,
            eval_add_starter,
            eval_run,
            eval_team_overview,
            eval_compare_models,
            improve_overview,
            improve_set_policy,
            improve_propose,
            improve_test,
            improve_activate,
            improve_reject,
            improve_roll_back,
            improve_dataset,
            work_list,
            work_needs_user,
            work_steps,
            work_report_export,
            work_overview,
            work_training_export,
            work_rate,
            work_rating,
            leerbank_overzicht,
            leerbank_klaarzetten,
            leerbank_weghouden,
            leerbank_wissen,
            leerbank_versturen,
            leerbank_intrekken,
            tool_latency,
            speech_latency,
            record_speech_chain_timing,
            tool_registry,
            dev_activity,
            codeerhulp_overzicht,
            codeerhulp_installeren,
            ai_proef_starten,
            skill_deactivate,
            skill_activate,
            live_shell,
            software_registry,
            serverpakket_status,
            serverpakket_start,
            serverpakket_stop,
            serverpakket_remove,
            connectors_list,
            connector_add,
            connector_delete,
            connector_refresh,
            connector_permission,
            commander_propose,
            commander_start,
            skills_list,
            skill_save,
            skill_delete,
            skill_run,
            workflows_list,
            workflow_save,
            workflow_delete,
            workflow_start,
            work_board,
            work_stalled,
            work_today,
            work_tools,
            work_create,
            work_cancel,
            work_retry,
            work_inlogvenster_tonen,
            work_run_now,
            automations_list,
            automation_runs,
            automation_create,
            automation_update,
            automation_set_status,
            automation_run_now,
            automation_timezone,
            automation_suggestions,
            automation_suggestion_dismiss,
            connector_preferences_list,
            connector_preference_save,
            agent_settings_save,
            agent_settings_restore,
            agent_settings_reset,
            agents_overview,
            agent_presets,
            agent_apply_preset,
            aria_agent_wijzigen,
            aria_instellingen_tonen,
            aria_instelling_voorstellen,
            aria_instelling_bevestigen,
            aria_instelling_afwijzen,
            aria_instellingen_geschiedenis,
            aria_instelling_terugzetten,
            aria_shopify_recht_opdracht,
            inlog_lijst,
            inlog_opslaan,
            inlog_verwijderen,
            agents_use_default_model,
            agents_invalid_models,
            ai_register_overview,
            ai_register_verify,
            agents_repair_models,
            agent_set_model,
            agent_settings_export,
            agent_settings_import,
            agent_settings_test,
            list_platforms,
            set_platform_limit,
            list_tasks,
            business_reasoning_preview,
            local_reasoning_analyze,
            list_approvals,
            decide_approval,
            concept_use_improved,
            concept_restore_original,
            runtime_status,
            latest_briefing,
            clear_demo,
            shopify_test,
            shopify_sync_now,
            shopify_summary,
            shopify_products,
            shop_product_image,
            shop_product_image_pick,
            shop_product_image_remove,
            shopify_orders,
            list_notifications,
            send_test_notification,
            notifications_check_now,
            briefing_refresh_now,
            briefing_send_now,
            finance_overview,
            finance_set_cost,
            finance_latest_report,
            cashflow_overview,
            cashflow_simulate,
            cashflow_create_recurring,
            cashflow_toggle_recurring,
            cashflow_delete_recurring,
            event_rules_list,
            event_rules_runs,
            event_rule_create,
            event_rule_toggle,
            event_rule_delete,
            event_rules_evaluate,
            customer_rfm_overview,
            customer_rfm_propose,
            competitor_list,
            competitor_create,
            competitor_delete,
            competitor_check,
            competitor_snapshots,
            competitor_propose,
            reminder_chain_overview,
            reminder_chain_propose,
            ceo_scorecard_get,
            ceo_scorecard_notify,
            retainers_list,
            retainer_create,
            retainer_toggle,
            retainer_delete,
            retainer_generate_now,
            retainers_generate_due,
            bookkeeping_meta,
            bookkeeping_overview,
            bookkeeping_transactions,
            bookkeeping_add,
            bookkeeping_delete,
            bookkeeping_set_category,
            bookkeeping_export,
            bookkeeping_suggest,
            invoices_list,
            invoice_create,
            invoice_delete,
            invoice_mark_paid,
            invoice_request_send,
            invoice_missing_settings,
            invoice_preview,
            smtp_test,
            support_list,
            support_status,
            support_check_now,
            support_save_draft,
            support_ignore,
            support_resolve_uncertain,
            support_request_reply,
            marketing_overview,
            marketing_seo,
            marketing_sync_now,
            marketing_accounts,
            marketing_check_token,
            marketing_concept,
            proxy_status,
            command_interpret,
            assistant_ask,
            db_watch,
            assistant_conversations,
            assistant_view,
            assistant_delete,
            assistant_search,
            assistant_rename,
            assistant_set_pinned,
            assistant_set_archived,
            assistant_duplicate,
            assistant_rewind,
            sessie_overzicht,
            sessie_verwijzingen,
            antwoordcache_legen,
            assistant_record_action,
            assistant_attach,
            assistant_stop,
            assistant_set_model,
            assistant_new_local,
            assistant_set_werkmap,
            sessie_statussen,
            sessie_melden,
            sessie_gelezen,
            sessie_geheugen_overzicht,
            sessie_lezen,
            werkmap_basis,
            werkmap_kiezen,
            werkmap_openen,
            werkmap_bekijken,
            werkmap_lezen,
            werkmap_zoeken,
            werkmap_wijzigen,
            werkmap_terugzetten,
            command_execute,
            dropship_products,
            dropship_orders,
            dropship_set_supplier,
            dropship_mark_ordered,
            video_status,
            video_list,
            video_pick_file,
            video_product,
            video_remove_silences,
            video_shorts,
            video_open,
            stream_overview,
            stream_plan,
            stream_set_check,
            stream_delete,
            stream_concept,
            stream_obs_check,
            stream_obs_autoconnect,
            stream_mark,
            stream_make_clips,
            subtitles_status,
            subtitles_download,
            subtitles_make,
            open_link,
            backup_create,
            backup_restore,
            exposure::exposure_tools_status,
            exposure::exposure_install_tools,
            exposure::exposure_fetch_media_metadata,
            exposure::exposure_start_searxng,
            exposure::exposure_list_campaigns,
            exposure::exposure_save_campaign,
            exposure::exposure_delete_campaign,
            exposure::exposure_campaign_overview,
            exposure::exposure_regenerate_media_kit,
            exposure::exposure_add_asset,
            exposure::exposure_delete_asset,
            exposure::exposure_calculate_deal,
            exposure::exposure_pick_media_file,
            exposure::exposure_discover_prospects,
            exposure::exposure_list_prospects,
            exposure::exposure_add_prospect,
            exposure::exposure_enrich_prospect,
            exposure::exposure_update_prospect_status,
            exposure::exposure_delete_prospect,
            exposure::exposure_sync_prospect_relation,
            exposure::exposure_export_prospects_csv,
            exposure::exposure_list_outreach,
            exposure::exposure_outreach_today_count,
            exposure::exposure_draft_batch_outreach,
            exposure::exposure_update_outreach_draft,
            exposure::exposure_propose_outreach_send,
            exposure::exposure_mark_outreach_sent,
            exposure::exposure_record_outreach_reply,
            exposure::exposure_due_followups,
            exposure::exposure_create_followup_draft,
            exposure::exposure_list_deals,
            exposure::exposure_create_deal,
            exposure::exposure_propose_deal_approval,
            exposure::exposure_update_deal_status,
            exposure::exposure_verify_clip,
            exposure::exposure_list_verifications,
            exposure::exposure_own_channels,
            exposure::exposure_list_publications,
            exposure::exposure_create_publication,
            exposure::exposure_update_publication,
            exposure::exposure_propose_publication,
            exposure::exposure_delete_publication,
            exposure::exposure_generate_content_pack,
            exposure::exposure_generate_multi_hook_pack,
            exposure::exposure_build_vertical_clip,
            exposure::exposure_export_manual_pack,
            exposure::exposure_list_plans,
            exposure::exposure_get_plan,
            exposure::exposure_generate_plan,
            exposure::exposure_quick_launch,
            exposure::exposure_approve_plan,
            exposure::exposure_set_plan_status,
            exposure::exposure_execute_plan_step,
            exposure::exposure_run_plan_tick,
        ])
        .build(tauri::generate_context!())
        .expect("ARNET Command Center kon niet starten")
        .run(|_, event| {
            // Blijvende spraakherkenning (B177) netjes stoppen; geen los proces achterlaten.
            if let tauri::RunEvent::Exit = event {
                arnet_core::spraak_server::stop();
                arnet_core::spraak_parakeet::HELPER.stop();
                arnet_core::spraak_kroko::KROKO.stop();
                arnet_core::spraak_onderbreken::VAD_LIVE.stop();
                arnet_core::spraak::piper_worker::stop();
                arnet_core::spraak_voxtream::worker::stop();
            }
        });
}



