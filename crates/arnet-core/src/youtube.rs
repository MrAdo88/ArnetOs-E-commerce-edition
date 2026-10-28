//! YouTube-koppeling voor de Growth Commander (fase 10.2): video's plaatsen via de officiële
//! YouTube Data API v3, altijd na goedkeuring van de gebruiker.
//!
//! - Inloggen met OAuth 2.0 voor desktop-apps: de browser opent bij Google, Google stuurt terug naar
//!   een tijdelijk adres op deze pc (127.0.0.1), met PKCE en een willekeurige `state`. ARNET ziet het
//!   Google-wachtwoord nooit.
//! - De vernieuwingssleutel (refresh token) en het client-secret staan in de keyring.
//! - Rechten: `youtube.upload` (plaatsen) en `youtube.readonly` (kanaal en cijfers lezen). Geen recht
//!   om video's te verwijderen of het kanaal te wijzigen.
//! - Uploaden met het "resumable"-protocol. Een video telt pas als geplaatst als YouTube een video-ID
//!   teruggeeft én die video daarna echt op te vragen is.
//! - Let op: Google zet video's van een niet-geaudit API-project altijd op **privé**, ook als je
//!   openbaar kiest. Dat zeggen we eerlijk; openbaar zetten kan de gebruiker in YouTube Studio.

use base64::Engine;
use serde::Serialize;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpListener;
use std::path::Path;
use std::time::{Duration, Instant};

pub const AUTH_URL: &str = "https://accounts.google.com/o/oauth2/v2/auth";
pub const TOKEN_BASE: &str = "https://oauth2.googleapis.com";
pub const API_BASE: &str = "https://www.googleapis.com";
pub const SCOPES: &str = "https://www.googleapis.com/auth/youtube.upload https://www.googleapis.com/auth/youtube.readonly";
pub const PRIVACY: [&str; 3] = ["private", "unlisted", "public"];
/// Hoe lang ARNET op de terugkeer uit de browser wacht.
pub const LOGIN_TIMEOUT: Duration = Duration::from_secs(300);
/// Grootste video die ARNET plaatst (product- en plan-video's zijn veel kleiner).
pub const MAX_BYTES: u64 = 512 * 1024 * 1024;

fn agent(timeout_secs: u64) -> ureq::Agent {
    ureq::AgentBuilder::new().timeout(Duration::from_secs(timeout_secs)).build()
}

/// Begrijpelijke foutmelding uit een antwoord van Google.
fn google_error(e: ureq::Error) -> String {
    match e {
        ureq::Error::Status(code, r) => {
            let body: Value = r.into_json().unwrap_or(Value::Null);
            let reason = body["error"]["errors"][0]["reason"].as_str().or(body["error"].as_str()).unwrap_or("");
            let msg = body["error"]["message"].as_str().or(body["error_description"].as_str()).unwrap_or("onbekende fout");
            match (code, reason) {
                (_, "invalid_grant") | (401, _) => "De YouTube-toegang is verlopen of ingetrokken — koppel YouTube opnieuw".into(),
                (_, "quotaExceeded") => "Het dagquotum van je YouTube-project is op; probeer het morgen opnieuw".into(),
                (_, "uploadLimitExceeded") => "YouTube staat vandaag geen uploads meer toe voor dit kanaal".into(),
                (_, "youtubeSignupRequired") => "Dit Google-account heeft nog geen YouTube-kanaal; maak er eerst een aan".into(),
                (403, _) => format!("YouTube weigert (403): {msg}"),
                _ => format!("YouTube gaf foutcode {code}: {msg}"),
            }
        }
        ureq::Error::Transport(t) => format!("YouTube is niet bereikbaar — controleer je internet (technisch: {})", t.kind()),
    }
}

pub(crate) fn random_token(len: usize) -> String {
    use rand_core::{OsRng, RngCore};
    const CHARS: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-._~";
    let mut bytes = vec![0u8; len];
    OsRng.fill_bytes(&mut bytes);
    bytes.iter().map(|b| CHARS[*b as usize % CHARS.len()] as char).collect()
}

/// PKCE (RFC 7636): (verifier, challenge = base64url(sha256(verifier))).
pub fn pkce() -> (String, String) {
    let verifier = random_token(64);
    (verifier.clone(), challenge(&verifier))
}

pub fn challenge(verifier: &str) -> String {
    base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(Sha256::digest(verifier.as_bytes()))
}

pub fn auth_url(client_id: &str, redirect: &str, challenge: &str, state: &str) -> String {
    auth_url_scopes(client_id, redirect, challenge, state, SCOPES)
}

/// Inlogadres bij Google met andere rechten (bijv. Analytics en Search Console, alleen lezen).
pub fn auth_url_scopes(client_id: &str, redirect: &str, challenge: &str, state: &str, scopes: &str) -> String {
    let enc = crate::utm::encode;
    format!(
        "{AUTH_URL}?client_id={}&redirect_uri={}&response_type=code&scope={}&code_challenge={}&code_challenge_method=S256&state={}&access_type=offline&prompt=consent",
        enc(client_id),
        enc(redirect),
        enc(scopes),
        enc(challenge),
        enc(state)
    )
}

fn query_param(query: &str, key: &str) -> Option<String> {
    query.split('&').find_map(|kv| {
        let (k, v) = kv.split_once('=')?;
        (k == key).then(|| percent_decode(v))
    })
}

fn percent_decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            b'%' if i + 2 < b.len() => {
                match std::str::from_utf8(&b[i + 1..i + 3]).ok().and_then(|h| u8::from_str_radix(h, 16).ok()).ok_or(()) {
                    Ok(v) => {
                        out.push(v);
                        i += 3;
                        continue;
                    }
                    Err(_) => out.push(b'%'),
                }
            }
            b'+' => out.push(b' '),
            c => out.push(c),
        }
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// Wacht op de terugkeer van Google op het tijdelijke adres en geeft de code terug. Een andere
/// `state` (mogelijk een aanval) of een weigering geeft een fout.
pub fn wait_for_code(listener: &TcpListener, state: &str, timeout: Duration) -> Result<String, String> {
    wait_for_code_from(listener, state, timeout, "Google", "YouTube")
}

/// Zoals `wait_for_code`, voor een ander platform (`service` logt in, `product` wordt gekoppeld).
pub fn wait_for_code_from(listener: &TcpListener, state: &str, timeout: Duration, service: &str, product: &str) -> Result<String, String> {
    listener.set_nonblocking(true).map_err(|e| e.to_string())?;
    let end = Instant::now() + timeout;
    loop {
        match listener.accept() {
            Ok((mut stream, _)) => {
                stream.set_nonblocking(false).map_err(|e| e.to_string())?;
                stream.set_read_timeout(Some(Duration::from_secs(10))).ok();
                let mut line = String::new();
                BufReader::new(&mut stream).read_line(&mut line).map_err(|e| e.to_string())?;
                // "GET /?code=…&state=… HTTP/1.1"
                let path = line.split_whitespace().nth(1).unwrap_or("");
                let Some((_, query)) = path.split_once('?') else {
                    // bijv. /favicon.ico: negeren
                    let _ = stream.write_all(b"HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n");
                    continue;
                };
                let result = if query_param(query, "state").as_deref() != Some(state) {
                    Err(format!("De terugkeer van {service} klopte niet (state); probeer het opnieuw"))
                } else if let Some(e) = query_param(query, "error") {
                    Err(if e == "access_denied" { format!("Je hebt de toegang tot {product} geweigerd") } else { format!("{service} gaf een fout: {e}") })
                } else {
                    query_param(query, "code").filter(|c| !c.is_empty()).ok_or_else(|| format!("{service} stuurde geen code terug"))
                };
                let page = if result.is_ok() {
                    format!("<!doctype html><meta charset=utf-8><title>ARNET OS</title><p style='font-family:sans-serif'>{product} is gekoppeld aan ARNET OS. Je kunt dit venster sluiten.</p>")
                } else {
                    "<!doctype html><meta charset=utf-8><title>ARNET OS</title><p style='font-family:sans-serif'>Koppelen is niet gelukt. Ga terug naar ARNET OS voor de uitleg.</p>".to_string()
                };
                let _ = write!(stream, "HTTP/1.1 200 OK\r\nContent-Type: text/html; charset=utf-8\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{page}", page.len());
                return result;
            }
            Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                if Instant::now() >= end {
                    return Err(format!("Geen antwoord van {service} binnen 5 minuten; probeer het opnieuw"));
                }
                std::thread::sleep(Duration::from_millis(100));
            }
            Err(e) => return Err(e.to_string()),
        }
    }
}

/// Wisselt de code om voor een vernieuwingssleutel (refresh token).
pub fn exchange_code(token_base: &str, client_id: &str, secret: &str, code: &str, verifier: &str, redirect: &str) -> Result<String, String> {
    let r: Value = agent(30)
        .post(&format!("{token_base}/token"))
        .send_form(&[
            ("code", code),
            ("client_id", client_id),
            ("client_secret", secret),
            ("redirect_uri", redirect),
            ("grant_type", "authorization_code"),
            ("code_verifier", verifier),
        ])
        .map_err(google_error)?
        .into_json()
        .map_err(|e| e.to_string())?;
    r["refresh_token"].as_str().map(String::from).ok_or_else(|| "Google gaf geen vernieuwingssleutel terug; koppel opnieuw".to_string())
}

/// Kortlevende toegangssleutel uit de vernieuwingssleutel.
pub fn access_token(token_base: &str, client_id: &str, secret: &str, refresh: &str) -> Result<String, String> {
    let r: Value = agent(30)
        .post(&format!("{token_base}/token"))
        .send_form(&[("client_id", client_id), ("client_secret", secret), ("refresh_token", refresh), ("grant_type", "refresh_token")])
        .map_err(google_error)?
        .into_json()
        .map_err(|e| e.to_string())?;
    r["access_token"].as_str().map(String::from).ok_or_else(|| "Google gaf geen toegangssleutel terug".to_string())
}

/// Trekt de toegang in bij Google (ontkoppelen).
pub fn revoke(token_base: &str, token: &str) -> Result<(), String> {
    agent(30).post(&format!("{token_base}/revoke")).send_form(&[("token", token)]).map_err(google_error)?;
    Ok(())
}

/// (kanaal-ID, kanaalnaam) van het ingelogde account.
pub fn channel(api_base: &str, token: &str) -> Result<(String, String), String> {
    let r: Value = agent(30)
        .get(&format!("{api_base}/youtube/v3/channels?part=snippet&mine=true"))
        .set("Authorization", &format!("Bearer {token}"))
        .call()
        .map_err(google_error)?
        .into_json()
        .map_err(|e| e.to_string())?;
    let item = &r["items"][0];
    match (item["id"].as_str(), item["snippet"]["title"].as_str()) {
        (Some(id), Some(title)) => Ok((id.into(), title.into())),
        _ => Err("Dit Google-account heeft nog geen YouTube-kanaal; maak er eerst een aan".into()),
    }
}

pub struct VideoMeta<'a> {
    pub title: &'a str,
    pub description: &'a str,
    pub privacy: &'a str,
}

/// Controleert titel, beschrijving en privacy volgens de regels van YouTube.
pub fn validate(meta: &VideoMeta) -> Result<(), String> {
    let t = meta.title.trim();
    if t.is_empty() || t.chars().count() > 100 {
        return Err("De titel moet 1 tot 100 tekens zijn".into());
    }
    if t.contains(['<', '>']) || meta.description.contains(['<', '>']) {
        return Err("YouTube staat de tekens < en > niet toe in titel of beschrijving".into());
    }
    if meta.description.len() > 5_000 {
        return Err("De beschrijving mag hooguit 5000 tekens zijn".into());
    }
    if !PRIVACY.contains(&meta.privacy) {
        return Err("Kies privé, verborgen of openbaar".into());
    }
    Ok(())
}

/// Plaatst een video (resumable upload) en geeft het video-ID van YouTube terug.
pub fn upload(api_base: &str, token: &str, file: &Path, meta: &VideoMeta) -> Result<String, String> {
    validate(meta)?;
    let bytes = std::fs::metadata(file).map_err(|_| format!("Videobestand niet gevonden: {}", file.display()))?.len();
    if bytes == 0 || bytes > MAX_BYTES {
        return Err("Het videobestand is leeg of te groot".into());
    }
    let body = json!({
        "snippet": { "title": meta.title.trim(), "description": meta.description, "categoryId": "22" },
        "status": { "privacyStatus": meta.privacy, "selfDeclaredMadeForKids": false }
    });
    let start = agent(60)
        .post(&format!("{api_base}/upload/youtube/v3/videos?uploadType=resumable&part=snippet,status"))
        .set("Authorization", &format!("Bearer {token}"))
        .set("X-Upload-Content-Type", "video/mp4")
        .set("X-Upload-Content-Length", &bytes.to_string())
        .send_json(body)
        .map_err(google_error)?;
    let location = start.header("Location").map(String::from).ok_or("YouTube gaf geen uploadadres terug")?;
    let mut data = Vec::new();
    std::fs::File::open(file).and_then(|mut f| f.read_to_end(&mut data)).map_err(|e| e.to_string())?;
    let r: Value = agent(1800)
        .put(&location)
        .set("Authorization", &format!("Bearer {token}"))
        .set("Content-Type", "video/mp4")
        .send_bytes(&data)
        .map_err(google_error)?
        .into_json()
        .map_err(|e| format!("Onverwacht antwoord van YouTube na het uploaden: {e}"))?;
    r["id"].as_str().filter(|id| !id.is_empty()).map(String::from).ok_or_else(|| "YouTube gaf geen video-ID terug; de upload is niet bevestigd".to_string())
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct VideoStatus {
    pub upload_status: String,
    pub privacy_status: String,
    pub views: Option<i64>,
    pub likes: Option<i64>,
    pub comments: Option<i64>,
}

fn count(v: &Value) -> Option<i64> {
    v.as_str().and_then(|s| s.parse().ok()).or(v.as_i64())
}

/// Status en cijfers van een video; None als YouTube de video niet (meer) kent.
pub fn video_status(api_base: &str, token: &str, id: &str) -> Result<Option<VideoStatus>, String> {
    let r: Value = agent(30)
        .get(&format!("{api_base}/youtube/v3/videos?part=status,statistics&id={}", crate::utm::encode(id)))
        .set("Authorization", &format!("Bearer {token}"))
        .call()
        .map_err(google_error)?
        .into_json()
        .map_err(|e| e.to_string())?;
    let item = &r["items"][0];
    if item.is_null() {
        return Ok(None);
    }
    Ok(Some(VideoStatus {
        upload_status: item["status"]["uploadStatus"].as_str().unwrap_or("").into(),
        privacy_status: item["status"]["privacyStatus"].as_str().unwrap_or("").into(),
        views: count(&item["statistics"]["viewCount"]),
        likes: count(&item["statistics"]["likeCount"]),
        comments: count(&item["statistics"]["commentCount"]),
    }))
}

pub fn watch_url(id: &str) -> String {
    format!("https://www.youtube.com/watch?v={id}")
}

#[cfg(test)]
pub mod tests {
    use super::*;
    use std::net::TcpStream;
    use std::sync::{Arc, Mutex};
    use std::thread;

    /// Testserver die meerdere verzoeken beantwoordt, ook met grote bodies en eigen headers.
    /// Geeft (adres, vastgelegde verzoeken: methode, pad, headers, lengte body).
    pub type Seen = Arc<Mutex<Vec<(String, String, String, usize)>>>;

    /// Antwoord van de testserver: (status, extra headers, body).
    pub type Response = (&'static str, Vec<(&'static str, String)>, String);

    pub fn server(responses: Vec<Response>) -> (String, Seen) {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        let seen: Seen = Arc::new(Mutex::new(Vec::new()));
        let log = seen.clone();
        let base = url.clone();
        thread::spawn(move || {
            for (status, headers, body) in responses {
                let (mut stream, _) = listener.accept().unwrap();
                let mut reader = BufReader::new(stream.try_clone().unwrap());
                let mut first = String::new();
                reader.read_line(&mut first).unwrap();
                let mut head = String::new();
                let mut len = 0usize;
                loop {
                    let mut l = String::new();
                    reader.read_line(&mut l).unwrap();
                    if l == "\r\n" || l.is_empty() {
                        break;
                    }
                    if let Some(v) = l.to_lowercase().strip_prefix("content-length:") {
                        len = v.trim().parse().unwrap();
                    }
                    head.push_str(&l);
                }
                let mut buf = vec![0u8; len];
                reader.read_exact(&mut buf).unwrap();
                let mut parts = first.split_whitespace();
                let (m, p) = (parts.next().unwrap_or("").to_string(), parts.next().unwrap_or("").to_string());
                log.lock().unwrap().push((m, p, format!("{head}\n{}", String::from_utf8_lossy(&buf[..buf.len().min(2000)])), len));
                let extra: String = headers.iter().map(|(k, v)| format!("{k}: {}\r\n", v.replace("{base}", &base))).collect();
                let resp = format!("HTTP/1.1 {status}\r\nContent-Type: application/json\r\n{extra}Content-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len());
                stream.write_all(resp.as_bytes()).unwrap();
            }
        });
        (url, seen)
    }

    #[test]
    fn pkce_en_inlogadres() {
        // Zelfde uitkomst als Python: base64.urlsafe_b64encode(hashlib.sha256(v).digest()) zonder '='
        assert_eq!(challenge("dBjftJeZ4CVP-mB92K27uhbUJU1p1r7wW1gFWFOEjXk"), "bwWFMyPfdG9qreDhH2lmftFx_dFeLDalzcT1gb_j68g");
        let (v, c) = pkce();
        assert_eq!(v.len(), 64);
        assert_eq!(challenge(&v), c);
        let url = auth_url("123.apps.googleusercontent.com", "http://127.0.0.1:5000", &c, "abc");
        assert!(url.starts_with(AUTH_URL));
        assert!(url.contains("redirect_uri=http%3A%2F%2F127.0.0.1%3A5000"));
        assert!(url.contains("code_challenge_method=S256") && url.contains("state=abc"));
        assert!(url.contains("youtube.upload") && !url.contains("auth%2Fyoutube%20") && !url.contains("force-ssl"));
    }

    fn redirect(port: u16, query: &str) {
        let mut s = TcpStream::connect(("127.0.0.1", port)).unwrap();
        write!(s, "GET /?{query} HTTP/1.1\r\nHost: localhost\r\n\r\n").unwrap();
        let mut out = String::new();
        let _ = s.read_to_string(&mut out);
    }

    #[test]
    fn terugkeer_uit_de_browser() {
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = l.local_addr().unwrap().port();
        thread::spawn(move || redirect(port, "state=goed&code=4%2F0Ab%2Bc"));
        assert_eq!(wait_for_code(&l, "goed", Duration::from_secs(5)).unwrap(), "4/0Ab+c");
        // Andere state: geweigerd
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = l.local_addr().unwrap().port();
        thread::spawn(move || redirect(port, "state=fout&code=x"));
        assert!(wait_for_code(&l, "goed", Duration::from_secs(5)).unwrap_err().contains("state"));
        // Geweigerd door de gebruiker
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = l.local_addr().unwrap().port();
        thread::spawn(move || redirect(port, "state=goed&error=access_denied"));
        assert_eq!(wait_for_code(&l, "goed", Duration::from_secs(5)).unwrap_err(), "Je hebt de toegang tot YouTube geweigerd");
        // Niemand komt terug
        let l = TcpListener::bind("127.0.0.1:0").unwrap();
        assert!(wait_for_code(&l, "goed", Duration::from_millis(300)).unwrap_err().contains("5 minuten"));
    }

    #[test]
    fn sleutels_ophalen_en_fouten() {
        let (url, seen) = server(vec![
            ("200 OK", vec![], r#"{"access_token":"a1","refresh_token":"r1","expires_in":3599}"#.into()),
            ("200 OK", vec![], r#"{"access_token":"a2","expires_in":3599}"#.into()),
            ("400 Bad Request", vec![], r#"{"error":"invalid_grant","error_description":"Token has been expired or revoked."}"#.into()),
        ]);
        assert_eq!(exchange_code(&url, "cid", "sec", "code", "ver", "http://127.0.0.1:1").unwrap(), "r1");
        assert_eq!(access_token(&url, "cid", "sec", "r1").unwrap(), "a2");
        assert!(access_token(&url, "cid", "sec", "r1").unwrap_err().contains("koppel YouTube opnieuw"));
        let s = seen.lock().unwrap();
        assert!(s[0].2.contains("code_verifier=ver") && s[0].2.contains("grant_type=authorization_code"));
        assert!(s[1].2.contains("grant_type=refresh_token"));
    }

    #[test]
    fn uploaden_met_video_id_en_controle() {
        let d = tempfile::tempdir().unwrap();
        let file = d.path().join("v.mp4");
        std::fs::write(&file, vec![7u8; 300_000]).unwrap();
        let (url, seen) = server(vec![
            ("200 OK", vec![("Location", "{base}/upload/sessie-1".into())], String::new()),
            ("200 OK", vec![], r#"{"id":"dQw4w9WgXcQ","status":{"uploadStatus":"uploaded","privacyStatus":"private"}}"#.into()),
            ("200 OK", vec![], r#"{"items":[{"id":"dQw4w9WgXcQ","status":{"uploadStatus":"processed","privacyStatus":"private"},"statistics":{"viewCount":"12","likeCount":"1","commentCount":"0"}}]}"#.into()),
            ("200 OK", vec![], r#"{"items":[]}"#.into()),
        ]);
        let meta = VideoMeta { title: "Bamboe telefoonhoes in 15 seconden", description: "Bekijk via https://winkel.nl", privacy: "public" };
        assert_eq!(upload(&url, "tok", &file, &meta).unwrap(), "dQw4w9WgXcQ");
        let st = video_status(&url, "tok", "dQw4w9WgXcQ").unwrap().unwrap();
        assert_eq!((st.upload_status.as_str(), st.privacy_status.as_str(), st.views), ("processed", "private", Some(12)));
        assert_eq!(video_status(&url, "tok", "weg").unwrap(), None);
        let s = seen.lock().unwrap();
        assert_eq!(s[0].0, "POST");
        assert!(s[0].1.contains("uploadType=resumable"));
        let head = s[0].2.to_lowercase();
        assert!(head.contains("authorization: bearer tok") && head.contains("x-upload-content-length: 300000"), "{}", s[0].2);
        assert!(s[0].2.contains("\"privacyStatus\":\"public\""));
        assert_eq!((s[1].0.as_str(), s[1].1.as_str(), s[1].3), ("PUT", "/upload/sessie-1", 300_000));
    }

    #[test]
    fn mislukte_upload_is_geen_succes() {
        let d = tempfile::tempdir().unwrap();
        let file = d.path().join("v.mp4");
        std::fs::write(&file, b"x").unwrap();
        let meta = VideoMeta { title: "Titel", description: "", privacy: "private" };
        // Quotum op
        let (url, _) = server(vec![("403 Forbidden", vec![], r#"{"error":{"code":403,"message":"quota","errors":[{"reason":"quotaExceeded"}]}}"#.into())]);
        assert!(upload(&url, "tok", &file, &meta).unwrap_err().contains("dagquotum"));
        // Geen uploadadres
        let (url, _) = server(vec![("200 OK", vec![], String::new())]);
        assert_eq!(upload(&url, "tok", &file, &meta).unwrap_err(), "YouTube gaf geen uploadadres terug");
        // Upload zonder ID
        let (url, _) = server(vec![("200 OK", vec![("Location", "{base}/u".into())], String::new()), ("200 OK", vec![], r#"{"kind":"youtube#video"}"#.into())]);
        assert!(upload(&url, "tok", &file, &meta).unwrap_err().contains("niet bevestigd"));
        // Ongeldige gegevens: geen verzoek
        assert!(validate(&VideoMeta { title: "a<b", description: "", privacy: "private" }).is_err());
        assert!(validate(&VideoMeta { title: &"x".repeat(101), description: "", privacy: "private" }).is_err());
        assert!(validate(&VideoMeta { title: "ok", description: "", privacy: "iedereen" }).is_err());
        assert!(upload("http://127.0.0.1:9", "tok", &d.path().join("bestaat-niet.mp4"), &meta).unwrap_err().contains("niet gevonden"));
    }
}
