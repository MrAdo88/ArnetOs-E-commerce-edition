//! Contentkalender (B69, Sintra-benchmark fase 3): één opdracht levert een week aan social-mediaposts
//! per kanaal (tekst, hashtags, beeldidee). De Marketing-agent schrijft ze via `agentconfig::generate`,
//! dus met zijn rechten, budget, geheugen en merkstem uit de Learning Studio.
//!
//! Alles blijft een **concept**: ARNET plaatst niets. De gebruiker past aan, kopieert en zet een post
//! op "gebruikt". Een beeld kan de gebruiker zelf laten maken in de Creative Studio (alleen na klik).

use crate::ai::Endpoints;
use crate::db::err;
use crate::store::{append_log, now, Paths, Settings};
use rusqlite::{params, Connection, OptionalExtension, Row};
use serde::Serialize;

pub const AGENT_ID: &str = "marketing";
pub const CHANNELS: [(&str, &str); 5] = [("instagram", "Instagram"), ("tiktok", "TikTok"), ("facebook", "Facebook"), ("linkedin", "LinkedIn"), ("x", "X (Twitter)")];
pub const DAYS: [&str; 7] = ["maandag", "dinsdag", "woensdag", "donderdag", "vrijdag", "zaterdag", "zondag"];

const SYSTEM: &str = "Je bent de Marketing-agent en maakt een contentkalender voor één week. Schrijf in het Nederlands, passend bij het kanaal. Verzin geen prijzen, kortingen, cijfers, klantverhalen of beloften; zet [tussen haken] wat de ondernemer zelf moet invullen. Wissel af tussen informeren, laten zien en een oproep tot actie. Antwoord met precies één JSON-object: {\"posts\": [{\"dag\": 1-7, \"tekst\": \"...\", \"hashtags\": [\"...\"], \"beeld\": \"korte beschrijving van het beeld\"}]} met precies 7 posts (dag 1 = maandag).";

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Post {
    pub id: i64,
    pub week: String,
    pub channel: String,
    pub day: i64,
    pub topic: String,
    pub text: String,
    pub hashtags: Vec<String>,
    pub image_idea: String,
    pub status: String,
    pub created_at: String,
    pub updated_at: String,
}

const COLS: &str = "id, week, channel, day, topic, text, hashtags, image_idea, status, created_at, updated_at";

fn row(r: &Row) -> rusqlite::Result<Post> {
    let tags: String = r.get(6)?;
    Ok(Post {
        id: r.get(0)?,
        week: r.get(1)?,
        channel: r.get(2)?,
        day: r.get(3)?,
        topic: r.get(4)?,
        text: r.get(5)?,
        hashtags: serde_json::from_str(&tags).unwrap_or_default(),
        image_idea: r.get(7)?,
        status: r.get(8)?,
        created_at: r.get(9)?,
        updated_at: r.get(10)?,
    })
}

/// Maandag van de week van `date` (JJJJ-MM-DD), als JJJJ-MM-DD.
pub fn week_of(date: &str) -> Result<String, String> {
    use chrono::Datelike;
    let d = chrono::NaiveDate::parse_from_str(date.trim(), "%Y-%m-%d").map_err(|_| "Geef een datum als JJJJ-MM-DD".to_string())?;
    Ok((d - chrono::Duration::days(d.weekday().num_days_from_monday() as i64)).format("%Y-%m-%d").to_string())
}

fn tag(t: &str) -> Option<String> {
    let t: String = t.trim().trim_start_matches('#').chars().filter(|c| c.is_alphanumeric() || *c == '_').collect();
    (!t.is_empty() && t.chars().count() <= 40).then(|| format!("#{t}"))
}

/// Eén dag uit het AI-antwoord: (dag 1-7, tekst, hashtags, beeldidee).
pub type Draft = (i64, String, Vec<String>, String);

/// Het antwoord van de AI controleren: 7 posts, dagen 1-7 (elke dag één keer), tekst niet leeg.
pub fn parse_posts(text: &str) -> Result<Vec<Draft>, String> {
    let v = crate::opdracht::parse_json(text).ok_or("De AI gaf geen bruikbare kalender (geen JSON); probeer opnieuw")?;
    let list = v["posts"].as_array().ok_or("De AI gaf geen posts")?;
    let mut out: Vec<Draft> = Vec::new();
    for p in list {
        let day = p["dag"].as_i64().unwrap_or(0);
        let body = p["tekst"].as_str().unwrap_or("").trim().chars().take(2_200).collect::<String>();
        if !(1..=7).contains(&day) || body.is_empty() || out.iter().any(|(d, ..)| *d == day) {
            continue;
        }
        let tags: Vec<String> = p["hashtags"].as_array().map(|a| a.iter().filter_map(|t| t.as_str()).filter_map(tag).take(10).collect()).unwrap_or_default();
        let image = p["beeld"].as_str().unwrap_or("").trim().chars().take(400).collect();
        out.push((day, body, tags, image));
    }
    if out.len() < 7 {
        return Err(format!("De AI gaf maar {} van de 7 dagen; probeer opnieuw", out.len()));
    }
    out.sort_by_key(|p| p.0);
    Ok(out)
}

/// Een week aan posts maken voor de gekozen kanalen. Een bestaande week voor hetzelfde kanaal wordt
/// vervangen, behalve posts die al "gebruikt" zijn.
#[allow(clippy::too_many_arguments)]
pub fn make_week(conn: &Connection, paths: &Paths, settings: &Settings, endpoints: &Endpoints, date: &str, topic: &str, audience: &str, channels: &[String]) -> Result<Vec<Post>, String> {
    let week = week_of(date)?;
    let topic = topic.trim();
    if topic.is_empty() || topic.chars().count() > 300 {
        return Err("Waarover gaan de posts? (product, actie of thema; max. 300 tekens)".into());
    }
    if channels.is_empty() || channels.len() > 3 {
        return Err("Kies 1 tot 3 kanalen".into());
    }
    for c in channels {
        if !CHANNELS.iter().any(|(id, _)| id == c) {
            return Err(format!("Onbekend kanaal: {c}"));
        }
    }
    for c in channels {
        let label = CHANNELS.iter().find(|(id, _)| id == c).map(|(_, l)| *l).unwrap_or(c);
        let prompt = format!("Kanaal: {label}\nWeek van maandag {week}\nOnderwerp: {topic}\nDoelgroep: {}", if audience.trim().is_empty() { "(niet opgegeven)" } else { audience.trim() });
        let answer = crate::agentconfig::generate(conn, settings, endpoints, AGENT_ID, SYSTEM, &prompt)?;
        let posts = parse_posts(&answer)?;
        let t = now();
        conn.execute("DELETE FROM content_posts WHERE week = ?1 AND channel = ?2 AND status != 'gebruikt'", params![week, c]).map_err(err)?;
        for (day, text, tags, image) in posts {
            if conn.query_row("SELECT 1 FROM content_posts WHERE week = ?1 AND channel = ?2 AND day = ?3", params![week, c, day], |_| Ok(())).optional().map_err(err)?.is_some() {
                continue;
            }
            conn.execute(
                "INSERT INTO content_posts (week, channel, day, topic, text, hashtags, image_idea, status, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, 'concept', ?8, ?8)",
                params![week, c, day, topic, text, serde_json::to_string(&tags).unwrap_or_default(), image, t],
            )
            .map_err(err)?;
        }
    }
    append_log(paths, "Marketing", "Contentkalender gemaakt", &format!("week van {week}, {} kana(a)l(en): {topic} (concepten, niets geplaatst)", channels.len()))?;
    list(conn, &week)
}

pub fn list(conn: &Connection, week: &str) -> Result<Vec<Post>, String> {
    let mut stmt = conn.prepare(&format!("SELECT {COLS} FROM content_posts WHERE week = ?1 ORDER BY channel, day")).map_err(err)?;
    let rows = stmt.query_map([week], row).map_err(err)?;
    rows.collect::<Result<_, _>>().map_err(err)
}

/// Weken met posts, nieuwste eerst.
pub fn weeks(conn: &Connection) -> Result<Vec<String>, String> {
    let mut stmt = conn.prepare("SELECT DISTINCT week FROM content_posts ORDER BY week DESC LIMIT 52").map_err(err)?;
    let rows = stmt.query_map([], |r| r.get(0)).map_err(err)?;
    rows.collect::<Result<_, _>>().map_err(err)
}

pub fn get(conn: &Connection, id: i64) -> Result<Post, String> {
    conn.query_row(&format!("SELECT {COLS} FROM content_posts WHERE id = ?1"), [id], row).optional().map_err(err)?.ok_or_else(|| format!("Post #{id} bestaat niet"))
}

/// Tekst en hashtags aanpassen (door de gebruiker).
pub fn update(conn: &Connection, id: i64, text: &str, hashtags: &[String]) -> Result<Post, String> {
    get(conn, id)?;
    let text = text.trim();
    if text.is_empty() || text.chars().count() > 2_200 {
        return Err("Tekst is 1 tot 2.200 tekens".into());
    }
    let tags: Vec<String> = hashtags.iter().filter_map(|t| tag(t)).take(10).collect();
    conn.execute("UPDATE content_posts SET text = ?1, hashtags = ?2, updated_at = ?3 WHERE id = ?4", params![text, serde_json::to_string(&tags).unwrap_or_default(), now(), id]).map_err(err)?;
    get(conn, id)
}

/// "gebruikt" (de gebruiker heeft hem zelf geplaatst) of terug naar "concept".
pub fn set_status(conn: &Connection, paths: &Paths, id: i64, status: &str) -> Result<Post, String> {
    if status != "concept" && status != "gebruikt" {
        return Err("Status is concept of gebruikt".into());
    }
    let p = get(conn, id)?;
    conn.execute("UPDATE content_posts SET status = ?1, updated_at = ?2 WHERE id = ?3", params![status, now(), id]).map_err(err)?;
    if status == "gebruikt" {
        append_log(paths, "gebruiker", "Post gebruikt", &format!("{} {} ({}): door de gebruiker zelf geplaatst", p.channel, DAYS[(p.day - 1).clamp(0, 6) as usize], p.week))?;
    }
    get(conn, id)
}

pub fn delete_week(conn: &Connection, paths: &Paths, week: &str) -> Result<usize, String> {
    let n = conn.execute("DELETE FROM content_posts WHERE week = ?1", [week]).map_err(err)?;
    append_log(paths, "gebruiker", "Contentkalender gewist", &format!("week van {week}: {n} post(s)"))?;
    Ok(n)
}

/// B487: leesbare kanaalnaam (bijv. "instagram" → "Instagram").
pub fn channel_label(id: &str) -> &str {
    CHANNELS.iter().find(|(c, _)| *c == id).map(|(_, l)| *l).unwrap_or(id)
}

/// B487: samenvatting van de contentkalender van deze week.
#[derive(Clone, Debug, PartialEq)]
pub struct WeekSummary {
    pub week: String,
    /// 1 = maandag .. 7 = zondag
    pub today_day: i64,
    pub today_concepts: Vec<Post>,
    pub earlier_concepts: Vec<Post>,
    pub upcoming_concepts: Vec<Post>,
    pub used_count: usize,
}

pub fn summary_on(conn: &Connection, date: chrono::NaiveDate) -> Result<WeekSummary, String> {
    use chrono::Datelike;
    let monday = date - chrono::Duration::days(date.weekday().num_days_from_monday() as i64);
    let week = monday.format("%Y-%m-%d").to_string();
    let today_day = date.weekday().number_from_monday() as i64;
    let posts = list(conn, &week)?;
    let mut today_concepts = Vec::new();
    let mut earlier_concepts = Vec::new();
    let mut upcoming_concepts = Vec::new();
    let mut used_count = 0;
    for p in posts {
        if p.status == "gebruikt" {
            used_count += 1;
        } else if p.day == today_day {
            today_concepts.push(p);
        } else if p.day < today_day {
            earlier_concepts.push(p);
        } else {
            upcoming_concepts.push(p);
        }
    }
    Ok(WeekSummary { week, today_day, today_concepts, earlier_concepts, upcoming_concepts, used_count })
}

pub fn summary_today(conn: &Connection) -> Result<WeekSummary, String> {
    summary_on(conn, chrono::Local::now().date_naive())
}

/// B487: herkent directe chatvragen naar de geplande contentkalender / posts voor vandaag of deze week (0 tokens, alleen lezen).
pub fn vraagt_contentkalender(text: &str) -> bool {
    let t = crate::intentie::normalize(text);
    if [
        "maak een", "schrijf een", "bedenk een", "genereer", "plan een", "plan elke", "plan iedere",
        "hoe maak", "hoe werkt", "wat is een", "uitleg", "tips", "strategie",
        "create a", "make a", "write a", "generate", "how do i", "how does", "what is a",
    ]
    .iter()
    .any(|p| t.contains(p))
    {
        return false;
    }
    const DIRECT: &[&str] = &[
        "contentkalender",
        "content kalender",
        "welke posts staan gepland",
        "welke posts staan er gepland",
        "wat staat er op mijn contentkalender",
        "wat moet ik vandaag posten",
        "wat moet ik deze week posten",
        "geplande posts",
        "posts voor vandaag",
        "posts deze week",
        "mijn posts deze week",
        "content calendar",
        "scheduled posts",
        "what should i post today",
        "posts for today",
        "posts this week",
    ];
    DIRECT.iter().any(|p| t.contains(p))
}

fn day_label(day: i64, english: bool) -> &'static str {
    const EN_DAYS: [&str; 7] = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"];
    let idx = (day - 1).clamp(0, 6) as usize;
    if english { EN_DAYS[idx] } else { DAYS[idx] }
}

fn snippet(text: &str) -> String {
    let flat: String = text.split_whitespace().collect::<Vec<_>>().join(" ");
    if flat.chars().count() > 80 {
        let mut s: String = flat.chars().take(79).collect();
        s.push('…');
        s
    } else {
        flat
    }
}

/// B487: kant-en-klaar alleen-lezen overzicht van de contentkalender van deze week (0 tokens).
pub fn summary_text(s: &WeekSummary, english: bool) -> String {
    let total = s.today_concepts.len() + s.earlier_concepts.len() + s.upcoming_concepts.len() + s.used_count;
    if total == 0 {
        return if english {
            format!("There are no posts in your content calendar for this week (week of {}) yet. Open Customers & Ads → Marketing to generate a weekly calendar (everything stays a draft; ARNET never posts automatically).", s.week)
        } else {
            format!("Er staan voor deze week (week van {}) nog geen posts in je contentkalender. Open Klanten en reclame → Marketing om een weekkalender te maken (alles blijft eerst een concept; ARNET plaatst niets zelf).", s.week)
        };
    }
    let today_name = day_label(s.today_day, english);
    let mut lines = vec![if english {
        format!("Content calendar for week of {} (read-only):", s.week)
    } else {
        format!("Contentkalender voor de week van {} (alleen gelezen):", s.week)
    }];
    lines.push(String::new());
    if s.today_concepts.is_empty() {
        lines.push(if english {
            format!("- **Today ({today_name}):** no open draft posts")
        } else {
            format!("- **Vandaag ({today_name}):** geen open conceptposts")
        });
    } else {
        lines.push(if english {
            format!("**Today ({today_name}, {} draft(s)):**", s.today_concepts.len())
        } else {
            format!("**Vandaag ({today_name}, {} concept(en)):**", s.today_concepts.len())
        });
        for p in s.today_concepts.iter().take(6) {
            lines.push(format!("- **{}** ({}): {}", channel_label(&p.channel), p.topic, snippet(&p.text)));
        }
    }
    if !s.earlier_concepts.is_empty() {
        lines.push(String::new());
        lines.push(if english {
            format!("**Earlier this week (still draft, {}):**", s.earlier_concepts.len())
        } else {
            format!("**Eerder deze week (nog concept, {}):**", s.earlier_concepts.len())
        });
        for p in s.earlier_concepts.iter().take(5) {
            lines.push(format!("- **{} · {}** ({})", day_label(p.day, english), channel_label(&p.channel), p.topic));
        }
        if s.earlier_concepts.len() > 5 {
            lines.push(if english {
                format!("- … and {} more", s.earlier_concepts.len() - 5)
            } else {
                format!("- … en nog {} overige", s.earlier_concepts.len() - 5)
            });
        }
    }
    lines.push(String::new());
    lines.push(if english {
        format!("- **Later this week (draft):** {} · **Already used:** {}", s.upcoming_concepts.len(), s.used_count)
    } else {
        format!("- **Later deze week (concept):** {} · **Al gebruikt:** {}", s.upcoming_concepts.len(), s.used_count)
    });
    lines.push(String::new());
    lines.push(if english {
        "ARNET never posts to social media automatically. Edit, copy and mark posts as used under Customers & Ads → Marketing.".into()
    } else {
        "ARNET plaatst nooit zelf op social media. Pas posts aan, kopieer ze en zet ze op \"gebruikt\" onder Klanten en reclame → Marketing.".into()
    });
    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::open_in_memory;
    use crate::store::read_log;
    use crate::youtube::tests::server;
    use serde_json::json;

    fn setup() -> (tempfile::TempDir, Paths, Connection) {
        let d = tempfile::tempdir().unwrap();
        let p = Paths { config_dir: d.path().join("c"), data_dir: d.path().join("d") };
        (d, p, open_in_memory().unwrap())
    }

    fn week_json(prefix: &str) -> String {
        let posts: Vec<_> = (1..=7).map(|d| json!({"dag": d, "tekst": format!("{prefix} dag {d}"), "hashtags": ["duurzaam", "#bamboe", "met spatie", ""], "beeld": "tandenborstel op hout"})).collect();
        json!({ "posts": posts }).to_string()
    }

    fn ai(answers: Vec<String>) -> Settings {
        let responses =
            answers.into_iter().map(|a| ("200 OK", vec![("Content-Type", "application/json".to_string())], json!({ "response": a, "prompt_eval_count": 10, "eval_count": 5 }).to_string())).collect();
        let (url, _) = server(responses);
        Settings { ai_provider: "ollama".into(), ai_model: "test".into(), ollama_url: url, ..Settings::default() }
    }

    #[test]
    fn week_berekenen_en_antwoord_controleren() {
        assert_eq!(week_of("2026-10-30").unwrap(), "2026-10-26");
        assert_eq!(week_of("2026-10-26").unwrap(), "2026-10-26");
        assert!(week_of("30-10-2026").is_err());
        let p = parse_posts(&week_json("Post")).unwrap();
        assert_eq!(p.len(), 7);
        assert_eq!(p[0].2, vec!["#duurzaam", "#bamboe", "#metspatie"]);
        // Te weinig of dubbele dagen: geweigerd.
        let six = json!({"posts": (1..=6).map(|d| json!({"dag": d, "tekst": "x"})).collect::<Vec<_>>()}).to_string();
        assert!(parse_posts(&six).unwrap_err().contains("6 van de 7"));
        assert!(parse_posts("geen json").is_err());
    }

    #[test]
    fn week_maken_aanpassen_gebruikt_en_vervangen() {
        let (_d, p, conn) = setup();
        let s = ai(vec![week_json("Insta"), week_json("Tik")]);
        let posts = make_week(&conn, &p, &s, &Endpoints::default(), "2026-10-30", "bamboe tandenborstel", "jonge gezinnen", &["instagram".into(), "tiktok".into()]).unwrap();
        assert_eq!(posts.len(), 14);
        assert!(posts.iter().all(|x| x.week == "2026-10-26" && x.status == "concept"));
        assert_eq!(weeks(&conn).unwrap(), vec!["2026-10-26"]);
        let first = posts.iter().find(|x| x.channel == "instagram" && x.day == 1).unwrap();
        let edited = update(&conn, first.id, "Nieuwe tekst", &["eigen".into()]).unwrap();
        assert_eq!((edited.text.as_str(), edited.hashtags.clone()), ("Nieuwe tekst", vec!["#eigen".to_string()]));
        set_status(&conn, &p, first.id, "gebruikt").unwrap();
        assert!(set_status(&conn, &p, first.id, "geplaatst").is_err(), "ARNET plaatst zelf niets");
        // Opnieuw maken voor Instagram: de gebruikte post blijft, de rest wordt vervangen.
        let s = ai(vec![week_json("Nieuw")]);
        let again = make_week(&conn, &p, &s, &Endpoints::default(), "2026-10-28", "bamboe tandenborstel", "", &["instagram".into()]).unwrap();
        let insta: Vec<&Post> = again.iter().filter(|x| x.channel == "instagram").collect();
        assert_eq!(insta.len(), 7);
        assert_eq!(insta[0].text, "Nieuwe tekst");
        assert_eq!(insta[0].status, "gebruikt");
        assert_eq!(insta[1].text, "Nieuw dag 2");
        assert_eq!(again.iter().filter(|x| x.channel == "tiktok").count(), 7, "andere kanalen blijven staan");
        let log = read_log(&p, 10).unwrap();
        assert!(log.iter().any(|e| e.action == "Contentkalender gemaakt" && e.detail.contains("niets geplaatst")));
        assert_eq!(delete_week(&conn, &p, "2026-10-26").unwrap(), 14);
    }

    #[test]
    fn invoer_wordt_gecontroleerd() {
        let (_d, p, conn) = setup();
        let s = Settings::default();
        let e = Endpoints::default();
        assert!(make_week(&conn, &p, &s, &e, "2026-10-30", "", "", &["instagram".into()]).unwrap_err().contains("Waarover"));
        assert!(make_week(&conn, &p, &s, &e, "2026-10-30", "x", "", &[]).unwrap_err().contains("1 tot 3"));
        assert!(make_week(&conn, &p, &s, &e, "2026-10-30", "x", "", &["myspace".into()]).unwrap_err().contains("Onbekend kanaal"));
    }

    #[test]
    fn b487_chat_vraag_en_weekoverzicht() {
        assert!(vraagt_contentkalender("Wat staat er op mijn contentkalender?"));
        assert!(vraagt_contentkalender("Welke posts staan er gepland?"));
        assert!(vraagt_contentkalender("Wat moet ik vandaag posten?"));
        assert!(vraagt_contentkalender("Show my content calendar"));
        assert!(!vraagt_contentkalender("Maak een contentkalender voor volgende week"));
        assert!(!vraagt_contentkalender("Schrijf een Instagram post over koffie"));
        assert!(!vraagt_contentkalender("Plan elke vrijdag een post"));
        assert!(!vraagt_contentkalender("Hoe werkt een contentkalender?"));

        let (_d, p, conn) = setup();
        let wed = chrono::NaiveDate::from_ymd_opt(2026, 10, 28).unwrap(); // woensdag (dag 3)
        let empty = summary_on(&conn, wed).unwrap();
        assert!(summary_text(&empty, false).contains("nog geen posts in je contentkalender"));
        assert!(summary_text(&empty, true).contains("no posts in your content calendar"));

        let s = ai(vec![week_json("Herfst")]);
        let posts = make_week(&conn, &p, &s, &Endpoints::default(), "2026-10-28", "herfstcollectie", "", &["instagram".into()]).unwrap();
        // Maandag (dag 1) markeren als gebruikt → dinsdag (dag 2) blijft eerder concept, woensdag (dag 3) = vandaag, do–zo (4..7) = later.
        set_status(&conn, &p, posts[0].id, "gebruikt").unwrap();

        let ov = summary_on(&conn, wed).unwrap();
        assert_eq!((ov.today_concepts.len(), ov.earlier_concepts.len(), ov.upcoming_concepts.len(), ov.used_count), (1, 1, 4, 1));
        let nl = summary_text(&ov, false);
        assert!(nl.contains("Vandaag (woensdag, 1 concept(en))") && nl.contains("Instagram") && nl.contains("herfstcollectie"), "{nl}");
        assert!(nl.contains("Eerder deze week (nog concept, 1)") && nl.contains("dinsdag"), "{nl}");
        assert!(nl.contains("ARNET plaatst nooit zelf op social media"), "{nl}");

        let en = summary_text(&ov, true);
        assert!(en.contains("Today (Wednesday, 1 draft(s))") && en.contains("Earlier this week (still draft, 1)"), "{en}");
    }
}
