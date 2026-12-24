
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

