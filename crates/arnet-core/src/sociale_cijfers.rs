//! B350: cijfers van TikTok en Instagram **lezen** (nooit iets plaatsen of wijzigen).
//!
//! - TikTok: volgers, likes en aantal video's (`GET /v2/user/info/`, recht `user.info.stats`) en de
//!   laatste video's met weergaven, likes, reacties en keren gedeeld (`POST /v2/video/list/`, recht
//!   `video.list`). Die rechten vraagt ARNET alleen bij "Koppel opnieuw met cijfers" (`tiktok::STATS_SCOPES`),
//!   zodat gewoon koppelen en plaatsen blijft werken voor wie de Display API niet heeft.
//! - Instagram: volgers en aantal posts van het bedrijfs- of creatoraccount en de laatste posts met
//!   likes, reacties, moment en link (Graph API, met de paginasleutel uit `meta_posts`; recht
//!   `instagram_basic`, `pages_read_engagement` en meestal `pages_show_list`). Bereik en vertoningen (insights) leest ARNET niet:
//!   die vragen een extra recht (`instagram_manage_insights`).
//! - De laatste stand staat in `sociale-cijfers.json` in de gegevensmap (geen databasewijziging), per
//!   kanaal met het moment van ophalen en een eventuele fout. Een mislukte poging laat de vorige
//!   geslaagde stand staan, maar zegt eerlijk dat de laatste poging mislukte.
//! - Wat TikTok of Instagram niet teruggeeft, is `None` ("onbekend"), nooit 0.

use crate::store::{append_log, now, Paths, Settings};
use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::time::Duration;

pub const BESTAND: &str = "sociale-cijfers.json";
/// Zoveel laatste video's of posts per kanaal.
pub const AANTAL: usize = 10;
const TIKTOK_VELDEN: &str = "open_id,display_name,follower_count,following_count,likes_count,video_count";
const VIDEO_VELDEN: &str = "id,title,video_description,create_time,share_url,view_count,like_count,comment_count,share_count";
const IG_VELDEN: &str = "username,followers_count,follows_count,media_count";
const POST_VELDEN: &str = "id,caption,media_type,timestamp,permalink,like_count,comments_count";

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct Stand {
    pub tiktok: Option<Kanaal<TiktokCijfers>>,
    pub instagram: Option<Kanaal<InstagramCijfers>>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Kanaal<T> {
    /// Laatste poging (UTC).
    pub poging_op: String,
    /// Laatste geslaagde ophaalactie (UTC); `None` = nog nooit gelukt.
    pub opgehaald_op: Option<String>,
    /// Fout van de laatste poging; `None` als die lukte.
    pub fout: Option<String>,
    /// Cijfers van de laatste geslaagde poging.
    pub cijfers: Option<T>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct TiktokCijfers {
    pub account: String,
    pub volgers: Option<i64>,
    pub volgend: Option<i64>,
    pub likes: Option<i64>,
    pub aantal_videos: Option<i64>,
    /// Waarom het profiel (volgers, likes) niet gelezen kon worden, als de video's wel lukten.
    pub profiel_fout: Option<String>,
    pub videos: Vec<TiktokVideo>,
    /// Waarom de video's niet gelezen konden worden, als het profiel wel lukte.
    pub videos_fout: Option<String>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct TiktokVideo {
    pub id: String,
    pub titel: String,
    /// Moment van plaatsen (UTC), als TikTok het gaf.
    pub geplaatst_op: Option<String>,
    pub link: Option<String>,
    pub weergaven: Option<i64>,
    pub likes: Option<i64>,
    pub reacties: Option<i64>,
    pub gedeeld: Option<i64>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct InstagramCijfers {
    pub account: String,
    pub volgers: Option<i64>,
    pub volgend: Option<i64>,
    pub aantal_posts: Option<i64>,
    pub profiel_fout: Option<String>,
    pub posts: Vec<InstagramPost>,
    pub posts_fout: Option<String>,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
pub struct InstagramPost {
    pub id: String,
    pub tekst: String,
    pub soort: String,
    pub geplaatst_op: Option<String>,
    pub link: Option<String>,
    /// `None` als de maker de likes verbergt of Instagram ze niet gaf.
    pub likes: Option<i64>,
    pub reacties: Option<i64>,
}

fn agent() -> crate::http::Http {
    crate::http::agent(Duration::from_secs(30))
}

// --- TikTok ---

/// Foutmelding van TikTok, met het recht dat nodig is als dat ontbreekt.
fn tiktok_fout(code: &str, message: &str, wat: &str, recht: &str) -> String {
    match code {
        "scope_not_authorized" | "scope_permission_missed" => format!(
            "TikTok gaf geen toestemming om {wat} te lezen: het recht {recht} ontbreekt. Zet {recht} aan in je app op developers.tiktok.com (product Display API) en klik daarna bij Groei → Koppelingen voor Groei → TikTok op \"Koppel opnieuw met cijfers\"."
        ),
        _ => crate::tiktok::api_error(code, message),
    }
}

fn tiktok_antwoord(r: Result<ureq::Response, ureq::Error>, wat: &str, recht: &str) -> Result<Value, String> {
    let v: Value = match r {
        Ok(r) => r.into_json().map_err(|_| "TikTok gaf een onverwacht antwoord".to_string())?,
        Err(ureq::Error::Status(status, r)) => {
            let body: Value = r.into_json().unwrap_or(Value::Null);
            let code = body["error"]["code"].as_str().unwrap_or("");
            let msg = body["error"]["message"].as_str().unwrap_or("onbekende fout");
            return Err(if code.is_empty() { format!("TikTok gaf foutcode {status}: {msg}") } else { tiktok_fout(code, msg, wat, recht) });
        }
        Err(ureq::Error::Transport(t)) => return Err(format!("TikTok is niet bereikbaar — controleer je internet (technisch: {})", t.kind())),
    };
    match v["error"]["code"].as_str() {
        None | Some("ok") | Some("") => Ok(v),
        Some(code) => Err(tiktok_fout(code, v["error"]["message"].as_str().unwrap_or(""), wat, recht)),
    }
}

fn utc_van_unix(secs: Option<i64>) -> Option<String> {
    secs.and_then(|s| chrono::DateTime::from_timestamp(s, 0)).map(|t| t.to_rfc3339_opts(chrono::SecondsFormat::Secs, true))
}

/// Profiel en laatste video's van TikTok. Lukt één van beide, dan telt het als gelukt (met de reden
/// waarom het andere ontbreekt); lukken ze allebei niet, dan is het een fout.
pub fn haal_tiktok(api: &str, token: &str, account: &str) -> Result<TiktokCijfers, String> {
    let api = api.trim_end_matches('/');
    let bearer = format!("Bearer {token}");
    let profiel = tiktok_antwoord(
        agent().get(&format!("{api}/v2/user/info/")).query("fields", TIKTOK_VELDEN).set("Authorization", &bearer).call(),
        "volgers en likes",
        "user.info.stats",
    );
    let videos = tiktok_antwoord(
        agent()
            .post(&format!("{api}/v2/video/list/"))
            .query("fields", VIDEO_VELDEN)
            .set("Authorization", &bearer)
            .set("Content-Type", "application/json; charset=UTF-8")
            .send_string(&json!({ "max_count": AANTAL }).to_string()),
        "je video's",
        "video.list",
    );
    if let (Err(a), Err(b)) = (&profiel, &videos) {
        return Err(if a == b { a.clone() } else { format!("{a} Ook de video's lukten niet: {b}") });
    }
    let mut c = TiktokCijfers { account: account.to_string(), ..Default::default() };
    match profiel {
        Ok(v) => {
            let u = &v["data"]["user"];
            if let Some(n) = u["display_name"].as_str().filter(|n| !n.is_empty()) {
                c.account = n.to_string();
            }
            c.volgers = u["follower_count"].as_i64();
            c.volgend = u["following_count"].as_i64();
            c.likes = u["likes_count"].as_i64();
            c.aantal_videos = u["video_count"].as_i64();
        }
        Err(e) => c.profiel_fout = Some(e),
    }
    match videos {
        Ok(v) => {
            c.videos = v["data"]["videos"]
                .as_array()
                .map(|l| {
                    l.iter()
                        .take(AANTAL)
                        .map(|x| TiktokVideo {
                            id: x["id"].as_str().map(String::from).or_else(|| x["id"].as_i64().map(|n| n.to_string())).unwrap_or_default(),
                            titel: x["title"].as_str().filter(|t| !t.is_empty()).or(x["video_description"].as_str()).unwrap_or("").chars().take(150).collect(),
                            geplaatst_op: utc_van_unix(x["create_time"].as_i64()),
                            link: x["share_url"].as_str().map(String::from),
                            weergaven: x["view_count"].as_i64(),
                            likes: x["like_count"].as_i64(),
                            reacties: x["comment_count"].as_i64(),
                            gedeeld: x["share_count"].as_i64(),
                        })
                        .collect()
                })
                .unwrap_or_default();
        }
        Err(e) => c.videos_fout = Some(e),
    }
    Ok(c)
}

// --- Instagram ---

fn meta_fout(status: Option<u16>, body: &Value, wat: &str) -> String {
    let e = &body["error"];
    let code = e["code"].as_i64().unwrap_or(0);
    let msg = e["message"].as_str().unwrap_or("onbekende fout");
    match code {
        190 => "De Facebook-paginasleutel is verlopen of ingetrokken — sla een nieuwe paginasleutel op (pagina Apps)".into(),
        10 | 200..=299 => format!(
            "Meta gaf geen toestemming om {wat} te lezen. Nodig: de rechten instagram_basic en pages_read_engagement in je Meta-app; maak daarna een nieuwe paginasleutel en sla die op (pagina Apps). (Meta: {msg})"
        ),
        4 | 17 | 32 | 613 => "Te veel verzoeken aan Instagram; probeer het over een uur opnieuw".into(),
        _ => match status {
            Some(s) => format!("Instagram gaf foutcode {s}: {msg}"),
            None => format!("Instagram gaf een fout: {msg}"),
        },
    }
}

fn meta_get(url: &str, fields: &str, extra: &[(&str, &str)], token: &str, wat: &str) -> Result<Value, String> {
    let mut req = agent().get(url).query("fields", fields).query("access_token", token);
    for (k, v) in extra {
        req = req.query(k, v);
    }
    let v: Value = match req.call() {
        Ok(r) => r.into_json().map_err(|_| "Instagram gaf een onverwacht antwoord".to_string())?,
        Err(ureq::Error::Status(status, r)) => return Err(meta_fout(Some(status), &r.into_json().unwrap_or(Value::Null), wat)),
        Err(ureq::Error::Transport(t)) => return Err(format!("Instagram is niet bereikbaar — controleer je internet (technisch: {})", t.kind())),
    };
    if v.get("error").is_some() {
        return Err(meta_fout(None, &v, wat));
    }
    Ok(v)
}

/// Profiel en laatste posts van het Instagram-bedrijfs- of creatoraccount. `graph` is het Graph-adres
/// met versie (zoals bij `meta_posts`).
pub fn haal_instagram(graph: &str, token: &str, ig_id: &str, account: &str) -> Result<InstagramCijfers, String> {
    let base = format!("{}/{}", graph.trim_end_matches('/'), ig_id);
    let profiel = meta_get(&base, IG_VELDEN, &[], token, "de volgers van je Instagram-account");
    let limit = AANTAL.to_string();
    let posts = meta_get(&format!("{base}/media"), POST_VELDEN, &[("limit", &limit)], token, "je Instagram-posts");
    if let (Err(a), Err(b)) = (&profiel, &posts) {
        return Err(if a == b { a.clone() } else { format!("{a} Ook de posts lukten niet: {b}") });
    }
    let mut c = InstagramCijfers { account: account.to_string(), ..Default::default() };
    match profiel {
        Ok(v) => {
            if let Some(n) = v["username"].as_str().filter(|n| !n.is_empty()) {
                c.account = n.to_string();
            }
            c.volgers = v["followers_count"].as_i64();
            c.volgend = v["follows_count"].as_i64();
            c.aantal_posts = v["media_count"].as_i64();
        }
        Err(e) => c.profiel_fout = Some(e),
    }
    match posts {
        Ok(v) => {
            c.posts = v["data"]
                .as_array()
                .map(|l| {
                    l.iter()
                        .take(AANTAL)
                        .map(|x| InstagramPost {
                            id: x["id"].as_str().unwrap_or("").to_string(),
                            tekst: x["caption"].as_str().unwrap_or("").chars().take(150).collect(),
                            soort: x["media_type"].as_str().unwrap_or("").to_string(),
                            geplaatst_op: x["timestamp"].as_str().and_then(|t| chrono::DateTime::parse_from_str(t, "%Y-%m-%dT%H:%M:%S%z").ok()).map(|t| {
                                t.with_timezone(&chrono::Utc).to_rfc3339_opts(chrono::SecondsFormat::Secs, true)
                            }),
                            link: x["permalink"].as_str().map(String::from),
                            likes: x["like_count"].as_i64(),
                            reacties: x["comments_count"].as_i64(),
                        })
                        .collect()
                })
                .unwrap_or_default();
        }
        Err(e) => c.posts_fout = Some(e),
    }
    Ok(c)
}

// --- Bewaren ---

fn bestand(paths: &Paths) -> std::path::PathBuf {
    paths.data_dir.join(BESTAND)
}

/// De bewaarde stand; ontbreekt het bestand (of is het onleesbaar), dan is er nog niets opgehaald.
pub fn lees(paths: &Paths) -> Stand {
    std::fs::read_to_string(bestand(paths)).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
}

fn bewaar(paths: &Paths, stand: &Stand) -> Result<(), String> {
    crate::store::write_json(&bestand(paths), stand)
}

/// Nieuwe stand van een kanaal na een poging: bij een fout blijven de vorige cijfers staan.
pub fn werk_bij<T>(oud: Option<Kanaal<T>>, uitkomst: Result<T, String>, moment: &str) -> Kanaal<T> {
    match uitkomst {
        Ok(c) => Kanaal { poging_op: moment.to_string(), opgehaald_op: Some(moment.to_string()), fout: None, cijfers: Some(c) },
        Err(e) => {
            let (opgehaald_op, cijfers) = oud.map(|o| (o.opgehaald_op, o.cijfers)).unwrap_or((None, None));
            Kanaal { poging_op: moment.to_string(), opgehaald_op, fout: Some(e), cijfers }
        }
    }
}

/// Welke kanalen gekoppeld zijn: (TikTok-accountnaam, (Instagram-ID, gebruikersnaam)).
fn gekoppeld(conn: &Connection) -> (Option<String>, Option<(String, String)>) {
    let tiktok = crate::growth_channels::tiktok_account(conn).ok().flatten().map(|a| a.display_name);
    let instagram = crate::meta_posts::instagram(conn).ok().flatten();
    (tiktok, instagram)
}

/// Voor het scherm Groei: welke kanalen gekoppeld zijn, met de bewaarde stand.
#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Overzicht {
    pub tiktok_gekoppeld: bool,
    pub instagram_gekoppeld: bool,
    pub stand: Stand,
}

pub fn overzicht(conn: &Connection, paths: &Paths) -> Overzicht {
    let (tt, ig) = gekoppeld(conn);
    Overzicht { tiktok_gekoppeld: tt.is_some(), instagram_gekoppeld: ig.is_some(), stand: lees(paths) }
}

type Haal<'a, T> = Option<&'a dyn Fn() -> Result<T, String>>;

/// Eén ophaalronde voor de gegeven kanalen; schrijft de stand en een regel in het actielogboek.
fn ronde(paths: &Paths, wie: &str, tiktok: Haal<TiktokCijfers>, instagram: Haal<InstagramCijfers>) -> Result<Stand, String> {
    let moment = now();
    // Eerst ophalen (dat duurt), dan het bestand opnieuw lezen en alleen de eigen kanalen vervangen:
    // zo overschrijft deze ronde geen kanaal dat een andere ronde of een ontkoppeling intussen bijwerkte.
    let tt = tiktok.map(|f| f());
    let ig = instagram.map(|f| f());
    let mut stand = lees(paths);
    let mut regels = Vec::new();
    if let Some(r) = tt {
        let k = werk_bij(stand.tiktok.take(), r, &moment);
        regels.push(match &k.fout {
            Some(e) => format!("TikTok mislukt: {e}"),
            None => "TikTok gelezen".to_string(),
        });
        stand.tiktok = Some(k);
    }
    if let Some(r) = ig {
        let k = werk_bij(stand.instagram.take(), r, &moment);
        regels.push(match &k.fout {
            Some(e) => format!("Instagram mislukt: {e}"),
            None => "Instagram gelezen".to_string(),
        });
        stand.instagram = Some(k);
    }
    bewaar(paths, &stand)?;
    append_log(paths, wie, "Cijfers van sociale media opgehaald (alleen lezen)", &regels.join("; "))?;
    Ok(stand)
}

/// Kanaal ontkoppeld: de oude stand weghalen, zodat die nooit als huidige stand getoond wordt.
pub fn vergeet(paths: &Paths, kanaal: &str) -> Result<(), String> {
    if !bestand(paths).exists() {
        return Ok(());
    }
    let mut stand = lees(paths);
    let weg = match kanaal {
        "tiktok" => stand.tiktok.take().is_some(),
        "instagram" => stand.instagram.take().is_some(),
        _ => false,
    };
    if weg {
        bewaar(paths, &stand)?;
    }
    Ok(())
}

fn echte_tiktok<'a>(settings: &'a Settings, endpoints: &'a crate::ai::Endpoints, naam: String) -> impl Fn() -> Result<TiktokCijfers, String> + 'a {
    move || {
        let c = crate::growth_channels::tiktok_client(settings, endpoints)?;
        haal_tiktok(&c.api, &c.token, &naam)
    }
}

fn echte_instagram<'a>(endpoints: &'a crate::ai::Endpoints, ig: (String, String)) -> impl Fn() -> Result<InstagramCijfers, String> + 'a {
    move || {
        let token = crate::secrets::get(crate::meta_posts::SECRET)?.ok_or("De Facebook-paginasleutel ontbreekt; sla die op bij Apps")?;
        haal_instagram(&endpoints.meta, &token, &ig.0, &ig.1)
    }
}

/// Op verzoek van de gebruiker (knop "Cijfers ophalen"): alle gekoppelde kanalen lezen.
pub fn ophalen(conn: &Connection, paths: &Paths, settings: &Settings, endpoints: &crate::ai::Endpoints) -> Result<Stand, String> {
    let (tt, ig) = gekoppeld(conn);
    if tt.is_none() && ig.is_none() {
        return Err("Koppel eerst TikTok (Groei → Koppelingen voor Groei) of Instagram (pagina Apps → Meta); dan kan ARNET de cijfers lezen".into());
    }
    let t = tt.map(|n| echte_tiktok(settings, endpoints, n));
    let i = ig.map(|x| echte_instagram(endpoints, x));
    ronde(paths, "gebruiker", t.as_ref().map(|f| f as &dyn Fn() -> _), i.as_ref().map(|f| f as &dyn Fn() -> _))
}

/// Na een mislukte poging (of mislukt bewaren) zoveel minuten wachten voor de volgende.
pub const OPNIEUW_NA_FOUT_MIN: i64 = 120;

/// Moet de runtime dit kanaal nu lezen? Ja als er vandaag (lokale dag) nog geen poging was, of als de
/// laatste poging mislukte en al ±2 uur geleden is (een fout blokkeert dus niet de hele dag).
fn nodig<T>(k: &Option<Kanaal<T>>) -> bool {
    k.as_ref().is_none_or(|k| k.poging_op < crate::db::local_day_start() || (k.fout.is_some() && k.poging_op < crate::store::minutes_ago(OPNIEUW_NA_FOUT_MIN)))
}

/// Mislukt bewaren (bijv. schijf vol)? Dan staat de poging niet in het bestand; onthoud haar in het geheugen
/// per gegevensmap, zodat de runtime niet elke ronde opnieuw het netwerk op gaat en het logboek volschrijft.
static BEWAREN_MISLUKT: std::sync::Mutex<std::collections::BTreeMap<std::path::PathBuf, String>> = std::sync::Mutex::new(std::collections::BTreeMap::new());

fn bewaren_onlangs_mislukt(paths: &Paths) -> bool {
    BEWAREN_MISLUKT.lock().map(|m| m.get(&paths.data_dir).is_some_and(|t| *t >= crate::store::minutes_ago(OPNIEUW_NA_FOUT_MIN))).unwrap_or(false)
}

/// Agent-runtime: één keer per dag de gekoppelde kanalen lezen (na een fout opnieuw na ±2 uur).
/// Geeft `true` als er een ronde was.
pub fn dagelijks(conn: &Connection, paths: &Paths, settings: &Settings, endpoints: &crate::ai::Endpoints) -> Result<bool, String> {
    if bewaren_onlangs_mislukt(paths) {
        return Ok(false);
    }
    let (tt, ig) = gekoppeld(conn);
    let stand = lees(paths);
    let tt = tt.filter(|_| nodig(&stand.tiktok));
    let ig = ig.filter(|_| nodig(&stand.instagram));
    if tt.is_none() && ig.is_none() {
        return Ok(false);
    }
    let t = tt.map(|n| echte_tiktok(settings, endpoints, n));
    let i = ig.map(|x| echte_instagram(endpoints, x));
    match ronde(paths, crate::growth::AGENT_ID, t.as_ref().map(|f| f as &dyn Fn() -> _), i.as_ref().map(|f| f as &dyn Fn() -> _)) {
        Ok(_) => {
            if let Ok(mut m) = BEWAREN_MISLUKT.lock() {
                m.remove(&paths.data_dir);
            }
            Ok(true)
        }
        Err(e) => {
            if let Ok(mut m) = BEWAREN_MISLUKT.lock() {
                m.insert(paths.data_dir.clone(), now());
            }
            Err(e)
        }
    }
}

// --- Feit voor ARIA ---

fn lokaal(utc: &str) -> String {
    chrono::DateTime::parse_from_rfc3339(utc).map(|t| t.with_timezone(&chrono::Local).format("%d-%m-%Y %H:%M").to_string()).unwrap_or_else(|_| utc.to_string())
}

fn getal(n: Option<i64>) -> String {
    n.map(|n| n.to_string()).unwrap_or_else(|| "onbekend".into())
}

fn tiktok_tekst(c: &TiktokCijfers) -> String {
    let mut s = match &c.profiel_fout {
        Some(e) => format!("volgers en likes niet gelezen ({e})"),
        None => format!("{} volgers, {} likes in totaal, {} video's", getal(c.volgers), getal(c.likes), getal(c.aantal_videos)),
    };
    match &c.videos_fout {
        Some(e) => s.push_str(&format!("; video's niet gelezen ({e})")),
        None if c.videos.is_empty() => s.push_str("; geen video's gevonden"),
        None => {
            let l: Vec<String> = c
                .videos
                .iter()
                .map(|v| {
                    format!(
                        "\"{}\"{}: {} weergaven, {} likes, {} reacties, {} keer gedeeld",
                        if v.titel.is_empty() { "(zonder titel)" } else { &v.titel },
                        v.geplaatst_op.as_deref().map(|t| format!(" ({})", lokaal(t))).unwrap_or_default(),
                        getal(v.weergaven),
                        getal(v.likes),
                        getal(v.reacties),
                        getal(v.gedeeld)
                    )
                })
                .collect();
            s.push_str(&format!(". Laatste video's: {}", l.join("; ")));
        }
    }
    s
}

fn instagram_tekst(c: &InstagramCijfers) -> String {
    let mut s = match &c.profiel_fout {
        Some(e) => format!("volgers niet gelezen ({e})"),
        None => format!("{} volgers, {} posts", getal(c.volgers), getal(c.aantal_posts)),
    };
    match &c.posts_fout {
        Some(e) => s.push_str(&format!("; posts niet gelezen ({e})")),
        None if c.posts.is_empty() => s.push_str("; geen posts gevonden"),
        None => {
            let l: Vec<String> = c
                .posts
                .iter()
                .map(|p| {
                    format!(
                        "\"{}\"{}: {} likes, {} reacties",
                        if p.tekst.is_empty() { "(zonder tekst)" } else { &p.tekst },
                        p.geplaatst_op.as_deref().map(|t| format!(" ({})", lokaal(t))).unwrap_or_default(),
                        getal(p.likes),
                        getal(p.reacties)
                    )
                })
                .collect();
            s.push_str(&format!(". Laatste posts: {}", l.join("; ")));
        }
    }
    s
}

fn kanaal_tekst<T>(naam: &str, gekoppeld: bool, k: &Option<Kanaal<T>>, tekst: impl Fn(&T) -> String) -> String {
    match k {
        _ if !gekoppeld => format!("  • {naam}: niet (meer) gekoppeld; geen actuele cijfers."),
        None => format!("  • {naam}: gekoppeld, maar nog niet opgehaald; er zijn dus nog geen cijfers (knop \"Cijfers ophalen\" bij Groei)."),
        Some(k) => {
            let laatst = match (&k.opgehaald_op, &k.cijfers) {
                (Some(t), Some(c)) => format!("stand van {}: {}", lokaal(t), tekst(c)),
                _ => "nog nooit gelukt op te halen; er zijn dus geen cijfers".into(),
            };
            match &k.fout {
                Some(e) => format!("  • {naam}: laatste poging ({}) mislukt: {e}. Laatst gelukte {laatst}.", lokaal(&k.poging_op)),
                None => format!("  • {naam}: {laatst}."),
            }
        }
    }
}

/// Feit voor ARIA met de bewaarde stand (nooit 0 als er niets is).
pub fn feit(conn: &Connection, paths: &Paths) -> String {
    let (tt, ig) = gekoppeld(conn);
    let stand = lees(paths);
    [
        "- Cijfers van TikTok en Instagram (door ARNET gelezen, alleen lezen; noem alleen deze cijfers, met de datum, en verzin er geen bij):".to_string(),
        kanaal_tekst("TikTok", tt.is_some(), &stand.tiktok, |c| format!("@{}: {}", c.account, tiktok_tekst(c))),
        kanaal_tekst("Instagram", ig.is_some(), &stand.instagram, |c| format!("@{}: {}", c.account, instagram_tekst(c))),
        "  • Bereik en vertoningen van Instagram en cijfers van Twitch leest ARNET niet.".to_string(),
    ]
    .join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::youtube::tests::server;

    fn ok(v: Value) -> crate::youtube::tests::Response {
        ("200 OK", vec![], v.to_string())
    }

    fn paths() -> (tempfile::TempDir, Paths) {
        let d = tempfile::tempdir().unwrap();
        let p = Paths { config_dir: d.path().join("c"), data_dir: d.path().join("d") };
        (d, p)
    }

    #[test]
    fn tiktok_profiel_en_videos() {
        let (api, seen) = server(vec![
            ok(json!({"data": {"user": {"open_id": "o1", "display_name": "groenetanden", "follower_count": 1250, "following_count": 3, "likes_count": 9800, "video_count": 42}}, "error": {"code": "ok"}})),
            ok(json!({"data": {"videos": [
                {"id": "7300000000000000001", "title": "Bamboe hoes", "create_time": 1764230400, "share_url": "https://www.tiktok.com/@x/video/1", "view_count": 3000, "like_count": 120, "comment_count": 8, "share_count": 0},
                {"id": "7300000000000000002", "title": "", "video_description": "Zonder titel", "view_count": 50}
            ], "cursor": 0, "has_more": false}, "error": {"code": "ok"}})),
        ]);
        let c = haal_tiktok(&api, "tok", "oud").unwrap();
        assert_eq!((c.account.as_str(), c.volgers, c.likes, c.aantal_videos), ("groenetanden", Some(1250), Some(9800), Some(42)));
        assert_eq!(c.videos.len(), 2);
        assert_eq!(c.videos[0].weergaven, Some(3000));
        assert_eq!(c.videos[0].gedeeld, Some(0), "een echte 0 blijft 0");
        assert_eq!(c.videos[0].geplaatst_op.as_deref(), Some("2025-11-27T08:00:00Z"));
        assert_eq!((c.videos[1].titel.as_str(), c.videos[1].likes), ("Zonder titel", None), "ontbreekt = onbekend, geen 0");
        let s = seen.lock().unwrap();
        assert!(s[0].1.starts_with("/v2/user/info/?fields=") && s[0].1.contains("follower_count") && s[0].2.to_lowercase().contains("authorization: bearer tok"));
        assert_eq!(s[1].0, "POST");
        assert!(s[1].1.starts_with("/v2/video/list/?fields=") && s[1].1.contains("view_count") && s[1].2.contains("\"max_count\":10"));
    }

    #[test]
    fn tiktok_ontbrekend_recht_geeft_melding_geen_nullen() {
        // Profiel zonder user.info.stats (fout in een 401), video's lukken wel.
        let (api, _) = server(vec![
            ("401 Unauthorized", vec![], json!({"error": {"code": "scope_not_authorized", "message": "x"}}).to_string()),
            ok(json!({"data": {"videos": []}, "error": {"code": "ok"}})),
        ]);
        let c = haal_tiktok(&api, "tok", "acc").unwrap();
        assert_eq!((c.volgers, c.likes), (None, None));
        let e = c.profiel_fout.unwrap();
        assert!(e.contains("user.info.stats") && e.contains("Koppel opnieuw met cijfers") && e.contains("developers.tiktok.com"), "{e}");
        assert!(c.videos_fout.is_none());
        // Beide rechten missen (ook als fout in een 200-antwoord): geen cijfers, één duidelijke fout.
        let (api, _) = server(vec![
            ok(json!({"data": {}, "error": {"code": "scope_not_authorized", "message": "x"}})),
            ok(json!({"data": {}, "error": {"code": "scope_not_authorized", "message": "x"}})),
        ]);
        let e = haal_tiktok(&api, "tok", "acc").unwrap_err();
        assert!(e.contains("user.info.stats") && e.contains("video.list"), "{e}");
        // Verlopen toegang
        let (api, _) = server(vec![
            ("401 Unauthorized", vec![], json!({"error": {"code": "access_token_invalid", "message": "x"}}).to_string()),
            ("401 Unauthorized", vec![], json!({"error": {"code": "access_token_invalid", "message": "x"}}).to_string()),
        ]);
        assert!(haal_tiktok(&api, "tok", "acc").unwrap_err().contains("koppel TikTok opnieuw"));
    }

    #[test]
    fn instagram_profiel_en_posts() {
        let (graph, seen) = server(vec![
            ok(json!({"username": "groenetanden", "followers_count": 830, "follows_count": 12, "media_count": 57, "id": "1784"})),
            ok(json!({"data": [
                {"id": "m1", "caption": "Nieuw: bamboe!", "media_type": "IMAGE", "timestamp": "2026-11-26T09:15:00+0000", "permalink": "https://www.instagram.com/p/abc/", "like_count": 64, "comments_count": 5},
                {"id": "m2", "media_type": "VIDEO", "timestamp": "2026-11-20T18:00:00+0000", "comments_count": 0}
            ]})),
        ]);
        let c = haal_instagram(&format!("{graph}/v25.0/"), "ptok", "1784", "oud").unwrap();
        assert_eq!((c.account.as_str(), c.volgers, c.aantal_posts), ("groenetanden", Some(830), Some(57)));
        assert_eq!(c.posts[0].geplaatst_op.as_deref(), Some("2026-11-26T09:15:00Z"));
        assert_eq!((c.posts[0].likes, c.posts[1].likes, c.posts[1].reacties), (Some(64), None, Some(0)), "verborgen likes = onbekend");
        let s = seen.lock().unwrap();
        assert!(s[0].1.starts_with("/v25.0/1784?fields=username%2Cfollowers_count") && s[0].1.contains("access_token=ptok"), "{}", s[0].1);
        assert!(s[1].1.starts_with("/v25.0/1784/media?fields=") && s[1].1.contains("like_count") && s[1].1.contains("limit=10"), "{}", s[1].1);
    }

    #[test]
    fn instagram_fouten_begrijpelijk() {
        let perm = json!({"error": {"message": "(#10) Application does not have permission", "type": "OAuthException", "code": 10}}).to_string();
        let (graph, _) = server(vec![("403 Forbidden", vec![], perm.clone()), ("403 Forbidden", vec![], perm)]);
        let e = haal_instagram(&graph, "t", "1784", "a").unwrap_err();
        assert!(e.contains("instagram_basic") && e.contains("pages_read_engagement"), "{e}");
        let exp = json!({"error": {"message": "Session has expired", "code": 190}}).to_string();
        let (graph, _) = server(vec![("400 Bad Request", vec![], exp.clone()), ("400 Bad Request", vec![], exp)]);
        assert!(haal_instagram(&graph, "t", "1784", "a").unwrap_err().contains("paginasleutel is verlopen"));
        // Profiel lukt, posts niet: de volgers blijven staan, met de reden voor de posts.
        let (graph, _) = server(vec![ok(json!({"username": "a", "followers_count": 5})), ("500 Internal Server Error", vec![], json!({"error": {"message": "kapot", "code": 1}}).to_string())]);
        let c = haal_instagram(&graph, "t", "1784", "a").unwrap();
        assert_eq!((c.volgers, c.aantal_posts), (Some(5), None));
        assert!(c.posts_fout.unwrap().contains("foutcode 500"));
    }

    #[test]
    fn bewaren_fout_houdt_vorige_stand_en_feit_zegt_het_eerlijk() {
        let (_d, p) = paths();
        let conn = crate::db::open_in_memory().unwrap();
        // Niets gekoppeld, niets opgehaald: geen nullen.
        let f = feit(&conn, &p);
        assert!(f.contains("TikTok: niet (meer) gekoppeld; geen actuele cijfers") && f.contains("Instagram: niet (meer) gekoppeld") && !f.contains(" 0 "), "{f}");
        assert!(ophalen(&conn, &p, &Settings::default(), &crate::ai::Endpoints::default()).unwrap_err().contains("Koppel eerst"));
        conn.execute("INSERT INTO tiktok_account (id, open_id, display_name, connected_at) VALUES (1, 'o1', 'groenetanden', 'x')", []).unwrap();
        assert!(feit(&conn, &p).contains("TikTok: gekoppeld, maar nog niet opgehaald"));
        let o = overzicht(&conn, &p);
        assert!(o.tiktok_gekoppeld && !o.instagram_gekoppeld && o.stand == Stand::default());
        // Gelukt
        let goed = || Ok(TiktokCijfers { account: "groenetanden".into(), volgers: Some(1250), likes: Some(9800), aantal_videos: Some(42), ..Default::default() });
        let s = ronde(&p, "gebruiker", Some(&goed), None).unwrap();
        let k = s.tiktok.clone().unwrap();
        assert!(k.fout.is_none() && k.opgehaald_op.is_some() && s.instagram.is_none());
        assert_eq!(lees(&p), s, "bewaard in het bestand");
        assert!(p.data_dir.join(BESTAND).exists());
        let f = feit(&conn, &p);
        assert!(f.contains("@groenetanden: 1250 volgers, 9800 likes in totaal, 42 video's") && f.contains("geen video's gevonden"), "{f}");
        // Mislukt: vorige cijfers blijven, met de fout en het moment.
        let fout = || Err::<TiktokCijfers, _>("TikTok is niet bereikbaar".to_string());
        let s = ronde(&p, "gebruiker", Some(&fout), None).unwrap();
        let k = s.tiktok.unwrap();
        assert_eq!((k.fout.as_deref(), k.cijfers.unwrap().volgers), (Some("TikTok is niet bereikbaar"), Some(1250)));
        let f = feit(&conn, &p);
        assert!(f.contains("mislukt: TikTok is niet bereikbaar") && f.contains("Laatst gelukte stand van"), "{f}");
        let log = crate::store::read_log(&p, 50).unwrap();
        assert!(log.iter().any(|r| r.action.contains("Cijfers van sociale media") && r.detail.contains("TikTok mislukt")));
        // Nooit gelukt
        let (_d2, p2) = paths();
        ronde(&p2, "gebruiker", None, Some(&|| Err("Meta gaf geen toestemming".into()))).unwrap();
        conn.execute("INSERT INTO app_accounts (app, account, detail, connected_at) VALUES ('meta_instagram', 'groenetanden', '1784', 'x')", []).unwrap();
        assert!(feit(&conn, &p2).contains("Instagram: laatste poging") && feit(&conn, &p2).contains("nog nooit gelukt"));
        // Ontkoppeld: de oude stand telt niet meer als huidig, ook als die nog in het bestand staat ...
        conn.execute("DELETE FROM tiktok_account", []).unwrap();
        let f = feit(&conn, &p);
        assert!(f.contains("TikTok: niet (meer) gekoppeld") && !f.contains("1250 volgers"), "{f}");
        // ... en vergeten haalt hem uit het bestand.
        vergeet(&p, "tiktok").unwrap();
        assert!(lees(&p).tiktok.is_none());
        let (_d3, p3) = paths();
        vergeet(&p3, "tiktok").unwrap();
        assert!(!p3.data_dir.join(BESTAND).exists(), "geen bestand aanmaken bij vergeten");
    }

    #[test]
    fn dagelijks_alleen_als_gekoppeld_en_nog_niet_vandaag() {
        let (_d, p) = paths();
        let conn = crate::db::open_in_memory().unwrap();
        let s = Settings::default();
        let e = crate::ai::Endpoints::default();
        assert!(!dagelijks(&conn, &p, &s, &e).unwrap(), "niets gekoppeld: niets ophalen");
        assert!(!p.data_dir.join(BESTAND).exists());
        // Vandaag al geprobeerd: geen nieuwe ronde (dus ook geen netwerk).
        conn.execute("INSERT INTO tiktok_account (id, open_id, display_name, connected_at) VALUES (1, 'o1', 'g', 'x')", []).unwrap();
        bewaar(&p, &Stand { tiktok: Some(werk_bij(None, Err::<TiktokCijfers, _>("x".into()), &now())), instagram: None }).unwrap();
        assert!(!dagelijks(&conn, &p, &s, &e).unwrap());
        assert!(!nodig(&lees(&p).tiktok), "net mislukt: nog niet opnieuw");
        assert!(nodig(&Some(werk_bij(None, Err::<TiktokCijfers, _>("x".into()), "2020-01-01T00:00:00Z"))));
        assert!(nodig::<TiktokCijfers>(&None));
        // Na een fout opnieuw na ±2 uur, ook op dezelfde dag; na een geslaagde poging vandaag niet.
        let drie_uur = crate::store::minutes_ago(180);
        let fout = werk_bij(None, Err::<TiktokCijfers, _>("x".into()), &drie_uur);
        assert!(nodig(&Some(fout)));
        if crate::store::minutes_ago(60) >= crate::db::local_day_start() {
            let goed = werk_bij(None, Ok(TiktokCijfers::default()), &crate::store::minutes_ago(1));
            assert!(!nodig(&Some(goed)));
            let uur = werk_bij(None, Err::<TiktokCijfers, _>("x".into()), &crate::store::minutes_ago(60));
            assert!(!nodig(&Some(uur)), "binnen 2 uur na een fout niet opnieuw");
        }
    }

    #[test]
    fn mislukt_bewaren_geeft_geen_ronde_per_tick() {
        // De gegevensmap is een bestand: bewaren mislukt. Daarna niet elke ronde opnieuw (geen netwerk, geen logstroom).
        let d = tempfile::tempdir().unwrap();
        std::fs::write(d.path().join("d"), b"geen map").unwrap();
        let p = Paths { config_dir: d.path().join("c"), data_dir: d.path().join("d") };
        let conn = crate::db::open_in_memory().unwrap();
        conn.execute("INSERT INTO tiktok_account (id, open_id, display_name, connected_at) VALUES (1, 'o1', 'g', 'x')", []).unwrap();
        // Zonder client key faalt TikTok al lokaal (geen netwerk); daarna faalt het bewaren.
        let (s, e) = (Settings::default(), crate::ai::Endpoints::default());
        assert!(dagelijks(&conn, &p, &s, &e).is_err());
        assert!(!dagelijks(&conn, &p, &s, &e).unwrap(), "binnen 2 uur geen nieuwe poging");
    }
}
