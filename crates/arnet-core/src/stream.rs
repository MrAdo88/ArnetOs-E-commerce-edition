//! Stream-agent, stap 1: plannen, meekijken met OBS, momenten markeren, clips maken en de chat
//! meelezen. De agent doet niets namens de gebruiker:
//!
//! - OBS: alleen Get…-verzoeken via de ingebouwde WebSocket-server (geen starten/stoppen).
//! - Twitch-chat: anoniem meelezen; er wordt nooit een chatbericht verstuurd.
//! - Clips worden lokaal met FFmpeg uit de eigen opname gemaakt.

use crate::db::{err, Cents};
use crate::store::{append_log, now, Paths, Settings};
use crate::video::{self, VideoResult};
use base64::Engine;
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::net::{TcpStream, ToSocketAddrs};
use std::path::{Path, PathBuf};
use std::time::Duration;
use tungstenite::stream::MaybeTlsStream;
use tungstenite::{Message, WebSocket};

pub const AGENT_ID: &str = "stream";
pub const PLATFORMS: [&str; 5] = ["twitch", "youtube", "tiktok", "instagram", "anders"];
pub const TWITCH_CHAT_URL: &str = "wss://irc-ws.chat.twitch.tv:443";
/// Seconden vóór en na een gemarkeerd moment in een clip.
pub const CLIP_BEFORE: f64 = 30.0;
pub const CLIP_AFTER: f64 = 15.0;
/// Waarschuwing bij zoveel procent weggevallen beelden tijdens het streamen.
pub const DROPPED_WARN_PCT: f64 = 5.0;
const CHAT_KEEP: i64 = 1000;

pub const CHECKLIST: [&str; 6] = [
    "Licht en camera getest",
    "Microfoon getest",
    "Producten klaar om te laten zien",
    "Link naar de winkel in de beschrijving",
    "Telefoon op stil",
    "OBS: opnemen staat aan (nodig voor clips)",
];

type Ws = WebSocket<MaybeTlsStream<TcpStream>>;

fn ws_connect(url: &str, timeout: Duration) -> Result<Ws, String> {
    let rest = url.split_once("://").map(|(_, r)| r).ok_or("Ongeldig adres")?;
    let hostport = rest.split('/').next().unwrap_or(rest);
    let default_port = if url.starts_with("wss://") { 443 } else { 80 };
    let addr_text = if hostport.contains(':') { hostport.to_string() } else { format!("{hostport}:{default_port}") };
    let addr = addr_text.to_socket_addrs().map_err(|e| e.to_string())?.next().ok_or("Adres niet gevonden")?;
    let tcp = TcpStream::connect_timeout(&addr, timeout).map_err(|e| e.to_string())?;
    tcp.set_read_timeout(Some(timeout)).map_err(|e| e.to_string())?;
    tcp.set_write_timeout(Some(timeout)).map_err(|e| e.to_string())?;
    let (ws, _) = tungstenite::client_tls_with_config(url, tcp, None, None).map_err(|e| e.to_string())?;
    Ok(ws)
}

fn text(ws: &mut Ws) -> Result<Option<String>, tungstenite::Error> {
    match ws.read()? {
        Message::Text(t) => Ok(Some(t.as_str().to_string())),
        _ => Ok(None),
    }
}

// --- OBS (alleen lezen) ---

/// De enige verzoeken die ARNET naar OBS stuurt. Starten, stoppen of scènes wisselen kan niet.
pub const OBS_READ_ONLY: [&str; 4] = ["GetVersion", "GetStreamStatus", "GetRecordStatus", "GetRecordDirectory"];

/// Wachtwoordbewijs volgens obs-websocket 5: base64(sha256(base64(sha256(wachtwoord + zout)) + uitdaging)).
pub fn obs_auth(password: &str, salt: &str, challenge: &str) -> String {
    let b64 = base64::engine::general_purpose::STANDARD;
    let secret = b64.encode(Sha256::digest(format!("{password}{salt}").as_bytes()));
    b64.encode(Sha256::digest(format!("{secret}{challenge}").as_bytes()))
}

pub struct Obs {
    ws: Ws,
    next: u64,
}

fn obs_unreachable(e: impl std::fmt::Display) -> String {
    format!("OBS is niet bereikbaar — start OBS en zet de WebSocket-server aan (Extra → WebSocket-serverinstellingen). Technisch: {e}")
}

impl Obs {
    pub fn connect(url: &str, password: Option<&str>) -> Result<Obs, String> {
        if !url.starts_with("ws://") {
            return Err("Het OBS-adres moet beginnen met ws://".into());
        }
        let mut ws = ws_connect(url, Duration::from_secs(3)).map_err(obs_unreachable)?;
        let hello: Value = loop {
            if let Some(t) = text(&mut ws).map_err(obs_unreachable)? {
                break serde_json::from_str(&t).map_err(|_| "OBS gaf een onverwacht antwoord")?;
            }
        };
        let mut identify = json!({"op": 1, "d": {"rpcVersion": 1, "eventSubscriptions": 0}});
        if let Some(auth) = hello["d"]["authentication"].as_object() {
            let pw = password.ok_or("OBS vraagt een wachtwoord — vul het in bij Instellingen → Livestream")?;
            identify["d"]["authentication"] = json!(obs_auth(pw, auth["salt"].as_str().unwrap_or(""), auth["challenge"].as_str().unwrap_or("")));
        }
        ws.send(Message::text(identify.to_string())).map_err(obs_unreachable)?;
        loop {
            match ws.read() {
                Ok(Message::Text(t)) => {
                    let v: Value = serde_json::from_str(t.as_str()).unwrap_or(Value::Null);
                    if v["op"] == 2 {
                        return Ok(Obs { ws, next: 1 });
                    }
                }
                Ok(Message::Close(_)) | Err(_) => return Err("OBS weigert de verbinding — controleer het WebSocket-wachtwoord".into()),
                Ok(_) => {}
            }
        }
    }

    pub fn request(&mut self, kind: &str) -> Result<Value, String> {
        if !OBS_READ_ONLY.contains(&kind) {
            return Err(format!("ARNET stuurt OBS alleen leesverzoeken (geweigerd: {kind})"));
        }
        let id = self.next.to_string();
        self.next += 1;
        self.ws
            .send(Message::text(json!({"op": 6, "d": {"requestType": kind, "requestId": id}}).to_string()))
            .map_err(obs_unreachable)?;
        loop {
            let Some(t) = text(&mut self.ws).map_err(obs_unreachable)? else { continue };
            let v: Value = serde_json::from_str(&t).unwrap_or(Value::Null);
            if v["op"] == 7 && v["d"]["requestId"] == id.as_str() {
                if v["d"]["requestStatus"]["result"] != true {
                    return Err(format!("OBS: {}", v["d"]["requestStatus"]["comment"].as_str().unwrap_or("verzoek mislukt")));
                }
                return Ok(v["d"]["responseData"].clone());
            }
        }
    }
}

#[derive(Clone, Debug, Default, Serialize, PartialEq)]
pub struct ObsStatus {
    pub enabled: bool,
    pub connected: bool,
    pub streaming: bool,
    pub recording: bool,
    pub stream_secs: f64,
    pub record_secs: f64,
    pub dropped_pct: f64,
    pub congestion: f64,
    pub record_dir: Option<String>,
    /// Begin van de huidige opname (dient als naam van de "sessie" voor momenten en clips).
    pub session: Option<String>,
    pub last_check: Option<String>,
    pub last_error: Option<String>,
}

/// Haalt de status op uit OBS (alleen lezen).
pub fn obs_status(obs: &mut Obs) -> Result<ObsStatus, String> {
    let s = obs.request("GetStreamStatus")?;
    let r = obs.request("GetRecordStatus")?;
    let dir = obs.request("GetRecordDirectory").ok().and_then(|d| d["recordDirectory"].as_str().map(String::from));
    let total = s["outputTotalFrames"].as_f64().unwrap_or(0.0);
    let skipped = s["outputSkippedFrames"].as_f64().unwrap_or(0.0);
    let recording = r["outputActive"].as_bool().unwrap_or(false);
    let record_secs = r["outputDuration"].as_f64().unwrap_or(0.0) / 1000.0;
    let session = recording.then(|| {
        let start = chrono::Utc::now() - chrono::Duration::milliseconds((record_secs * 1000.0) as i64);
        start.to_rfc3339_opts(chrono::SecondsFormat::Secs, true)
    });
    Ok(ObsStatus {
        enabled: true,
        connected: true,
        streaming: s["outputActive"].as_bool().unwrap_or(false),
        recording,
        stream_secs: s["outputDuration"].as_f64().unwrap_or(0.0) / 1000.0,
        record_secs,
        dropped_pct: if total > 0.0 { skipped * 100.0 / total } else { 0.0 },
        congestion: s["outputCongestion"].as_f64().unwrap_or(0.0),
        record_dir: dir,
        session,
        last_check: Some(now()),
        last_error: None,
    })
}

/// Eén meeleesronde van de runtime: status opslaan, of de fout. Een fout stopt de runtime niet.
pub fn poll_obs(conn: &Connection, settings: &Settings, password: Option<&str>) -> Result<ObsStatus, String> {
    let result = Obs::connect(&settings.obs_url, password).and_then(|mut o| obs_status(&mut o));
    match result {
        Ok(mut s) => {
            // Een lopende opname houdt dezelfde sessienaam, ook al schuift de berekende begintijd een seconde.
            let (prev_session, prev_recording) = conn
                .query_row("SELECT session, recording FROM obs_state WHERE id = 1", [], |r| Ok((r.get::<_, Option<String>>(0)?, r.get::<_, bool>(1)?)))
                .optional()
                .map_err(err)?
                .unwrap_or((None, false));
            if s.recording && prev_recording {
                s.session = prev_session.or(s.session);
            }
            conn.execute(
                "INSERT INTO obs_state (id, connected, streaming, recording, stream_secs, record_secs, dropped_pct, congestion, record_dir, session, last_check, last_error)
                 VALUES (1, 1, ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, NULL)
                 ON CONFLICT(id) DO UPDATE SET connected = 1, streaming = ?1, recording = ?2, stream_secs = ?3, record_secs = ?4, dropped_pct = ?5,
                   congestion = ?6, record_dir = COALESCE(?7, record_dir), session = CASE WHEN ?2 THEN ?8 ELSE session END, last_check = ?9, last_error = NULL",
                params![s.streaming, s.recording, s.stream_secs, s.record_secs, s.dropped_pct, s.congestion, s.record_dir, s.session, s.last_check],
            )
            .map_err(err)?;
            Ok(s)
        }
        Err(e) => {
            conn.execute(
                "INSERT INTO obs_state (id, connected, last_check, last_error) VALUES (1, 0, ?1, ?2)
                 ON CONFLICT(id) DO UPDATE SET connected = 0, streaming = 0, recording = 0, last_check = ?1, last_error = ?2",
                params![now(), e],
            )
            .map_err(err)?;
            Err(e)
        }
    }
}

pub fn stored_obs(conn: &Connection, settings: &Settings) -> Result<ObsStatus, String> {
    let s = conn
        .query_row(
            "SELECT connected, streaming, recording, stream_secs, record_secs, dropped_pct, congestion, record_dir, session, last_check, last_error FROM obs_state WHERE id = 1",
            [],
            |r| {
                Ok(ObsStatus {
                    enabled: settings.obs_enabled,
                    connected: r.get(0)?,
                    streaming: r.get(1)?,
                    recording: r.get(2)?,
                    stream_secs: r.get(3)?,
                    record_secs: r.get(4)?,
                    dropped_pct: r.get(5)?,
                    congestion: r.get(6)?,
                    record_dir: r.get(7)?,
                    session: r.get(8)?,
                    last_check: r.get(9)?,
                    last_error: r.get(10)?,
                })
            },
        )
        .optional()
        .map_err(err)?;
    Ok(s.unwrap_or(ObsStatus { enabled: settings.obs_enabled, ..ObsStatus::default() }))
}

/// Melding als de stream hapert (per uur hooguit één).
pub fn obs_alert(conn: &Connection) -> Result<Option<(String, String)>, String> {
    let row: Option<(bool, f64, f64)> = conn
        .query_row("SELECT streaming, dropped_pct, congestion FROM obs_state WHERE id = 1 AND connected = 1", [], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
        .optional()
        .map_err(err)?;
    Ok(row.and_then(|(streaming, dropped, congestion)| {
        let problem = if dropped >= DROPPED_WARN_PCT {
            format!("{:.0}% van de beelden valt weg", dropped)
        } else if congestion >= 0.8 {
            "je internetverbinding is overbelast".to_string()
        } else {
            return None;
        };
        streaming.then(|| {
            (
                format!("obs:{}", chrono::Local::now().format("%Y%m%d%H")),
                format!("Je livestream hapert: {problem}. Verlaag de bitrate in OBS of gebruik een kabel in plaats van wifi."),
            )
        })
    }))
}

// --- Momenten en clips ---

/// Uitkomst van "OBS automatisch koppelen".
#[derive(Debug, Clone, PartialEq)]
pub struct ObsSetup {
    pub password: String,
    pub port: u16,
    /// true: ARNET heeft een nieuw wachtwoord gemaakt; false: het bestaande OBS-wachtwoord is overgenomen.
    pub new_password: bool,
}

/// Map met de OBS-instellingen van de gebruiker (`~/.config/obs-studio`).
pub fn obs_config_dir() -> Option<PathBuf> {
    std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
        .map(|c| c.join("obs-studio"))
}

/// Draait OBS nu? (OBS overschrijft zijn instellingen bij het afsluiten.)
pub fn obs_running() -> bool {
    std::fs::read_dir("/proc")
        .map(|dir| {
            dir.flatten().any(|e| {
                std::fs::read_to_string(e.path().join("comm")).map(|c| c.trim() == "obs").unwrap_or(false)
            })
        })
        .unwrap_or(false)
}

/// Zet de WebSocket-server van OBS aan, met wachtwoord, zodat de Stream-assistent kan meelezen.
/// Heeft OBS al een wachtwoord, dan wordt dat overgenomen (niets wordt overschreven); anders maakt
/// ARNET een sterk willekeurig wachtwoord. OBS moet dicht zijn. Andere OBS-instellingen blijven staan.
pub fn obs_websocket_setup(obs_dir: &Path, running: bool) -> Result<ObsSetup, String> {
    if running {
        return Err("Sluit OBS eerst. OBS overschrijft zijn instellingen bij het afsluiten; open OBS daarna weer.".into());
    }
    let dir = obs_dir.join("plugin_config/obs-websocket");
    let file = dir.join("config.json");
    let mut cfg: serde_json::Map<String, Value> = match std::fs::read_to_string(&file) {
        Ok(text) => serde_json::from_str(&text).map_err(|e| format!("OBS-instellingen onleesbaar ({}): {e}", file.display()))?,
        Err(_) => serde_json::Map::new(),
    };
    let port = cfg.get("server_port").and_then(Value::as_u64).filter(|p| (1..=65535).contains(p)).unwrap_or(4455) as u16;
    let existing = cfg
        .get("server_password")
        .and_then(Value::as_str)
        .filter(|p| !p.is_empty() && cfg.get("auth_required").and_then(Value::as_bool).unwrap_or(false))
        .map(str::to_string);
    let new_password = existing.is_none();
    let password = existing.unwrap_or_else(random_password);
    cfg.insert("server_enabled".into(), json!(true));
    cfg.insert("server_port".into(), json!(port));
    cfg.insert("auth_required".into(), json!(true));
    cfg.insert("server_password".into(), json!(password));
    cfg.insert("first_load".into(), json!(false));
    cfg.entry("alerts_enabled").or_insert(json!(false));
    std::fs::create_dir_all(&dir).map_err(|e| format!("Map {} maken mislukt: {e}", dir.display()))?;
    let text = serde_json::to_string_pretty(&Value::Object(cfg)).map_err(|e| e.to_string())?;
    // Eerst naar een tijdelijk bestand, dan vervangen: nooit een half geschreven OBS-bestand.
    let tmp = dir.join("config.json.arnet");
    std::fs::write(&tmp, text).map_err(|e| format!("OBS-instellingen schrijven mislukt: {e}"))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let _ = std::fs::set_permissions(&tmp, std::fs::Permissions::from_mode(0o600));
    }
    std::fs::rename(&tmp, &file).map_err(|e| format!("OBS-instellingen schrijven mislukt: {e}"))?;
    // OBS tot en met 30.1 leest dezelfde instellingen uit global.ini; nieuwere versies nemen ze daaruit over.
    let ini = obs_dir.join("global.ini");
    let old = std::fs::read_to_string(&ini).unwrap_or_default();
    let values = [
        ("FirstLoad", "false".to_string()),
        ("ServerEnabled", "true".to_string()),
        ("ServerPort", port.to_string()),
        ("AuthRequired", "true".to_string()),
        ("ServerPassword", password.clone()),
    ];
    std::fs::write(&ini, ini_set(&old, "OBSWebSocket", &values)).map_err(|e| format!("OBS-instellingen schrijven mislukt: {e}"))?;
    Ok(ObsSetup { password, port, new_password })
}

/// Zet sleutels in één sectie van een ini-bestand; de rest van het bestand blijft zoals het was.
fn ini_set(text: &str, section: &str, values: &[(&str, String)]) -> String {
    let header = format!("[{section}]");
    let mut out: Vec<String> = Vec::new();
    let mut in_section = false;
    let mut found = false;
    let flush = |out: &mut Vec<String>| {
        for (k, v) in values {
            out.push(format!("{k}={v}"));
        }
    };
    for line in text.lines() {
        let t = line.trim();
        if t.starts_with('[') {
            if in_section {
                flush(&mut out);
            }
            in_section = t == header;
            found |= in_section;
        } else if in_section && values.iter().any(|(k, _)| t.split('=').next() == Some(*k)) {
            continue;
        }
        out.push(line.to_string());
    }
    if in_section {
        flush(&mut out);
    }
    if !found {
        if out.last().is_some_and(|l| !l.is_empty()) {
            out.push(String::new());
        }
        out.push(header);
        flush(&mut out);
    }
    out.join("\n") + "\n"
}

/// 24 tekens (letters en cijfers) uit de toevalsgenerator van het systeem.
fn random_password() -> String {
    use rand_core::{OsRng, RngCore};
    const CHARS: &[u8] = b"ABCDEFGHJKLMNPQRSTUVWXYZabcdefghijkmnopqrstuvwxyz23456789";
    let mut out = String::new();
    while out.len() < 24 {
        let mut b = [0u8; 1];
        OsRng.fill_bytes(&mut b);
        // Afwijzen boven het grootste veelvoud van CHARS.len(): elke letter even waarschijnlijk.
        if (b[0] as usize) < 256 - 256 % CHARS.len() {
            out.push(CHARS[b[0] as usize % CHARS.len()] as char);
        }
    }
    out
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Marker {
    pub id: i64,
    pub session: String,
    pub offset_secs: f64,
    pub at: String,
    pub label: String,
    pub clip_path: Option<String>,
}

/// Legt een moment vast in de lopende opname (positie volgens OBS).
pub fn add_marker(conn: &Connection, paths: &Paths, status: &ObsStatus, label: &str) -> Result<Marker, String> {
    let session = status.session.clone().filter(|_| status.recording).ok_or("OBS neemt nu niet op — markeren werkt alleen tijdens een opname")?;
    let label: String = label.trim().chars().take(80).collect();
    conn.execute(
        "INSERT INTO stream_markers (session, offset_secs, at, label) VALUES (?1, ?2, ?3, ?4)",
        params![session, status.record_secs, now(), label],
    )
    .map_err(err)?;
    let id = conn.last_insert_rowid();
    let mins = (status.record_secs / 60.0).floor();
    let secs = status.record_secs - mins * 60.0;
    append_log(paths, "Stream-assistent", "Moment gemarkeerd", &format!("{:.0}:{:02.0} in de opname{}", mins, secs.floor(), if label.is_empty() { String::new() } else { format!(" ({label})") }))?;
    Ok(Marker { id, session, offset_secs: status.record_secs, at: now(), label, clip_path: None })
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Session {
    pub session: String,
    pub markers: Vec<Marker>,
}

pub fn sessions(conn: &Connection, limit: usize) -> Result<Vec<Session>, String> {
    let mut stmt = conn
        .prepare("SELECT id, session, offset_secs, at, label, clip_path FROM stream_markers ORDER BY session DESC, offset_secs")
        .map_err(err)?;
    let markers = stmt
        .query_map([], |r| Ok(Marker { id: r.get(0)?, session: r.get(1)?, offset_secs: r.get(2)?, at: r.get(3)?, label: r.get(4)?, clip_path: r.get(5)? }))
        .map_err(err)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(err)?;
    let mut out: Vec<Session> = Vec::new();
    for m in markers {
        match out.last_mut() {
            Some(s) if s.session == m.session => s.markers.push(m),
            _ => out.push(Session { session: m.session.clone(), markers: vec![m] }),
        }
    }
    out.truncate(limit);
    Ok(out)
}

/// De opname bij een sessie: het nieuwste videobestand in de OBS-opnamemap dat na het begin van
/// de sessie gewijzigd is.
pub fn find_recording(record_dir: &Path, session: &str) -> Option<PathBuf> {
    let start: std::time::SystemTime = chrono::DateTime::parse_from_rfc3339(session).ok()?.with_timezone(&chrono::Utc).into();
    std::fs::read_dir(record_dir)
        .ok()?
        .flatten()
        .filter(|e| e.path().extension().and_then(|x| x.to_str()).is_some_and(|x| video::VIDEO_EXTENSIONS.contains(&x.to_lowercase().as_str())))
        .filter_map(|e| Some((e.metadata().ok()?.modified().ok()?, e.path())))
        .filter(|(m, _)| *m >= start)
        .max_by_key(|(m, _)| *m)
        .map(|(_, p)| p)
}

/// Maakt van elk gemarkeerd moment zonder clip een staande clip (30 s ervoor, 15 s erna).
pub fn make_clips(conn: &Connection, paths: &Paths, ffmpeg: &str, session: &str, recording: &Path, out_dir: &Path) -> Result<Vec<VideoResult>, String> {
    let stem = video::check_input(recording)?;
    let (duration, _) = video::probe(ffmpeg, recording)?;
    let markers: Vec<Marker> = sessions(conn, usize::MAX)?.into_iter().find(|s| s.session == session).map(|s| s.markers).unwrap_or_default();
    let todo: Vec<&Marker> = markers.iter().filter(|m| m.clip_path.is_none()).collect();
    if todo.is_empty() {
        return Err("Alle momenten van deze stream hebben al een clip".into());
    }
    if todo.iter().all(|m| m.offset_secs > duration + 1.0) {
        return Err("De gemarkeerde momenten vallen na het einde van deze video — kies de opname van deze stream".into());
    }
    let dir = out_dir.join(format!("{stem}-clips"));
    std::fs::create_dir_all(&dir).map_err(|e| format!("Map voor clips kan niet gemaakt worden: {e}"))?;
    let mut out = Vec::new();
    for (i, m) in todo.iter().enumerate().filter(|(_, m)| m.offset_secs <= duration + 1.0) {
        let start = (m.offset_secs - CLIP_BEFORE).max(0.0);
        let len = (m.offset_secs + CLIP_AFTER).min(duration) - start;
        let name = if m.label.is_empty() { format!("moment-{:02}", i + 1) } else { format!("moment-{:02}-{}", i + 1, video::slug(&m.label)) };
        let path = video::free_path(&dir, &name, "mp4");
        let args: Vec<String> = vec![
            "-hide_banner".into(),
            "-y".into(),
            "-ss".into(),
            format!("{start:.2}"),
            "-i".into(),
            recording.to_string_lossy().into(),
            "-t".into(),
            format!("{len:.2}"),
            "-vf".into(),
            "crop='min(iw,ih*9/16)':ih,scale=1080:1920,setsar=1".into(),
            "-c:v".into(),
            "libx264".into(),
            "-preset".into(),
            "veryfast".into(),
            "-crf".into(),
            "21".into(),
            "-pix_fmt".into(),
            "yuv420p".into(),
            "-c:a".into(),
            "aac".into(),
            "-movflags".into(),
            "+faststart".into(),
            path.to_string_lossy().into(),
        ];
        video::run(ffmpeg, &args)?;
        conn.execute("UPDATE stream_markers SET clip_path = ?1 WHERE id = ?2", params![path.to_string_lossy(), m.id]).map_err(err)?;
        out.push(VideoResult { path: path.to_string_lossy().into(), seconds: len, detail: m.label.clone(), caption: None });
    }
    let task = crate::tasks::create(conn, AGENT_ID, "Clips gemaakt", "Uit de eigen opname, op deze pc — er is niets geplaatst", false)?;
    let detail = format!("{} clip(s) uit {} → {}", out.len(), recording.display(), dir.display());
    crate::tasks::set_status(conn, task.id, crate::tasks::KLAAR, Some(&detail))?;
    append_log(paths, &task.agent_name, "Clips gemaakt", &detail)?;
    Ok(out)
}

// --- Planning ---

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct CheckItem {
    pub text: String,
    pub done: bool,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct PlannedStream {
    pub id: i64,
    pub title: String,
    pub platform: String,
    pub starts_at: String,
    pub duration_mins: i64,
    pub notes: String,
    pub checklist: Vec<CheckItem>,
}

#[derive(Clone, Debug, Deserialize)]
pub struct NewStream {
    pub title: String,
    pub platform: String,
    /// "2026-10-22T20:00" (lokale tijd, zoals een datum/tijd-veld het geeft) of RFC 3339.
    pub starts_at: String,
    pub duration_mins: i64,
    pub notes: String,
}

/// Lokale tijd uit een invoerveld of RFC 3339 → RFC 3339 in UTC.
pub fn parse_start(s: &str) -> Option<String> {
    if let Ok(t) = chrono::DateTime::parse_from_rfc3339(s) {
        return Some(t.with_timezone(&chrono::Utc).to_rfc3339_opts(chrono::SecondsFormat::Secs, true));
    }
    let naive = chrono::NaiveDateTime::parse_from_str(s, "%Y-%m-%dT%H:%M").ok()?;
    let local = naive.and_local_timezone(chrono::Local).earliest()?;
    Some(local.with_timezone(&chrono::Utc).to_rfc3339_opts(chrono::SecondsFormat::Secs, true))
}

pub fn plan(conn: &Connection, paths: &Paths, s: &NewStream) -> Result<PlannedStream, String> {
    let title = s.title.trim();
    if title.is_empty() || title.chars().count() > 100 {
        return Err("Vul een titel in (hooguit 100 tekens)".into());
    }
    if !PLATFORMS.contains(&s.platform.as_str()) {
        return Err("Kies een platform".into());
    }
    let starts_at = parse_start(&s.starts_at).ok_or("Vul een geldige datum en tijd in")?;
    if !(10..=720).contains(&s.duration_mins) {
        return Err("Duur moet tussen 10 en 720 minuten liggen".into());
    }
    let checklist: Vec<CheckItem> = CHECKLIST.iter().map(|t| CheckItem { text: t.to_string(), done: false }).collect();
    conn.execute(
        "INSERT INTO streams (title, platform, starts_at, duration_mins, notes, checklist, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
        params![title, s.platform, starts_at, s.duration_mins, s.notes.trim(), serde_json::to_string(&checklist).unwrap_or_default(), now()],
    )
    .map_err(err)?;
    let id = conn.last_insert_rowid();
    append_log(paths, "gebruiker", "Livestream gepland", &format!("{title} ({}, {})", s.platform, s.starts_at))?;
    Ok(PlannedStream { id, title: title.into(), platform: s.platform.clone(), starts_at, duration_mins: s.duration_mins, notes: s.notes.trim().into(), checklist })
}

fn row_to_stream(r: &rusqlite::Row) -> rusqlite::Result<PlannedStream> {
    let checklist: String = r.get(6)?;
    Ok(PlannedStream {
        id: r.get(0)?,
        title: r.get(1)?,
        platform: r.get(2)?,
        starts_at: r.get(3)?,
        duration_mins: r.get(4)?,
        notes: r.get(5)?,
        checklist: serde_json::from_str(&checklist).unwrap_or_default(),
    })
}

/// Komende (en lopende) streams, eerstvolgende eerst.
pub fn upcoming(conn: &Connection) -> Result<Vec<PlannedStream>, String> {
    let since = (chrono::Utc::now() - chrono::Duration::hours(12)).to_rfc3339_opts(chrono::SecondsFormat::Secs, true);
    let mut stmt = conn
        .prepare("SELECT id, title, platform, starts_at, duration_mins, notes, checklist FROM streams WHERE starts_at >= ?1 ORDER BY starts_at")
        .map_err(err)?;
    let rows = stmt.query_map([since], row_to_stream).map_err(err)?.collect::<Result<Vec<_>, _>>().map_err(err);
    rows
}

pub fn set_check(conn: &Connection, id: i64, index: usize, done: bool) -> Result<(), String> {
    let s = conn
        .query_row("SELECT id, title, platform, starts_at, duration_mins, notes, checklist FROM streams WHERE id = ?1", [id], row_to_stream)
        .optional()
        .map_err(err)?
        .ok_or("Onbekende stream")?;
    let mut list = s.checklist;
    list.get_mut(index).ok_or("Onbekend punt op de checklist")?.done = done;
    conn.execute("UPDATE streams SET checklist = ?1 WHERE id = ?2", params![serde_json::to_string(&list).unwrap_or_default(), id]).map_err(err)?;
    Ok(())
}

pub fn delete(conn: &Connection, paths: &Paths, id: i64) -> Result<(), String> {
    let title: String = conn.query_row("SELECT title FROM streams WHERE id = ?1", [id], |r| r.get(0)).optional().map_err(err)?.ok_or("Onbekende stream")?;
    conn.execute("DELETE FROM streams WHERE id = ?1", [id]).map_err(err)?;
    append_log(paths, "gebruiker", "Livestream geschrapt", &title)
}

/// Concepttitel en -beschrijving voor de stream (vaste tekst). De gebruiker plaatst ze zelf.
pub fn concept(s: &PlannedStream, settings: &Settings, top_product: Option<(&str, Option<Cents>)>) -> (String, String) {
    let shop = if settings.company_name.is_empty() { "onze webshop".to_string() } else { settings.company_name.clone() };
    let product = top_product.map(|(t, p)| format!(" Vandaag laten we o.a. {t}{} zien.", p.map(|p| format!(" ({})", crate::db::euro(p))).unwrap_or_default()));
    (
        format!("🔴 LIVE: {}", s.title),
        format!(
            "Kom live kijken bij {shop}!{}\n\nStel je vragen in de chat — we beantwoorden ze live.\n\nBestellen? De link naar de winkel staat hieronder.",
            product.unwrap_or_default()
        ),
    )
}

/// Herinneringen voor de Executive Assistant: 60 en 10 minuten vooraf.
pub fn reminders(conn: &Connection) -> Result<Vec<(String, String)>, String> {
    let mut out = Vec::new();
    let now_t = chrono::Utc::now();
    for s in upcoming(conn)? {
        let Ok(start) = chrono::DateTime::parse_from_rfc3339(&s.starts_at) else { continue };
        let mins = (start.with_timezone(&chrono::Utc) - now_t).num_minutes();
        let open = s.checklist.iter().filter(|c| !c.done).count();
        let check = if open == 0 { "checklist is klaar".to_string() } else { format!("nog {open} van {} punten op de checklist open", s.checklist.len()) };
        let local = start.with_timezone(&chrono::Local).format("%H:%M");
        if (0..=10).contains(&mins) {
            out.push((format!("stream10:{}", s.id), format!("Over {mins} minuten ({local}) begint je livestream \"{}\" — {check}.", s.title)));
        } else if (11..=60).contains(&mins) {
            out.push((format!("stream60:{}", s.id), format!("Om {local} begint je livestream \"{}\" — {check}.", s.title)));
        }
    }
    Ok(out)
}

/// B490: herkent directe chatvragen naar geplande livestreams en hun checklist (0 tokens, alleen lezen).
pub fn vraagt_livestreams(text: &str) -> bool {
    let t = crate::intentie::normalize(text);
    if [
        "plan een", "maak een", "start obs", "start stream", "start de livestream", "hoe werkt", "wat is een",
        "uitleg", "tips", "instellen", "koppel obs", "plan a", "schedule a", "how does", "setup obs",
    ]
    .iter()
    .any(|p| t.contains(p))
    {
        return false;
    }
    const DIRECT: &[&str] = &[
        "geplande livestreams",
        "geplande streams",
        "komende livestreams",
        "komende streams",
        "volgende livestream",
        "volgende stream",
        "mijn livestreams",
        "mijn streams",
        "welke livestreams staan gepland",
        "welke streams staan gepland",
        "wanneer is mijn livestream",
        "wanneer is mijn volgende livestream",
        "livestream checklist",
        "stream checklist",
        "upcoming streams",
        "planned livestreams",
        "planned streams",
        "next livestream",
        "next stream",
        "when is my next stream",
    ];
    DIRECT.iter().any(|p| t.contains(p))
}

/// B490: formatteert een starttijd (RFC 3339) in lokale leesbare tijd.
pub fn format_local_start(starts_at: &str) -> String {
    chrono::DateTime::parse_from_rfc3339(starts_at)
        .map(|t| t.with_timezone(&chrono::Local).format("%d-%m-%Y %H:%M").to_string())
        .unwrap_or_else(|_| starts_at.to_string())
}

/// B490: kant-en-klaar alleen-lezen overzicht van geplande livestreams en checklists (0 tokens).
pub fn upcoming_text(streams: &[PlannedStream], english: bool) -> String {
    if streams.is_empty() {
        return if english {
            "There are currently no livestreams scheduled. Open Shop → Livestream to schedule a stream with a preparation checklist (ARNET never starts a broadcast automatically).".into()
        } else {
            "Er staan op dit moment geen livestreams gepland. Open Winkel → Livestream om een stream te plannen met voorbereidingschecklist (ARNET start nooit zelf een uitzending).".into()
        };
    }
    let mut lines = vec![if english {
        format!("Scheduled livestreams ({}, read-only):", streams.len())
    } else {
        format!("Geplande livestreams ({}, alleen gelezen):", streams.len())
    }];
    lines.push(String::new());
    for s in streams.iter().take(8) {
        let when = format_local_start(&s.starts_at);
        let open = s.checklist.iter().filter(|c| !c.done).count();
        let check = if open == 0 {
            if english { "checklist complete".to_string() } else { "checklist klaar".to_string() }
        } else if english {
            format!("{open} of {} checklist items open", s.checklist.len())
        } else {
            format!("{open} van {} checklistpunten open", s.checklist.len())
        };
        lines.push(format!("- **{}** ({}) — {when} · {} min · {check}", s.title, s.platform, s.duration_mins));
    }
    if streams.len() > 8 {
        lines.push(if english {
            format!("- … and {} more", streams.len() - 8)
        } else {
            format!("- … en nog {} overige", streams.len() - 8)
        });
    }
    lines.push(String::new());
    lines.push(if english {
        "ARNET never starts a livestream automatically. Open Shop → Livestream to check off items or monitor OBS.".into()
    } else {
        "ARNET start nooit zelf een livestream. Open Winkel → Livestream om je checklist af te vinken of OBS mee te laten lezen.".into()
    });
    lines.join("\n")
}

// --- Twitch-chat (alleen lezen) ---

/// "#ArnetShop", "https://www.twitch.tv/arnetshop" → "arnetshop".
pub fn normalize_channel(input: &str) -> Option<String> {
    let s = input.trim().trim_end_matches('/');
    let s = s.rsplit('/').next().unwrap_or(s).trim_start_matches('#').to_lowercase();
    ((3..=25).contains(&s.len()) && s.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')).then_some(s)
}

/// ":naam!naam@naam.tmi.twitch.tv PRIVMSG #kanaal :tekst" → (naam, tekst).
pub fn parse_privmsg(line: &str) -> Option<(String, String)> {
    let line = line.strip_prefix(':')?;
    let (prefix, rest) = line.split_once(' ')?;
    let rest = rest.strip_prefix("PRIVMSG ")?;
    let (_, text) = rest.split_once(" :")?;
    Some((prefix.split('!').next()?.to_string(), text.trim_end_matches('\r').to_string()))
}

const QUESTION_WORDS: [&str; 22] = [
    "hoe", "wat", "wanneer", "waar", "waarom", "welke", "hoeveel", "kan", "kun", "kunnen", "is", "zijn", "heb", "hebben", "verzenden", "how", "what",
    "when", "where", "which", "price", "ship",
];
const RUDE: [&str; 14] = ["kut", "kanker", "tering", "tyfus", "klootzak", "lul", "hoer", "debiel", "mongool", "fuck", "shit", "bitch", "idiot", "kkr"];

/// vraag | ongepast | spam | normaal — alleen om de streamer te helpen; er wordt niets verwijderd.
pub fn classify(text: &str) -> &'static str {
    let lower = text.to_lowercase();
    let words: Vec<String> = lower.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).map(String::from).collect();
    if words.iter().any(|w| RUDE.contains(&w.as_str()) || RUDE.iter().any(|r| r.len() >= 5 && w.starts_with(r))) {
        return "ongepast";
    }
    let letters: Vec<char> = text.chars().filter(|c| c.is_alphabetic()).collect();
    let shouting = letters.len() >= 12 && letters.iter().filter(|c| c.is_uppercase()).count() * 10 >= letters.len() * 9;
    let link = lower.contains("http") || lower.contains("www.") || [".com", ".ru", ".xyz", "bit.ly"].iter().any(|d| lower.contains(d));
    let repeated = text.chars().collect::<Vec<_>>().windows(6).any(|w| w.iter().all(|c| *c == w[0] && !c.is_whitespace()));
    if link || shouting || repeated || ["followers", "free v-bucks", "primes"].iter().any(|s| lower.contains(s)) {
        return "spam";
    }
    if text.trim_end().ends_with('?') || words.first().is_some_and(|w| QUESTION_WORDS.contains(&w.as_str())) {
        return "vraag";
    }
    "normaal"
}

/// Commando's die naar de chatserver mogen: inloggen (anoniem), kanaal volgen en PING beantwoorden.
/// PRIVMSG (een bericht sturen) staat hier bewust niet tussen.
const CHAT_COMMANDS: [&str; 5] = ["PASS", "NICK", "JOIN", "PONG", "PART"];

fn chat_send(ws: &mut Ws, line: &str) -> Result<(), String> {
    let cmd = line.split_whitespace().next().unwrap_or("");
    if !CHAT_COMMANDS.contains(&cmd) {
        return Err(format!("De Stream-agent schrijft niets in de chat (geweigerd: {cmd})"));
    }
    ws.send(Message::text(line.to_string())).map_err(|e| e.to_string())
}

/// Leest de chat van één kanaal tot `stop()` waar wordt of de verbinding wegvalt. Berichten gaan
/// via `store` (de runtime slaat ze op in de database).
pub fn read_chat(url: &str, channel: &str, stop: &dyn Fn() -> bool, store: &mut dyn FnMut(&str, &str) -> Result<(), String>) -> Result<(), String> {
    let mut ws = ws_connect(url, Duration::from_secs(10)).map_err(|e| format!("Twitch-chat niet bereikbaar: {e}"))?;
    if let MaybeTlsStream::Plain(s) = ws.get_mut() {
        s.set_read_timeout(Some(Duration::from_secs(1))).map_err(|e| e.to_string())?;
    } else if let MaybeTlsStream::Rustls(s) = ws.get_mut() {
        s.get_mut().set_read_timeout(Some(Duration::from_secs(1))).map_err(|e| e.to_string())?;
    }
    chat_send(&mut ws, "PASS SCHMOOPIIE")?;
    chat_send(&mut ws, &format!("NICK justinfan{}", 10_000 + chrono::Utc::now().timestamp_subsec_micros() % 80_000))?;
    chat_send(&mut ws, &format!("JOIN #{channel}"))?;
    loop {
        if stop() {
            let _ = chat_send(&mut ws, &format!("PART #{channel}"));
            let _ = ws.close(None);
            return Ok(());
        }
        match ws.read() {
            Ok(Message::Text(t)) => {
                for line in t.as_str().lines() {
                    if let Some(server) = line.strip_prefix("PING ") {
                        chat_send(&mut ws, &format!("PONG {server}"))?;
                    } else if let Some((user, text)) = parse_privmsg(line) {
                        store(&user, &text)?;
                    }
                }
            }
            Ok(Message::Close(_)) => return Err("Twitch heeft de chatverbinding gesloten".into()),
            Ok(_) => {}
            Err(tungstenite::Error::Io(e)) if matches!(e.kind(), std::io::ErrorKind::WouldBlock | std::io::ErrorKind::TimedOut) => {}
            Err(e) => return Err(format!("Chatverbinding verbroken: {e}")),
        }
    }
}

/// Blijft draaien in de agent-runtime: leest de chat van het ingestelde Twitch-kanaal zolang de
/// noodstop uit staat, en verbindt opnieuw na een storing (na 30 seconden).
pub fn chat_supervisor(paths: &Paths, url: &str) -> ! {
    let wanted = || -> Option<String> {
        if crate::store::emergency_active(paths) {
            return None;
        }
        crate::store::load_settings(paths).ok().and_then(|s| normalize_channel(&s.twitch_channel))
    };
    let mut idle_written = false;
    loop {
        let Some(channel) = wanted() else {
            if !idle_written {
                if let Ok(c) = crate::db::open(paths) {
                    idle_written = set_chat_state(&c, None, None).is_ok();
                }
            }
            std::thread::sleep(Duration::from_secs(5));
            continue;
        };
        idle_written = false;
        let Ok(conn) = crate::db::open(paths) else {
            std::thread::sleep(Duration::from_secs(30));
            continue;
        };
        let _ = set_chat_state(&conn, Some(&channel), None);
        let _ = append_log(paths, "Stream-assistent", "Chat meelezen gestart", &format!("Twitch-kanaal {channel} (alleen lezen)"));
        let stop = || wanted().as_deref() != Some(channel.as_str());
        match read_chat(url, &channel, &stop, &mut |user, text| store_chat(&conn, &channel, user, text)) {
            Ok(()) => {
                let _ = append_log(paths, "Stream-assistent", "Chat meelezen gestopt", &channel);
            }
            Err(e) => {
                let _ = set_chat_state(&conn, Some(&channel), Some(&e));
                std::thread::sleep(Duration::from_secs(30));
            }
        }
    }
}

pub fn store_chat(conn: &Connection, channel: &str, user: &str, text: &str) -> Result<(), String> {
    let text: String = text.chars().take(500).collect();
    conn.execute(
        "INSERT INTO stream_chat (channel, user, text, kind, at) VALUES (?1, ?2, ?3, ?4, ?5)",
        params![channel, user, text, classify(&text), now()],
    )
    .map_err(err)?;
    conn.execute("DELETE FROM stream_chat WHERE id <= (SELECT MAX(id) FROM stream_chat) - ?1", [CHAT_KEEP]).map_err(err)?;
    Ok(())
}

pub fn set_chat_state(conn: &Connection, channel: Option<&str>, error: Option<&str>) -> Result<(), String> {
    let connected = channel.is_some() && error.is_none();
    conn.execute(
        "INSERT INTO chat_state (id, channel, connected_at, last_error) VALUES (1, ?1, ?2, ?3)
         ON CONFLICT(id) DO UPDATE SET channel = ?1, connected_at = ?2, last_error = ?3",
        params![channel, connected.then(now), error],
    )
    .map_err(err)?;
    Ok(())
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct ChatMessage {
    pub id: i64,
    pub user: String,
    pub text: String,
    pub kind: String,
    pub at: String,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Chat {
    pub channel: Option<String>,
    pub connected_at: Option<String>,
    pub last_error: Option<String>,
    pub messages: Vec<ChatMessage>,
}

pub fn chat(conn: &Connection, limit: usize) -> Result<Chat, String> {
    let (channel, connected_at, last_error) = conn
        .query_row("SELECT channel, connected_at, last_error FROM chat_state WHERE id = 1", [], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
        .optional()
        .map_err(err)?
        .unwrap_or((None, None, None));
    let mut stmt = conn.prepare("SELECT id, user, text, kind, at FROM stream_chat ORDER BY id DESC LIMIT ?1").map_err(err)?;
    let messages = stmt
        .query_map([limit as i64], |r| Ok(ChatMessage { id: r.get(0)?, user: r.get(1)?, text: r.get(2)?, kind: r.get(3)?, at: r.get(4)? }))
        .map_err(err)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(err)?;
    Ok(Chat { channel, connected_at, last_error, messages })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::open_in_memory;
    use crate::store::read_log;
    use std::net::TcpListener;
    use std::sync::{Arc, Mutex};

    fn setup() -> (tempfile::TempDir, Paths, Connection) {
        let d = tempfile::tempdir().unwrap();
        let p = Paths { config_dir: d.path().join("c"), data_dir: d.path().join("d") };
        (d, p, open_in_memory().unwrap())
    }

    #[test]
    fn obs_password_proof_matches_protocol() {
        // Zelfde berekening met Python (hashlib + base64) gecontroleerd.
        assert_eq!(obs_auth("geheim", "zout", "uitdaging"), "dVupm7wIsgvXr2xDyqFA0a3mf772mdfhEh20RJIPXQs=");
    }

    /// Nagebootste OBS: vraagt een wachtwoord, beantwoordt Get…-verzoeken en onthoudt alles wat binnenkomt.
    fn fake_obs(recording_ms: f64, skipped: f64) -> (String, Arc<Mutex<Vec<String>>>) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("ws://{}", listener.local_addr().unwrap());
        let seen = Arc::new(Mutex::new(Vec::new()));
        let log = seen.clone();
        std::thread::spawn(move || {
            for stream in listener.incoming().flatten() {
                let mut ws = tungstenite::accept(stream).unwrap();
                ws.send(Message::text(json!({"op": 0, "d": {"rpcVersion": 1, "authentication": {"challenge": "uitdaging", "salt": "zout"}}}).to_string())).unwrap();
                while let Ok(msg) = ws.read() {
                    let Message::Text(t) = msg else { continue };
                    log.lock().unwrap().push(t.as_str().to_string());
                    let v: Value = serde_json::from_str(t.as_str()).unwrap();
                    if v["op"] == 1 {
                        if v["d"]["authentication"] != obs_auth("geheim", "zout", "uitdaging") {
                            let _ = ws.close(None);
                            break;
                        }
                        ws.send(Message::text(json!({"op": 2, "d": {"negotiatedRpcVersion": 1}}).to_string())).unwrap();
                    } else if v["op"] == 6 {
                        let data = match v["d"]["requestType"].as_str().unwrap() {
                            "GetStreamStatus" => json!({"outputActive": true, "outputDuration": 600000.0, "outputSkippedFrames": skipped, "outputTotalFrames": 1000.0, "outputCongestion": 0.0}),
                            "GetRecordStatus" => json!({"outputActive": recording_ms > 0.0, "outputDuration": recording_ms}),
                            "GetRecordDirectory" => json!({"recordDirectory": "/home/gebruiker/Video's"}),
                            _ => json!({}),
                        };
                        // Eerst een gebeurtenis (die genegeerd moet worden), dan het antwoord.
                        ws.send(Message::text(json!({"op": 5, "d": {"eventType": "Iets"}}).to_string())).unwrap();
                        ws.send(Message::text(json!({"op": 7, "d": {"requestId": v["d"]["requestId"], "requestStatus": {"result": true}, "responseData": data}}).to_string())).unwrap();
                    }
                }
            }
        });
        (url, seen)
    }

    #[test]
    fn obs_is_only_read_and_markers_follow_the_recording() {
        let (_d, p, conn) = setup();
        let (url, seen) = fake_obs(95_000.0, 80.0);
        let s = Settings { obs_enabled: true, obs_url: url.clone(), ..Settings::default() };
        assert!(Obs::connect(&url, None).err().unwrap().contains("wachtwoord"));
        assert!(Obs::connect(&url, Some("fout")).is_err());
        let mut obs = Obs::connect(&url, Some("geheim")).unwrap();
        assert!(obs.request("StartRecord").unwrap_err().contains("alleen leesverzoeken"));
        assert!(obs.request("StopStream").is_err());
        drop(obs);

        let st = poll_obs(&conn, &s, Some("geheim")).unwrap();
        assert!(st.streaming && st.recording);
        assert_eq!((st.record_secs, st.dropped_pct), (95.0, 8.0));
        let requests: Vec<String> = seen.lock().unwrap().iter().filter(|m| m.contains("\"op\":6")).cloned().collect();
        assert!(!requests.is_empty() && requests.iter().all(|r| OBS_READ_ONLY.iter().any(|k| r.contains(&format!("\"requestType\":\"{k}\"")))), "{requests:?}");

        let (key, text) = obs_alert(&conn).unwrap().unwrap();
        assert!(key.starts_with("obs:") && text.contains("8% van de beelden valt weg"));
        conn.execute("UPDATE obs_state SET dropped_pct = 1, congestion = 0.9", []).unwrap();
        assert!(obs_alert(&conn).unwrap().unwrap().1.contains("internetverbinding is overbelast"));
        conn.execute("UPDATE obs_state SET congestion = 0.1", []).unwrap();
        assert!(obs_alert(&conn).unwrap().is_none());
        conn.execute("UPDATE obs_state SET dropped_pct = 8", []).unwrap();

        let m = add_marker(&conn, &p, &stored_obs(&conn, &s).unwrap(), "Unboxing").unwrap();
        assert_eq!(m.offset_secs, 95.0);
        assert_eq!(read_log(&p, 1).unwrap()[0].detail, "1:35 in de opname (Unboxing)");
        // Volgende ronde: dezelfde opname houdt dezelfde sessie.
        poll_obs(&conn, &s, Some("geheim")).unwrap();
        add_marker(&conn, &p, &stored_obs(&conn, &s).unwrap(), "").unwrap();
        let sess = sessions(&conn, 10).unwrap();
        assert_eq!((sess.len(), sess[0].markers.len()), (1, 2));
    }

    #[test]
    fn obs_offline_is_explained_and_marking_needs_a_recording() {
        let (_d, p, conn) = setup();
        let s = Settings { obs_enabled: true, obs_url: "ws://127.0.0.1:1".into(), ..Settings::default() };
        assert!(poll_obs(&conn, &s, None).unwrap_err().starts_with("OBS is niet bereikbaar"));
        let st = stored_obs(&conn, &s).unwrap();
        assert!(!st.connected && st.last_error.is_some());
        assert!(add_marker(&conn, &p, &st, "").unwrap_err().contains("niet op"));
        assert!(obs_alert(&conn).unwrap().is_none());
    }

    #[test]
    fn planning_checklist_and_reminders() {
        let (_d, p, conn) = setup();
        let soon = (chrono::Local::now() + chrono::Duration::minutes(45)).format("%Y-%m-%dT%H:%M").to_string();
        let s = NewStream { title: "Nieuwe collectie".into(), platform: "twitch".into(), starts_at: soon, duration_mins: 60, notes: String::new() };
        assert!(plan(&conn, &p, &NewStream { title: " ".into(), ..s.clone() }).is_err());
        assert!(plan(&conn, &p, &NewStream { platform: "myspace".into(), ..s.clone() }).is_err());
        assert!(plan(&conn, &p, &NewStream { starts_at: "morgen".into(), ..s.clone() }).is_err());
        let st = plan(&conn, &p, &s).unwrap();
        assert_eq!(st.checklist.len(), 6);
        set_check(&conn, st.id, 0, true).unwrap();
        assert!(set_check(&conn, st.id, 99, true).is_err());
        let r = reminders(&conn).unwrap();
        assert_eq!(r.len(), 1);
        assert!(r[0].0 == format!("stream60:{}", st.id) && r[0].1.contains("nog 5 van 6 punten"), "{r:?}");
        let (title, body) = concept(&upcoming(&conn).unwrap()[0], &Settings { company_name: "Arnet Test BV".into(), ..Settings::default() }, Some(("Yogamat Pro", Some(3_900))));
        assert_eq!(title, "🔴 LIVE: Nieuwe collectie");
        assert!(body.contains("Arnet Test BV") && body.contains("Yogamat Pro (€39,00)"), "{body}");
        delete(&conn, &p, st.id).unwrap();
        assert!(upcoming(&conn).unwrap().is_empty());
    }

    #[test]
    fn chat_messages_are_classified() {
        assert_eq!(classify("Hoeveel kost die mat?"), "vraag");
        assert_eq!(classify("verzenden jullie naar belgie"), "vraag");
        assert_eq!(classify("mooie kleur!"), "normaal");
        assert_eq!(classify("BUY FOLLOWERS at www.cheap.xyz"), "spam");
        assert_eq!(classify("WAAROM ZIE IK NIKS MEER IN BEELD"), "spam");
        assert_eq!(classify("kanker stream"), "ongepast");
        assert_eq!(classify("Klapschaats"), "normaal", "geen woord dat toevallig een scheldwoord bevat");
        assert_eq!(normalize_channel("https://www.twitch.tv/ArnetShop/").as_deref(), Some("arnetshop"));
        assert_eq!(normalize_channel("#arnet_shop").as_deref(), Some("arnet_shop"));
        assert!(normalize_channel("a b").is_none());
        assert_eq!(parse_privmsg(":jan!jan@jan.tmi.twitch.tv PRIVMSG #arnetshop :Hoi allemaal\r"), Some(("jan".into(), "Hoi allemaal".into())));
    }

    #[test]
    fn chat_is_read_and_nothing_is_written() {
        let (_d, _p, conn) = setup();
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("ws://{}", listener.local_addr().unwrap());
        let received = Arc::new(Mutex::new(Vec::<String>::new()));
        let log = received.clone();
        std::thread::spawn(move || {
            let mut ws = tungstenite::accept(listener.incoming().next().unwrap().unwrap()).unwrap();
            for _ in 0..3 {
                let Message::Text(t) = ws.read().unwrap() else { continue };
                log.lock().unwrap().push(t.as_str().to_string());
            }
            ws.send(Message::text("PING :tmi.twitch.tv\r\n:jan!jan@jan.tmi.twitch.tv PRIVMSG #arnetshop :Hoeveel kost de hoes?\r\n")).unwrap();
            ws.send(Message::text(":bot!bot@bot.tmi.twitch.tv PRIVMSG #arnetshop :FREE FOLLOWERS http://spam.ru\r\n")).unwrap();
            while let Ok(Message::Text(t)) = ws.read() {
                log.lock().unwrap().push(t.as_str().to_string());
            }
        });
        let stored = std::cell::RefCell::new(0);
        let stop = || *stored.borrow() >= 2;
        read_chat(&url, "arnetshop", &stop, &mut |user, text| {
            *stored.borrow_mut() += 1;
            store_chat(&conn, "arnetshop", user, text)
        })
        .unwrap();
        let c = chat(&conn, 10).unwrap();
        assert_eq!(c.messages.len(), 2);
        assert_eq!((c.messages[1].kind.as_str(), c.messages[0].kind.as_str()), ("vraag", "spam"));
        std::thread::sleep(Duration::from_millis(200));
        let sent = received.lock().unwrap().clone();
        assert!(sent.iter().any(|s| s.starts_with("PONG")), "{sent:?}");
        assert!(sent.iter().all(|s| !s.contains("PRIVMSG")), "nooit een chatbericht versturen: {sent:?}");
        // Ook expliciet: een chatbericht sturen wordt geweigerd.
        assert!(CHAT_COMMANDS.iter().all(|c| *c != "PRIVMSG"));
    }

    #[test]
    fn clips_from_marked_moments() {
        let (_d, p, conn) = setup();
        let work = tempfile::tempdir().unwrap();
        let rec = work.path().join("2026-10-21 20-00-00.mkv");
        let ok = crate::proces::stil("ffmpeg")
            .args(["-hide_banner", "-loglevel", "error", "-y", "-f", "lavfi", "-i", "testsrc=size=640x360:rate=25:duration=50", "-f", "lavfi", "-i", "sine=d=50"])
            .args(["-c:v", "libx264", "-preset", "ultrafast", "-c:a", "aac", "-shortest"])
            .arg(&rec)
            .status()
            .is_ok_and(|s| s.success());
        assert!(ok, "FFmpeg is nodig voor deze test (sudo apt install ffmpeg)");
        let session = (chrono::Utc::now() - chrono::Duration::minutes(5)).to_rfc3339_opts(chrono::SecondsFormat::Secs, true);
        let st = ObsStatus { recording: true, record_secs: 40.0, session: Some(session.clone()), ..ObsStatus::default() };
        add_marker(&conn, &p, &st, "Korting!").unwrap();
        add_marker(&conn, &p, &ObsStatus { record_secs: 10.0, ..st.clone() }, "").unwrap();
        add_marker(&conn, &p, &ObsStatus { record_secs: 500.0, ..st.clone() }, "").unwrap();
        assert_eq!(find_recording(work.path(), &session).as_deref(), Some(rec.as_path()));
        let out = work.path().join("ARNET");
        let clips = make_clips(&conn, &p, "ffmpeg", &session, &rec, &out).unwrap();
        assert_eq!(clips.len(), 2, "het moment na het einde van de video wordt overgeslagen");
        assert_eq!(clips[0].seconds, 25.0); // 10 s: vanaf 0 tot 25
        assert!((clips[1].seconds - 40.0).abs() < 0.1, "{}", clips[1].seconds); // 40 s: 10–50 (video stopt op 50)
        assert!(clips[1].path.ends_with("moment-02-korting.mp4"), "{}", clips[1].path);
        let (d, _) = video::probe("ffmpeg", Path::new(&clips[1].path)).unwrap();
        assert!((39.0..=41.0).contains(&d), "{d}");
        // Nog een keer: alleen het moment na het einde is over, dus er valt niets te maken.
        assert!(make_clips(&conn, &p, "ffmpeg", &session, &rec, &out).unwrap_err().contains("na het einde"));
        assert_eq!(read_log(&p, 1).unwrap()[0].action, "Clips gemaakt");
    }

    #[test]
    fn obs_setup_enables_websocket_and_keeps_existing_password_and_settings() {
        let d = tempfile::tempdir().unwrap();
        // OBS draait: niets aanraken
        assert!(obs_websocket_setup(d.path(), true).unwrap_err().contains("Sluit OBS eerst"));
        assert!(!d.path().join("plugin_config").exists());

        // Nog geen instellingen: nieuw sterk wachtwoord, standaardpoort
        let a = obs_websocket_setup(d.path(), false).unwrap();
        assert!(a.new_password && a.port == 4455 && a.password.len() == 24);
        assert!(a.password.chars().all(|c| c.is_ascii_alphanumeric()));
        let file = d.path().join("plugin_config/obs-websocket/config.json");
        let cfg: Value = serde_json::from_str(&std::fs::read_to_string(&file).unwrap()).unwrap();
        assert_eq!((cfg["server_enabled"].as_bool(), cfg["auth_required"].as_bool()), (Some(true), Some(true)));
        assert_eq!(cfg["server_password"].as_str(), Some(a.password.as_str()));
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(std::fs::metadata(&file).unwrap().permissions().mode() & 0o777, 0o600);
        }

        // Tweede keer: hetzelfde wachtwoord, niets nieuws
        let b = obs_websocket_setup(d.path(), false).unwrap();
        assert_eq!((b.password.as_str(), b.new_password), (a.password.as_str(), false));

        // Eigen OBS-instellingen (poort, waarschuwingen, onbekende sleutels) blijven staan
        std::fs::write(&file, r#"{"server_port":4460,"auth_required":true,"server_password":"eigen-geheim","alerts_enabled":true,"iets":1}"#).unwrap();
        let c = obs_websocket_setup(d.path(), false).unwrap();
        assert_eq!((c.port, c.password.as_str(), c.new_password), (4460, "eigen-geheim", false));
        let cfg: Value = serde_json::from_str(&std::fs::read_to_string(&file).unwrap()).unwrap();
        assert_eq!((cfg["alerts_enabled"].as_bool(), cfg["iets"].as_i64()), (Some(true), Some(1)));

        // Wachtwoord uitgeschakeld in OBS: ARNET zet het aan met een nieuw wachtwoord
        std::fs::write(&file, r#"{"auth_required":false,"server_password":"oud"}"#).unwrap();
        let e = obs_websocket_setup(d.path(), false).unwrap();
        assert!(e.new_password && e.password != "oud");

        // Ook in global.ini (oudere OBS); andere secties en sleutels blijven staan
        let ini = std::fs::read_to_string(d.path().join("global.ini")).unwrap();
        assert!(ini.contains("[OBSWebSocket]") && ini.contains(&format!("ServerPassword={}", e.password)));
        std::fs::write(d.path().join("global.ini"), "[General]\nName=Test\n\n[OBSWebSocket]\nServerPassword=oud\nAlertsEnabled=true\n\n[Video]\nFPS=30\n").unwrap();
        let f = obs_websocket_setup(d.path(), false).unwrap();
        let ini = std::fs::read_to_string(d.path().join("global.ini")).unwrap();
        assert!(ini.contains("[General]\nName=Test") && ini.contains("[Video]\nFPS=30") && ini.contains("AlertsEnabled=true"));
        assert!(ini.contains(&format!("ServerPassword={}", f.password)) && !ini.contains("ServerPassword=oud"));
        assert_eq!(ini.matches("[OBSWebSocket]").count(), 1);

        // Kapot bestand: duidelijke fout, niet stilletjes overschrijven
        std::fs::write(&file, "{kapot").unwrap();
        assert!(obs_websocket_setup(d.path(), false).unwrap_err().contains("onleesbaar"));
        assert_eq!(std::fs::read_to_string(&file).unwrap(), "{kapot");
    }


    /// Met de echte OBS: `cargo test -- --ignored obs_setup_works_with_real_obs` (OBS en een scherm nodig).
    #[test]
    #[ignore]
    fn obs_setup_works_with_real_obs() {
        let d = tempfile::tempdir().unwrap();
        let setup = obs_websocket_setup(&d.path().join("obs-studio"), false).unwrap();
        let mut obs_proc = std::process::Command::new("obs")
            .args(["--minimize-to-tray", "--disable-shutdown-check"])
            .env("XDG_CONFIG_HOME", d.path())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
            .expect("obs starten");
        let url = format!("ws://127.0.0.1:{}", setup.port);
        let mut result = Err("niet geprobeerd".to_string());
        for _ in 0..60 {
            std::thread::sleep(Duration::from_secs(1));
            result = Obs::connect(&url, Some(&setup.password)).and_then(|mut o| obs_status(&mut o));
            if result.is_ok() {
                break;
            }
        }
        // Verkeerd wachtwoord wordt geweigerd
        let wrong = Obs::connect(&url, Some("fout-wachtwoord"));
        let _ = obs_proc.kill();
        let _ = obs_proc.wait();
        let status = result.unwrap();
        assert!(status.connected && !status.streaming && !status.recording);
        assert!(wrong.is_err());
    }

    #[test]
    fn b490_chat_vraag_en_livestream_overzicht() {
        assert!(vraagt_livestreams("Wanneer is mijn volgende livestream?"));
        assert!(vraagt_livestreams("Welke livestreams staan gepland?"));
        assert!(vraagt_livestreams("Toon mijn stream checklist"));
        assert!(vraagt_livestreams("Show my upcoming streams"));
        assert!(!vraagt_livestreams("Plan een livestream voor vrijdag"));
        assert!(!vraagt_livestreams("Start OBS voor mijn stream"));
        assert!(!vraagt_livestreams("Hoe werkt een livestream?"));

        let empty: Vec<PlannedStream> = Vec::new();
        assert!(upcoming_text(&empty, false).contains("geen livestreams gepland"));
        assert!(upcoming_text(&empty, true).contains("no livestreams scheduled"));

        let d = tempfile::tempdir().unwrap();
        let p = Paths { config_dir: d.path().join("c"), data_dir: d.path().join("d") };
        let conn = crate::db::open_in_memory().unwrap();
        let start = (chrono::Utc::now() + chrono::Duration::hours(3)).to_rfc3339_opts(chrono::SecondsFormat::Secs, true);
        let st = plan(
            &conn,
            &p,
            &NewStream { title: "Productlancering Live".into(), platform: "youtube".into(), starts_at: start, duration_mins: 60, notes: String::new() },
        )
        .unwrap();
        let list = upcoming(&conn).unwrap();
        assert_eq!(list.len(), 1);
        let nl = upcoming_text(&list, false);
        assert!(nl.contains("Productlancering Live") && nl.contains("youtube") && nl.contains("checklistpunten open"), "{nl}");
        assert!(nl.contains("ARNET start nooit zelf een livestream"), "{nl}");
        let en = upcoming_text(&list, true);
        assert!(en.contains("Scheduled livestreams (1, read-only)") && en.contains("checklist items open"), "{en}");

        // Alle punten afvinken → checklist klaar.
        for i in 0..st.checklist.len() {
            set_check(&conn, st.id, i, true).unwrap();
        }
        let done_nl = upcoming_text(&upcoming(&conn).unwrap(), false);
        assert!(done_nl.contains("checklist klaar"), "{done_nl}");
    }
}
