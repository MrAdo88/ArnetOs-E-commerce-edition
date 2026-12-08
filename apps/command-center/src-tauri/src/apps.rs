//! Tauri-commando's voor de app-koppelingen (B71). Alleen doorgeven aan de kern
//! (arnet-core/apps.rs, apps_gebruik.rs, google_werk.rs, microsoft.rs, meta_posts.rs, notion.rs).

use super::{blocking, paths};
use arnet_core::ai::Endpoints;
use arnet_core::apps::{self, Action, AppAccount, EventItem, FileItem, MailItem, Webhook};
use arnet_core::apps_gebruik::{self as gebruik, Listed};
use arnet_core::leren::Source;
use arnet_core::notion::Page;
use arnet_core::{db, google_werk, meta_posts, microsoft, notion, store};
use serde::Serialize;

fn open_browser(url: &str) -> Result<(), String> {
    crate::openen::open(url).map_err(|_| "De browser kon niet geopend worden".to_string())?;
    Ok(())
}

#[derive(Serialize)]
pub struct AppsOverview {
    accounts: Vec<AppAccount>,
    actions: Vec<Action>,
    webhooks: Vec<Webhook>,
    /// Instagram-gebruikersnaam als die aan de Facebook-pagina hangt.
    instagram: Option<String>,
}

#[tauri::command]
pub async fn apps_overview() -> Result<AppsOverview, String> {
    let p = paths()?;
    blocking(move || {
        let conn = db::open(&p)?;
        Ok(AppsOverview {
            accounts: apps::accounts(&conn)?.into_iter().filter(|a| a.app != "meta_instagram").collect(),
            actions: apps::actions(&conn, 30)?,
            webhooks: apps::webhooks(&conn)?,
            instagram: meta_posts::instagram(&conn)?.map(|(_, u)| u),
        })
    })
    .await
}

#[tauri::command]
pub async fn apps_connect(app: String) -> Result<AppAccount, String> {
    let p = paths()?;
    let settings = store::load_settings(&p)?;
    blocking(move || {
        let conn = db::open(&p)?;
        let e = Endpoints::default();
        match app.as_str() {
            "google" => google_werk::connect(&conn, &p, &settings, &e, &open_browser),
            "microsoft" => microsoft::connect(&conn, &p, &settings, &e, &open_browser),
            "meta" => meta_posts::connect(&conn, &p, &e.meta, &settings.meta_page_id, &arnet_core::secrets::get(meta_posts::SECRET)?.ok_or("Sla eerst de Facebook-paginasleutel op")?),
            "notion" => notion::connect(&conn, &p, &e.notion, &notion::token()?),
            other => Err(format!("Onbekende app: {other}")),
        }
    })
    .await
}

#[tauri::command]
pub async fn apps_disconnect(app: String) -> Result<(), String> {
    let p = paths()?;
    blocking(move || {
        let conn = db::open(&p)?;
        match app.as_str() {
            "google" => google_werk::disconnect(&conn, &p, &Endpoints::default()),
            "microsoft" => microsoft::disconnect(&conn, &p),
            "meta" => meta_posts::disconnect(&conn, &p),
            "notion" => notion::disconnect(&conn, &p),
            other => Err(format!("Onbekende app: {other}")),
        }
    })
    .await
}

#[tauri::command]
pub async fn apps_inbox() -> Result<Listed<MailItem>, String> {
    let p = paths()?;
    let settings = store::load_settings(&p)?;
    blocking(move || gebruik::inbox(&db::open(&p)?, &settings, &Endpoints::default())).await
}

#[tauri::command]
pub async fn apps_mail_draft(mail: MailItem, instruction: String) -> Result<String, String> {
    let p = paths()?;
    let settings = store::load_settings(&p)?;
    blocking(move || gebruik::draft_reply(&db::open(&p)?, &settings, &Endpoints::default(), &mail, &instruction)).await
}

#[tauri::command]
pub async fn apps_mail_summary(mails: Vec<MailItem>) -> Result<String, String> {
    let p = paths()?;
    let settings = store::load_settings(&p)?;
    blocking(move || gebruik::summarize(&db::open(&p)?, &settings, &Endpoints::default(), &mails)).await
}

#[tauri::command]
pub async fn apps_propose_mail(app: String, to: String, subject: String, body: String, reply: Option<MailItem>) -> Result<Action, String> {
    let p = paths()?;
    blocking(move || gebruik::propose_mail(&db::open(&p)?, &p, &app, &to, &subject, &body, reply.as_ref())).await
}

#[tauri::command]
pub async fn apps_agenda(days: i64) -> Result<Listed<EventItem>, String> {
    let p = paths()?;
    let settings = store::load_settings(&p)?;
    blocking(move || gebruik::agenda(&db::open(&p)?, &settings, &Endpoints::default(), days)).await
}

#[tauri::command]
pub async fn apps_propose_event(app: String, title: String, start: String, end: String, location: String, description: String) -> Result<Action, String> {
    let p = paths()?;
    blocking(move || gebruik::propose_event(&db::open(&p)?, &p, &app, &title, &start, &end, &location, &description)).await
}

#[tauri::command]
pub async fn apps_files(app: String, query: String) -> Result<Vec<FileItem>, String> {
    let p = paths()?;
    let settings = store::load_settings(&p)?;
    blocking(move || gebruik::search_files(&db::open(&p)?, &settings, &Endpoints::default(), &app, &query)).await
}

#[tauri::command]
pub async fn apps_import_file(app: String, id: String, scope: String, agents: Vec<String>) -> Result<Source, String> {
    let p = paths()?;
    let settings = store::load_settings(&p)?;
    blocking(move || gebruik::import_file(&db::open(&p)?, &p, &settings, &Endpoints::default(), &app, &id, &scope, &agents)).await
}

#[tauri::command]
pub async fn apps_notion_search(query: String) -> Result<Vec<Page>, String> {
    let p = paths()?;
    blocking(move || gebruik::notion_search(&db::open(&p)?, &Endpoints::default(), &query)).await
}

#[tauri::command]
pub async fn apps_notion_import(id: String, scope: String, agents: Vec<String>) -> Result<Source, String> {
    let p = paths()?;
    blocking(move || gebruik::notion_import(&db::open(&p)?, &p, &Endpoints::default(), &id, &scope, &agents)).await
}

#[tauri::command]
pub async fn apps_notion_propose(parent: String, parent_title: String, title: String, text: String) -> Result<Action, String> {
    let p = paths()?;
    blocking(move || notion::propose_page(&db::open(&p)?, &p, gebruik::AGENT_ID, &parent, &parent_title, &title, &text)).await
}

/// B202: product als concept in Shopify voorstellen (pas na goedkeuring).
#[tauri::command]
pub async fn shopify_product_propose(title: String, description: String, price: String, images: Vec<String>, tags: Vec<String>) -> Result<Action, String> {
    let p = paths()?;
    blocking(move || {
        let settings = arnet_core::store::load_settings(&p)?;
        arnet_core::shopify_schrijven::propose_product(&db::open(&p)?, &p, &settings, arnet_core::shopify_schrijven::AGENT_ID, &title, &description, &price, &images, &tags)
    })
    .await
}

// --- Business Action Orchestrator (B204) ---

use arnet_core::bedrijfsacties::{self, Overview as BusinessOverview, Proposed, Rule};
use arnet_core::shopify_schrijven::Variant;

#[tauri::command]
pub async fn business_overview() -> Result<BusinessOverview, String> {
    let p = paths()?;
    blocking(move || bedrijfsacties::overview(&db::open(&p)?)).await
}

#[tauri::command]
pub async fn business_rule_set(rule: Rule) -> Result<Rule, String> {
    let p = paths()?;
    blocking(move || bedrijfsacties::set_rule(&db::open(&p)?, &p, &rule)).await
}

#[tauri::command]
pub async fn business_pause(paused: bool) -> Result<(), String> {
    let p = paths()?;
    blocking(move || bedrijfsacties::set_paused(&db::open(&p)?, &p, paused)).await
}

#[tauri::command]
pub async fn shopify_variants() -> Result<Vec<Variant>, String> {
    let p = paths()?;
    blocking(move || arnet_core::shopify_schrijven::variants(&db::open(&p)?)).await
}

/// De gebruiker zet zelf een wijziging klaar (via de Shopify-agent, dus dezelfde regels en controles).
#[tauri::command]
pub async fn shopify_change(kind: String, variant: String, value: String) -> Result<Proposed, String> {
    let p = paths()?;
    blocking(move || {
        let settings = arnet_core::store::load_settings(&p)?;
        let conn = db::open(&p)?;
        let agent = arnet_core::shopify_schrijven::AGENT_ID;
        match kind.as_str() {
            "prijs" => arnet_core::shopify_schrijven::propose_price(&conn, &p, &settings, agent, &variant, &value),
            "voorraad" => {
                let n: i64 = value.trim().parse().map_err(|_| "Voorraad: een heel getal, bijvoorbeeld 8".to_string())?;
                arnet_core::shopify_schrijven::propose_stock(&conn, &p, &settings, agent, &variant, n)
            }
            "status" => arnet_core::shopify_schrijven::propose_status(&conn, &p, &settings, agent, &variant, value == "ACTIVE"),
            other => Err(format!("Onbekende wijziging: {other}")),
        }
    })
    .await
}

// --- bol.com (B206) ---

#[tauri::command]
pub async fn bol_status() -> Result<arnet_core::bol::Status, String> {
    let p = paths()?;
    blocking(move || arnet_core::bol::status(&db::open(&p)?)).await
}

/// Inloggen bij bol.com en alle aanbiedingen lezen (schrijft niets naar bol.com).
#[tauri::command]
pub async fn bol_sync_now() -> Result<arnet_core::bol::Status, String> {
    let p = paths()?;
    blocking(move || {
        let conn = db::open(&p)?;
        match arnet_core::bol::client().and_then(|b| arnet_core::bol::sync(&conn, &b)) {
            Ok(n) => {
                store::append_log(&p, "Shopify", "bol.com-aanbiedingen gelezen", &format!("{n} aanbieding(en)"))?;
                arnet_core::bol::status(&conn)
            }
            Err(e) => {
                arnet_core::bol::record_error(&conn, &e)?;
                Err(e)
            }
        }
    })
    .await
}

#[tauri::command]
pub async fn bol_offers() -> Result<Vec<arnet_core::bol::Offer>, String> {
    let p = paths()?;
    blocking(move || arnet_core::bol::offers(&db::open(&p)?)).await
}

#[tauri::command]
pub async fn bol_change(kind: String, offer: String, value: String) -> Result<Proposed, String> {
    let p = paths()?;
    blocking(move || {
        let conn = db::open(&p)?;
        let agent = arnet_core::shopify_schrijven::AGENT_ID;
        match kind.as_str() {
            "prijs" => arnet_core::bol::propose_price(&conn, &p, agent, &offer, &value),
            "voorraad" => {
                let n: i64 = value.trim().parse().map_err(|_| "Voorraad: een heel getal, bijvoorbeeld 8".to_string())?;
                arnet_core::bol::propose_stock(&conn, &p, agent, &offer, n)
            }
            other => Err(format!("Onbekende wijziging: {other}")),
        }
    })
    .await
}

// --- WooCommerce (B207) ---

#[tauri::command]
pub async fn woo_status() -> Result<arnet_core::woo::Status, String> {
    let p = paths()?;
    blocking(move || arnet_core::woo::status(&db::open(&p)?)).await
}

/// Inloggen bij de WooCommerce-winkel en alle producten lezen (schrijft niets naar de winkel).
#[tauri::command]
pub async fn woo_sync_now() -> Result<arnet_core::woo::Status, String> {
    let p = paths()?;
    blocking(move || {
        let conn = db::open(&p)?;
        match arnet_core::woo::client().and_then(|w| arnet_core::woo::sync(&conn, &w)) {
            Ok(n) => {
                store::append_log(&p, "Shopify", "WooCommerce-producten gelezen", &format!("{n} product(en) en variant(en)"))?;
                arnet_core::woo::status(&conn)
            }
            Err(e) => {
                arnet_core::woo::record_error(&conn, &e)?;
                Err(e)
            }
        }
    })
    .await
}

#[tauri::command]
pub async fn woo_items() -> Result<Vec<arnet_core::woo::Item>, String> {
    let p = paths()?;
    blocking(move || arnet_core::woo::items(&db::open(&p)?)).await
}

#[tauri::command]
pub async fn woo_change(kind: String, item: String, value: String) -> Result<Proposed, String> {
    let p = paths()?;
    blocking(move || {
        let conn = db::open(&p)?;
        let agent = arnet_core::shopify_schrijven::AGENT_ID;
        match kind.as_str() {
            "prijs" => arnet_core::woo::propose_price(&conn, &p, agent, &item, &value),
            "voorraad" => {
                let n: i64 = value.trim().parse().map_err(|_| "Voorraad: een heel getal, bijvoorbeeld 8".to_string())?;
                arnet_core::woo::propose_stock(&conn, &p, agent, &item, n)
            }
            "status" => arnet_core::woo::propose_status(&conn, &p, agent, &item, value == "publish"),
            other => Err(format!("Onbekende wijziging: {other}")),
        }
    })
    .await
}

// --- Proefwijziging met de echte winkel (B351): +1, controleren, terugzetten ---

#[tauri::command]
pub async fn proof_status() -> Result<arnet_core::proef::Proof, String> {
    let p = paths()?;
    blocking(move || arnet_core::proef::status(&db::open(&p)?)).await
}

#[tauri::command]
pub async fn proof_start(variant: String) -> Result<Proposed, String> {
    let p = paths()?;
    blocking(move || arnet_core::proef::start(&db::open(&p)?, &p, &arnet_core::store::load_settings(&p)?, &variant)).await
}

/// Eindtest D: testproduct als concept (wacht altijd op goedkeuring).
#[tauri::command]
pub async fn proof_product() -> Result<arnet_core::apps::Action, String> {
    let p = paths()?;
    blocking(move || arnet_core::proef::start_product(&db::open(&p)?, &p, &arnet_core::store::load_settings(&p)?)).await
}

#[tauri::command]
pub async fn proof_revert() -> Result<Proposed, String> {
    let p = paths()?;
    blocking(move || arnet_core::proef::revert(&db::open(&p)?, &p, &arnet_core::store::load_settings(&p)?)).await
}

// --- Gebeurtenis: lage voorraad zet het team in (B331) ---

#[tauri::command]
pub async fn event_config() -> Result<arnet_core::gebeurtenissen::Config, String> {
    let p = paths()?;
    blocking(move || arnet_core::gebeurtenissen::config(&db::open(&p)?)).await
}

#[tauri::command]
pub async fn event_config_set(enabled: bool, max_per_day: i64) -> Result<arnet_core::gebeurtenissen::Config, String> {
    let p = paths()?;
    blocking(move || arnet_core::gebeurtenissen::set_config(&db::open(&p)?, &p, enabled, max_per_day)).await
}

/// B348: factuur betaald, offerte geaccepteerd, nieuwe klant.
#[tauri::command]
pub async fn event_kinds() -> Result<Vec<arnet_core::gebeurtenissen::KindConfig>, String> {
    let p = paths()?;
    blocking(move || arnet_core::gebeurtenissen::kind_configs(&db::open(&p)?)).await
}

#[tauri::command]
pub async fn event_kind_set(kind: String, enabled: bool, max_per_day: i64) -> Result<arnet_core::gebeurtenissen::KindConfig, String> {
    let p = paths()?;
    blocking(move || arnet_core::gebeurtenissen::set_kind_config(&db::open(&p)?, &p, &kind, enabled, max_per_day)).await
}

#[tauri::command]
pub async fn event_runs() -> Result<Vec<arnet_core::gebeurtenissen::EventRun>, String> {
    let p = paths()?;
    blocking(move || arnet_core::gebeurtenissen::recent(&db::open(&p)?, 10)).await
}

/// B401 (ARIA-feedback): dagoverzicht "Dit deed ik zelf" (routines, automatiseringen, gebeurtenissen en automatische daglimiet-goedkeuringen).
#[tauri::command]
pub async fn self_done_today() -> Result<arnet_core::gebeurtenissen::SelfDoneSummary, String> {
    let p = paths()?;
    blocking(move || arnet_core::gebeurtenissen::self_done_today(&db::open(&p)?, &p)).await
}

/// B407: proactieve voorstellen voor gebeurtenissen die nog uit staan (op basis van echte gegevens/vragen).
#[tauri::command]
pub async fn event_suggestions() -> Result<Vec<arnet_core::gebeurtenissen::EventSuggestion>, String> {
    let p = paths()?;
    blocking(move || arnet_core::gebeurtenissen::suggest_events(&db::open(&p)?, &p)).await
}

/// B407: zet alle klare mailconcepten uit gebeurtenissen gebundeld klaar bij Goedkeuringen (verstuurt niets).
#[tauri::command]
pub async fn event_mail_propose_bundle(app: Option<String>) -> Result<arnet_core::gebeurtenissen::ConceptBundleResult, String> {
    let p = paths()?;
    let settings = store::load_settings(&p)?;
    blocking(move || arnet_core::gebeurtenissen::propose_ready_mail_bundle(&db::open(&p)?, &p, &settings, app.as_deref())).await
}

/// B355: werk uit een zakelijke gebeurtenis, met of er al een mailkaart klaarstaat.
#[tauri::command]
pub async fn event_mail_work() -> Result<Vec<arnet_core::gebeurtenissen::MailWerk>, String> {
    let p = paths()?;
    blocking(move || arnet_core::gebeurtenissen::mail_werk(&db::open(&p)?, 50)).await
}

/// B355: het voorstel voor het formulier (ontvanger, onderwerp, tekst). Schrijft niets.
#[tauri::command]
pub async fn event_mail_concept(work_id: i64) -> Result<arnet_core::gebeurtenissen::MailConcept, String> {
    let p = paths()?;
    blocking(move || arnet_core::gebeurtenissen::mail_concept(&db::open(&p)?, &store::load_settings(&p)?, work_id)).await
}

/// B355: de bevestigde mail als goedkeuringskaart klaarzetten (via `propose_mail`); er wordt niets verstuurd.
#[tauri::command]
pub async fn event_mail_propose(work_id: i64, app: String, to: String, subject: String, body: String) -> Result<Action, String> {
    let p = paths()?;
    blocking(move || arnet_core::gebeurtenissen::mail_klaarzetten(&db::open(&p)?, &p, &store::load_settings(&p)?, work_id, &app, &to, &subject, &body)).await
}

// --- Bedrijfscontext per winkel (B322): vers uitgerekend, schrijft niets ---

#[tauri::command]
pub async fn shop_context() -> Result<arnet_core::bedrijfscontext::Context, String> {
    let p = paths()?;
    blocking(move || arnet_core::bedrijfscontext::context(&db::open(&p)?, &arnet_core::store::load_settings(&p)?)).await
}

// --- Rechten per winkel (B321) ---

#[tauri::command]
pub async fn shop_rights() -> Result<Vec<arnet_core::winkelrechten::ShopRights>, String> {
    let p = paths()?;
    blocking(move || arnet_core::winkelrechten::overview(&db::open(&p)?, &arnet_core::store::load_settings(&p)?)).await
}

/// Nu controleren (Shopify: toegekende rechten lezen; schrijft niets).
#[tauri::command]
pub async fn shop_rights_check() -> Result<Vec<arnet_core::winkelrechten::ShopRights>, String> {
    let p = paths()?;
    blocking(move || arnet_core::winkelrechten::check(&db::open(&p)?, &arnet_core::store::load_settings(&p)?)).await
}

/// B414: alle koppelingen nu alleen-lezen controleren (AI, winkels, Meta Ads, Notion, Google, Microsoft).
/// Verstuurt, plaatst of wijzigt nooit iets; legt bij terugval (`werkt` → `werkt_niet`) één melding vast.
#[tauri::command]
pub async fn connections_check_now() -> Result<Vec<arnet_core::koppelingcheck::Uitkomst>, String> {
    let p = paths()?;
    blocking(move || {
        let conn = db::open(&p)?;
        let settings = arnet_core::store::load_settings(&p)?;
        arnet_core::koppelingcheck::controleer(&conn, &p, &settings, &Endpoints::default())
    })
    .await
}

/// B415 (vervolg B397): directe alleen-lezen nacontrole van winkelacties uit de afgelopen 24 uur (herhaalt nooit een wijziging).
#[tauri::command]
pub async fn business_recheck_now() -> Result<arnet_core::bedrijfsacties::RecheckReport, String> {
    let p = paths()?;
    blocking(move || {
        let conn = db::open(&p)?;
        let settings = arnet_core::store::load_settings(&p)?;
        arnet_core::bedrijfsacties::recheck_now(&conn, &p, &settings, &Endpoints::default())
    })
    .await
}

// --- Amazon (B312) ---

#[tauri::command]
pub async fn amazon_status() -> Result<arnet_core::amazon::Status, String> {
    let p = paths()?;
    blocking(move || arnet_core::amazon::status(&db::open(&p)?)).await
}

/// Inloggen bij Amazon en alle listings lezen (schrijft niets naar Amazon).
#[tauri::command]
pub async fn amazon_sync_now() -> Result<arnet_core::amazon::Status, String> {
    let p = paths()?;
    blocking(move || {
        let conn = db::open(&p)?;
        match arnet_core::amazon::client().and_then(|a| arnet_core::amazon::sync(&conn, &a)) {
            Ok(n) => {
                store::append_log(&p, "Shopify", "Amazon-listings gelezen", &format!("{n} listing(s)"))?;
                arnet_core::amazon::status(&conn)
            }
            Err(e) => {
                arnet_core::amazon::record_error(&conn, &e)?;
                Err(e)
            }
        }
    })
    .await
}

#[tauri::command]
pub async fn amazon_items() -> Result<Vec<arnet_core::amazon::Item>, String> {
    let p = paths()?;
    blocking(move || arnet_core::amazon::items(&db::open(&p)?)).await
}

#[tauri::command]
pub async fn amazon_change(kind: String, sku: String, value: String) -> Result<Proposed, String> {
    let p = paths()?;
    blocking(move || {
        let conn = db::open(&p)?;
        let agent = arnet_core::shopify_schrijven::AGENT_ID;
        match kind.as_str() {
            "prijs" => arnet_core::amazon::propose_price(&conn, &p, agent, &sku, &value),
            "voorraad" => {
                let n: i64 = value.trim().parse().map_err(|_| "Voorraad: een heel getal, bijvoorbeeld 8".to_string())?;
                arnet_core::amazon::propose_stock(&conn, &p, agent, &sku, n)
            }
            other => Err(format!("Onbekende wijziging: {other}")),
        }
    })
    .await
}

// --- Aanvulvoorstel (B222): rekent alleen, bestelt niets ---

#[tauri::command]
pub async fn restock_suggestions() -> Result<Vec<arnet_core::aanvullen::Suggestion>, String> {
    let p = paths()?;
    blocking(move || arnet_core::aanvullen::suggestions(&db::open(&p)?)).await
}

// --- Voorraad gelijk houden (B212) ---

#[tauri::command]
pub async fn stock_sync_get() -> Result<arnet_core::voorraadsync::Config, String> {
    let p = paths()?;
    blocking(move || arnet_core::voorraadsync::config(&db::open(&p)?)).await
}

#[tauri::command]
pub async fn stock_sync_set(enabled: bool, master: String) -> Result<arnet_core::voorraadsync::Config, String> {
    let p = paths()?;
    blocking(move || arnet_core::voorraadsync::set_config(&db::open(&p)?, &p, enabled, &master)).await
}

/// B349: verkopen in andere winkels ook van de leidende voorraad afhalen (optie, standaard uit).
#[tauri::command]
pub async fn stock_deduct_get() -> Result<arnet_core::voorraadsync::Aftrek, String> {
    let p = paths()?;
    blocking(move || arnet_core::voorraadsync::aftrek_config(&db::open(&p)?)).await
}

#[tauri::command]
pub async fn stock_deduct_set(enabled: bool) -> Result<arnet_core::voorraadsync::Aftrek, String> {
    let p = paths()?;
    blocking(move || arnet_core::voorraadsync::set_aftrek(&db::open(&p)?, &p, enabled)).await
}

#[tauri::command]
pub async fn stock_sync_plan(master: String) -> Result<arnet_core::voorraadsync::Plan, String> {
    let p = paths()?;
    blocking(move || arnet_core::voorraadsync::plan(&db::open(&p)?, &master)).await
}

/// Nu gelijk zetten: zet voor elk verschil een voorraadwijziging klaar (goedkeuring of routine).
#[tauri::command]
pub async fn stock_sync_run(master: String) -> Result<arnet_core::voorraadsync::Outcome, String> {
    let p = paths()?;
    blocking(move || {
        let settings = arnet_core::store::load_settings(&p)?;
        arnet_core::voorraadsync::run(&db::open(&p)?, &p, &settings, arnet_core::shopify_schrijven::AGENT_ID, &master)
    })
    .await
}

#[tauri::command]
pub async fn apps_meta_propose(network: String, text: String, image_file: String, image_url: String, when: String) -> Result<Action, String> {
    let p = paths()?;
    blocking(move || meta_posts::propose_post(&db::open(&p)?, &p, &network, &text, &image_file, &image_url, &when)).await
}

#[tauri::command]
pub async fn apps_webhook_set(slot: i64, name: String, url: String) -> Result<Webhook, String> {
    let p = paths()?;
    blocking(move || apps::set_webhook(&db::open(&p)?, &p, slot, &name, &url, &|k, v| arnet_core::secrets::set(k, v))).await
}

#[tauri::command]
pub async fn apps_webhook_delete(slot: i64) -> Result<(), String> {
    let p = paths()?;
    blocking(move || apps::delete_webhook(&db::open(&p)?, &p, slot)).await
}

#[tauri::command]
pub async fn apps_webhook_propose(slot: i64, message: String) -> Result<Action, String> {
    let p = paths()?;
    blocking(move || apps::propose_webhook(&db::open(&p)?, &p, gebruik::AGENT_ID, slot, &message, &serde_json::json!({}))).await
}
