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

