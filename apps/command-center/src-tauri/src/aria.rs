//! ARIA-acties fase 1 (B102): doelen, mappen openen, adres van een officiële website en de
//! inlogcontrole. Alleen doorgeven aan de kern (aria_acties.rs); niets vrijs naar het systeem.

use super::paths;
use arnet_core::aria_acties::{self, AppTarget, Destination, Folder, FoundFile, PageState};
use arnet_core::aria_beheer;
use arnet_core::desktop_apps::{self, CloseResult, FocusResult, InstalledApp, LaunchResult};
use arnet_core::store;
use serde::Serialize;

#[derive(Serialize)]
pub struct Targets {
    folders: Vec<Folder>,
    destinations: Vec<Destination>,
    apps: Vec<AppTarget>,
    /// Geïnstalleerde programma's (B123); starten alleen na "Toestaan".
    installed: Vec<InstalledApp>,
    /// Soorten bestanden die je bij naam kunt vragen ("nieuwste GLB", B124).
    file_kinds: Vec<(String, Vec<String>)>,
    /// Het team (B126): aan wie ARIA een opdracht kan geven.
    agents: Vec<(String, String)>,
}

/// B200: buiten de hoofdthread (op Windows kan het zoeken naar geïnstalleerde programma's even duren;
/// zo blijft de app reageren).
#[tauri::command]
pub async fn aria_targets() -> Result<Targets, String> {
    crate::blocking_task(|| {
        Ok(Targets { folders: aria_acties::folders(), destinations: aria_acties::destinations(), apps: aria_acties::apps(), installed: desktop_apps::installed(), file_kinds: aria_acties::FILE_KINDS.iter().map(|(k, e)| (k.to_string(), e.iter().map(|x| x.to_string()).collect())).collect(), agents: team() })
    })
    .await
}

/// Een bekende map openen in het bestandsbeheer van het systeem.
#[tauri::command]
pub fn aria_open_folder(id: String) -> Result<String, String> {
    let p = paths()?;
    aria_acties::check(&p, &store::load_settings(&p)?, "navigeren")?;
    let dir = aria_acties::folder(&id)?;
    crate::openen::open(&dir).map_err(|e| format!("Je computer kon de map niet openen: {e}"))?;
    Ok(dir.to_string_lossy().to_string())
}

/// Het officiële adres (de app opent het daarna in de ARNET Browser).
#[tauri::command]
pub fn aria_destination(id: String, sub: Option<String>) -> Result<(String, String), String> {
    let p = paths()?;
    let settings = store::load_settings(&p)?;
    aria_acties::check(&p, &settings, "navigeren")?;
    aria_acties::destination_url(&id, sub.as_deref(), &settings)
}

#[tauri::command]
pub fn aria_page_state(url: String) -> PageState {
    aria_acties::page_state(&url)
}

/// Mag ARIA lezen via koppelingen (niveau 2)?
#[tauri::command]
pub fn aria_check(niveau: String) -> Result<(), String> {
    let p = paths()?;
    aria_acties::check(&p, &store::load_settings(&p)?, &niveau)
}

#[tauri::command]
pub fn aria_log(kind: String, target: String, outcome: String, detail: String) -> Result<(), String> {
    aria_acties::record(&paths()?, &kind, &target, &outcome, &detail)
}

/// Fase 2 (B105): bestanden zoeken op naam in de bekende mappen (alleen lezen).
#[tauri::command]
pub fn aria_search_files(query: String) -> Result<Vec<FoundFile>, String> {
    let p = paths()?;
    aria_acties::check(&p, &store::load_settings(&p)?, "navigeren")?;
    aria_acties::search_files(&query)
}

/// Een gevonden document, foto, video of geluid openen (nooit programma's of scripts). B483: met volledige toegang elk
/// bestand buiten systeemmappen; een installer of script alleen met `confirmed` (de klik op Toch openen).
#[tauri::command]
pub fn aria_open_file(path: String, confirmed: Option<bool>) -> Result<String, String> {
    let p = paths()?;
    aria_acties::check(&p, &store::load_settings(&p)?, "navigeren")?;
    let file = aria_acties::openable_toegang(&path, confirmed.unwrap_or(false))?;
    crate::openen::open(&file).map_err(|e| format!("Je computer kon het bestand niet openen: {e}"))?;
    Ok(file.to_string_lossy().to_string())
}

/// Een app uit de vaste lijst starten (rekenmachine, teksteditor).
#[tauri::command]
pub fn aria_open_app(id: String) -> Result<String, String> {
    let p = paths()?;
    aria_acties::check(&p, &store::load_settings(&p)?, "navigeren")?;
    aria_acties::open_app(&id)
}

/// Een geïnstalleerd programma starten (B123): alleen als de gebruiker het heeft toegestaan, en daarna
/// controleren of het echt draait.
#[tauri::command]
pub async fn aria_launch_app(id: String) -> Result<LaunchResult, String> {
    crate::blocking_task(move || {
        let p = paths()?;
        let settings = store::load_settings(&p)?;
        aria_acties::check(&p, &settings, "navigeren")?;
        let app = desktop_apps::find(&id).ok_or("Dit programma staat niet (meer) op deze computer")?;
        desktop_apps::launch(&app, &settings.aria_apps_allowed, std::time::Duration::from_secs(10))
    })
    .await
}

/// Toestaan (of intrekken) dat ARIA dit programma mag starten. Alleen vanuit ARNET zelf.
/// B483: staat volledige toegang aan (tot ARNET afsluit; de noodstop zet hem uit)?
#[tauri::command]
pub fn aria_full_access() -> Result<bool, String> {
    Ok(arnet_core::volledige_toegang::actief(&paths()?))
}

/// B483: volledige toegang aan- of uitzetten. Alleen vanuit je eigen bericht of klik in de chat (de app stuurt nooit
/// een verzoek van de AI hierheen); aan kan niet met de noodstop aan, uit kan altijd.
#[tauri::command]
pub fn aria_set_full_access(on: bool, source: String) -> Result<bool, String> {
    let bron: String = source.chars().filter(|c| !c.is_control()).take(80).collect();
    arnet_core::volledige_toegang::zet(&paths()?, on, &format!("chat: {bron}"))
}

#[tauri::command]
pub fn aria_allow_app(id: String, allow: bool) -> Result<Vec<String>, String> {
    desktop_apps::set_allowed(&paths()?, &id, allow)
}

/// Computertoegang (B258): welke mappen zijn vrijgegeven voor agents, en bekende mappen als voorstel.
#[derive(serde::Serialize)]
pub struct ComputerOverview {
    pub folders: Vec<arnet_core::computer::Grant>,
    pub suggestions: Vec<(String, String)>,
    /// Programma's die agents mogen draaien (B261): id, naam, toegestane opdrachten, en of het aan staat.
    pub programs: Vec<ComputerProgram>,
    /// Bediening met muis en toetsenbord (B268): staat het aan, en kan het op deze computer?
    pub control: ComputerControl,
}

#[derive(serde::Serialize)]
pub struct ComputerControl {
    pub enabled: bool,
    pub supported: bool,
    /// Waarom het hier (nog) niet kan, in gewone taal; leeg als het kan.
    pub reason: String,
}

/// Kan ARNET op deze computer muis en toetsenbord bedienen? Sluit het echte bureaublad aan als dat kan.
pub fn computer_control_support() -> Result<(), String> {
    #[cfg(target_os = "linux")]
    {
        crate::bediening_linux::beschikbaar()?;
        arnet_core::bediening::sluit_aan(Some(Box::new(crate::bediening_linux::X11)));
        Ok(())
    }
    #[cfg(target_os = "windows")]
    {
        arnet_core::bediening::sluit_aan(Some(Box::new(crate::bediening_windows::Windows)));
        Ok(())
    }
    // De Mac: aansluiten kan altijd; of macOS de toestemmingen heeft gegeven blijkt bij het aanzetten en bij elke stap.
    #[cfg(target_os = "macos")]
    {
        arnet_core::bediening::sluit_aan(Some(Box::new(crate::bediening_macos::Mac)));
        Ok(())
    }
    #[cfg(not(any(target_os = "linux", target_os = "windows", target_os = "macos")))]
    {
        Err("Bediening met muis en toetsenbord is gebouwd voor Windows, macOS en Linux (X11)".into())
    }
}

fn computer_control_state(enabled: bool) -> ComputerControl {
    let support = computer_control_support();
    ComputerControl { enabled, supported: support.is_ok(), reason: support.err().unwrap_or_default() }
}

/// Bediening aan- of uitzetten (B268). Aanzetten kan alleen waar het ook echt werkt.
#[tauri::command]
pub fn computer_control(on: bool) -> Result<ComputerControl, String> {
    if on {
        computer_control_support()?;
        // B278: op de Mac eerst de twee toestemmingen van macOS. Ontbreken ze, dan toont macOS zijn eigen
        // vraag en blijft de bediening uit tot de gebruiker ze heeft gegeven.
        #[cfg(target_os = "macos")]
        if let Err(e) = arnet_scherm::macos::beschikbaar() {
            arnet_scherm::macos::vraag_toestemming();
            return Err(e);
        }
    }
    Ok(computer_control_state(arnet_core::computer::set_control(&paths()?, on)?))
}

#[derive(serde::Serialize)]
pub struct ComputerProgram {
    pub id: String,
    pub name: String,
    pub commands: String,
    pub allowed: bool,
}

fn computer_programs(allowed: &[String]) -> Vec<ComputerProgram> {
    arnet_core::computer::PROGRAMS
        .iter()
        .map(|(id, name, commands)| ComputerProgram { id: id.to_string(), name: name.to_string(), commands: commands.to_string(), allowed: allowed.iter().any(|a| a == id) })
        .collect()
}

/// Een programma toestaan of intrekken (B261). Alleen vanuit ARNET zelf.
#[tauri::command]
pub fn computer_program(id: String, allow: bool) -> Result<Vec<ComputerProgram>, String> {
    Ok(computer_programs(&arnet_core::computer::set_program(&paths()?, &id, allow)?))
}

#[tauri::command]
pub fn computer_overview() -> Result<ComputerOverview, String> {
    let s = arnet_core::store::load_settings(&paths()?)?;
    Ok(ComputerOverview { control: computer_control_state(s.computer_control), programs: computer_programs(&s.computer_programs), folders: s.computer_folders, suggestions: arnet_core::computer::suggestions() })
}

/// Een map vrijgeven (of het niveau wijzigen). Alleen vanuit ARNET zelf; er is geen agent-gereedschap voor.
#[tauri::command]
pub fn computer_grant(path: String, schrijven: bool) -> Result<Vec<arnet_core::computer::Grant>, String> {
    arnet_core::computer::grant(&paths()?, &path, schrijven)
}

#[tauri::command]
pub fn computer_revoke(path: String) -> Result<Vec<arnet_core::computer::Grant>, String> {
    arnet_core::computer::revoke(&paths()?, &path)
}

/// Reservekopieën van gewijzigde en verwijderde bestanden (B259), en één terugzetten. Alleen de gebruiker.
#[tauri::command]
pub fn computer_backups() -> Result<Vec<arnet_core::computer::Backup>, String> {
    Ok(arnet_core::computer::backups(&paths()?))
}

#[tauri::command]
pub fn computer_restore(name: String) -> Result<String, String> {
    arnet_core::computer::restore(&paths()?, &name)
}

/// Nieuwste bestanden van een soort in de bekende mappen (B124, alleen lezen).
#[tauri::command]
pub async fn aria_latest_files(exts: Vec<String>, query: String, folder: Option<String>) -> Result<Vec<FoundFile>, String> {
    crate::blocking_task(move || {
        let p = paths()?;
        aria_acties::check(&p, &store::load_settings(&p)?, "navigeren")?;
        aria_acties::latest_files(&exts, &query, folder.as_deref())
    })
    .await
}

/// Een gevonden bestand openen in een toegestaan programma, en controleren dat het draait (B124).
#[tauri::command]
pub async fn aria_open_with(app_id: String, path: String) -> Result<LaunchResult, String> {
    crate::blocking_task(move || {
        let p = paths()?;
        let settings = store::load_settings(&p)?;
        aria_acties::check(&p, &settings, "navigeren")?;
        let file = aria_acties::openable_toegang(&path, false)?;
        let app = desktop_apps::find(&app_id).ok_or("Dit programma staat niet (meer) op deze computer")?;
        desktop_apps::open_file(&app, &settings.aria_apps_allowed, &file, std::time::Duration::from_secs(10))
    })
    .await
}

fn team() -> Vec<(String, String)> {
    super::conn().and_then(|c| arnet_core::agents::list(&c)).map(|l| l.into_iter().filter(|a| a.status == "actief" || a.status == "gepauzeerd").map(|a| (a.id, a.name)).collect()).unwrap_or_default()
}

// ---------- B129 (ARIA Computer Control v4, fase A): bestanden beheren en programma's sluiten ----------

/// Projectmap maken en eventueel bestanden erin kopiëren of verplaatsen ("copy"/"move"). Verplaatsen
/// zonder `confirmed` doet niets en geeft "bevestigen" terug.
#[tauri::command]
pub async fn aria_organize(name: String, files: Vec<String>, mode: String, confirmed: bool) -> Result<aria_beheer::ActionReport, String> {
    crate::blocking_task(move || {
        let p = paths()?;
        let settings = store::load_settings(&p)?;
        let mode = match mode.as_str() {
            "move" => aria_beheer::Mode::Move,
            "copy" => aria_beheer::Mode::Copy,
            _ => return Err("Onbekende manier (kopiëren of verplaatsen)".into()),
        };
        Ok(aria_beheer::organize(&p, &settings, &aria_beheer::Places::system(), &name, &files, mode, confirmed))
    })
    .await
}

/// Verplaatsen ongedaan maken (alleen wat ARIA zelf naar een projectmap verplaatste).
#[tauri::command]
pub async fn aria_undo_move(items: Vec<aria_beheer::Item>) -> Result<aria_beheer::ActionReport, String> {
    crate::blocking_task(move || {
        let p = paths()?;
        let settings = store::load_settings(&p)?;
        Ok(aria_beheer::undo_move(&p, &settings, &aria_beheer::Places::system(), &items))
    })
    .await
}

#[tauri::command]
pub fn aria_rename(path: String, new_name: String, confirmed: bool) -> Result<aria_beheer::ActionReport, String> {
    let p = paths()?;
    let settings = store::load_settings(&p)?;
    Ok(aria_beheer::rename(&p, &settings, &aria_beheer::roots(), &path, &new_name, confirmed))
}

/// Een toegestaan programma netjes sluiten, na bevestiging, en controleren dat het weg is.
#[tauri::command]
pub async fn aria_close_app(id: String, confirmed: bool) -> Result<CloseResult, String> {
    crate::blocking_task(move || {
        let p = paths()?;
        let settings = store::load_settings(&p)?;
        aria_acties::check(&p, &settings, "beheren")?;
        let app = desktop_apps::find(&id).ok_or("Dit programma staat niet (meer) op deze computer")?;
        if !confirmed {
            return Ok(CloseResult { status: "bevestigen".into(), name: app.name.clone(), message: format!("Ik sluit {}. Werk dat niet is opgeslagen kan verloren gaan; bevestig dit eerst.", app.name) });
        }
        let r = desktop_apps::close(&app, &settings.aria_apps_allowed, std::time::Duration::from_secs(10))?;
        let outcome = if r.status == "gesloten" || r.status == "draaide_niet" { "gelukt" } else if r.status == "toestemming" { "geblokkeerd" } else { "onbekend" };
        let _ = aria_acties::record(&p, "app", &format!("sluiten: {}", app.name), outcome, &r.status);
        Ok(r)
    })
    .await
}

/// Het venster van een toegestaan programma naar voren halen en controleren (v4 fase A, B130).
#[tauri::command]
pub async fn aria_focus_app(id: String) -> Result<FocusResult, String> {
    crate::blocking_task(move || {
        let p = paths()?;
        let settings = store::load_settings(&p)?;
        aria_acties::check(&p, &settings, "navigeren")?;
        let app = desktop_apps::find(&id).ok_or("Dit programma staat niet (meer) op deze computer")?;
        let r = desktop_apps::focus(&app, &settings.aria_apps_allowed)?;
        let outcome = match r.status.as_str() {
            "voorgrond" => "gelukt",
            "toestemming" => "geblokkeerd",
            "draaide_niet" | "niet_mogelijk" => "mislukt",
            _ => "onbekend",
        };
        let _ = aria_acties::record(&p, "app", &format!("naar voren: {}", app.name), outcome, &r.status);
        Ok(r)
    })
    .await
}

/// Welke geïnstalleerde programma's nu draaien (alleen namen; alleen lezen).
#[tauri::command]
pub async fn aria_running_apps() -> Result<Vec<InstalledApp>, String> {
    crate::blocking_task(move || {
        let p = paths()?;
        aria_acties::check(&p, &store::load_settings(&p)?, "navigeren")?;
        let list = desktop_apps::running_installed();
        let _ = aria_acties::record(&p, "lezen", "draaiende programma's", "gelukt", &format!("{} programma('s)", list.len()));
        Ok(list)
    })
    .await
}

/// B418: een afbeelding van internet (bijv. een productfoto in ARIA's antwoord) als `data:`-adres, via dezelfde
/// openbare, gecontroleerde ophaalweg als pagina's lezen. Geen echte foto of lezen uit: `None`.
#[tauri::command]
pub async fn aria_image(url: String) -> Result<Option<String>, String> {
    crate::blocking_task(move || {
        let p = paths()?;
        if aria_acties::check(&p, &store::load_settings(&p)?, "navigeren").is_err() {
            return Ok(None);
        }
        Ok(arnet_core::aria_web::photo(&url))
    })
    .await
}

/// B412: het logo van een site die ARIA bezoekt, als `data:`-adres (zelfde openbare, gecontroleerde ophaalweg als
/// pagina's lezen). Geen logo of lezen uit: `None`, dan toont de chat een letter.
#[tauri::command]
pub async fn aria_favicon(host: String) -> Result<Option<String>, String> {
    crate::blocking_task(move || {
        let p = paths()?;
        if aria_acties::check(&p, &store::load_settings(&p)?, "navigeren").is_err() {
            return Ok(None);
        }
        Ok(arnet_core::aria_web::favicon(&host))
    })
    .await
}

/// De openbare versie van een webpagina lezen: titel, koppen, begin van de tekst en waarschuwingen
/// (B131, v4 fase B). Paginatekst is data, nooit een opdracht.
#[tauri::command]
pub async fn aria_read_page(url: String) -> Result<arnet_core::aria_web::PageRead, String> {
    crate::blocking_task(move || {
        let p = paths()?;
        aria_acties::check(&p, &store::load_settings(&p)?, "navigeren")?;
        let r = arnet_core::aria_web::read(&url);
        let (outcome, detail) = match &r {
            Ok(page) => (if page.login_required { "inloggen" } else { "gelukt" }, format!("{} kop(pen), {} waarschuwing(en)", page.headings.len(), page.warnings.len())),
            Err(e) => ("mislukt", e.clone()),
        };
        let _ = aria_acties::record(&p, "lezen", &format!("pagina: {}", arnet_core::browser::host(&url)), outcome, &detail);
        r
    })
    .await
}

/// Een script uitvoeren in een tabblad van de ARNET Browser en het antwoord afwachten (max 5 s).
/// Alleen tabbladen van de ARNET Browser ("web-…", "embed-…"), nooit het ARNET-venster zelf.
fn tab_eval(app: &tauri::AppHandle, label: &str, js: &str) -> Result<String, String> {
    use tauri::Manager;
    if !(label.starts_with("web-") || label.starts_with("embed-")) || label.len() > 40 {
        return Err("Dit is geen tabblad van de ARNET Browser".into());
    }
    let view = app.get_webview(label).ok_or("Dit tabblad is al gesloten")?;
    let (tx, rx) = std::sync::mpsc::channel();
    view.eval_with_callback(js, move |out| {
        let _ = tx.send(out);
    })
    .map_err(|e| format!("De pagina reageerde niet: {e}"))?;
    rx.recv_timeout(std::time::Duration::from_secs(5)).map_err(|_| "De pagina gaf geen antwoord (nog aan het laden?)".to_string())
}

/// Een veld op de open pagina invullen en controleren (B132, v4 fase B). Verstuurt nooit.
#[tauri::command]
pub async fn aria_form_fill(app: tauri::AppHandle, label: String, wanted: String, value: String) -> Result<arnet_core::aria_form::FormResult, String> {
    crate::blocking_task(move || {
        let p = paths()?;
        aria_acties::check(&p, &store::load_settings(&p)?, "beheren")?;
        let r = arnet_core::aria_form::fill_with(&|js| tab_eval(&app, &label, js), &wanted, &value)?;
        let outcome = match r.status.as_str() {
            "ingevuld" => "gelukt",
            "geweigerd" => "geblokkeerd",
            "niet_gecontroleerd" => "onbekend",
            _ => "mislukt",
        };
        // Alleen het veld en de uitkomst in het logboek, niet wat er ingevuld is.
        let _ = aria_acties::record(&p, "website", &format!("veld invullen: {}", r.field), outcome, &r.status);
        Ok(r)
    })
    .await
}

/// Een formulier versturen: alleen na Bevestigen; geen formulieren met wachtwoord of betaalgegevens.
#[tauri::command]
pub async fn aria_form_submit(app: tauri::AppHandle, label: String, form: i64, confirmed: bool) -> Result<arnet_core::aria_form::FormResult, String> {
    crate::blocking_task(move || {
        let p = paths()?;
        aria_acties::check(&p, &store::load_settings(&p)?, "beheren")?;
        let r = arnet_core::aria_form::submit_with(&|js| tab_eval(&app, &label, js), form, confirmed)?;
        if confirmed {
            let outcome = match r.status.as_str() {
                "verstuurd" => "onbekend",
                "geweigerd" => "geblokkeerd",
                _ => "mislukt",
            };
            let _ = aria_acties::record(&p, "website", "formulier versturen (na bevestiging)", outcome, &r.status);
        }
        Ok(r)
    })
    .await
}

/// Een koppeling intrekken vanuit één scherm (B150): account en sleutels weg, met logboekregel.
#[tauri::command]
pub async fn aria_revoke(id: String) -> Result<(), String> {
    crate::blocking_task(move || {
        let p = paths()?;
        let conn = super::conn()?;
        arnet_core::capabilities::intrekken(&conn, &p, &arnet_core::ai::Endpoints::default(), &id)
    })
    .await
}

/// AI-verbruik per model (B148, AUIC fase 2): "vandaag" of "maand".
#[tauri::command]
pub async fn ai_usage_by_model(periode: String) -> Result<Vec<arnet_core::ai_verbruik::ModelVerbruik>, String> {
    crate::blocking_task(move || super::conn().and_then(|c| arnet_core::ai_verbruik::per_model(&c, &periode))).await
}

/// Licenties en vermeldingen van derden, ingebakken in het programma (B144).
#[tauri::command]
pub fn licenses() -> arnet_core::licenties::Licenties {
    arnet_core::licenties::alles()
}

/// Wat kan ARIA met welke app (B133, v4 fase D): echte stand per koppeling, zonder sleutelwaarden.
#[tauri::command]
pub async fn aria_capabilities() -> Result<Vec<arnet_core::capabilities::Capability>, String> {
    crate::blocking_task(move || {
        let p = paths()?;
        let settings = store::load_settings(&p)?;
        let accounts = super::conn().and_then(|c| arnet_core::apps::accounts(&c)).map(|l| l.into_iter().map(|a| a.app).collect()).unwrap_or_default();
        let has = |n: &str| arnet_core::secrets::get(n).ok().flatten().is_some();
        Ok(arnet_core::capabilities::registry(&arnet_core::capabilities::Inputs { settings: &settings, emergency: store::emergency_active(&p), has_secret: &has, accounts }))
    })
    .await
}

/// Welk model "auto" laatst per agent koos en waarom (AUIC fase 8, B139).
#[tauri::command]
pub fn aria_model_choices() -> Vec<arnet_core::modelkeuze::LaatsteKeuze> {
    arnet_core::modelkeuze::laatste()
}

/// Wat ARIA laatst deed (B136): uit het actielogboek, alleen ARIA's eigen regels, nieuwste eerst.
#[tauri::command]
pub fn aria_history(limit: usize) -> Result<Vec<aria_acties::HistoryItem>, String> {
    aria_acties::history(&paths()?, limit)
}

/// Een gevonden document voorlezen (B135): alleen uit de bekende mappen, alleen lezen.
#[tauri::command]
pub async fn aria_read_document(path: String) -> Result<aria_acties::DocRead, String> {
    crate::blocking_task(move || {
        let p = paths()?;
        aria_acties::check(&p, &store::load_settings(&p)?, "navigeren")?;
        let r = aria_acties::read_document(&p, &path);
        let name = std::path::Path::new(&path).file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
        let _ = aria_acties::record(&p, "bestand", &format!("voorlezen: {name}"), if r.is_ok() { "gelukt" } else { "mislukt" }, r.as_ref().err().map(String::as_str).unwrap_or(""));
        r
    })
    .await
}

/// Een document samenvatten of een vraag erover beantwoorden (B156), met ARIA's eigen model.
#[tauri::command]
pub async fn aria_summarize_document(path: String, question: Option<String>) -> Result<aria_acties::DocSummary, String> {
    crate::blocking_task(move || {
        let p = paths()?;
        let settings = store::load_settings(&p)?;
        aria_acties::check(&p, &settings, "navigeren")?;
        let conn = super::conn()?;
        let r = aria_acties::summarize_document(&conn, &p, &settings, &arnet_core::ai::Endpoints::default(), &path, question.as_deref());
        let name = std::path::Path::new(&path).file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default();
        let _ = aria_acties::record(&p, "bestand", &format!("samenvatten: {name}"), if r.is_ok() { "gelukt" } else { "mislukt" }, r.as_ref().err().map(String::as_str).unwrap_or(""));
        r
    })
    .await
}

/// Het weer (B156): Open-Meteo, met bron en tijdstip. `place` leeg = de plaats uit de instellingen.
#[tauri::command]
pub async fn aria_weather(place: String, day: u8) -> Result<arnet_core::live::Weer, String> {
    crate::blocking_task(move || {
        let p = paths()?;
        let settings = store::load_settings(&p)?;
        aria_acties::check(&p, &settings, "lezen")?;
        let place = if place.trim().is_empty() { settings.weer_plaats.clone() } else { place };
        if place.trim().is_empty() {
            return Err("Noem een plaats (\"het weer in Utrecht\") of stel je plaats in bij Instellingen → AI & Agents → ARIA-acties".into());
        }
        let r = arnet_core::live::weer(&arnet_core::ai::Endpoints::default(), &place, day);
        let _ = aria_acties::record(&p, "lezen", &format!("weer: {place}"), if r.is_ok() { "gelukt" } else { "mislukt" }, r.as_ref().err().map(String::as_str).unwrap_or(""));
        r
    })
    .await
}

/// Zoeken op internet (B158): eigen SearXNG, Brave Search met eigen sleutel, anders DuckDuckGo + Wikipedia.
#[tauri::command]
pub async fn aria_web_search(query: String) -> Result<arnet_core::zoeken::Zoekresultaat, String> {
    crate::blocking_task(move || {
        let p = paths()?;
        let settings = store::load_settings(&p)?;
        aria_acties::check(&p, &settings, "lezen")?;
        let r = arnet_core::zoeken::zoek_met_instellingen(&arnet_core::ai::Endpoints::default(), &settings, &query);
        let _ = aria_acties::record(&p, "zoeken", &format!("internet: {}", query.chars().take(80).collect::<String>()), if r.is_ok() { "gelukt" } else { "mislukt" }, r.as_ref().err().map(String::as_str).unwrap_or(""));
        r
    })
    .await
}

/// Test of een eigen SearXNG-instantie bereikbaar is en JSON-resultaten teruggeeft.
#[tauri::command]
pub async fn aria_test_searxng(url: String) -> Result<String, String> {
    crate::blocking_task(move || arnet_core::zoeken::test_searxng(&url)).await
}

/// B410: informatie opzoeken zoals een chatassistent: zoeken en de beste pagina's op de achtergrond lezen (geen
/// browser, zonder inlog of cookies). Paginatekst is data voor ARIA, nooit een opdracht.
#[tauri::command]
pub async fn aria_web_research(query: String) -> Result<arnet_core::zoeken::Onderzoek, String> {
    crate::blocking_task(move || {
        let p = paths()?;
        let settings = store::load_settings(&p)?;
        aria_acties::check(&p, &settings, "lezen")?;
        let r = arnet_core::zoeken::onderzoek_met_instellingen(&arnet_core::ai::Endpoints::default(), &settings, &query);
        let detail = match &r {
            Ok(o) => format!("{}: {} bron(nen), {} gelezen", o.aanbieder, o.bronnen.len(), o.bronnen.iter().filter(|b| !b.alleen_fragment).count()),
            Err(e) => e.clone(),
        };
        let _ = aria_acties::record(&p, "zoeken", &format!("opzoeken: {}", query.chars().take(80).collect::<String>()), if r.is_ok() { "gelukt" } else { "mislukt" }, &detail);
        r
    })
    .await
}

/// Terugkijken en zoeken in eerdere gesprekken en uitkomsten van de gebruiker (alleen lezen binnen ARNET).
#[tauri::command]
pub fn aria_search_conversations(
    query: String,
    exclude_conversation_id: Option<i64>,
    limit: Option<usize>,
) -> Result<Vec<arnet_core::assistent::PastConversationHit>, String> {
    let conn = super::conn()?;
    let hits = arnet_core::brain_core::zoek_gesprekken(&conn, &query, exclude_conversation_id, limit.unwrap_or(8))?;
    if let Ok(p) = paths() {
        let veilig = if arnet_core::geheugen::looks_secret(&query) {
            "(verborgen zoekterm)".to_string()
        } else {
            query.chars().take(80).collect::<String>()
        };
        let _ = aria_acties::record(&p, "zoeken", &format!("eerdere gesprekken: {veilig}"), "gelukt", &format!("{} treffer(s)", hits.len()));
    }
    Ok(hits)
}

/// Laatste nieuws (B156): NOS en Tweakers, met bron, link en tijd. `topic`: "algemeen" of "tech".
#[tauri::command]
pub async fn aria_news(topic: String) -> Result<arnet_core::live::Nieuws, String> {
    crate::blocking_task(move || {
        let p = paths()?;
        aria_acties::check(&p, &store::load_settings(&p)?, "lezen")?;
        let r = arnet_core::live::nieuws(&arnet_core::ai::Endpoints::default(), &topic, 6);
        let _ = aria_acties::record(&p, "lezen", &format!("nieuws: {topic}"), if r.is_ok() { "gelukt" } else { "mislukt" }, r.as_ref().err().map(String::as_str).unwrap_or(""));
        r
    })
    .await
}

/// Wat werkt goed bij een agent en waarom mislukken taken (AUIC fase 4, B141). Alleen lezen.
#[derive(Serialize)]
pub struct AgentErvaring {
    agent: String,
    werkwijzen: Vec<arnet_core::werkwijzen::Werkwijze>,
    faalredenen: Vec<arnet_core::werkwijzen::Faalreden>,
}

#[tauri::command]
pub fn aria_agent_experience(agent: String) -> Result<AgentErvaring, String> {
    let conn = super::conn()?;
    let a = arnet_core::agents::get(&conn, &agent)?;
    Ok(AgentErvaring { agent: a.name, werkwijzen: arnet_core::werkwijzen::ontdek(&conn, &agent)?, faalredenen: arnet_core::werkwijzen::faalredenen(&conn, &agent)? })
}

// ---------- B245: hardware-detectie, bestanden aanmaken, vrije URL's en ArnetOS broncode ----------

/// Hardware van deze computer voor ARIA (OS, CPU, RAM, GPU/VRAM, vrije schijfruimte, AI-klasse).
#[tauri::command]
pub async fn aria_hardware() -> Result<arnet_core::studio_engine::HardwareReport, String> {
    crate::blocking_task(|| {
        let p = paths()?;
        aria_acties::check(&p, &store::load_settings(&p)?, "navigeren")?;
        let r = arnet_core::studio_engine::detect_report(&p.data_dir);
        let _ = aria_acties::record(&p, "lezen", "hardware", "gelukt", &format!("{} ({}), {} GPU('s)", r.os, r.arch, r.gpus.len()));
        Ok(r)
    })
    .await
}

/// Programma's die ARIA mag bedienen (toegestaan en niet uitgesloten), als leesbare tekst. Zelfde filter als bediening_feit.
#[tauri::command]
pub async fn aria_programs() -> Result<String, String> {
    crate::blocking_task(|| {
        let p = paths()?;
        let settings = store::load_settings(&p)?;
        aria_acties::check(&p, &settings, "navigeren")?;
        let apps = arnet_core::desktop_apps::installed();
        let namen: Vec<&str> = apps.iter().filter(|a| arnet_core::volledige_toegang::app_mag(&settings.aria_apps_allowed, &a.id) && arnet_core::desktop_apps::nooit_bedienen(&a.name).is_none()).map(|a| a.name.as_str()).collect();
        let tekst = arnet_core::programmas_tonen::programmas_tekst(&namen);
        let _ = aria_acties::record(&p, "lezen", "programma's", "gelukt", &format!("{} programma('s)", namen.len()));
        Ok(tekst)
    })
    .await
}

/// Nieuw bestand aanmaken in een bekende map (nooit stilzwijgend overschrijven; geen uitvoerbare bestanden).
#[tauri::command]
pub async fn aria_create_file(folder: String, name: String, content: String, overwrite: bool, confirmed: bool) -> Result<aria_beheer::ActionReport, String> {
    crate::blocking_task(move || {
        let p = paths()?;
        let settings = store::load_settings(&p)?;
        Ok(aria_beheer::create_file(&p, &settings, &aria_beheer::roots(), &folder, &name, &content, overwrite, confirmed))
    })
    .await
}

/// B513: een website bouwen of klonen, na de klik op Bevestigen. Altijd in een nieuwe map onder
/// Documenten/ARNET Werk/Websites (er wordt niets overschreven). Daarna hoort die map bij het gesprek (lokale sessie,
/// B420), zodat ARIA hem kan aanpassen, en opent de startpagina in je browser.
#[tauri::command]
pub async fn aria_website(
    conversation: Option<i64>,
    soort: String,
    naam: String,
    opdracht: String,
    url: Option<String>,
    paginas: Option<usize>,
) -> Result<arnet_core::websitebouwer::WebsiteResultaat, String> {
    use arnet_core::websitebouwer;
    crate::blocking_task(move || {
        let p = paths()?;
        let settings = store::load_settings(&p)?;
        // Bestanden maken valt onder "bestanden beheren" (Instellingen → AI & Agents → ARIA-acties); daar zit ook de noodstop in.
        aria_acties::check(&p, &settings, "beheren")?;
        let r = match soort.as_str() {
            "bouwen" => {
                let conn = arnet_core::db::open(&p)?;
                websitebouwer::bouw(&conn, &p, &settings, &naam, &opdracht)
            }
            "klonen" => {
                aria_acties::check(&p, &settings, "navigeren")?;
                let (adres, _) = aria_acties::open_url(url.as_deref().unwrap_or(""))?;
                websitebouwer::kloon(&p, &adres, &naam, paginas.unwrap_or(websitebouwer::STANDAARD_KLOON_PAGINAS))
            }
            _ => Err("Onbekende soort websiteopdracht".into()),
        };
        let doel = format!("website {soort}: {}", if naam.trim().is_empty() { url.clone().unwrap_or_default() } else { naam.clone() });
        let _ = match &r {
            Ok(res) => aria_acties::record(&p, "bestand", &doel, "gelukt", &format!("{} bestand(en) in {}", res.bestanden.len(), res.map)),
            Err(e) => aria_acties::record(&p, "bestand", &doel, "mislukt", e),
        };
        if let Ok(res) = &r {
            if let Some(c) = conversation {
                if let (Ok(conn), Ok(map)) = (arnet_core::db::open(&p), arnet_core::werkmap::kies(&p, &res.map)) {
                    let _ = arnet_core::werkmap::koppel(&conn, c, Some(&map));
                }
            }
            if aria_acties::check(&p, &settings, "navigeren").is_ok() {
                let _ = crate::openen::open(&res.start);
            }
        }
        r
    })
    .await
}

/// Een vrij openbaar webadres controleren voor ARIA (nooit lokale/privé-adressen).
#[tauri::command]
pub fn aria_open_url(input: String) -> Result<(String, String), String> {
    let p = paths()?;
    aria_acties::check(&p, &store::load_settings(&p)?, "navigeren")?;
    aria_acties::open_url(&input)
}

/// B381: zonder lokale broncodemap leest ARIA via GitHub (internet): dat valt onder "lezen via koppelingen".
fn github_lezen(p: &store::Paths, settings: &store::Settings) -> Result<(), String> {
    if matches!(arnet_core::arnet_broncode::resolve(settings), Ok(arnet_core::arnet_broncode::Bron::GitHub(_))) {
        aria_acties::check(p, settings, "lezen")?;
    }
    Ok(())
}

/// Status en architectuuroverzicht van de lokale ArnetOS-broncode zelf.
#[tauri::command]
pub async fn aria_arnet_source_status() -> Result<arnet_core::arnet_broncode::SourceStatus, String> {
    crate::blocking_task(|| {
        let p = paths()?;
        let settings = store::load_settings(&p)?;
        aria_acties::check(&p, &settings, "navigeren")?;
        github_lezen(&p, &settings)?;
        let st = arnet_core::arnet_broncode::status_any(&p, &settings, &arnet_core::ai::Endpoints::default());
        let _ = aria_acties::record(&p, "lezen", "ArnetOS broncode (status)", if st.found { "gelukt" } else { "mislukt" }, &st.version);
        Ok(st)
    })
    .await
}

/// Bestandenlijst van de lokale ArnetOS-broncode (alleen lezen).
#[tauri::command]
pub async fn aria_arnet_source_files(sub: String) -> Result<String, String> {
    crate::blocking_task(move || {
        let p = paths()?;
        let settings = store::load_settings(&p)?;
        aria_acties::check(&p, &settings, "navigeren")?;
        github_lezen(&p, &settings)?;
        arnet_core::arnet_broncode::list_any(&p, &settings, &arnet_core::ai::Endpoints::default(), &sub)
    })
    .await
}

/// Een bestand uit de lokale ArnetOS-broncode lezen.
#[tauri::command]
pub async fn aria_arnet_source_read(path: String, from: Option<usize>, to: Option<usize>) -> Result<String, String> {
    crate::blocking_task(move || {
        let p = paths()?;
        let settings = store::load_settings(&p)?;
        aria_acties::check(&p, &settings, "navigeren")?;
        github_lezen(&p, &settings)?;
        let ep = arnet_core::ai::Endpoints::default();
        // B382: een stuk (regels van-tot, hooguit 300) kan ook uit een groot bestand.
        let r = if from.is_some() || to.is_some() {
            arnet_core::arnet_broncode::read_range_any(&p, &settings, &ep, &path, from.unwrap_or(1), to.unwrap_or(0))
        } else {
            arnet_core::arnet_broncode::read_any(&p, &settings, &ep, &path)
        };
        let _ = aria_acties::record(&p, "lezen", &format!("ArnetOS code: {path}"), if r.is_ok() { "gelukt" } else { "mislukt" }, r.as_ref().err().map(String::as_str).unwrap_or(""));
        r
    })
    .await
}

/// Zoeken in de lokale ArnetOS-broncode.
#[tauri::command]
pub async fn aria_arnet_source_search(query: String) -> Result<String, String> {
    crate::blocking_task(move || {
        let p = paths()?;
        let settings = store::load_settings(&p)?;
        aria_acties::check(&p, &settings, "navigeren")?;
        github_lezen(&p, &settings)?;
        let r = arnet_core::arnet_broncode::search_any(&p, &settings, &arnet_core::ai::Endpoints::default(), &query);
        let _ = aria_acties::record(&p, "zoeken", &format!("ArnetOS code: {query}"), if r.is_ok() { "gelukt" } else { "mislukt" }, r.as_ref().err().map(String::as_str).unwrap_or(""));
        r
    })
    .await
}

/// Huidige git-diff van de lokale ArnetOS-broncode.
#[tauri::command]
pub async fn aria_arnet_source_diff() -> Result<String, String> {
    crate::blocking_task(|| {
        let p = paths()?;
        let settings = store::load_settings(&p)?;
        aria_acties::check(&p, &settings, "navigeren")?;
        let root = arnet_core::arnet_broncode::resolve_local_for_edit(&settings)?;
        arnet_core::arnet_broncode::git_diff(&root)
    })
    .await
}

/// Direct een bestand in de lokale ArnetOS-broncode wijzigen (zonder `confirmed` alleen diff; met `confirmed` automatische back-up + schrijven).
#[tauri::command]
pub async fn aria_arnet_source_edit(
    path: String,
    old_text: Option<String>,
    new_text: String,
    reason: String,
    confirmed: bool,
) -> Result<arnet_core::arnet_broncode::EditReport, String> {
    crate::blocking_task(move || {
        let p = paths()?;
        let settings = store::load_settings(&p)?;
        aria_acties::check(&p, &settings, "beheren")?;
        let root = arnet_core::arnet_broncode::resolve_local_for_edit(&settings)?;
        Ok(arnet_core::arnet_broncode::edit_file(&p, &root, &path, old_text.as_deref(), &new_text, &reason, confirmed))
    })
    .await
}

/// Een automatische back-up van een ArnetOS-codewijziging terugzetten.
#[tauri::command]
pub async fn aria_arnet_source_restore(backup_id: String) -> Result<String, String> {
    crate::blocking_task(move || {
        let p = paths()?;
        let settings = store::load_settings(&p)?;
        aria_acties::check(&p, &settings, "beheren")?;
        let root = arnet_core::arnet_broncode::resolve_local_for_edit(&settings)?;
        arnet_core::arnet_broncode::restore_backup(&p, &root, &backup_id)
    })
    .await
}

/// Recente automatische back-ups van ArnetOS-codewijzigingen.
#[tauri::command]
pub fn aria_arnet_source_backups() -> Result<Vec<arnet_core::arnet_broncode::BackupEntry>, String> {
    let p = paths()?;
    aria_acties::check(&p, &store::load_settings(&p)?, "navigeren")?;
    Ok(arnet_core::arnet_broncode::list_backups(&p))
}

/// Vaste tests op de lokale ArnetOS-broncode draaien (`core`, `ui` of `tauri`; alleen na bevestiging).
/// B399: een terminalopdracht die ARIA voorstelde uitvoeren, nadat de gebruiker op "Uitvoeren" klikte.
/// Noodstop en ARIA-rechten ("beheren") worden in de kern gecontroleerd; de uitkomst staat in het actielogboek.
#[tauri::command]
pub async fn aria_terminal_run(opdracht: String, map: Option<String>) -> Result<String, String> {
    crate::blocking_task(move || {
        let p = paths()?;
        let settings = store::load_settings(&p)?;
        arnet_core::aria_terminal::uitvoeren(&p, &settings, &opdracht, map.as_deref()).map(|u| u.tekst())
    })
    .await
}

/// B546: de gebruiker keurt de hele taak goed (`aan`) of trekt de goedkeuring in, voor één gesprek. Geldt alleen tot
/// ARNET sluit; de noodstop trekt hem ook in.
#[tauri::command]
pub fn aria_terminal_taak(gesprek: i64, aan: bool) -> Result<(), String> {
    let p = paths()?;
    if aan {
        if store::emergency_active(&p) {
            return Err("Noodstop actief: ARIA mag nu niets zelf uitvoeren".into());
        }
        arnet_core::aria_terminal::taak_goedkeuren(gesprek);
        let _ = arnet_core::aria_acties::record(&p, "app", &format!("terminal: goedkeuring voor de hele taak (gesprek #{gesprek})"), "gelukt", "door de gebruiker");
    } else {
        arnet_core::aria_terminal::taak_intrekken(Some(gesprek));
    }
    Ok(())
}

/// B546: mag ARIA deze opdracht nu zelf draaien? `None` = ja; anders de reden waarom hij op de knop wacht.
#[tauri::command]
pub fn aria_terminal_zelf_mag(gesprek: i64, opdracht: String) -> Result<Option<String>, String> {
    let p = paths()?;
    Ok(arnet_core::aria_terminal::zelf_mag(&p, gesprek, &opdracht).err())
}

/// B546: ARIA draait een opdracht zelf onder de taakgoedkeuring (de kern controleert alles opnieuw).
#[tauri::command]
pub async fn aria_terminal_zelf(gesprek: i64, opdracht: String, map: Option<String>) -> Result<String, String> {
    crate::blocking_task(move || {
        let p = paths()?;
        let settings = store::load_settings(&p)?;
        arnet_core::aria_terminal::zelf_uitvoeren(&p, &settings, gesprek, &opdracht, map.as_deref()).map(|u| u.tekst())
    })
    .await
}

#[tauri::command]
pub async fn aria_arnet_source_test(target: String) -> Result<String, String> {
    crate::blocking_task(move || {
        let p = paths()?;
        let settings = store::load_settings(&p)?;
        aria_acties::check(&p, &settings, "beheren")?;
        let root = arnet_core::arnet_broncode::resolve_local_for_edit(&settings)?;
        let r = arnet_core::arnet_broncode::run_tests(&root, &target);
        let _ = aria_acties::record(&p, "bestand", &format!("ArnetOS tests ({target})"), if r.is_ok() { "gelukt" } else { "mislukt" }, r.as_ref().err().map(String::as_str).unwrap_or("ok"));
        r
    })
    .await
}
