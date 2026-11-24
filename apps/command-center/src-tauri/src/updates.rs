//! Automatische updates van ARNET Desktop (Tauri-updater).
//!
//! - Alleen als de Desktop-instellingen een openbare sleutel hebben (`plugins.updater.pubkey` in
//!   `tauri.desktop.conf.json`); de ISO-versie (`.deb` in ARNET OS) krijgt updates via apt.
//! - Elke update is ondertekend; de app installeert alleen een update met een geldige handtekening.
//! - Installeren gebeurt nooit vanzelf: pas na de knop "Nu installeren" (daarna herstart de app).
//! - Op Linux kan alleen de `.AppImage` zichzelf vervangen; bij een `.deb` melden we de nieuwe
//!   versie met de downloadlink.

use arnet_core::store;
use serde::Serialize;
use tauri::{AppHandle, Config, Runtime};
use tauri_plugin_updater::UpdaterExt;

/// Waar je de nieuwe versie met de hand kunt downloaden (o.a. voor `.deb`).
pub const DOWNLOAD_URL: &str = "https://mrado88.github.io/arnet-os-updates/desktop/";

#[derive(Serialize, Debug, PartialEq)]
pub struct UpdateInfo {
    /// Updates ingesteld in deze versie van de app?
    pub configured: bool,
    pub current: String,
    /// Nieuwere versie, als die er is.
    pub version: Option<String>,
    pub notes: Option<String>,
    /// Kan deze installatie zichzelf bijwerken (Windows, macOS, Linux-AppImage)?
    pub can_install: bool,
    pub download_url: String,
}

/// Heeft deze build een openbare sleutel voor updates?
pub fn configured(config: &Config) -> bool {
    config
        .plugins
        .0
        .get("updater")
        .and_then(|u| u.get("pubkey"))
        .and_then(|k| k.as_str())
        .is_some_and(|k| !k.trim().is_empty())
}

fn can_install() -> bool {
    !cfg!(target_os = "linux") || std::env::var_os("APPIMAGE").is_some()
}

fn info<R: Runtime>(app: &AppHandle<R>, version: Option<String>, notes: Option<String>) -> UpdateInfo {
    UpdateInfo {
        configured: configured(app.config()),
        current: app.package_info().version.to_string(),
        version,
        notes,
        can_install: can_install(),
        download_url: DOWNLOAD_URL.into(),
    }
}

fn error_text(e: tauri_plugin_updater::Error) -> String {
    match e {
        tauri_plugin_updater::Error::Reqwest(_) | tauri_plugin_updater::Error::Network(_) => {
            "Het updatekanaal is niet bereikbaar. Controleer je internetverbinding (of de proxy bij Instellingen).".into()
        }
        tauri_plugin_updater::Error::Minisign(_) | tauri_plugin_updater::Error::SignatureUtf8(_) => {
            "De update heeft geen geldige handtekening en is niet geïnstalleerd.".into()
        }
        // B203: een installer boven de 100 MiB van GitHub staat niet in het kanaal; dit systeem houdt de vorige versie.
        tauri_plugin_updater::Error::TargetNotFound(_) | tauri_plugin_updater::Error::TargetsNotFound(_) => {
            format!("Er is een nieuwe versie, maar nog niet als automatische update voor dit systeem. Download hem met de hand: {DOWNLOAD_URL}")
        }
        other => format!("Bijwerken lukte niet: {other}"),
    }
}

#[tauri::command]
pub async fn update_check(app: AppHandle) -> Result<UpdateInfo, String> {
    if !configured(app.config()) {
        return Ok(info(&app, None, None));
    }
    let update = app.updater().map_err(error_text)?.check().await.map_err(error_text)?;
    Ok(match update {
        Some(u) => info(&app, Some(u.version.clone()), u.body.clone()),
        None => info(&app, None, None),
    })
}

/// Downloadt en installeert de nieuwe versie (na de klik van de gebruiker) en herstart de app.
#[tauri::command]
pub async fn update_install(app: AppHandle) -> Result<(), String> {
    if !configured(app.config()) {
        return Err("Automatische updates zijn in deze versie nog niet ingesteld".into());
    }
    if !can_install() {
        return Err(format!("Deze installatie (.deb) kan zichzelf niet bijwerken. Download de nieuwe versie op {DOWNLOAD_URL}"));
    }
    let update = app
        .updater()
        .map_err(error_text)?
        .check()
        .await
        .map_err(error_text)?
        .ok_or("Er is geen nieuwere versie (meer)")?;
    let from = app.package_info().version.to_string();
    update.download_and_install(|_, _| {}, || {}).await.map_err(error_text)?;
    if let Ok(p) = store::Paths::for_user() {
        let _ = store::append_log(&p, "gebruiker", "Update geïnstalleerd", &format!("ARNET Desktop {from} → {} (handtekening gecontroleerd)", update.version));
    }
    app.restart();
}

/// Registreert de updater alleen als deze build daarvoor is ingesteld.
pub fn setup<R: Runtime>(app: &mut tauri::App<R>) -> Result<(), Box<dyn std::error::Error>> {
    if configured(app.config()) {
        app.handle().plugin(tauri_plugin_updater::Builder::new().build())?;
        self_test(app.handle());
    }
    Ok(())
}

/// Alleen voor de automatische test van het zelf bijwerken (workflow Desktop, job "Zelf bijwerken"):
/// met `ARNET_UPDATE_TEST_ENDPOINT` (https) en `ARNET_UPDATE_TEST_RESULT` zoekt de app meteen een
/// update op dat adres, installeert die zonder klik, schrijft de uitkomst in het bestand en stopt.
/// De handtekening wordt net zo gecontroleerd als altijd (zelfde openbare sleutel); zonder geldige
/// handtekening wordt niets geïnstalleerd. Zonder deze variabelen gebeurt er niets.
fn self_test<R: Runtime>(app: &AppHandle<R>) {
    let (Ok(endpoint), Ok(result)) = (std::env::var("ARNET_UPDATE_TEST_ENDPOINT"), std::env::var("ARNET_UPDATE_TEST_RESULT")) else {
        return;
    };
    let app = app.clone();
    // Na het installeren start Windows de app opnieuw (met dezelfde omgeving): dan niet nog eens.
    if let Ok(before) = std::fs::read_to_string(&result) {
        if !before.trim().is_empty() {
            let _ = std::fs::write(&result, format!("{} | na herstart {}", before.trim(), app.package_info().version));
            app.exit(0);
            return;
        }
    }
    tauri::async_runtime::spawn(async move {
        let write = |t: &str| {
            let _ = std::fs::write(&result, t);
        };
        let outcome: Result<String, String> = async {
            let url: tauri::Url = endpoint.parse().map_err(|e| format!("ongeldig adres: {e}"))?;
            let found = app.updater_builder().endpoints(vec![url]).map_err(error_text)?.build().map_err(error_text)?.check().await.map_err(error_text)?;
            let Some(update) = found else { return Ok("geen update".into()) };
            // Op Windows sluit de app tijdens het installeren; daarom eerst vastleggen wat er gevonden is.
            write(&format!("gevonden {}", update.version));
            update.download_and_install(|_, _| {}, || {}).await.map_err(error_text)?;
            Ok(format!("geinstalleerd {}", update.version))
        }
        .await;
        match outcome {
            Ok(t) => write(&t),
            Err(e) => write(&format!("fout: {e}")),
        }
        app.exit(0);
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn config_with(plugins: serde_json::Value) -> Config {
        let mut c: Config = serde_json::from_value(serde_json::json!({ "identifier": "os.arnet.test" })).unwrap();
        c.plugins = serde_json::from_value(plugins).unwrap();
        c
    }

    #[test]
    fn ontbrekend_systeem_in_het_kanaal_geeft_uitleg_b203() {
        let t = error_text(tauri_plugin_updater::Error::TargetsNotFound(vec!["linux-x86_64".into()]));
        assert!(t.contains("met de hand") && t.contains(DOWNLOAD_URL), "{t}");
    }

    #[test]
    fn alleen_ingesteld_met_een_openbare_sleutel() {
        assert!(!configured(&config_with(serde_json::json!({}))));
        assert!(!configured(&config_with(serde_json::json!({ "updater": { "pubkey": " ", "endpoints": ["https://x"] } }))));
        assert!(configured(&config_with(serde_json::json!({ "updater": { "pubkey": "dW50cnVzdGVk", "endpoints": ["https://x"] } }))));
    }

    #[test]
    fn de_desktop_instellingen_wijzen_naar_het_openbare_kanaal() {
        let c: serde_json::Value = serde_json::from_str(include_str!("../tauri.desktop.conf.json")).unwrap();
        let u = &c["plugins"]["updater"];
        assert_eq!(u["endpoints"][0], format!("{DOWNLOAD_URL}latest.json"));
        assert_eq!(u["windows"]["installMode"], "passive");
        // De ISO-versie (ARNET OS) heeft geen updater: die krijgt updates via apt.
        let iso: serde_json::Value = serde_json::from_str(include_str!("../tauri.conf.json")).unwrap();
        assert!(iso["plugins"]["updater"].is_null());
    }

    #[test]
    fn csp_laat_eigen_glb_en_blob_texturen_toe_zonder_extern_internet() {
        let conf: serde_json::Value = serde_json::from_str(include_str!("../tauri.conf.json")).unwrap();
        let csp = conf["app"]["security"]["csp"].as_str().expect("csp aanwezig");
        // Three.js GLTFLoader laadt eigen lokale .glb-bestanden ('self') en ingebedde texturen via blob:-URL's.
        let connect = csp.split(';').find(|s| s.trim().starts_with("connect-src")).expect("connect-src");
        assert!(connect.contains("'self'"), "connect-src moet eigen app-assets toestaan: {connect}");
        assert!(connect.contains("blob:"), "connect-src moet lokale blob-texturen toestaan: {connect}");
        assert!(!connect.contains("https:") && !connect.contains('*'), "geen extern internet in connect-src: {connect}");
        let img = csp.split(';').find(|s| s.trim().starts_with("img-src")).expect("img-src");
        assert!(img.contains("blob:"), "img-src moet lokale blob-texturen toestaan: {img}");
    }
}
