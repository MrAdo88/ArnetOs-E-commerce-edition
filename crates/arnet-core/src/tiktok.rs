//! TikTok-koppeling voor de Growth Commander (fase 10.5): video's plaatsen via de officiële
//! Content Posting API (Direct Post), altijd na goedkeuring van de gebruiker.
//!
//! - Inloggen met Login Kit for Desktop: browser naar TikTok, terug naar 127.0.0.1 op deze pc, met
//!   PKCE (S256). Let op: TikTok wil de challenge **hex**-gecodeerd (niet base64url zoals Google).
//! - Rechten: `user.info.basic` (naam van het account) en `video.publish` (plaatsen); alleen bij "Koppel opnieuw
//!   met cijfers" (B350, alleen lezen) ook `user.info.stats` en `video.list`.
//! - Zolang de TikTok-app van de gebruiker niet door TikTok is gecontroleerd ("audit"), zijn alle
//!   plaatsingen **privé** (alleen zichtbaar voor de maker) en kan alleen naar een privé-account
//!   geplaatst worden. Dat zeggen we eerlijk.
//! - Uploaden: FILE_UPLOAD in stukken (5–64 MB per stuk, kleiner dan 5 MB in één keer). Daarna
//!   verwerkt TikTok de video; pas bij status PUBLISH_COMPLETE telt hij als geplaatst.

use serde::Serialize;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;
use std::time::Duration;

pub const AUTH_URL: &str = "https://www.tiktok.com/v2/auth/authorize/";
pub const API_BASE: &str = "https://open.tiktokapis.com";
pub const SCOPES: &str = "user.info.basic,video.publish";
/// B350: extra rechten om cijfers te lezen (volgers, likes; cijfers per video). Alleen bij "Koppel opnieuw met
/// cijfers": wie de Display API niet in de eigen TikTok-app heeft, kan zo gewoon blijven koppelen en plaatsen.
pub const STATS_SCOPES: &str = "user.info.stats,video.list";
/// Pad van het terugkeeradres; registreer in TikTok: http://127.0.0.1:*/callback/
pub const CALLBACK_PATH: &str = "/callback/";
pub const MAX_BYTES: u64 = 512 * 1024 * 1024;
const MB: u64 = 1_000_000;
/// Stukgrootte bij video's boven 64 MB (TikTok: 5–64 MB per stuk, laatste stuk tot 128 MB).
const CHUNK: u64 = 10 * MB;
/// Langste titel (TikTok: 2200 UTF-16-tekens).
pub const MAX_TITLE: usize = 2200;

fn agent(timeout_secs: u64) -> crate::http::Http {
    crate::http::agent(Duration::from_secs(timeout_secs))
}

/// Foutmelding uit een TikTok-antwoord: `{"error": {"code": "...", "message": "..."}}`.
pub(crate) fn api_error(code: &str, message: &str) -> String {
    match code {
        "access_token_invalid" | "invalid_grant" => "De TikTok-toegang is verlopen of ingetrokken — koppel TikTok opnieuw".into(),
        "scope_not_authorized" => "TikTok gaf geen toestemming om te plaatsen (video.publish); koppel opnieuw en sta plaatsen toe".into(),
        "unaudited_client_can_only_post_to_private_accounts" => {
            "Je TikTok-app is nog niet gecontroleerd door TikTok: dan kan ARNET alleen plaatsen op een privé-account. Zet je account op privé in de TikTok-app, of vraag de controle (audit) aan.".into()
        }
        "spam_risk_too_many_posts" => "TikTok staat vandaag geen plaatsingen meer toe voor dit account".into(),
        "spam_risk_user_banned_from_posting" => "Dit TikTok-account mag op dit moment niet plaatsen".into(),
        "rate_limit_exceeded" => "Te veel verzoeken aan TikTok; probeer het over een paar minuten opnieuw".into(),
        "privacy_level_option_mismatch" => "De gekozen zichtbaarheid is voor dit account niet toegestaan".into(),
        _ => format!("TikTok gaf een fout ({code}): {message}"),
    }
}

fn http_error(e: ureq::Error) -> String {
    match e {
        ureq::Error::Status(status, r) => {
            let body: Value = r.into_json().unwrap_or(Value::Null);
            let code = body["error"]["code"].as_str().or(body["error"].as_str()).unwrap_or("");
            let msg = body["error"]["message"].as_str().or(body["error_description"].as_str()).unwrap_or("onbekende fout");
            if code.is_empty() {
                format!("TikTok gaf foutcode {status}: {msg}")
            } else {
                api_error(code, msg)
            }
        }
        ureq::Error::Transport(t) => format!("TikTok is niet bereikbaar — controleer je internet (technisch: {})", t.kind()),
    }
}

/// Controleert `error.code` in een geslaagd HTTP-antwoord (TikTok geeft ook dan soms een fout).
fn checked(v: Value) -> Result<Value, String> {
    match v["error"]["code"].as_str() {
        None | Some("ok") | Some("") => Ok(v),
        Some(code) => Err(api_error(code, v["error"]["message"].as_str().unwrap_or(""))),
    }
}

/// PKCE voor TikTok-desktop: (verifier, challenge = hex(sha256(verifier))).
pub fn pkce() -> (String, String) {
    let verifier = crate::youtube::random_token(64);
    (verifier.clone(), challenge(&verifier))
}

pub fn challenge(verifier: &str) -> String {
    Sha256::digest(verifier.as_bytes()).iter().map(|b| format!("{b:02x}")).collect()
}

pub fn auth_url(client_key: &str, redirect: &str, challenge: &str, state: &str, met_cijfers: bool) -> String {
    let enc = crate::utm::encode;
    let scopes = if met_cijfers { format!("{SCOPES},{STATS_SCOPES}") } else { SCOPES.to_string() };
    format!(
        "{AUTH_URL}?client_key={}&scope={}&response_type=code&redirect_uri={}&state={}&code_challenge={}&code_challenge_method=S256",
        enc(client_key),
        enc(&scopes),
        enc(redirect),
        enc(state),
        enc(challenge)
    )
}

#[derive(Debug, PartialEq)]
pub struct Tokens {
    pub access: String,
    pub refresh: String,
    pub open_id: String,
}

fn tokens(v: Value) -> Result<Tokens, String> {
    let v = checked(v)?;
    match (v["access_token"].as_str(), v["refresh_token"].as_str()) {
        (Some(a), Some(r)) => Ok(Tokens { access: a.into(), refresh: r.into(), open_id: v["open_id"].as_str().unwrap_or("").into() }),
        _ => Err(api_error(v["error"].as_str().unwrap_or("geen_sleutel"), v["error_description"].as_str().unwrap_or("TikTok gaf geen sleutel terug"))),
    }
}

pub fn exchange_code(api: &str, client_key: &str, secret: &str, code: &str, verifier: &str, redirect: &str) -> Result<Tokens, String> {
    let r: Value = agent(30)
        .post(&format!("{api}/v2/oauth/token/"))
        .send_form(&[
            ("client_key", client_key),
            ("client_secret", secret),
            ("code", code),
            ("grant_type", "authorization_code"),
            ("redirect_uri", redirect),
            ("code_verifier", verifier),
        ])
        .map_err(http_error)?
        .into_json()
        .map_err(|e| e.to_string())?;
    tokens(r)
}

/// Verse toegangssleutel. TikTok kan een nieuwe vernieuwingssleutel teruggeven; die moet bewaard worden.
pub fn refresh(api: &str, client_key: &str, secret: &str, refresh_token: &str) -> Result<Tokens, String> {
    let r: Value = agent(30)
        .post(&format!("{api}/v2/oauth/token/"))
        .send_form(&[("client_key", client_key), ("client_secret", secret), ("grant_type", "refresh_token"), ("refresh_token", refresh_token)])
        .map_err(http_error)?
        .into_json()
        .map_err(|e| e.to_string())?;
    tokens(r)
}

pub fn revoke(api: &str, client_key: &str, secret: &str, token: &str) -> Result<(), String> {
    agent(30)
        .post(&format!("{api}/v2/oauth/revoke/"))
        .send_form(&[("client_key", client_key), ("client_secret", secret), ("token", token)])
        .map_err(http_error)?;
    Ok(())
}

fn post_json(url: &str, token: &str, body: Value) -> Result<Value, String> {
    let r: Value = agent(60)
        .post(url)
        .set("Authorization", &format!("Bearer {token}"))
        .set("Content-Type", "application/json; charset=UTF-8")
        .send_string(&body.to_string())
        .map_err(http_error)?
        .into_json()
        .map_err(|e| e.to_string())?;
    checked(r)
}

pub fn display_name(api: &str, token: &str) -> Result<String, String> {
    let r: Value = agent(30)
        .get(&format!("{api}/v2/user/info/?fields=open_id,display_name"))
        .set("Authorization", &format!("Bearer {token}"))
        .call()
        .map_err(http_error)?
        .into_json()
        .map_err(|e| e.to_string())?;
    Ok(checked(r)?["data"]["user"]["display_name"].as_str().unwrap_or("TikTok-account").to_string())
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct CreatorInfo {
    pub nickname: String,
    /// Toegestane zichtbaarheden voor dit account (PUBLIC_TO_EVERYONE, SELF_ONLY, …).
    pub privacy_options: Vec<String>,
    pub max_seconds: Option<i64>,
}

/// Wat dit account mag (verplicht vóór elke plaatsing).
pub fn creator_info(api: &str, token: &str) -> Result<CreatorInfo, String> {
    let v = post_json(&format!("{api}/v2/post/publish/creator_info/query/"), token, json!({}))?;
    let d = &v["data"];
    Ok(CreatorInfo {
        nickname: d["creator_nickname"].as_str().unwrap_or("").into(),
        privacy_options: d["privacy_level_options"].as_array().map(|a| a.iter().filter_map(|x| x.as_str().map(String::from)).collect()).unwrap_or_default(),
        max_seconds: d["max_video_post_duration_sec"].as_i64(),
    })
}

/// ARNET-zichtbaarheid → TikTok. "Verborgen" bestaat niet op TikTok.
pub fn privacy_level(privacy: &str) -> Result<&'static str, String> {
    match privacy {
        "private" => Ok("SELF_ONLY"),
        "public" => Ok("PUBLIC_TO_EVERYONE"),
        _ => Err("TikTok kent alleen privé (alleen jij) of openbaar".into()),
    }
}

/// (stukgrootte, aantal stukken) volgens de regels van TikTok.
pub fn chunks(size: u64) -> (u64, u64) {
    if size <= 64 * MB {
        (size, 1)
    } else {
        (CHUNK, size / CHUNK)
    }
}

/// Start de plaatsing en uploadt het bestand. Geeft de publish_id terug (om de status te volgen).
pub fn publish(api: &str, token: &str, file: &Path, title: &str, privacy: &str) -> Result<String, String> {
    let level = privacy_level(privacy)?;
    let size = std::fs::metadata(file).map_err(|_| "Het videobestand bestaat niet meer; maak de video opnieuw".to_string())?.len();
    if size == 0 || size > MAX_BYTES {
        return Err(format!("De video moet tussen 1 byte en {} MB zijn", MAX_BYTES / (1024 * 1024)));
    }
    let (chunk, count) = chunks(size);
    let v = post_json(
        &format!("{api}/v2/post/publish/video/init/"),
        token,
        json!({
            "post_info": { "title": title, "privacy_level": level, "disable_duet": false, "disable_stitch": false, "disable_comment": false },
            "source_info": { "source": "FILE_UPLOAD", "video_size": size, "chunk_size": chunk, "total_chunk_count": count }
        }),
    )?;
    let publish_id = v["data"]["publish_id"].as_str().ok_or("TikTok gaf geen publish_id terug")?.to_string();
    let upload_url = v["data"]["upload_url"].as_str().ok_or("TikTok gaf geen uploadadres terug")?.to_string();
    let mut f = std::fs::File::open(file).map_err(|e| e.to_string())?;
    for i in 0..count {
        let start = i * chunk;
        // Het laatste stuk neemt de rest mee.
        let end = if i + 1 == count { size } else { start + chunk };
        let mut buf = vec![0u8; (end - start) as usize];
        f.seek(SeekFrom::Start(start)).map_err(|e| e.to_string())?;
        f.read_exact(&mut buf).map_err(|e| e.to_string())?;
        agent(600)
            .put(&upload_url)
            .set("Content-Type", "video/mp4")
            .set("Content-Range", &format!("bytes {start}-{}/{size}", end - 1))
            .send_bytes(&buf)
            .map_err(|e| format!("Uploaden naar TikTok mislukte bij stuk {} van {count}: {}", i + 1, http_error(e)))?;
    }
    Ok(publish_id)
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct PostStatus {
    /// PROCESSING_UPLOAD | PUBLISH_COMPLETE | FAILED | SEND_TO_USER_INBOX | …
    pub status: String,
    pub fail_reason: Option<String>,
    /// Alleen bij openbare video's na de controle door TikTok.
    pub post_id: Option<String>,
}

pub fn status(api: &str, token: &str, publish_id: &str) -> Result<PostStatus, String> {
    let v = post_json(&format!("{api}/v2/post/publish/status/fetch/"), token, json!({ "publish_id": publish_id }))?;
    let d = &v["data"];
    Ok(PostStatus {
        status: d["status"].as_str().unwrap_or("").into(),
        fail_reason: d["fail_reason"].as_str().filter(|s| !s.is_empty()).map(String::from),
        // TikTok spelt het veld zo ("publicaly").
        post_id: d["publicaly_available_post_id"].as_array().and_then(|a| a.first()).map(|x| x.as_i64().map(|n| n.to_string()).or(x.as_str().map(String::from)).unwrap_or_default()),
    })
}

pub fn fail_text(reason: &str) -> String {
    match reason {
        "file_format_check_failed" => "TikTok accepteert het bestandsformaat niet".into(),
        "duration_check_failed" => "De video is te lang of te kort voor TikTok".into(),
        "frame_rate_check_failed" => "De beeldsnelheid wordt niet ondersteund door TikTok".into(),
        "picture_size_check_failed" => "Het beeldformaat wordt niet ondersteund door TikTok".into(),
        "publish_cancelled" => "De plaatsing is geannuleerd".into(),
        "auth_removed" => "De toegang van ARNET tot TikTok is ingetrokken".into(),
        r if r.starts_with("spam_risk") => "TikTok heeft de plaatsing tegengehouden (spamcontrole)".into(),
        other => format!("TikTok: {other}"),
    }
}

/// Link naar een openbare video (alleen als TikTok een post-ID gaf).
pub fn video_url(open_id_or_name: &str, post_id: &str) -> String {
    format!("https://www.tiktok.com/@{open_id_or_name}/video/{post_id}")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::youtube::tests::server;

    #[test]
    fn pkce_is_hex_voor_tiktok() {
        // sha256("abc") in hex
        assert_eq!(challenge("abc"), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
        let (v, c) = pkce();
        assert_eq!((v.len(), c.len()), (64, 64));
        let url = auth_url("key1", "http://127.0.0.1:5000/callback/", &c, "st", false);
        assert!(url.starts_with("https://www.tiktok.com/v2/auth/authorize/?client_key=key1&scope=user.info.basic%2Cvideo.publish&"), "{url}");
        // B350: de cijferrechten alleen als de gebruiker daarom vraagt.
        let met = auth_url("key1", "http://127.0.0.1:5000/callback/", &c, "st", true);
        assert!(met.contains("scope=user.info.basic%2Cvideo.publish%2Cuser.info.stats%2Cvideo.list&"), "{met}");
        assert!(url.contains("redirect_uri=http%3A%2F%2F127.0.0.1%3A5000%2Fcallback%2F") && url.contains("code_challenge_method=S256"));
    }

    #[test]
    fn stukken_volgens_de_regels() {
        assert_eq!(chunks(3 * MB), (3 * MB, 1));
        assert_eq!(chunks(64 * MB), (64 * MB, 1));
        // 50.000.123 bytes passen in één stuk (≤ 64 MB); 100.000.123 → 10 stukken van 10 MB, rest bij het laatste
        assert_eq!(chunks(100 * MB + 123), (10 * MB, 10));
        assert_eq!(privacy_level("unlisted").unwrap_err(), "TikTok kent alleen privé (alleen jij) of openbaar");
    }

    #[test]
    fn upload_en_status_volledig() {
        let dir = tempfile::tempdir().unwrap();
        let f = dir.path().join("v.mp4");
        std::fs::write(&f, vec![7u8; 1234]).unwrap();
        // Upload-server (los), daarna API-server met init en status.
        let (up, up_seen) = server(vec![("201 Created", vec![], String::new())]);
        let (api, seen) = server(vec![
            ("200 OK", vec![], json!({"data": {"publish_id": "v_pub_1", "upload_url": format!("{up}/upload/abc?sig=1")}, "error": {"code": "ok"}}).to_string()),
            ("200 OK", vec![], json!({"data": {"status": "PUBLISH_COMPLETE", "publicaly_available_post_id": [7300000000000000001_i64]}, "error": {"code": "ok"}}).to_string()),
        ]);
        assert_eq!(publish(&api, "tok", &f, "Titel", "private").unwrap(), "v_pub_1");
        let s = seen.lock().unwrap();
        assert_eq!(s[0].1, "/v2/post/publish/video/init/");
        assert!(s[0].2.contains("\"privacy_level\":\"SELF_ONLY\"") && s[0].2.contains("\"video_size\":1234") && s[0].2.contains("\"total_chunk_count\":1"), "{}", s[0].2);
        assert!(s[0].2.to_lowercase().contains("authorization: bearer tok"));
        drop(s);
        let u = up_seen.lock().unwrap();
        assert_eq!((u[0].0.as_str(), u[0].1.as_str(), u[0].3), ("PUT", "/upload/abc?sig=1", 1234));
        assert!(u[0].2.to_lowercase().contains("content-range: bytes 0-1233/1234"), "{}", u[0].2);
        drop(u);
        let st = status(&api, "tok", "v_pub_1").unwrap();
        assert_eq!(st, PostStatus { status: "PUBLISH_COMPLETE".into(), fail_reason: None, post_id: Some("7300000000000000001".into()) });
    }

    #[test]
    fn fouten_van_tiktok_begrijpelijk() {
        let dir = tempfile::tempdir().unwrap();
        let f = dir.path().join("v.mp4");
        std::fs::write(&f, b"x").unwrap();
        let (api, _) = server(vec![(
            "403 Forbidden",
            vec![],
            json!({"error": {"code": "unaudited_client_can_only_post_to_private_accounts", "message": "x"}}).to_string(),
        )]);
        assert!(publish(&api, "tok", &f, "t", "private").unwrap_err().contains("privé-account"));
        // Fout in een 200-antwoord
        let (api, _) = server(vec![("200 OK", vec![], json!({"data": {}, "error": {"code": "access_token_invalid", "message": "x"}}).to_string())]);
        assert!(status(&api, "tok", "p").unwrap_err().contains("koppel TikTok opnieuw"));
        assert!(publish(&api, "tok", &dir.path().join("weg.mp4"), "t", "private").unwrap_err().contains("bestaat niet meer"));
        assert!(fail_text("spam_risk_text").contains("spamcontrole"));
    }

    #[test]
    fn sleutels_ophalen_en_vernieuwen() {
        let (api, seen) = server(vec![
            ("200 OK", vec![], json!({"access_token": "act.1", "refresh_token": "rft.1", "open_id": "o1", "expires_in": 86400}).to_string()),
            ("200 OK", vec![], json!({"access_token": "act.2", "refresh_token": "rft.2", "open_id": "o1"}).to_string()),
            ("400 Bad Request", vec![], json!({"error": "invalid_grant", "error_description": "x"}).to_string()),
        ]);
        let t = exchange_code(&api, "key", "sec", "c%2A1", "ver", "http://127.0.0.1:1/callback/").unwrap();
        assert_eq!(t, Tokens { access: "act.1".into(), refresh: "rft.1".into(), open_id: "o1".into() });
        assert_eq!(refresh(&api, "key", "sec", "rft.1").unwrap().refresh, "rft.2");
        assert!(refresh(&api, "key", "sec", "rft.2").unwrap_err().contains("koppel TikTok opnieuw"));
        let s = seen.lock().unwrap();
        assert_eq!(s[0].1, "/v2/oauth/token/");
        assert!(s[0].2.contains("code_verifier=ver") && s[0].2.contains("grant_type=authorization_code") && s[0].2.contains("client_key=key"));
    }
}
