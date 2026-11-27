//! Tauri-commando's voor AI Connect (B72): Ollama-beheer en de kostenmodus. Alleen doorgeven aan
//! de kern (arnet-core/ollama_beheer.rs); downloaden loopt op de achtergrond met voortgang.

use super::{blocking, paths};
use arnet_core::ollama_beheer::{self as ob, Benchmark, Billing, EigenModel, Recommendation, Status};
use arnet_core::studio_engine::{self, Hardware};
use arnet_core::{db, store};
use serde::Serialize;
use std::collections::BTreeMap;
use std::sync::{Mutex, OnceLock};

#[derive(Clone, Serialize)]
pub struct PullProgress {
    name: String,
    status: String,
    completed: u64,
    total: u64,
    done: bool,
    error: Option<String>,
}

fn pulls() -> &'static Mutex<BTreeMap<String, PullProgress>> {
    static P: OnceLock<Mutex<BTreeMap<String, PullProgress>>> = OnceLock::new();
    P.get_or_init(|| Mutex::new(BTreeMap::new()))
}

#[derive(Serialize)]
pub struct AiConnectOverview {
    billing: Billing,
    ollama: Status,
    hardware: Hardware,
    recommendations: Vec<Recommendation>,
    /// B253: wat je van de snelheid mag verwachten zonder videokaart (leeg = niets te melden).
    speed_note: Option<String>,
    /// B341: ARNET's eigen model (proefversie), toe te voegen uit een bestand.
    dunky: EigenModel,
}

#[tauri::command]
pub async fn aiconnect_overview() -> Result<AiConnectOverview, String> {
    let p = paths()?;
    let settings = store::load_settings(&p)?;
    blocking(move || {
        let billing = ob::billing(&db::open(&p)?, &settings)?;
        let ollama = ob::status(&settings.ollama_url);
        let hardware = studio_engine::detect(&p.data_dir);
        let names: Vec<String> = ollama.models.iter().map(|m| m.name.clone()).collect();
        let recommendations = ob::recommend(&hardware, &names);
        let speed_note = ob::speed_note(&hardware);
        Ok(AiConnectOverview { billing, ollama, hardware, recommendations, speed_note, dunky: ob::DUNKY })
    })
    .await
}

/// Always finish the progress entry in the worker, including when Ollama panics.
/// Otherwise a panic leaves done=false and every retry of that model is rejected.
fn run_ollama_pull(
    state: &Mutex<BTreeMap<String, PullProgress>>,
    name: &str,
    work: impl FnOnce(&mut dyn FnMut(&str, u64, u64)) -> Result<(), String>,
) {
    struct Finish<'a> {
        state: &'a Mutex<BTreeMap<String, PullProgress>>,
        name: &'a str,
        error: Option<String>,
    }
    impl Drop for Finish<'_> {
        fn drop(&mut self) {
            if let Ok(mut map) = self.state.lock() {
                if let Some(progress) = map.get_mut(self.name) {
                    progress.done = true;
                    progress.error = if std::thread::panicking() {
                        Some("Ollama-modeldownload onverwacht afgebroken".into())
                    } else {
                        self.error.take()
                    };
                }
            }
        }
    }

    let mut finish = Finish { state, name, error: None };
    let mut report = |status: &str, completed: u64, total: u64| {
        if let Ok(mut map) = state.lock() {
            if let Some(progress) = map.get_mut(name) {
                progress.status = status.to_string();
                if total > 0 {
                    progress.completed = completed;
                    progress.total = total;
                }
            }
        }
    };
    finish.error = work(&mut report).err();
}

/// Reserve a model slot and recover it if the operating system cannot start the worker.
/// A failed thread spawn must not leave the model permanently marked as downloading.
fn start_ollama_pull(
    state: &Mutex<BTreeMap<String, PullProgress>>,
    name: &str,
    spawn: impl FnOnce() -> std::io::Result<()>,
) -> Result<(), String> {
    {
        let mut map = state.lock().map_err(|e| e.to_string())?;
        if map.get(name).is_some_and(|progress| !progress.done) {
            return Err(format!("{name} wordt al gedownload"));
        }
        map.insert(
            name.to_string(),
            PullProgress {
                name: name.to_string(),
                status: "starten".into(),
                completed: 0,
                total: 0,
                done: false,
                error: None,
            },
        );
    }

    if let Err(err) = spawn() {
        let message = format!("Kon Ollama-modeldownload niet starten: {err}");
        let mut map = state.lock().map_err(|e| e.to_string())?;
        if let Some(progress) = map.get_mut(name) {
            progress.done = true;
            progress.error = Some(message.clone());
        }
        return Err(message);
    }
    Ok(())
}

/// Start een download op de achtergrond; de voortgang via `ollama_pull_progress`.
#[tauri::command]
pub fn ollama_pull(name: String) -> Result<(), String> {
    let name = ob::check_name(&name)?;
    let p = paths()?;
    let url = store::load_settings(&p)?.ollama_url;
    let worker_name = name.clone();
    start_ollama_pull(pulls(), &name, move || {
        std::thread::Builder::new()
            .name("arnet-ollama-pull".into())
            .spawn(move || {
                run_ollama_pull(pulls(), &worker_name, |report| {
                    ob::pull(&p, &url, &worker_name, report)
                });
            })
            .map(|_| ())
    })
}

#[cfg(test)]
mod ollama_pull_cleanup_tests {
    use super::*;

    fn active_pull() -> Mutex<BTreeMap<String, PullProgress>> {
        Mutex::new(BTreeMap::from([(
            "test-model".into(),
            PullProgress {
                name: "test-model".into(),
                status: "starten".into(),
                completed: 0,
                total: 0,
                done: false,
                error: None,
            },
        )]))
    }

    #[test]
    fn failed_pull_finishes_and_retry_clears_error() {
        let state = active_pull();
        run_ollama_pull(&state, "test-model", |report| {
            report("downloading", 3, 10);
            Err("network unavailable".into())
        });
        {
            let map = state.lock().unwrap();
            let progress = &map["test-model"];
            assert!(progress.done);
            assert_eq!(progress.error.as_deref(), Some("network unavailable"));
            assert_eq!(progress.completed, 3);
            assert_eq!(progress.total, 10);
        }

        // Simulate the next explicit user request replacing the completed entry.
        state.lock().unwrap().get_mut("test-model").unwrap().done = false;
        run_ollama_pull(&state, "test-model", |_| Ok(()));
        let map = state.lock().unwrap();
        assert!(map["test-model"].done);
        assert!(map["test-model"].error.is_none());
    }

    #[test]
    fn failed_thread_spawn_releases_slot_for_retry() {
        let state = active_pull();
        state.lock().unwrap().clear();
        let err = start_ollama_pull(&state, "test-model", || {
            Err(std::io::Error::other("worker unavailable"))
        })
        .unwrap_err();
        assert!(err.contains("worker unavailable"));
        {
            let map = state.lock().unwrap();
            let progress = &map["test-model"];
            assert!(progress.done, "failed spawn must not wedge the model slot");
            assert_eq!(progress.error.as_deref(), Some(err.as_str()));
        }
        let mut started = false;
        start_ollama_pull(&state, "test-model", || {
            started = true;
            Ok(())
        })
        .unwrap();
        assert!(started, "retry must be allowed after spawn failure");
        assert!(!state.lock().unwrap()["test-model"].done);
    }

    #[test]
    fn duplicate_pull_does_not_start_second_worker() {
        let state = active_pull();
        let mut started = false;
        let err = start_ollama_pull(&state, "test-model", || {
            started = true;
            Ok(())
        })
        .unwrap_err();
        assert!(err.contains("al gedownload"));
        assert!(!started, "duplicate request must not launch another worker");
        assert!(!state.lock().unwrap()["test-model"].done);
    }

    #[test]
    fn panicking_pull_finishes_instead_of_blocking_retries() {
        let state = active_pull();
        let result = std::panic::catch_unwind(|| {
            run_ollama_pull(&state, "test-model", |_| -> Result<(), String> {
                panic!("simulated Ollama worker panic");
            });
        });
        assert!(result.is_err());
        let map = state.lock().unwrap();
        assert!(map["test-model"].done, "a panicked worker must release its progress entry");
        assert_eq!(
            map["test-model"].error.as_deref(),
            Some("Ollama-modeldownload onverwacht afgebroken")
        );
    }
}

#[tauri::command]
pub fn ollama_pull_progress() -> Result<Vec<PullProgress>, String> {
    Ok(pulls().lock().map_err(|e| e.to_string())?.values().cloned().collect())
}

#[tauri::command]
pub async fn ollama_delete(name: String) -> Result<(), String> {
    let p = paths()?;
    let url = store::load_settings(&p)?.ollama_url;
    blocking(move || ob::delete(&p, &url, &name)).await
}

#[tauri::command]
pub async fn ollama_unload(name: String) -> Result<(), String> {
    let url = store::load_settings(&paths()?)?.ollama_url;
    blocking(move || ob::unload(&url, &name)).await
}

#[tauri::command]
pub async fn ollama_benchmark(name: String) -> Result<Benchmark, String> {
    let p = paths()?;
    let url = store::load_settings(&p)?.ollama_url;
    blocking(move || ob::benchmark(&p, &url, &name)).await
}

/// Opent de officiële downloadpagina van Ollama in de browser.
#[tauri::command]
pub fn ollama_open_download() -> Result<(), String> {
    crate::openen::open(ob::DOWNLOAD_URL).map_err(|_| "De browser kon niet geopend worden".to_string())
}


/// Read-only offline GGUF model inventory. No model execution occurs here.
#[tauri::command]
pub async fn arnet_llm_models() -> Result<Vec<arnet_core::arnet_llm_models::NativeModel>, String> {
    let p = paths()?;
    blocking(move || arnet_core::arnet_llm_models::list(&p)).await
}

/// Explicit user action: desktop picker, source-provided hash and license
/// acknowledgement. No arbitrary caller path is accepted over IPC.
#[tauri::command]
pub async fn arnet_llm_import(
    app: tauri::AppHandle,
    expected_sha256: String,
    license_accepted: bool,
) -> Result<Option<arnet_core::arnet_llm_models::NativeModel>, String> {
    use tauri_plugin_dialog::DialogExt;
    if !license_accepted {
        return Err("Bevestig eerst dat je de modellicentie hebt gelezen".into());
    }
    let p = paths()?;
    blocking(move || {
        let chosen = app.dialog().file()
            .set_title("Selecteer een lokaal GGUF-model voor ARNET LLM")
            .add_filter("GGUF-model", &["gguf"])
            .blocking_pick_file()
            .and_then(|f| f.into_path().ok());
        match chosen {
            Some(path) => arnet_core::arnet_llm_models::import(&p, &path, &expected_sha256, license_accepted)
                .map(Some),
            None => Ok(None),
        }
    }).await
}


/// Uitkomst van Dunky toevoegen (B341).
#[derive(Clone, Serialize)]
pub struct DunkyToegevoegd {
    naam: String,
    /// Staat Dunky nu ingesteld voor de rol "klein" (modelkeuze "auto")?
    rol_klein: bool,
}

/// Dunky toevoegen (B341): de gebruiker kiest het gedownloade bestand; de kern controleert het controlegetal en
/// maakt het model in Ollama. Met `als_klein` wordt Dunky ook het model voor de rol "klein". Geen bestand gekozen
/// = `None`, er verandert niets.
#[tauri::command]
pub async fn dunky_toevoegen(app: tauri::AppHandle, als_klein: bool) -> Result<Option<DunkyToegevoegd>, String> {
    use tauri_plugin_dialog::DialogExt;
    let p = paths()?;
    blocking(move || {
        let Some(pad) = app.dialog().file().set_title("Kies het Dunky-bestand").add_filter("Dunky (GGUF)", &["gguf"]).blocking_pick_file().and_then(|f| f.into_path().ok()) else {
            return Ok(None);
        };
        let mut settings = store::load_settings(&p)?;
        let naam = ob::eigen_model_toevoegen(&p, &settings.ollama_url, &ob::DUNKY, &pad, &mut |_| {})?;
        if als_klein {
            settings.ai_rol_klein = naam.clone();
            store::save_settings(&p, &settings)?;
        }
        Ok(Some(DunkyToegevoegd { naam, rol_klein: als_klein }))
    })
    .await
}

/// Voortgang van de (ene) catalogusdownload van ARNET LLM; de interface vraagt dit elke seconde op.
#[derive(Clone, Default, Serialize)]
pub struct CatalogProgress {
    id: String,
    done: u64,
    total: u64,
    running: bool,
    error: Option<String>,
}

fn catalog_state() -> &'static Mutex<CatalogProgress> {
    static S: OnceLock<Mutex<CatalogProgress>> = OnceLock::new();
    S.get_or_init(|| Mutex::new(CatalogProgress::default()))
}

static CATALOG_CANCEL: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Vaste lijst gratis modellen met "past op deze computer" (P1 stap 4, B76). Downloadt niets.
#[tauri::command]
pub async fn arnet_llm_catalog() -> Result<Vec<arnet_core::arnet_llm_catalog::CatalogEntry>, String> {
    let p = paths()?;
    blocking(move || arnet_core::arnet_llm_catalog::overview(&p)).await
}

/// Reserve the single download slot only after fallible setup succeeds.
/// A failed paths() lookup must not leave the catalog stuck in "running".
fn begin_catalog_download<P>(
    state: &Mutex<CatalogProgress>,
    cancel: &std::sync::atomic::AtomicBool,
    id: String,
    preflight: impl FnOnce() -> Result<P, String>,
) -> Result<P, String> {
    // Reject duplicate requests before doing fallible (potentially slow) setup.
    // Never hold the mutex across preflight: it may perform filesystem work.
    {
        let s = state.lock().map_err(|_| "Downloadstatus niet beschikbaar".to_string())?;
        if s.running {
            return Err("Er loopt al een modeldownload; wacht tot die klaar is of stop hem".into());
        }
    }
    let p = preflight()?;
    // Another request may have reserved the slot while preflight was running.
    let mut s = state.lock().map_err(|_| "Downloadstatus niet beschikbaar".to_string())?;
    if s.running {
        return Err("Er loopt al een modeldownload; wacht tot die klaar is of stop hem".into());
    }
    // Reset cancellation before publishing running=true; a subsequent cancel must win.
    cancel.store(false, std::sync::atomic::Ordering::SeqCst);
    *s = CatalogProgress { id, running: true, ..Default::default() };
    Ok(p)
}

/// Release the single-download slot when the worker itself finishes, even if
/// the async IPC caller has disconnected. A panic must not wedge future downloads.
fn run_catalog_download<T>(
    state: &Mutex<CatalogProgress>,
    work: impl FnOnce() -> Result<T, String>,
) -> Result<T, String> {
    struct WorkerCleanup<'a>(&'a Mutex<CatalogProgress>);
    impl Drop for WorkerCleanup<'_> {
        fn drop(&mut self) {
            if let Ok(mut progress) = self.0.lock() {
                progress.running = false;
                if std::thread::panicking() {
                    progress.error = Some("Modeldownload onverwacht afgebroken".into());
                }
            }
        }
    }
    let _cleanup = WorkerCleanup(state);
    let result = work();
    if let Ok(mut progress) = state.lock() {
        progress.error = result.as_ref().err().cloned();
    }
    result
}

/// Perform both slot reservation and cleanup *inside* the blocking worker.
/// An IPC future cancelled before spawn_blocking is polled must not leave
/// running=true without any worker to release the slot.
fn execute_catalog_download<P, T>(
    state: &Mutex<CatalogProgress>,
    cancel: &std::sync::atomic::AtomicBool,
    id: String,
    preflight: impl FnOnce() -> Result<P, String>,
    work: impl FnOnce(P) -> Result<T, String>,
) -> Result<T, String> {
    let p = begin_catalog_download(state, cancel, id, preflight)?;
    run_catalog_download(state, || work(p))
}

/// Eén model downloaden na een klik met licentiebevestiging. Eén download tegelijk.
#[tauri::command]
pub async fn arnet_llm_catalog_download(id: String, license_accepted: bool) -> Result<arnet_core::arnet_llm_models::NativeModel, String> {
    // No shared state is reserved before the blocking worker actually starts:
    // the caller may disconnect while its async future is still pending.
    blocking(move || {
        execute_catalog_download(catalog_state(), &CATALOG_CANCEL, id.clone(), paths, |p| {
            arnet_core::arnet_llm_catalog::download(&p, &id, license_accepted, &CATALOG_CANCEL, &mut |done, total| {
                if let Ok(mut s) = catalog_state().lock() {
                    s.done = done;
                    s.total = total;
                }
            })
        })
    })
    .await
}

#[tauri::command]
pub fn arnet_llm_catalog_progress() -> Result<CatalogProgress, String> {
    catalog_state().lock().map(|s| s.clone()).map_err(|_| "Downloadstatus niet beschikbaar".into())
}

/// Stopt de lopende download; het deel dat er al is blijft staan, opnieuw starten gaat verder.
#[tauri::command]
pub fn arnet_llm_catalog_cancel() {
    CATALOG_CANCEL.store(true, std::sync::atomic::Ordering::SeqCst);
}

/// Returns validated local runtime state without downloading/executing code.
#[tauri::command]
pub async fn arnet_llm_runtime_status() -> Result<arnet_core::arnet_llm_install::RuntimeInfo, String> {
    let p = paths()?;
    blocking(move || Ok(arnet_core::arnet_llm_install::status(&p))).await
}

/// Explicit user-selected, offline, source-pinned runtime ZIP import.
#[tauri::command]
pub async fn arnet_llm_runtime_install(
    app: tauri::AppHandle,
    acknowledged: bool,
) -> Result<Option<arnet_core::arnet_llm_install::RuntimeInfo>, String> {
    use tauri_plugin_dialog::DialogExt;
    if !acknowledged { return Err("Bevestig eerst de officiële herkomst en licentie".into()); }
    let p = paths()?;
    blocking(move || {
        let mac=cfg!(all(target_os="macos",target_arch="aarch64"));
        let mut picker=app.dialog().file().set_title(
            if mac { "Selecteer officiële llama.cpp macOS ARM64 tar.gz (b12038)" }
            else { "Selecteer officiële llama.cpp Windows x64 CPU ZIP (b12038)" }
        );
        picker=if mac { picker.add_filter("llama.cpp macOS tar.gz", &["gz"]) }
               else { picker.add_filter("llama.cpp Windows ZIP", &["zip"]) };
        let selected=picker.blocking_pick_file().and_then(|f| f.into_path().ok());
        selected.map(|f| arnet_core::arnet_llm_install::install_official(&p,&f,acknowledged))
            .transpose()
    }).await
}

/// Open only the exact pinned upstream release page; not a caller URL.
#[tauri::command]
pub fn arnet_llm_release_open() -> Result<(), String> {
    crate::openen::open(arnet_core::arnet_llm_install::RELEASE_PAGE)
        .map_err(|_| "Officiële llama.cpp releasepagina kon niet geopend worden".to_string())
}


/// Read-only hardware-aware planning, with NO implicit provider changes.
#[tauri::command]
pub async fn arnet_llm_plan() -> Result<arnet_core::arnet_llm_planner::LocalPlan, String> {
    let p=paths()?;
    blocking(move || arnet_core::arnet_llm_planner::detect_plan(&p)).await
}

/// One-shot, explicitly acknowledged local test using the agent's SAVED
/// instructions and existing AI permission. No cloud API or provider fallback.
/// The client may supply only registered model and agent IDs, never file paths.
#[tauri::command]
pub async fn arnet_llm_agent_preview(
    agent_id: String,
    model_name: String,
    prompt: String,
    acknowledged: bool,
) -> Result<arnet_core::arnet_llm_planner::LocalPreview, String> {
    if !acknowledged {
        return Err("Bevestig expliciet dat je deze lokale agenttest wilt starten".into());
    }
    let p = paths()?;
    blocking(move || {
        let conn = db::open(&p)?;
        arnet_core::agentconfig::native_preview(&conn, &p, &agent_id, &model_name, &prompt)
    }).await
}

/// Run one explicitly acknowledged TEXT-ONLY task using the model and
/// permissions saved for this agent. The caller cannot pass a model name,
/// executable path, system prompt, provider or fallback. The native Rust
/// core rechecks permissions, registered hashes, memory and emergency stop.
/// Any failure stays local and NEVER triggers a paid API request.
#[tauri::command]
pub async fn arnet_llm_agent_task(
    agent_id: String,
    prompt: String,
    acknowledged: bool,
) -> Result<String, String> {
    if !acknowledged {
        return Err("Bevestig deze afzonderlijke lokale ARNET LLM-teksttaak expliciet".into());
    }
    if prompt.trim().is_empty() || prompt.len() > 4096 {
        return Err("Een lokale agenttaak moet een vraag van 1 tot 4096 bytes bevatten".into());
    }
    let p = paths()?;
    blocking(move || {
        let conn = db::open(&p)?;
        arnet_core::agentconfig::generate_native_task(
            &conn, &p, &agent_id,
            "Schrijf alleen een informatief antwoord; voer geen acties uit.", &prompt,
        )
    }).await
}

/// An explicit local CPU-only preview invoked by the desktop user. The
/// selected name is looked up in the verified GGUF registry; the client does
/// NOT supply paths, executable checksums, commands or providers.
#[tauri::command]
pub async fn arnet_llm_preview(
    model_name: String,
    prompt: String,
) -> Result<arnet_core::arnet_llm_planner::LocalPreview, String> {
    let p=paths()?;
    blocking(move || arnet_core::arnet_llm_planner::preview(&p,&model_name,&prompt)).await
}

#[cfg(test)]
mod catalog_download_start_tests {
    use super::*;
    use std::sync::atomic::{AtomicBool, Ordering};

    #[test]
    fn preflight_failure_does_not_wedge_the_download_slot() {
        let state = Mutex::new(CatalogProgress::default());
        let cancel = AtomicBool::new(true);
        let failed = begin_catalog_download(&state, &cancel, "broken".into(), || {
            Err::<(), String>("Appgegevens niet beschikbaar".into())
        });
        assert_eq!(failed.unwrap_err(), "Appgegevens niet beschikbaar");
        {
            let progress = state.lock().unwrap();
            assert!(!progress.running);
            assert!(progress.id.is_empty());
        }
        // A failed preflight must not clear a pending cancellation either.
        assert!(cancel.load(Ordering::SeqCst));

        // A later valid attempt can reserve the slot without restarting ARNET.
        begin_catalog_download(&state, &cancel, "working".into(), || Ok::<(), String>(())).unwrap();
        {
            let progress = state.lock().unwrap();
            assert!(progress.running);
            assert_eq!(progress.id, "working");
        }
        assert!(!cancel.load(Ordering::SeqCst));

        // An overlapping attempt must not overwrite the active download.
        // A duplicate request must fail as busy without even invoking preflight.
        // Previously a failing paths() call masked the active-download error.
        let busy = begin_catalog_download(&state, &cancel, "overlap".into(), || -> Result<(), String> {
            panic!("preflight must not run for an already active download");
        });
        assert_eq!(busy.unwrap_err(), "Er loopt al een modeldownload; wacht tot die klaar is of stop hem");
        assert_eq!(state.lock().unwrap().id, "working");
        assert!(!cancel.load(Ordering::SeqCst));
    }

    #[test]
    fn detached_worker_releases_download_slot_only_after_work_finishes() {
        use std::sync::{mpsc, Arc};
        let state = Arc::new(Mutex::new(CatalogProgress::default()));
        let cancel = AtomicBool::new(false);
        begin_catalog_download(&state, &cancel, "first".into(), || Ok::<(), String>(())).unwrap();

        let (entered_tx, entered_rx) = mpsc::channel();
        let (release_tx, release_rx) = mpsc::channel();
        let (done_tx, done_rx) = mpsc::channel();
        let worker_state = Arc::clone(&state);
        let handle = std::thread::spawn(move || {
            let result = run_catalog_download(&worker_state, || {
                entered_tx.send(()).unwrap();
                release_rx.recv().unwrap();
                Err::<(), String>("netwerkfout".into())
            });
            done_tx.send(result).unwrap();
        });
        drop(handle); // Simulate a disconnected IPC caller: no one awaits the worker.
        entered_rx.recv().unwrap();
        assert!(state.lock().unwrap().running, "the active worker still owns the slot");
        release_tx.send(()).unwrap();
        assert_eq!(done_rx.recv().unwrap().unwrap_err(), "netwerkfout");
        let progress = state.lock().unwrap();
        assert!(!progress.running, "worker completion releases the slot without an IPC waiter");
        assert_eq!(progress.error.as_deref(), Some("netwerkfout"));
    }

    #[test]
    fn queued_worker_does_not_reserve_slot_until_it_starts() {
        use std::sync::{mpsc, Arc};
        let state = Arc::new(Mutex::new(CatalogProgress::default()));
        let (ready_tx, ready_rx) = mpsc::channel();
        let (start_tx, start_rx) = mpsc::channel();
        let (working_tx, working_rx) = mpsc::channel();
        let (finish_tx, finish_rx) = mpsc::channel();
        let worker_state = Arc::clone(&state);
        let handle = std::thread::spawn(move || {
            let cancel = AtomicBool::new(false);
            ready_tx.send(()).unwrap();
            start_rx.recv().unwrap(); // Simulate a queued, not-yet-started blocking task.
            execute_catalog_download(&worker_state, &cancel, "queued".into(),
                || Ok::<(), String>(()), |_| {
                    working_tx.send(()).unwrap();
                    finish_rx.recv().unwrap();
                    Ok::<(), String>(())
                })
        });
        ready_rx.recv().unwrap();
        assert!(!state.lock().unwrap().running,
            "queued IPC work must not reserve a slot before its worker runs");
        start_tx.send(()).unwrap();
        working_rx.recv().unwrap();
        assert!(state.lock().unwrap().running, "active worker owns the slot");
        finish_tx.send(()).unwrap();
        handle.join().unwrap().unwrap();
        assert!(!state.lock().unwrap().running, "worker releases its slot");
    }

    #[test]
    fn panicking_worker_releases_download_slot() {
        let state = Mutex::new(CatalogProgress { id: "first".into(), running: true, ..Default::default() });
        let panic = std::panic::catch_unwind(|| {
            run_catalog_download(&state, || -> Result<(), String> { panic!("test worker panic") })
        });
        assert!(panic.is_err());
        let progress = state.lock().unwrap();
        assert!(!progress.running);
        assert_eq!(progress.error.as_deref(), Some("Modeldownload onverwacht afgebroken"));
    }
}
