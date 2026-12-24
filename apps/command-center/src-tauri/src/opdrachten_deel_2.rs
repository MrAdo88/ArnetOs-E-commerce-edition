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

