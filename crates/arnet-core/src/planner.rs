//! Planner voor terugkerende en geplande taken (B89): "iedere werkdag om 08:00 een briefing".
//!
//! Regels:
//! - Een automatisering is een **opdracht aan één agent** op vaste momenten. Elke uitvoering wordt
//!   een gewone werkstroom (`werk.rs`): dezelfde rechten, goedkeuringen, budgetten en noodstop.
//!   Een planning geeft nooit extra rechten; geld en dingen naar buiten gaan altijd via goedkeuring.
//! - Tijden in de tijdzone van de gebruiker, ook bij zomer-/wintertijd (IANA, `chrono-tz`).
//!   Bestaat een tijd niet (klok vooruit), dan het eerstvolgende geldige moment; bestaat hij twee
//!   keer (klok achteruit), dan de eerste keer.
//! - **Nooit dubbel:** elke uitvoering is uniek per (automatisering, gepland moment) in de database;
//!   twee processen kunnen hetzelfde moment niet allebei claimen.
//! - **Gemist** (app dicht, slaapstand, computer uit): bij hervatten past de planner het gekozen
//!   beleid toe (overslaan, één keer inhalen, beperkt inhalen) en schrijft eerlijk op wat niet is
//!   uitgevoerd. Er starten nooit tientallen taken tegelijk (`MAX_STARTS_PER_TICK`).
//! - Er draait nooit iets als ARNET niet draait: lokaal = alleen zolang de app of de
//!   achtergrondservice actief is.
//! - Kosten: het echte AI-verbruik van de agent tijdens een uitvoering. Lokale AI = €0. Betaald
//!   verbruik zonder bekende prijs is **onbekend**, nooit €0: met een kostenlimiet blokkeert dat.

use crate::agents;
use crate::db::err;
use crate::store::{append_log, now, Paths};
use crate::werk::{self, NewWork};
use chrono::{DateTime, Datelike, Duration, LocalResult, NaiveDate, NaiveTime, TimeZone, Utc, Weekday};
use chrono_tz::Tz;
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};

/// Hoeveel uitvoeringen er per ronde hooguit starten (rustig herstel na slaapstand).
pub const MAX_STARTS_PER_TICK: usize = 3;
/// "Beperkt inhalen": hooguit zoveel gemiste momenten alsnog uitvoeren.
pub const LIMITED_CATCH_UP: usize = 3;
/// Een moment geldt als "op tijd" tot zoveel minuten na het geplande tijdstip.
pub const GRACE_MINUTES: i64 = 15;
pub const MAX_AUTOMATIONS: i64 = 100;
const ACTOR: &str = "Planner";

pub const KINDS: [&str; 5] = ["eenmalig", "dagelijks", "werkdagen", "wekelijks", "maandelijks"];
pub const CATCH_UP: [&str; 3] = ["overslaan", "een_keer", "beperkt"];
pub const RUN_STATES: [&str; 9] = ["gepland", "bezig", "wacht_op_goedkeuring", "geblokkeerd", "geslaagd", "mislukt", "onzeker", "overgeslagen", "geannuleerd"];

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Schedule {
    /// "eenmalig", "dagelijks", "werkdagen", "wekelijks" of "maandelijks".
    pub kind: String,
    /// "08:00"
    pub time: String,
    /// Wekelijks: dagen 1 (ma) t/m 7 (zo).
    pub days: Vec<u8>,
    /// Maandelijks: dag 1–31 (bestaat de dag niet in die maand: de laatste dag).
    pub day_of_month: u8,
    /// Eenmalig: "2026-11-10".
    pub date: String,
}

impl Default for Schedule {
    fn default() -> Self {
        Self { kind: "dagelijks".into(), time: "08:00".into(), days: Vec::new(), day_of_month: 1, date: String::new() }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct NewAutomation {
    pub title: String,
    pub instruction: String,
    pub agent_id: String,
    pub schedule: Schedule,
    pub timezone: String,
    #[serde(default = "default_catch_up")]
    pub catch_up: String,
    /// Kostenlimiet per uitvoering in eurocent (None = alleen de budgetten van de agent).
    #[serde(default)]
    pub max_cost_cents: Option<i64>,
    /// B409: wat er met het resultaat gebeurt (standaard: alleen bewaren bij Taken).
    #[serde(default)]
    pub concept: ConceptKeuze,
}

/// B409 (ARIA-feedback, "routines voor voorbereidend werk"): een automatisering mag haar resultaat zelf als
/// **concept** klaarzetten bij Goedkeuringen. Alleen klaarzetten: versturen gebeurt pas na goedkeuring van de
/// gebruiker, via dezelfde mailkaart als altijd (`apps_gebruik::propose_mail_door`).
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct ConceptKeuze {
    /// "" = alleen bewaren bij Taken (zoals voorheen); "mail" = als mail klaarzetten bij Goedkeuringen.
    pub soort: String,
    /// Vaste ontvanger van de mail.
    pub aan: String,
    /// "google" (Gmail) of "microsoft" (Outlook).
    pub app: String,
}

pub const CONCEPT_MAIL: &str = "mail";
/// Begin van de titel van een conceptkaart van een routine; Goedkeuringen bundelt kaarten met deze titel.
pub const CONCEPT_TITEL: &str = "Concept van routine";

fn default_catch_up() -> String {
    "een_keer".into()
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Automation {
    pub id: i64,
    pub title: String,
    pub instruction: String,
    pub agent_id: String,
    pub agent_name: String,
    pub schedule: Schedule,
    pub timezone: String,
    pub catch_up: String,
    pub max_cost_cents: Option<i64>,
    pub concept: ConceptKeuze,
    /// "actief", "gepauzeerd" of "geblokkeerd".
    pub status: String,
    pub blocked_reason: String,
    /// Volgende uitvoering (UTC), of None als er geen meer komt (eenmalig, al gedaan).
    pub next_run_at: Option<String>,
    pub last_run: Option<Run>,
    /// In gewone taal: "Iedere werkdag om 08:00 (Europe/Amsterdam)".
    pub description: String,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Run {
    pub id: i64,
    pub automation_id: i64,
    pub scheduled_for: String,
    pub state: String,
    pub work_id: Option<i64>,
    pub result: String,
    pub error: String,
    /// Kosten in eurocent; None = onbekend (betaalde AI zonder prijs).
    pub cost_cents: Option<i64>,
    pub started_at: Option<String>,
    pub finished_at: Option<String>,
    /// B409: de klaargezette conceptkaart (actie bij Goedkeuringen); 0 = wordt klaargezet of lukte niet.
    pub concept_action_id: Option<i64>,
    /// B409: in gewone taal wat er met het concept gebeurde ("Klaargezet bij Goedkeuringen …" of waarom niet).
    pub concept_note: String,
}

fn shorten(s: &str, max: usize) -> String {
    if s.chars().count() <= max { s.to_string() } else { format!("{}…", s.chars().take(max - 1).collect::<String>()) }
}

fn tz(name: &str) -> Result<Tz, String> {
    name.parse::<Tz>().map_err(|_| format!("Onbekende tijdzone: {name}"))
}

fn time_of(s: &str) -> Result<NaiveTime, String> {
    NaiveTime::parse_from_str(s, "%H:%M").map_err(|_| "Een tijd is bijv. 08:00".to_string())
}

pub fn validate(n: &NewAutomation) -> Result<(), String> {
    let title = n.title.trim();
    if title.is_empty() || title.chars().count() > 80 {
        return Err("De naam van een automatisering is 1 tot 80 tekens".into());
    }
    if n.instruction.trim().is_empty() || n.instruction.chars().count() > 4000 {
        return Err("Beschrijf wat er moet gebeuren (hooguit 4000 tekens)".into());
    }
    if crate::assistent::about_money(&n.instruction) {
        return Err("Betalen of geld overmaken kan niet automatisch; dat gaat altijd via een goedkeuring per keer".into());
    }
    tz(&n.timezone)?;
    if !CATCH_UP.contains(&n.catch_up.as_str()) {
        return Err("Kies overslaan, één keer inhalen of beperkt inhalen".into());
    }
    if n.max_cost_cents.is_some_and(|c| c < 0) {
        return Err("Een kostenlimiet kan niet negatief zijn".into());
    }
    let s = &n.schedule;
    if !KINDS.contains(&s.kind.as_str()) {
        return Err("Kies eenmalig, dagelijks, werkdagen, wekelijks of maandelijks".into());
    }
    time_of(&s.time)?;
    match s.kind.as_str() {
        "wekelijks" if s.days.is_empty() || s.days.iter().any(|d| !(1..=7).contains(d)) => return Err("Kies minstens één dag (maandag t/m zondag)".into()),
        "maandelijks" if !(1..=31).contains(&s.day_of_month) => return Err("Kies een dag van de maand (1 t/m 31)".into()),
        "eenmalig" => {
            NaiveDate::parse_from_str(&s.date, "%Y-%m-%d").map_err(|_| "Kies een datum".to_string())?;
        }
        _ => {}
    }
    validate_concept(&n.concept)
}

/// B409: alleen bewaren (leeg) of als mail klaarzetten, met een geldig adres en Gmail of Outlook.
fn validate_concept(c: &ConceptKeuze) -> Result<(), String> {
    match c.soort.as_str() {
        "" => Ok(()),
        CONCEPT_MAIL => {
            if c.app != "google" && c.app != "microsoft" {
                return Err("Kies Gmail of Outlook voor het mailconcept".into());
            }
            crate::apps::email(&c.aan).map(|_| ()).map_err(|_| "Vul een geldig e-mailadres in voor het mailconcept".to_string())
        }
        _ => Err("Kies wat er met het resultaat gebeurt: bewaren bij Taken of als mail klaarzetten".into()),
    }
}

/// Een lokale datum + tijd in tijdzone `zone` naar UTC. Bestaat de tijd niet (klok vooruit): het
/// eerste geldige moment erna. Twee keer (klok achteruit): de eerste.
fn to_utc(zone: Tz, day: NaiveDate, t: NaiveTime) -> DateTime<Utc> {
    let mut local = day.and_time(t);
    for _ in 0..4 {
        match zone.from_local_datetime(&local) {
            LocalResult::Single(dt) => return dt.with_timezone(&Utc),
            LocalResult::Ambiguous(first, _) => return first.with_timezone(&Utc),
            LocalResult::None => local += Duration::minutes(30),
        }
    }
    Utc.from_utc_datetime(&day.and_time(t))
}

fn last_day_of_month(y: i32, m: u32) -> u32 {
    (28..=31).rev().find(|d| NaiveDate::from_ymd_opt(y, m, *d).is_some()).unwrap_or(28)
}

/// Het eerstvolgende moment **na** `after` (UTC) volgens de planning, of None (eenmalig voorbij).
pub fn next_after(s: &Schedule, zone_name: &str, after: DateTime<Utc>) -> Result<Option<DateTime<Utc>>, String> {
    let zone = tz(zone_name)?;
    let t = time_of(&s.time)?;
    if s.kind == "eenmalig" {
        let day = NaiveDate::parse_from_str(&s.date, "%Y-%m-%d").map_err(|_| "Kies een datum".to_string())?;
        let at = to_utc(zone, day, t);
        return Ok((at > after).then_some(at));
    }
    let start = after.with_timezone(&zone).date_naive();
    for offset in 0..400 {
        let day = start + Duration::days(offset);
        let ok = match s.kind.as_str() {
            "dagelijks" => true,
            "werkdagen" => !matches!(day.weekday(), Weekday::Sat | Weekday::Sun),
            "wekelijks" => s.days.contains(&(day.weekday().number_from_monday() as u8)),
            "maandelijks" => day.day() == (s.day_of_month as u32).min(last_day_of_month(day.year(), day.month())),
            _ => false,
        };
        if ok {
            let at = to_utc(zone, day, t);
            if at > after {
                return Ok(Some(at));
            }
        }
    }
    Ok(None)
}

const DAY_NAMES: [&str; 7] = ["maandag", "dinsdag", "woensdag", "donderdag", "vrijdag", "zaterdag", "zondag"];

pub fn describe(s: &Schedule, zone: &str) -> String {
    let when = match s.kind.as_str() {
        "eenmalig" => format!("Eenmalig op {} om {}", s.date, s.time),
        "dagelijks" => format!("Iedere dag om {}", s.time),
        "werkdagen" => format!("Iedere werkdag om {}", s.time),
        "wekelijks" => {
            let days: Vec<&str> = s.days.iter().filter_map(|d| DAY_NAMES.get((*d as usize).wrapping_sub(1)).copied()).collect();
            format!("Iedere {} om {}", days.join(" en "), s.time)
        }
        "maandelijks" => format!("Iedere maand op de {}e om {}", s.day_of_month, s.time),
        _ => s.kind.clone(),
    };
    format!("{when} ({zone})")
}

/// Het huidige moment (UTC); voor aanroepers zonder eigen `chrono`.
pub fn utc_now() -> DateTime<Utc> {
    Utc::now()
}

/// De tijdzone van deze computer (IANA-naam), anders Europe/Amsterdam.
pub fn local_timezone() -> String {
    iana_time_zone::get_timezone().ok().filter(|z| z.parse::<Tz>().is_ok()).unwrap_or_else(|| "Europe/Amsterdam".into())
}

const DAYS_NL: [&str; 7] = ["maandag", "dinsdag", "woensdag", "donderdag", "vrijdag", "zaterdag", "zondag"];
const DAYS_EN: [&str; 7] = ["monday", "tuesday", "wednesday", "thursday", "friday", "saturday", "sunday"];

/// Een tijd uit een zin: "om 9 uur", "om 9:30", "om 14.00", "at 9", "at 3 pm", "at 15:00".
fn parse_time(l: &str) -> Option<String> {
    let words: Vec<&str> = l.split(|c: char| c.is_whitespace() || c == ',').filter(|w| !w.is_empty()).collect();
    for (i, w) in words.iter().enumerate() {
        if *w != "om" && *w != "at" {
            continue;
        }
        let Some(raw) = words.get(i + 1) else { continue };
        let raw = raw.trim_end_matches(['.', '!', '?']);
        let (digits, mut pm, mut am) = (raw.trim_end_matches("am").trim_end_matches("pm").trim_end_matches('u'), raw.ends_with("pm"), raw.ends_with("am"));
        let next = words.get(i + 2).map(|w| w.trim_end_matches(['.', '!', '?'])).unwrap_or("");
        let window = words.iter().skip(i + 2).take(3).copied().collect::<Vec<_>>().join(" ");
        pm |= matches!(next, "pm" | "p.m" | "p.m.") || window.contains("middags") || window.contains("avonds") || window.contains("evening");
        am |= matches!(next, "am" | "a.m" | "a.m.");
        let mut parts = digits.split([':', '.']);
        let h: u32 = parts.next()?.parse().ok()?;
        let m: u32 = match parts.next() {
            Some(m) if !m.is_empty() => m.parse().ok()?,
            _ => 0,
        };
        let h = if pm && h < 12 { h + 12 } else if am && h == 12 { 0 } else { h };
        if h < 24 && m < 60 {
            return Some(format!("{h:02}:{m:02}"));
        }
    }
    None
}

/// Een terugkerend moment uit een zin ("iedere maandag om 9 uur", "every weekday at 8"), of None.
/// Bewust eenvoudig en voorspelbaar: wat niet herkend wordt, maakt de gebruiker in Automatiseringen.
pub fn parse_schedule(text: &str) -> Option<Schedule> {
    let l = format!(" {} ", text.to_lowercase().replace(['.', '!', '?'], " "));
    let explicit_time = parse_time(&l);
    let time = explicit_time.clone().unwrap_or_else(|| "09:00".into());
    // B443: "dagelijks gebruik", "wekelijkse omzet" of "maandelijkse kosten" is geen verzoek om iets te herhalen.
    // Een bijvoeglijk "dagelijks/wekelijks/maandelijks" telt alleen met een tijd, "elke/iedere", of iets dat je
    // terugkerend laat maken of sturen (overzicht, rapport, mail, herinnering, …).
    const TERUGKEREND: [&str; 22] = [
        "overzicht", "rapport", "report", "briefing", "samenvatting", "summary", "mail", "bericht", "herinnering", "reminder", "update",
        "controle", "check", "back-up", "backup", "nieuwsbrief", "newsletter", "post", "digest", "lijst", "export", "taak",
    ];
    let woorden: Vec<&str> = l.split(|c: char| !c.is_alphanumeric() && c != '-').filter(|w| !w.is_empty()).collect();
    let periodiek_ok = explicit_time.is_some() || woorden.iter().any(|w| TERUGKEREND.iter().any(|t| w.starts_with(t)));
    // Hele woorden (B345): "welke" bevat "elke", maar is geen herhaling.
    let every = l.split(|c: char| !c.is_alphanumeric()).any(|w| ["iedere", "elke", "every", "each"].contains(&w));
    let periodiek_ok = periodiek_ok || every;
    let mut s = Schedule { time, ..Schedule::default() };
    let days: Vec<u8> = (0..7u8)
        .filter(|i| {
            let (nl, en) = (DAYS_NL[*i as usize], DAYS_EN[*i as usize]);
            l.contains(&format!(" {nl}")) || l.contains(&format!(" {en}"))
        })
        .map(|i| i + 1)
        .collect();
    let plural_day = DAYS_NL.iter().any(|d| l.contains(&format!("{d}en "))) || DAYS_EN.iter().any(|d| l.contains(&format!("{d}s ")));
    if l.contains("werkdag") || l.contains("weekday") || l.contains("doordeweeks") {
        s.kind = "werkdagen".into();
    } else if !days.is_empty() && (every || plural_day || (periodiek_ok && (l.contains("wekelijks") || l.contains("weekly")))) {
        s.kind = "wekelijks".into();
        s.days = days;
    } else if periodiek_ok && (l.contains("dagelijks") || l.contains("daily")) || every && (l.contains(" dag ") || l.contains(" ochtend") || l.contains(" day ") || l.contains(" morning")) {
        s.kind = "dagelijks".into();
    } else if periodiek_ok && (l.contains("wekelijks") || l.contains("weekly")) || every && (l.contains(" week ")) {
        s.kind = "wekelijks".into();
        s.days = vec![1];
    } else if periodiek_ok && (l.contains("maandelijks") || l.contains("monthly")) || every && (l.contains(" maand ") || l.contains(" month ")) {
        s.kind = "maandelijks".into();
        s.day_of_month = l
            .split_whitespace()
            .find_map(|w| w.trim_end_matches(['e', 's', 't', 'h', 'n', 'd', 'r']).parse::<u8>().ok().filter(|d| (1..=31).contains(d) && (w.ends_with('e') || w.ends_with("th") || w.ends_with("st") || w.ends_with("nd") || w.ends_with("rd"))))
            .unwrap_or(1);
    } else {
        return None;
    }
    Some(s)
}

/// Een UTC-tijdstempel als lokale tijd voor mensen: "ma 9 nov 2026 08:00".
pub fn local_time(utc_ts: &str, zone: &str) -> String {
    match (parse_ts(utc_ts), tz(zone)) {
        (Some(t), Ok(z)) => {
            let l = t.with_timezone(&z);
            format!("{} {} {}", &DAY_NAMES[l.weekday().num_days_from_monday() as usize][..2], l.format("%-d-%-m-%Y"), l.format("%H:%M"))
        }
        _ => utc_ts.to_string(),
    }
}

fn parse_ts(s: &str) -> Option<DateTime<Utc>> {
    DateTime::parse_from_rfc3339(s).ok().map(|d| d.with_timezone(&Utc))
}

fn ts(d: DateTime<Utc>) -> String {
    d.to_rfc3339_opts(chrono::SecondsFormat::Secs, true)
}

fn read_run(r: &rusqlite::Row) -> rusqlite::Result<Run> {
    Ok(Run {
        id: r.get(0)?,
        automation_id: r.get(1)?,
        scheduled_for: r.get(2)?,
        state: r.get(3)?,
        work_id: r.get(4)?,
        result: r.get(5)?,
        error: r.get(6)?,
        cost_cents: r.get(7)?,
        started_at: r.get(8)?,
        finished_at: r.get(9)?,
        concept_action_id: r.get(10)?,
        concept_note: r.get(11)?,
    })
}
const RUN_COLS: &str = "id, automation_id, scheduled_for, state, work_id, result, error, cost_cents, started_at, finished_at, concept_action_id, concept_note";

pub fn runs(conn: &Connection, automation_id: i64, limit: usize) -> Result<Vec<Run>, String> {
    let mut stmt = conn
        .prepare(&format!("SELECT {RUN_COLS} FROM automation_runs WHERE automation_id = ?1 ORDER BY scheduled_for DESC, id DESC LIMIT ?2"))
        .map_err(err)?;
    let out = stmt.query_map(params![automation_id, limit as i64], read_run).map_err(err)?.collect::<Result<_, _>>().map_err(err);
    out
}

pub fn get(conn: &Connection, id: i64) -> Result<Automation, String> {
    let row = conn
        .query_row(
            "SELECT id, title, instruction, agent_id, schedule, timezone, catch_up, max_cost_cents, status, blocked_reason, next_run_at, \
             concept, concept_to, concept_app FROM automations WHERE id = ?1 AND status <> 'verwijderd'",
            [id],
            |r| {
                let schedule: String = r.get(4)?;
                Ok((
                    Automation {
                        id: r.get(0)?,
                        title: r.get(1)?,
                        instruction: r.get(2)?,
                        agent_id: r.get(3)?,
                        agent_name: String::new(),
                        schedule: Schedule::default(),
                        timezone: r.get(5)?,
                        catch_up: r.get(6)?,
                        max_cost_cents: r.get(7)?,
                        concept: ConceptKeuze { soort: r.get(11)?, aan: r.get(12)?, app: r.get(13)? },
                        status: r.get(8)?,
                        blocked_reason: r.get(9)?,
                        next_run_at: r.get(10)?,
                        last_run: None,
                        description: String::new(),
                    },
                    schedule,
                ))
            },
        )
        .optional()
        .map_err(err)?;
    let (mut a, schedule) = row.ok_or("Onbekende automatisering")?;
    a.schedule = serde_json::from_str(&schedule).map_err(|e| e.to_string())?;
    a.description = describe(&a.schedule, &a.timezone);
    a.agent_name = agents::get(conn, &a.agent_id).map(|x| x.name).unwrap_or_else(|_| a.agent_id.clone());
    a.last_run = runs(conn, id, 1)?.into_iter().next();
    Ok(a)
}

pub fn list(conn: &Connection) -> Result<Vec<Automation>, String> {
    let ids: Vec<i64> = conn
        .prepare("SELECT id FROM automations WHERE status <> 'verwijderd' ORDER BY COALESCE(next_run_at, '9999'), id")
        .map_err(err)?
        .query_map([], |r| r.get(0))
        .map_err(err)?
        .collect::<Result<_, _>>()
        .map_err(err)?;
    ids.into_iter().map(|id| get(conn, id)).collect()
}

/// Waarom een agent deze automatisering (nu) niet kan doen, of None als het kan.
fn agent_problem(conn: &Connection, agent_id: &str) -> Result<Option<String>, String> {
    let Ok(a) = agents::get(conn, agent_id) else {
        return Ok(Some("De gekozen agent bestaat niet meer".into()));
    };
    if a.status != "actief" {
        return Ok(Some(format!("{} is {} (niet actief)", a.name, a.status)));
    }
    if !crate::agentconfig::permits(conn, agent_id, "ai", "uitvoeren")? {
        return Ok(Some(format!("{} mag geen AI gebruiken (Agents → rechten)", a.name)));
    }
    Ok(None)
}

/// Een automatisering aanmaken. `request_key` (optioneel) maakt herhaald klikken veilig: dezelfde
/// sleutel geeft dezelfde automatisering terug in plaats van een tweede.
pub fn create(conn: &Connection, paths: &Paths, n: &NewAutomation, request_key: Option<&str>, at: DateTime<Utc>) -> Result<Automation, String> {
    if let Some(key) = request_key {
        if let Some(id) = conn.query_row("SELECT id FROM automations WHERE request_key = ?1", [key], |r| r.get::<_, i64>(0)).optional().map_err(err)? {
            return get(conn, id);
        }
    }
    validate(n)?;
    let count: i64 = conn.query_row("SELECT COUNT(*) FROM automations WHERE status <> 'verwijderd'", [], |r| r.get(0)).map_err(err)?;
    if count >= MAX_AUTOMATIONS {
        return Err(format!("Je kunt hooguit {MAX_AUTOMATIONS} automatiseringen hebben"));
    }
    agents::get(conn, &n.agent_id)?;
    let next = next_after(&n.schedule, &n.timezone, at)?;
    let (status, reason) = match agent_problem(conn, &n.agent_id)? {
        Some(p) => ("geblokkeerd", p),
        None => ("actief", String::new()),
    };
    conn.execute(
        "INSERT INTO automations (title, instruction, agent_id, schedule, timezone, catch_up, max_cost_cents, status, blocked_reason, next_run_at, request_key, created_at, updated_at, \
         concept, concept_to, concept_app) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?12, ?13, ?14, ?15)",
        params![
            n.title.trim(),
            n.instruction.trim(),
            n.agent_id,
            serde_json::to_string(&n.schedule).map_err(|e| e.to_string())?,
            n.timezone,
            n.catch_up,
            n.max_cost_cents,
            status,
            reason,
            next.map(ts),
            request_key,
            now(),
            n.concept.soort,
            n.concept.aan.trim(),
            n.concept.app
        ],
    )
    .map_err(err)?;
    let id = conn.last_insert_rowid();
    append_log(paths, "gebruiker", "Automatisering gemaakt", &format!("{} — {}", n.title.trim(), describe(&n.schedule, &n.timezone)))?;
    get(conn, id)
}

pub fn update(conn: &Connection, paths: &Paths, id: i64, n: &NewAutomation, at: DateTime<Utc>) -> Result<Automation, String> {
    validate(n)?;
    get(conn, id)?;
    agents::get(conn, &n.agent_id)?;
    let next = next_after(&n.schedule, &n.timezone, at)?;
    conn.execute(
        "UPDATE automations SET title = ?2, instruction = ?3, agent_id = ?4, schedule = ?5, timezone = ?6, catch_up = ?7, max_cost_cents = ?8, \
         next_run_at = ?9, updated_at = ?10, concept = ?11, concept_to = ?12, concept_app = ?13 WHERE id = ?1",
        params![
            id,
            n.title.trim(),
            n.instruction.trim(),
            n.agent_id,
            serde_json::to_string(&n.schedule).map_err(|e| e.to_string())?,
            n.timezone,
            n.catch_up,
            n.max_cost_cents,
            next.map(ts),
            now(),
            n.concept.soort,
            n.concept.aan.trim(),
            n.concept.app
        ],
    )
    .map_err(err)?;
    refresh_block(conn, id)?;
    append_log(paths, "gebruiker", "Automatisering gewijzigd", &n.title)?;
    get(conn, id)
}

/// Pauzeren, hervatten of verwijderen. Een lopende uitvoering wordt bij verwijderen geannuleerd.
pub fn set_status(conn: &Connection, paths: &Paths, id: i64, status: &str, at: DateTime<Utc>) -> Result<(), String> {
    let a = get(conn, id)?;
    match status {
        "gepauzeerd" => {
            conn.execute("UPDATE automations SET status = 'gepauzeerd', updated_at = ?2 WHERE id = ?1", params![id, now()]).map_err(err)?;
        }
        "actief" => {
            // Hervatten: de volgende uitvoering vanaf nu (gemiste momenten tijdens de pauze tellen niet).
            let next = next_after(&a.schedule, &a.timezone, at)?;
            conn.execute("UPDATE automations SET status = 'actief', blocked_reason = '', next_run_at = ?2, updated_at = ?3 WHERE id = ?1", params![id, next.map(ts), now()])
                .map_err(err)?;
            refresh_block(conn, id)?;
        }
        "verwijderd" => {
            for r in runs(conn, id, 50)?.into_iter().filter(|r| matches!(r.state.as_str(), "gepland" | "bezig" | "wacht_op_goedkeuring" | "geblokkeerd")) {
                if let Some(w) = r.work_id {
                    let _ = werk::cancel(conn, paths, w);
                }
                finish_run(conn, r.id, "geannuleerd", "", "De automatisering is verwijderd", None)?;
            }
            conn.execute("UPDATE automations SET status = 'verwijderd', next_run_at = NULL, updated_at = ?2 WHERE id = ?1", params![id, now()]).map_err(err)?;
        }
        _ => return Err("Kies actief, gepauzeerd of verwijderd".into()),
    }
    append_log(paths, "gebruiker", "Automatisering", &format!("{}: {status}", a.title))
}

fn refresh_block(conn: &Connection, id: i64) -> Result<(), String> {
    let (agent_id, status): (String, String) = conn.query_row("SELECT agent_id, status FROM automations WHERE id = ?1", [id], |r| Ok((r.get(0)?, r.get(1)?))).map_err(err)?;
    if status == "gepauzeerd" || status == "verwijderd" {
        return Ok(());
    }
    match agent_problem(conn, &agent_id)? {
        Some(p) => conn.execute("UPDATE automations SET status = 'geblokkeerd', blocked_reason = ?2 WHERE id = ?1", params![id, p]),
        None => conn.execute("UPDATE automations SET status = 'actief', blocked_reason = '' WHERE id = ?1", [id]),
    }
    .map_err(err)?;
    Ok(())
}

/// Eén rustige melding per uitkomst (B91): elk resultaat één keer; dezelfde fout van dezelfde
/// automatisering maar één keer (geen herhaalde meldingen).
fn notify_run(conn: &Connection, automation_id: i64, run_id: i64, state: &str, error: &str) -> Result<(), String> {
    let title: String = conn.query_row("SELECT title FROM automations WHERE id = ?1", [automation_id], |r| r.get(0)).map_err(err)?;
    // B409: bij een mailconcept zegt de melding of de mail klaarstaat bij Goedkeuringen, of waarom niet.
    let concept: Option<(Option<i64>, String)> = conn
        .query_row("SELECT concept_action_id, concept_note FROM automation_runs WHERE id = ?1 AND concept_note <> ''", [run_id], |r| Ok((r.get(0)?, r.get(1)?)))
        .optional()
        .map_err(err)?;
    let (key, text) = match state {
        "geslaagd" => (
            format!("automatisering-{automation_id}-{run_id}"),
            match concept {
                Some((Some(a), _)) if a > 0 => format!(
                    "Automatisering \"{title}\" is klaar. De mail staat klaar bij Goedkeuringen (actie #{a}); er is nog niets verstuurd."
                ),
                Some((_, note)) => format!("Automatisering \"{title}\" is klaar, maar de mail is niet klaargezet: {note}"),
                None => format!("Automatisering \"{title}\" is klaar. Het resultaat staat bij Taken → Automatiseringen."),
            },
        ),
        "geannuleerd" => return Ok(()),
        _ => {
            use std::hash::{Hash, Hasher};
            let mut h = std::collections::hash_map::DefaultHasher::new();
            error.hash(&mut h);
            (
                format!("automatisering-{automation_id}-fout-{:x}", h.finish()),
                format!("Automatisering \"{title}\": {} — {}", if state == "geblokkeerd" { "geblokkeerd" } else { "niet gelukt" }, if error.is_empty() { "zie Taken → Automatiseringen" } else { error }),
            )
        }
    };
    crate::notify::enqueue(conn, "automatisering", &key, &text)?;
    Ok(())
}

fn finish_run(conn: &Connection, run_id: i64, state: &str, result: &str, error: &str, cost: Option<i64>) -> Result<(), String> {
    conn.execute(
        "UPDATE automation_runs SET state = ?2, result = ?3, error = ?4, cost_cents = COALESCE(?5, cost_cents), finished_at = ?6 WHERE id = ?1",
        params![run_id, state, result, error, cost, now()],
    )
    .map_err(err)?;
    Ok(())
}

/// Een uitvoering claimen voor dit moment. Lukt alleen als niemand anders dit moment al heeft
/// (unieke sleutel in de database): zo starten twee processen nooit dezelfde uitvoering.
fn claim(conn: &Connection, automation_id: i64, scheduled_for: &str, state: &str, error: &str) -> Result<Option<i64>, String> {
    let n = conn
        .execute(
            "INSERT OR IGNORE INTO automation_runs (automation_id, scheduled_for, state, result, error, started_at) VALUES (?1, ?2, ?3, '', ?4, ?5)",
            params![automation_id, scheduled_for, state, error, now()],
        )
        .map_err(err)?;
    Ok((n == 1).then(|| conn.last_insert_rowid()))
}

/// Uitvoering starten als werkstroom (zelfde rechten, goedkeuringen en budgetten als altijd).
fn start(conn: &Connection, paths: &Paths, a: &Automation, run_id: i64, scheduled_for: &str) -> Result<(), String> {
    let work = NewWork {
        agent_id: a.agent_id.clone(),
        title: shorten(&format!("{} ({})", a.title, &scheduled_for[..scheduled_for.len().min(16)]), 80),
        description: format!(
            "{}\n\n(Automatisering \"{}\", {}. Gepland moment: {scheduled_for}. Lever het resultaat volledig; verzin geen gegevens.)",
            a.instruction, a.title, a.description
        ),
        required_outputs: String::new(),
        acceptance_criteria: String::new(),
        priority: 2,
    };
    // Brain Core: via de regisseur. Een volgende uitvoering van dezelfde automatisering start sowieso pas als
    // de vorige klaar is (`busy` hierboven, keuze founder 2-12-2026).
    match crate::brain_core::opdracht_of_melding(conn, paths, &work, ACTOR) {
        Ok(item) => {
            conn.execute("UPDATE automation_runs SET state = 'bezig', work_id = ?2 WHERE id = ?1", params![run_id, item.id]).map_err(err)?;
            Ok(())
        }
        Err(e) => finish_run(conn, run_id, "geblokkeerd", "", &e, None),
    }
}

/// Kosten van een uitvoering (B248): eerst exact uit de werkstroom-boom (`work_items` met
/// dezelfde `root_id`, dus inclusief gedelegeerde deeltaken en zonder ruis van andere taken op
/// dezelfde agent). Alleen als er op de werkstroom nog geen directe meting staat (oudere rijen
/// of directe `ai_usage`-invoer), valt hij terug op het tijdvenster in `ai_usage`.
/// Lokale AI = 0; betaald zonder bekende prijs = onbekend (`None`).
fn run_cost_for_item(conn: &Connection, item: &werk::WorkItem, agent_id: &str, from: &str, to: &str) -> Result<Option<i64>, String> {
    let (total_mc, unknown_calls, known_items): (i64, i64, i64) = conn
        .query_row(
            "SELECT COALESCE(SUM(cost_millicents), 0), COALESCE(SUM(unknown_cost_calls), 0), COUNT(cost_millicents) \
             FROM work_items WHERE root_id = ?1",
            [item.root_id],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .map_err(err)?;
    if unknown_calls > 0 {
        return Ok(None);
    }
    if known_items > 0 {
        return Ok(Some((total_mc + 999) / 1000));
    }
    run_cost(conn, agent_id, from, to)
}

/// Kosten van een uitvoering (tijdvenster-terugval): AI-verbruik van de agent tussen start en eind.
/// Lokale AI = 0; betaald zonder prijs = onbekend (`None`).
fn run_cost(conn: &Connection, agent_id: &str, from: &str, to: &str) -> Result<Option<i64>, String> {
    let mut stmt = conn
        .prepare("SELECT provider, cost_millicents FROM ai_usage WHERE agent_id = ?1 AND kind = 'taak' AND created_at >= ?2 AND created_at <= ?3")
        .map_err(err)?;
    let rows: Vec<(String, Option<i64>)> = stmt.query_map(params![agent_id, from, to], |r| Ok((r.get(0)?, r.get(1)?))).map_err(err)?.collect::<Result<_, _>>().map_err(err)?;
    let mut total = 0i64;
    for (provider, cost) in rows {
        match (provider.as_str(), cost) {
            ("ollama" | "arnet_llm", _) => {}
            (_, Some(mc)) => total += mc,
            (_, None) => return Ok(None),
        }
    }
    Ok(Some((total + 999) / 1000))
}

/// B409: na een geslaagde uitvoering het resultaat als mail klaarzetten bij Goedkeuringen, als de gebruiker dat bij
/// deze automatisering koos. Alleen **klaarzetten**: de kaart wacht op goedkeuring, ook bij hoge autonomie. Per
/// uitvoering hooguit één kaart (eerst claimen in de database). Lukt het niet, dan blijft het resultaat gewoon bij
/// Taken en staat de reden bij de uitvoering en in de melding. De noodstop en de pauzeknop voor routinewerk houden
/// het klaarzetten tegen.
fn concept_klaarzetten(conn: &Connection, paths: &Paths, automation_id: i64, run_id: i64, result: &str) -> Result<(), String> {
    let a = get(conn, automation_id)?;
    if a.concept.soort != CONCEPT_MAIL {
        return Ok(());
    }
    // Claimen: alleen de eerste die dit doet (app en agent-runtime kunnen tegelijk draaien).
    let claimed = conn
        .execute("UPDATE automation_runs SET concept_action_id = 0 WHERE id = ?1 AND concept_action_id IS NULL", [run_id])
        .map_err(err)?;
    if claimed == 0 {
        return Ok(());
    }
    let note = |text: &str| -> Result<(), String> {
        conn.execute("UPDATE automation_runs SET concept_note = ?2 WHERE id = ?1", params![run_id, text]).map_err(err)?;
        Ok(())
    };
    let waarom_niet = if crate::store::emergency_active(paths) {
        Some("de noodstop staat aan. Het resultaat staat bij Taken → Automatiseringen.".to_string())
    } else if crate::bedrijfsacties::paused(conn)? {
        Some("routinewerk staat op pauze. Het resultaat staat bij Taken → Automatiseringen.".to_string())
    } else if crate::apps::account(conn, &a.concept.app).ok().flatten().is_none() {
        Some(format!("{} is niet gekoppeld (pagina Apps). Het resultaat staat bij Taken → Automatiseringen.", if a.concept.app == "google" { "Gmail" } else { "Outlook" }))
    } else {
        None
    };
    if let Some(w) = waarom_niet {
        return note(&w);
    }
    let (eigen_onderwerp, body) = crate::gebeurtenissen::mailtekst(result);
    if body.is_empty() {
        return note("de uitvoering gaf geen tekst. Er is niets klaargezet.");
    }
    let onderwerp = eigen_onderwerp.unwrap_or_else(|| a.title.clone());
    let onderwerp = shorten(onderwerp.trim(), 200);
    let kaart = format!("{CONCEPT_TITEL} \"{}\": mail aan {}", a.title, a.concept.aan.trim());
    match crate::apps_gebruik::propose_mail_door(conn, paths, &a.agent_id, Some(&kaart), &a.concept.app, &a.concept.aan, &onderwerp, &body, None) {
        Ok(action) => {
            conn.execute(
                "UPDATE automation_runs SET concept_action_id = ?2, concept_note = ?3 WHERE id = ?1",
                params![run_id, action.id, format!("Klaargezet bij Goedkeuringen (actie #{}); nog niets verstuurd", action.id)],
            )
            .map_err(err)?;
            let _ = append_log(paths, ACTOR, "Concept klaargezet", &format!("{}: mail aan {} (actie #{}); wacht op goedkeuring", a.title, a.concept.aan.trim(), action.id));
            Ok(())
        }
        Err(e) => note(&format!("{e}. Het resultaat staat bij Taken → Automatiseringen.")),
    }
}

/// Lopende uitvoeringen bijwerken met de echte stand van hun werkstroom.
fn sync(conn: &Connection, paths: &Paths) -> Result<(), String> {
    let open: Vec<Run> = conn
        .prepare(&format!("SELECT {RUN_COLS} FROM automation_runs WHERE state IN ('bezig', 'wacht_op_goedkeuring') AND work_id IS NOT NULL"))
        .map_err(err)?
        .query_map([], read_run)
        .map_err(err)?
        .collect::<Result<_, _>>()
        .map_err(err)?;
    for r in open {
        let Ok(item) = werk::get(conn, r.work_id.unwrap_or_default()) else {
            finish_run(conn, r.id, "mislukt", "", "De werkstroom is niet meer te vinden", None)?;
            continue;
        };
        let (agent, max_cost): (String, Option<i64>) =
            conn.query_row("SELECT agent_id, max_cost_cents FROM automations WHERE id = ?1", [r.automation_id], |x| Ok((x.get(0)?, x.get(1)?))).map_err(err)?;
        let cost = run_cost_for_item(conn, &item, &agent, r.started_at.as_deref().unwrap_or(""), &now())?;
        // Kostenlimiet per uitvoering: overschreden of onbekend → stoppen, nooit doorrekenen.
        if let Some(limit) = max_cost {
            let over = match cost {
                Some(c) => c > limit,
                None => true,
            };
            if over && !matches!(item.state.as_str(), werk::COMPLETED | werk::FAILED | werk::CANCELLED) {
                let why = match cost {
                    Some(c) => format!("Kostenlimiet per uitvoering bereikt ({} van {})", crate::db::euro(c), crate::db::euro(limit)),
                    None => "Kosten van deze AI zijn onbekend; met een kostenlimiet gaat de uitvoering niet door".into(),
                };
                let _ = werk::cancel(conn, paths, item.id);
                finish_run(conn, r.id, "geblokkeerd", "", &why, cost)?;
                notify_run(conn, r.automation_id, r.id, "geblokkeerd", &why)?;
                continue;
            }
        }
        let state = match item.state.as_str() {
            werk::COMPLETED => "geslaagd",
            werk::FAILED => "mislukt",
            werk::CANCELLED => "geannuleerd",
            werk::APPROVAL_REQUIRED => "wacht_op_goedkeuring",
            werk::BLOCKED => "geblokkeerd",
            _ => "bezig",
        };
        if matches!(state, "geslaagd" | "mislukt" | "geannuleerd" | "geblokkeerd") {
            let result = item.result.clone().unwrap_or_default();
            let error = if state == "geslaagd" { String::new() } else { item.next_action.clone() };
            finish_run(conn, r.id, state, &result, &error, cost)?;
            if state == "geslaagd" {
                concept_klaarzetten(conn, paths, r.automation_id, r.id, &result)?;
            }
            notify_run(conn, r.automation_id, r.id, state, &error)?;
        } else if state != r.state {
            conn.execute("UPDATE automation_runs SET state = ?2 WHERE id = ?1", params![r.id, state]).map_err(err)?;
        }
    }
    Ok(())
}

/// Eén ronde van de planner (in de agent-runtime): momenten die aan de beurt zijn in de wachtrij
/// zetten (volgens het inhaalbeleid) en wachtende uitvoeringen starten. Geeft het aantal gestarte.
pub fn tick(conn: &Connection, paths: &Paths, at: DateTime<Utc>) -> Result<usize, String> {
    if crate::store::emergency_active(paths) {
        return Ok(0);
    }
    sync(conn, paths)?;
    let due: Vec<i64> = conn
        .prepare("SELECT id FROM automations WHERE status IN ('actief', 'geblokkeerd') AND next_run_at IS NOT NULL AND next_run_at <= ?1 ORDER BY next_run_at, id")
        .map_err(err)?
        .query_map([ts(at)], |r| r.get(0))
        .map_err(err)?
        .collect::<Result<_, _>>()
        .map_err(err)?;
    for id in due {
        refresh_block(conn, id)?;
        let a = get(conn, id)?;
        // Alle momenten die nu aan de beurt zijn of gemist werden (hooguit 50 terug).
        let mut moments = Vec::new();
        let mut cursor = a.next_run_at.as_deref().and_then(parse_ts);
        while let Some(m) = cursor {
            if m > at || moments.len() >= 50 {
                break;
            }
            moments.push(m);
            cursor = next_after(&a.schedule, &a.timezone, m)?;
        }
        let next = if cursor.is_some_and(|c| c > at) { cursor } else { next_after(&a.schedule, &a.timezone, at)? };
        let on_time = |m: &DateTime<Utc>| at - *m <= Duration::minutes(GRACE_MINUTES);
        // Welke momenten alsnog uitvoeren (nieuwste eerst), volgens het inhaalbeleid.
        let run_count = match a.catch_up.as_str() {
            "overslaan" => usize::from(moments.last().is_some_and(on_time)),
            "een_keer" => usize::from(!moments.is_empty()),
            _ => moments.len().min(LIMITED_CATCH_UP),
        };
        let split = moments.len().saturating_sub(run_count);
        for m in &moments[..split] {
            claim(conn, id, &ts(*m), "overgeslagen", "Gemist (ARNET draaide niet of de computer sliep); niet ingehaald volgens het inhaalbeleid")?;
        }
        if split > 0 {
            crate::notify::enqueue(
                conn,
                "automatisering",
                &format!("automatisering-{id}-gemist-{}", ts(moments[split - 1])),
                &format!("Automatisering \"{}\": {split} keer niet uitgevoerd terwijl ARNET niet draaide (app dicht, slaapstand of computer uit).", a.title),
            )?;
        }
        // In de wachtrij; ze starten één voor één (nooit dezelfde automatisering dubbel tegelijk).
        for m in &moments[split..] {
            claim(conn, id, &ts(*m), "gepland", "")?;
        }
        conn.execute("UPDATE automations SET next_run_at = ?2, updated_at = ?3 WHERE id = ?1", params![id, next.map(ts), now()]).map_err(err)?;
        if a.schedule.kind == "eenmalig" && next.is_none() && a.status == "actief" {
            append_log(paths, ACTOR, "Eenmalige automatisering gestart", &a.title)?;
        }
    }
    start_queued(conn, paths)
}

/// Wachtende uitvoeringen starten: per automatisering de oudste, alleen als er geen loopt,
/// en hooguit `MAX_STARTS_PER_TICK` per ronde.
fn start_queued(conn: &Connection, paths: &Paths) -> Result<usize, String> {
    let queued: Vec<(i64, i64, String)> = conn
        .prepare(
            "SELECT r.id, r.automation_id, r.scheduled_for FROM automation_runs r JOIN automations a ON a.id = r.automation_id \
             WHERE r.state = 'gepland' AND r.work_id IS NULL AND a.status <> 'verwijderd' ORDER BY r.scheduled_for, r.id",
        )
        .map_err(err)?
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
        .map_err(err)?
        .collect::<Result<_, _>>()
        .map_err(err)?;
    let mut started = 0;
    for (run_id, id, key) in queued {
        if started >= MAX_STARTS_PER_TICK || crate::store::emergency_active(paths) {
            break;
        }
        let a = get(conn, id)?;
        if a.status == "gepauzeerd" {
            continue;
        }
        if a.status == "geblokkeerd" {
            finish_run(conn, run_id, "geblokkeerd", "", &a.blocked_reason, None)?;
            continue;
        }
        let busy: i64 = conn
            .query_row("SELECT COUNT(*) FROM automation_runs WHERE automation_id = ?1 AND state IN ('bezig', 'wacht_op_goedkeuring')", [id], |r| r.get(0))
            .map_err(err)?;
        if busy > 0 {
            continue;
        }
        start(conn, paths, &a, run_id, &key)?;
        started += 1;
    }
    Ok(started)
}

/// "Nu uitvoeren": één extra uitvoering, met dezelfde rechten, goedkeuringen en kostenregels.
pub fn run_now(conn: &Connection, paths: &Paths, id: i64, at: DateTime<Utc>) -> Result<Run, String> {
    if crate::store::emergency_active(paths) {
        return Err("De noodstop staat aan".into());
    }
    refresh_block(conn, id)?;
    let a = get(conn, id)?;
    if a.status == "geblokkeerd" {
        return Err(format!("Kan niet uitvoeren: {}", a.blocked_reason));
    }
    let busy: i64 = conn
        .query_row("SELECT COUNT(*) FROM automation_runs WHERE automation_id = ?1 AND state IN ('bezig', 'wacht_op_goedkeuring')", [id], |r| r.get(0))
        .map_err(err)?;
    if busy > 0 {
        return Err("Er loopt al een uitvoering van deze automatisering".into());
    }
    let key = format!("{}#nu", ts(at));
    let run_id = claim(conn, id, &key, "gepland", "")?.ok_or("Deze uitvoering is al gestart")?;
    append_log(paths, "gebruiker", "Automatisering nu uitgevoerd", &a.title)?;
    start(conn, paths, &a, run_id, &key)?;
    runs(conn, id, 50)?.into_iter().find(|r| r.id == run_id).ok_or_else(|| "Uitvoering niet gevonden".into())
}

/// B341: proactief voorstel om een echt terugkerende opdracht om te zetten in een automatisering.
/// Wordt altijd vers uitgerekend uit afgeronde echte werkstromen (geen tweede tabel, nooit verzonnen).
#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct WorkflowSuggestion {
    pub key: String,
    pub title: String,
    pub instruction: String,
    pub agent_id: String,
    pub agent_name: String,
    pub count: usize,
    pub window_days: i64,
    pub reason: String,
    pub schedule: Schedule,
    pub schedule_label: String,
    pub last_run_at: String,
}

const SUGGESTION_WINDOW_DAYS: i64 = 30;
const SUGGESTION_MIN_COUNT: usize = 2;
const SUGGESTION_MAX: usize = 5;
const DISMISSED_FILE: &str = "workflow-suggesties-genegeerd.json";

fn dismissed_path(paths: &Paths) -> std::path::PathBuf {
    paths.data_dir.join(DISMISSED_FILE)
}

pub(crate) fn load_dismissed(paths: &Paths) -> Vec<String> {
    std::fs::read_to_string(dismissed_path(paths))
        .ok()
        .and_then(|s| serde_json::from_str::<Vec<String>>(&s).ok())
        .unwrap_or_default()
}

/// B341: één automatiseringsvoorstel negeren zodat ARIA het niet blijft aanbieden.
pub fn dismiss_suggestion(paths: &Paths, key: &str) -> Result<(), String> {
    let k = key.trim();
    if k.is_empty() {
        return Err("Geef de sleutel van het voorstel op".into());
    }
    let mut items = load_dismissed(paths);
    if !items.iter().any(|x| x == k) {
        items.push(k.to_string());
        if items.len() > 200 {
            let drop = items.len() - 200;
            items.drain(0..drop);
        }
        std::fs::create_dir_all(&paths.data_dir).map_err(|e| format!("Map maken lukte niet: {e}"))?;
        let json = serde_json::to_string_pretty(&items).map_err(|e| e.to_string())?;
        std::fs::write(dismissed_path(paths), json).map_err(|e| format!("Opslaan lukte niet: {e}"))?;
        append_log(paths, "gebruiker", "Workflow-voorstel genegeerd", k)?;
    }
    Ok(())
}

/// Normaliseert een taaktitel zodat herhaalde opdrachten (ook met datum/weeknummer tussen haakjes)
/// netjes bij elkaar worden geteld.
fn normalize_task_title(title: &str) -> String {
    let mut base = title.trim().to_string();
    while let Some(i) = base.rfind('(') {
        if base.ends_with(')') && i > 3 {
            base.truncate(i);
            base = base.trim_end().to_string();
        } else {
            break;
        }
    }
    let mut out = String::new();
    let mut last_space = true;
    for ch in base.chars() {
        if ch.is_alphabetic() {
            for lc in ch.to_lowercase() {
                out.push(lc);
            }
            last_space = false;
        } else if !last_space {
            out.push(' ');
            last_space = true;
        }
    }
    out.trim().to_string()
}

fn suggestion_key(agent_id: &str, title: &str) -> String {
    format!("{}::{}", agent_id.trim(), normalize_task_title(title))
}

fn infer_schedule(times: &[DateTime<Utc>], tz: &str) -> Schedule {
    let zone: Tz = tz.parse().unwrap_or(chrono_tz::Europe::Amsterdam);
    let locals: Vec<DateTime<Tz>> = times.iter().map(|t| t.with_timezone(&zone)).collect();
    // Meest voorkomende uur, netjes op het hele uur gezet.
    let mut hour_counts: std::collections::HashMap<u32, usize> = std::collections::HashMap::new();
    let mut weekday_counts: std::collections::HashMap<u8, usize> = std::collections::HashMap::new();
    let mut distinct_days: std::collections::BTreeSet<chrono::NaiveDate> = std::collections::BTreeSet::new();
    let mut has_weekend = false;
    for l in &locals {
        *hour_counts.entry(chrono::Timelike::hour(l)).or_insert(0) += 1;
        let wd = l.weekday().number_from_monday() as u8;
        if wd >= 6 {
            has_weekend = true;
        }
        *weekday_counts.entry(wd).or_insert(0) += 1;
        distinct_days.insert(l.date_naive());
    }
    let hour = hour_counts
        .into_iter()
        .max_by(|a, b| a.1.cmp(&b.1).then_with(|| b.0.cmp(&a.0)))
        .map(|(h, _)| h)
        .unwrap_or(9);
    let time = format!("{hour:02}:00");
    let span_days = distinct_days
        .iter()
        .next()
        .zip(distinct_days.iter().next_back())
        .map(|(a, b)| (*b - *a).num_days())
        .unwrap_or(0);
    if distinct_days.len() >= 4 && span_days <= 10 {
        return Schedule {
            kind: if has_weekend { "dagelijks" } else { "werkdagen" }.into(),
            time,
            ..Schedule::default()
        };
    }
    let mut top_days: Vec<(u8, usize)> = weekday_counts.into_iter().collect();
    top_days.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    if let Some(&(best_day, best_count)) = top_days.first() {
        if best_count >= 2 || span_days >= 5 {
            let mut days: Vec<u8> = top_days.iter().filter(|&&(_, c)| c == best_count).map(|&(d, _)| d).take(2).collect();
            days.sort_unstable();
            if days.is_empty() {
                days.push(best_day);
            }
            return Schedule { kind: "wekelijks".into(), time, days, ..Schedule::default() };
        }
    }
    Schedule { kind: "werkdagen".into(), time, ..Schedule::default() }
}

/// B341: stelt automatiseringen voor op basis van echt herhaalde afgeronde hoofdopdrachten uit de laatste 30 dagen.
/// Maakt zelf nooit iets aan; negeert demo-/interne taken, bestaande automatiseringen en genegeerde voorstellen.
pub fn suggest_automations(conn: &Connection, paths: &Paths, tz: &str, at: DateTime<Utc>) -> Result<Vec<WorkflowSuggestion>, String> {
    if crate::store::emergency_active(paths) {
        return Ok(Vec::new());
    }
    let cutoff = ts(at - Duration::days(SUGGESTION_WINDOW_DAYS));
    let mut stmt = conn
        .prepare(
            "SELECT w.agent_id, w.title, w.description, w.created_at FROM work_items w \
             LEFT JOIN tasks t ON t.id = w.task_id \
             WHERE w.parent_id IS NULL AND w.state = 'COMPLETED' AND w.created_at >= ?1 \
             AND COALESCE(t.demo, 0) = 0 \
             ORDER BY w.created_at DESC, w.id DESC LIMIT 400",
        )
        .map_err(err)?;
    let rows: Vec<(String, String, String, String)> = stmt
        .query_map([cutoff], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))
        .map_err(err)?
        .collect::<Result<_, _>>()
        .map_err(err)?;

    let existing_keys: std::collections::HashSet<String> = list(conn)?
        .into_iter()
        .map(|a| suggestion_key(&a.agent_id, &a.title))
        .collect();
    let dismissed: std::collections::HashSet<String> = load_dismissed(paths).into_iter().collect();

    struct Group {
        agent_id: String,
        latest_title: String,
        latest_instruction: String,
        latest_created_at: String,
        times: Vec<DateTime<Utc>>,
    }
    let mut groups: std::collections::HashMap<String, Group> = std::collections::HashMap::new();
    for (agent_id, title, description, created_at) in rows {
        if title.trim_start().starts_with("[ARNET]") || description.contains("(Automatisering \"") {
            continue;
        }
        let norm = normalize_task_title(&title);
        if norm.chars().count() < 5 {
            continue;
        }
        let key = format!("{agent_id}::{norm}");
        if existing_keys.contains(&key) || dismissed.contains(&key) {
            continue;
        }
        let Some(parsed_at) = parse_ts(&created_at) else { continue };
        let clean_title = title.split(" (").next().unwrap_or(&title).trim().chars().take(80).collect::<String>();
        let clean_instr = if description.trim().is_empty() { clean_title.clone() } else { description.trim().chars().take(400).collect() };
        groups
            .entry(key)
            .and_modify(|g| g.times.push(parsed_at))
            .or_insert_with(|| Group {
                agent_id,
                latest_title: clean_title,
                latest_instruction: clean_instr,
                latest_created_at: created_at,
                times: vec![parsed_at],
            });
    }

    let mut out = Vec::new();
    for (key, g) in groups {
        if g.times.len() < SUGGESTION_MIN_COUNT {
            continue;
        }
        let Ok(agent) = agents::get(conn, &g.agent_id) else { continue };
        let schedule = infer_schedule(&g.times, tz);
        let schedule_label = describe(&schedule, tz);
        let reason = format!("{}× afgerond in de afgelopen {} dagen", g.times.len(), SUGGESTION_WINDOW_DAYS);
        out.push(WorkflowSuggestion {
            key,
            title: g.latest_title,
            instruction: g.latest_instruction,
            agent_id: g.agent_id,
            agent_name: agent.name,
            count: g.times.len(),
            window_days: SUGGESTION_WINDOW_DAYS,
            reason,
            schedule,
            schedule_label,
            last_run_at: g.latest_created_at,
        });
    }
    out.sort_by(|a, b| b.count.cmp(&a.count).then_with(|| b.last_run_at.cmp(&a.last_run_at)));
    out.truncate(SUGGESTION_MAX);
    Ok(out)
}

/// B341: korte Nederlandse samenvatting van echte workflow-voorstellen voor ARIA-chat.
pub fn suggestions_summary(conn: &Connection, paths: &Paths, tz: &str, at: DateTime<Utc>) -> Result<String, String> {
    let items = suggest_automations(conn, paths, tz, at)?;
    if items.is_empty() {
        return Ok(String::new());
    }
    let lines: Vec<String> = items
        .iter()
        .map(|s| format!("- \"{}\" ({}) — {}; voorgesteld ritme: {}", s.title, s.agent_name, s.reason, s.schedule_label))
        .collect();
    Ok(format!(
        "Voorstellen voor nieuwe automatiseringen (op basis van echte terugkerende taken; gebruiker beslist bij Automatiseringen):\n{}",
        lines.join("\n")
    ))
}

/// B498: herkent directe leesvragen over geplande automatiseringen en actieve routines
/// (gebruikt `opdracht::automations_answer` als gedeeld één-brein antwoord, 0 tokens).
/// Schrijf-, plan-, pauzeer-, suggestie- en uitlegvragen gaan strikt normaal door.
pub fn vraagt_automatiseringen(text: &str) -> bool {
    let t: String = text
        .to_lowercase()
        .chars()
        .map(|c| if c.is_alphanumeric() || c.is_whitespace() { c } else { ' ' })
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    let exclude = [
        // Aanmaken, plannen of wijzigen gaat normaal door.
        "maak een", "plan een", "nieuwe automatisering", "pauzeer", "hervat", "verwijder",
        "wis ", "start nu", "zet aan", "zet uit", "elke dag", "elke ochtend", "elke week",
        "elke maandag", "elke vrijdag", "iedere ", "create ", "schedule ", "pause ", "resume ",
        "delete ", "remove ", "enable ", "disable ",
        // Suggesties & terugblik hebben eigen paden.
        "kan ik automatiseren", "te automatiseren", "suggest", "voorstel", "wat deed je zelf",
        "dit deed ik zelf",
        // Uitlegvragen.
        "hoe werkt", "wat is een", "uitleg", "how does", "what is an", "what is a",
    ];
    if exclude.iter().any(|p| t.contains(p)) {
        return false;
    }
    let direct = [
        "welke automatiseringen", "mijn automatiseringen", "geplande automatiseringen",
        "geblokkeerde automatiseringen", "hoe staan mijn automatiseringen",
        "status van mijn automatiseringen", "automatiseringen tonen", "toon automatiseringen",
        "welke routines lopen", "staan mijn automatische routines aan", "mijn routines",
        "which automations", "show my automations", "my automations", "blocked automations",
        "scheduled automations", "running automations",
    ];
    direct.iter().any(|p| t.contains(p))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn b345_welke_is_geen_elke() {
        // Uit het gesprek met ARIA: een gewone vraag kreeg de melding "nog geen automatisering gemaakt".
        assert!(parse_schedule("Welke stappen zou je zetten voor de producten van vorige maand?").is_none());
        assert_eq!(parse_schedule("Elke maand een rapport").map(|s| s.kind).as_deref(), Some("maandelijks"));
        assert_eq!(parse_schedule("stuur elke week om 10:00 het overzicht").map(|s| s.kind).as_deref(), Some("wekelijks"));
    }

    fn utc(s: &str) -> DateTime<Utc> {
        parse_ts(s).unwrap()
    }

    fn setup() -> (tempfile::TempDir, Paths, Connection) {
        let d = tempfile::tempdir().unwrap();
        let p = Paths { config_dir: d.path().join("c"), data_dir: d.path().join("d") };
        let conn = crate::db::open(&p).unwrap();
        (d, p, conn)
    }

    fn briefing(kind: &str, time: &str) -> NewAutomation {
        NewAutomation {
            title: "Bedrijfsbriefing".into(),
            instruction: "Maak een korte briefing van gisteren: verkoop, open facturen en wat op mij wacht.".into(),
            agent_id: "ceo".into(),
            schedule: Schedule { kind: kind.into(), time: time.into(), ..Schedule::default() },
            timezone: "Europe/Amsterdam".into(),
            catch_up: "een_keer".into(),
            max_cost_cents: None,
            concept: ConceptKeuze::default(),
        }
    }

    #[test]
    fn plain_sentences_become_schedules() {
        let p = |t: &str| parse_schedule(t).map(|s| (s.kind, s.time, s.days, s.day_of_month));
        assert_eq!(p("Maak iedere maandag om 9 uur een salesrapport"), Some(("wekelijks".into(), "09:00".into(), vec![1], 1)));
        assert_eq!(p("Elke werkdag om 8:30 een briefing graag"), Some(("werkdagen".into(), "08:30".into(), vec![], 1)));
        assert_eq!(p("Every Monday and Friday at 3 pm write a stock summary"), Some(("wekelijks".into(), "15:00".into(), vec![1, 5], 1)));
        assert_eq!(p("Give me a daily report at 7am"), Some(("dagelijks".into(), "07:00".into(), vec![], 1)));
        // B443: een bijvoeglijk "dagelijks/wekelijks/maandelijks" in een gewone vraag is geen herhaling.
        assert_eq!(p("Wat werkt er volgens jou niet goed genoeg in het dagelijks gebruik?"), None);
        assert_eq!(p("Wat is mijn wekelijkse omzet?"), None);
        assert_eq!(p("Hoe hoog zijn mijn maandelijkse kosten?"), None);
        assert_eq!(p("Stuur me een dagelijks overzicht van de bestellingen"), Some(("dagelijks".into(), "09:00".into(), vec![], 1)));
        assert_eq!(p("Maak een wekelijks rapport"), Some(("wekelijks".into(), "09:00".into(), vec![1], 1)));
        assert_eq!(p("Elke dag om 18.00 een overzicht van de bestellingen"), Some(("dagelijks".into(), "18:00".into(), vec![], 1)));
        assert_eq!(p("Iedere maand op de 15e een btw-check"), Some(("maandelijks".into(), "09:00".into(), vec![], 15)));
        assert_eq!(p("Elke dinsdagavond om 8 uur 's avonds"), Some(("wekelijks".into(), "20:00".into(), vec![2], 1)));
        assert_eq!(p("Maak een salesrapport"), None, "geen herhaling = gewone opdracht");
        assert_eq!(p("Wat heb ik maandag verkocht?"), None);
        assert!(local_timezone().parse::<Tz>().is_ok());
    }

    #[test]
    fn next_moments_respect_weekdays_months_and_daylight_saving() {
        let s = Schedule { kind: "werkdagen".into(), time: "08:00".into(), ..Schedule::default() };
        // Vrijdag 6 nov 2026 09:00 lokaal → maandag 9 nov 08:00 lokaal = 07:00 UTC (wintertijd).
        assert_eq!(next_after(&s, "Europe/Amsterdam", utc("2026-11-06T08:00:00Z")).unwrap(), Some(utc("2026-11-09T07:00:00Z")));
        // Zomertijd: 08:00 lokaal = 06:00 UTC.
        assert_eq!(next_after(&s, "Europe/Amsterdam", utc("2026-06-01T05:00:00Z")).unwrap(), Some(utc("2026-06-01T06:00:00Z")));
        // Klok vooruit (29 mrt 2026, 02:00 → 03:00): 02:30 bestaat niet → 03:00 lokaal = 01:00 UTC.
        let night = Schedule { kind: "dagelijks".into(), time: "02:30".into(), ..Schedule::default() };
        assert_eq!(next_after(&night, "Europe/Amsterdam", utc("2026-03-28T23:00:00Z")).unwrap(), Some(utc("2026-03-29T01:00:00Z")));
        // Klok achteruit (25 okt 2026): 02:30 bestaat twee keer → de eerste (00:30 UTC), één keer.
        assert_eq!(next_after(&night, "Europe/Amsterdam", utc("2026-10-24T23:00:00Z")).unwrap(), Some(utc("2026-10-25T00:30:00Z")));
        assert_eq!(next_after(&night, "Europe/Amsterdam", utc("2026-10-25T00:30:00Z")).unwrap(), Some(utc("2026-10-26T01:30:00Z")));
        // Maandelijks op de 31e: in februari de laatste dag.
        let monthly = Schedule { kind: "maandelijks".into(), time: "09:00".into(), day_of_month: 31, ..Schedule::default() };
        assert_eq!(next_after(&monthly, "Europe/Amsterdam", utc("2027-02-01T00:00:00Z")).unwrap(), Some(utc("2027-02-28T08:00:00Z")));
        // Wekelijks maandag en vrijdag.
        let weekly = Schedule { kind: "wekelijks".into(), time: "09:00".into(), days: vec![1, 5], ..Schedule::default() };
        assert_eq!(next_after(&weekly, "Europe/Amsterdam", utc("2026-11-09T09:00:00Z")).unwrap(), Some(utc("2026-11-13T08:00:00Z")));
        // Eenmalig: daarna niets meer.
        let once = Schedule { kind: "eenmalig".into(), time: "10:00".into(), date: "2026-11-10".into(), ..Schedule::default() };
        assert_eq!(next_after(&once, "Europe/Amsterdam", utc("2026-11-10T09:00:01Z")).unwrap(), None);
        assert_eq!(describe(&weekly, "Europe/Amsterdam"), "Iedere maandag en vrijdag om 09:00 (Europe/Amsterdam)");
    }

    #[test]
    fn a_due_briefing_runs_once_as_normal_work_and_records_the_result() {
        let (_d, p, conn) = setup();
        let a = create(&conn, &p, &briefing("werkdagen", "08:00"), None, utc("2026-11-09T06:00:00Z")).unwrap();
        assert_eq!(a.next_run_at.as_deref(), Some("2026-11-09T07:00:00Z"));
        assert_eq!(tick(&conn, &p, utc("2026-11-09T06:59:00Z")).unwrap(), 0, "nog niet");
        assert_eq!(tick(&conn, &p, utc("2026-11-09T07:00:30Z")).unwrap(), 1);
        assert_eq!(tick(&conn, &p, utc("2026-11-09T07:01:00Z")).unwrap(), 0, "niet dubbel");
        let run = runs(&conn, a.id, 5).unwrap().remove(0);
        assert_eq!(run.state, "bezig");
        let work = werk::get(&conn, run.work_id.unwrap()).unwrap();
        assert_eq!(work.agent_id, "ceo");
        assert!(work.description.contains("briefing van gisteren"));
        // Klaar → resultaat bewaard bij de uitvoering.
        conn.execute("UPDATE work_items SET state = 'COMPLETED', result = 'Gisteren 3 bestellingen.' WHERE id = ?1", [work.id]).unwrap();
        tick(&conn, &p, utc("2026-11-09T07:05:00Z")).unwrap();
        let run = runs(&conn, a.id, 5).unwrap().remove(0);
        assert_eq!((run.state.as_str(), run.result.as_str(), run.cost_cents), ("geslaagd", "Gisteren 3 bestellingen.", Some(0)));
        assert_eq!(get(&conn, a.id).unwrap().next_run_at.as_deref(), Some("2026-11-10T07:00:00Z"));
        // Acceptatie D (B93): precies één melding dat het resultaat klaarstaat.
        let klaar: Vec<_> = crate::notify::list(&conn, 50).unwrap().into_iter().filter(|n| n.text.contains("is klaar")).collect();
        assert_eq!(klaar.len(), 1, "{klaar:?}");
        tick(&conn, &p, utc("2026-11-09T07:10:00Z")).unwrap();
        assert_eq!(crate::notify::list(&conn, 50).unwrap().into_iter().filter(|n| n.text.contains("is klaar")).count(), 1, "niet herhalen");
    }

    #[test]
    fn missed_runs_after_sleep_follow_the_catch_up_policy_without_a_flood() {
        let (_d, p, conn) = setup();
        let mut skip = briefing("dagelijks", "08:00");
        skip.catch_up = "overslaan".into();
        let a = create(&conn, &p, &skip, None, utc("2026-11-01T00:00:00Z")).unwrap();
        let mut once = briefing("dagelijks", "08:00");
        once.title = "Eén keer inhalen".into();
        let b = create(&conn, &p, &once, None, utc("2026-11-01T00:00:00Z")).unwrap();
        let mut limited = briefing("dagelijks", "08:00");
        limited.title = "Beperkt".into();
        limited.catch_up = "beperkt".into();
        let c = create(&conn, &p, &limited, None, utc("2026-11-01T00:00:00Z")).unwrap();
        // Computer 6 dagen uit; wakker om 12:00 lokaal (geen moment meer "op tijd").
        let started = tick(&conn, &p, utc("2026-11-06T11:00:00Z")).unwrap();
        assert!(started <= MAX_STARTS_PER_TICK);
        let count = |id: i64, state: &str| runs(&conn, id, 50).unwrap().iter().filter(|r| r.state == state).count();
        assert_eq!((count(a.id, "bezig"), count(a.id, "overgeslagen")), (0, 6), "overslaan: niets ingehaald, eerlijk vastgelegd");
        assert_eq!((count(b.id, "bezig"), count(b.id, "overgeslagen")), (1, 5), "één keer inhalen");
        assert_eq!((count(c.id, "bezig"), count(c.id, "gepland"), count(c.id, "overgeslagen")), (1, 2, 3), "beperkt: 3 inhalen, één tegelijk");
        // De vorige klaar → de volgende uit de wachtrij start.
        let first = runs(&conn, c.id, 50).unwrap().into_iter().find(|r| r.state == "bezig").unwrap();
        conn.execute("UPDATE work_items SET state = 'COMPLETED', result = 'ok' WHERE id = ?1", [first.work_id.unwrap()]).unwrap();
        tick(&conn, &p, utc("2026-11-06T11:01:00Z")).unwrap();
        assert_eq!((count(c.id, "geslaagd"), count(c.id, "bezig"), count(c.id, "gepland")), (1, 1, 1));
        // Daarna gewoon weer volgens planning.
        assert_eq!(get(&conn, a.id).unwrap().next_run_at.as_deref(), Some("2026-11-07T07:00:00Z"));
        // Eerlijk gemeld (B91): één melding per automatisering, niet zes.
        let notes = crate::notify::list(&conn, 50).unwrap();
        let missed: Vec<_> = notes.iter().filter(|n| n.text.contains("niet uitgevoerd terwijl ARNET niet draaide")).collect();
        assert_eq!(missed.len(), 3, "{missed:?}");
        assert!(missed.iter().any(|n| n.text.contains("\"Bedrijfsbriefing\": 6 keer")));
    }

    #[test]
    fn emergency_stop_blocks_background_runs_and_run_now() {
        let (_d, p, conn) = setup();
        let a = create(&conn, &p, &briefing("dagelijks", "08:00"), None, utc("2026-11-09T00:00:00Z")).unwrap();
        crate::store::set_emergency_stop(&p, true, "test").unwrap();
        assert_eq!(tick(&conn, &p, utc("2026-11-09T07:00:00Z")).unwrap(), 0);
        assert!(runs(&conn, a.id, 5).unwrap().is_empty());
        assert!(run_now(&conn, &p, a.id, utc("2026-11-09T07:00:00Z")).unwrap_err().contains("noodstop"));
        crate::store::set_emergency_stop(&p, false, "test").unwrap();
        assert_eq!(tick(&conn, &p, utc("2026-11-09T07:01:00Z")).unwrap(), 1);
    }

    #[test]
    fn blocked_agent_paid_money_and_unknown_cost_are_honest() {
        let (_d, p, conn) = setup();
        // Geld automatiseren: nooit.
        let mut pay = briefing("dagelijks", "08:00");
        pay.instruction = "Betaal elke dag de leverancier €50".into();
        assert!(create(&conn, &p, &pay, None, utc("2026-11-09T00:00:00Z")).unwrap_err().contains("goedkeuring"));
        // Agent gepauzeerd → automatisering geblokkeerd met reden, uitvoering eerlijk "geblokkeerd".
        let mila = crate::team::add(&conn, &p, "marketing", &crate::team::Profile { name: "Mila".into(), ..Default::default() }).unwrap();
        let mut posts = briefing("dagelijks", "08:00");
        posts.agent_id = mila.id.clone();
        let a = create(&conn, &p, &posts, None, utc("2026-11-09T00:00:00Z")).unwrap();
        crate::team::set_status(&conn, &p, &mila.id, "gepauzeerd", None).unwrap();
        tick(&conn, &p, utc("2026-11-09T07:00:00Z")).unwrap();
        let a = get(&conn, a.id).unwrap();
        assert_eq!(a.status, "geblokkeerd");
        assert!(a.blocked_reason.contains("gepauzeerd"));
        assert_eq!(runs(&conn, a.id, 5).unwrap()[0].state, "geblokkeerd");
        // Betaalde AI zonder prijs bij een kostenlimiet: onbekend ≠ €0 → gestopt.
        let mut limited = briefing("dagelijks", "09:00");
        limited.max_cost_cents = Some(10);
        let b = create(&conn, &p, &limited, None, utc("2026-11-09T00:00:00Z")).unwrap();
        tick(&conn, &p, utc("2026-11-09T08:00:00Z")).unwrap();
        let run = runs(&conn, b.id, 1).unwrap().remove(0);
        conn.execute(
            "INSERT INTO ai_usage (agent_id, day, created_at, provider, model, input_tokens, output_tokens, cost_millicents, kind) VALUES ('ceo', '2026-11-09', ?1, 'openai', 'x', 10, 10, NULL, 'taak')",
            [run.started_at.clone().unwrap()],
        )
        .unwrap();
        tick(&conn, &p, utc("2026-11-09T08:01:00Z")).unwrap();
        let run = runs(&conn, b.id, 1).unwrap().remove(0);
        assert_eq!((run.state.as_str(), run.cost_cents), ("geblokkeerd", None));
        // Dezelfde fout opnieuw: geen tweede melding.
        let before = crate::notify::list(&conn, 50).unwrap().len();
        notify_run(&conn, b.id, run.id + 100, "geblokkeerd", &run.error).unwrap();
        assert_eq!(crate::notify::list(&conn, 50).unwrap().len(), before);
        assert!(run.error.contains("onbekend"));
        assert_eq!(werk::get(&conn, run.work_id.unwrap()).unwrap().state, werk::CANCELLED);
    }

    #[test]
    fn creating_twice_with_the_same_key_pause_resume_delete_and_run_now() {
        let (_d, p, conn) = setup();
        let at = utc("2026-11-09T00:00:00Z");
        let a = create(&conn, &p, &briefing("dagelijks", "08:00"), Some("wizard-1"), at).unwrap();
        let again = create(&conn, &p, &briefing("dagelijks", "08:00"), Some("wizard-1"), at).unwrap();
        assert_eq!(a.id, again.id);
        assert_eq!(list(&conn).unwrap().len(), 1);
        set_status(&conn, &p, a.id, "gepauzeerd", at).unwrap();
        assert_eq!(tick(&conn, &p, utc("2026-11-09T07:00:00Z")).unwrap(), 0, "gepauzeerd draait niet");
        set_status(&conn, &p, a.id, "actief", utc("2026-11-09T12:00:00Z")).unwrap();
        assert_eq!(get(&conn, a.id).unwrap().next_run_at.as_deref(), Some("2026-11-10T07:00:00Z"), "gemist tijdens pauze telt niet");
        let r = run_now(&conn, &p, a.id, utc("2026-11-09T12:00:00Z")).unwrap();
        assert_eq!(r.state, "bezig");
        assert!(run_now(&conn, &p, a.id, utc("2026-11-09T12:00:05Z")).unwrap_err().contains("loopt al"));
        set_status(&conn, &p, a.id, "verwijderd", at).unwrap();
        assert!(list(&conn).unwrap().is_empty());
        assert_eq!(werk::get(&conn, r.work_id.unwrap()).unwrap().state, werk::CANCELLED, "geen verweesde werkstroom");
        assert!(validate(&NewAutomation { timezone: "Mars/Olympus".into(), ..briefing("dagelijks", "08:00") }).is_err());
        // B370: een overzicht over geld is gewoon werk; een geldopdracht in gebiedende wijs niet.
        for ok in ["Maak een overzicht van alle terugbetalingen van deze week", "Welke klanten bestelden voor meer dan €100?", "Schrijf een post: alles 20% goedkoper deze week"] {
            assert!(validate(&NewAutomation { instruction: ok.into(), ..briefing("dagelijks", "08:00") }).is_ok(), "{ok}");
        }
        for nee in ["Stort elke vrijdag €100 terug naar Jansen", "Bestel elke maandag 20 thermoskannen bij de leverancier", "Verdubbel elke week het advertentiebudget"] {
            assert!(validate(&NewAutomation { instruction: nee.into(), ..briefing("dagelijks", "08:00") }).unwrap_err().contains("kan niet automatisch"), "{nee}");
        }
        assert!(validate(&NewAutomation { schedule: Schedule { kind: "wekelijks".into(), time: "08:00".into(), ..Schedule::default() }, ..briefing("wekelijks", "08:00") }).is_err());
    }

    #[test]
    fn b248_automatisering_kosten_is_per_werkstroom_en_inclusief_deeltaken() {
        let (_d, p, conn) = setup();
        // 1) Gelijktijdige dure AI-aanroep op dezelfde agent (`ceo`) in `ai_usage` mag een gratis
        //    lokale automatisering niet onterecht blokkeren zodra de werkstroom zelf meet.
        let mut local_auto = briefing("dagelijks", "08:00");
        local_auto.max_cost_cents = Some(10);
        let a = create(&conn, &p, &local_auto, None, utc("2026-11-09T00:00:00Z")).unwrap();
        tick(&conn, &p, utc("2026-11-09T07:00:00Z")).unwrap();
        let run_a = runs(&conn, a.id, 1).unwrap().remove(0);
        let work_a = run_a.work_id.unwrap();
        conn.execute(
            "UPDATE work_items SET input_tokens = 250, output_tokens = 80, cost_millicents = 0, unknown_cost_calls = 0 WHERE id = ?1",
            [work_a],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO ai_usage (agent_id, day, created_at, provider, model, input_tokens, output_tokens, cost_millicents, kind) \
             VALUES ('ceo', '2026-11-09', ?1, 'openai', 'gpt-4o', 10000, 5000, 500000, 'taak')",
            [run_a.started_at.clone().unwrap()],
        )
        .unwrap();
        tick(&conn, &p, utc("2026-11-09T07:01:00Z")).unwrap();
        let run_a = runs(&conn, a.id, 1).unwrap().remove(0);
        assert_eq!(run_a.state, "bezig", "andere taak op dezelfde agent mag gratis automatisering niet blokkeren");
        conn.execute("UPDATE work_items SET state = 'COMPLETED', result = 'klaar' WHERE id = ?1", [work_a]).unwrap();
        tick(&conn, &p, utc("2026-11-09T07:02:00Z")).unwrap();
        let run_a = runs(&conn, a.id, 1).unwrap().remove(0);
        assert_eq!((run_a.state.as_str(), run_a.cost_cents), ("geslaagd", Some(0)));

        // 2) Kosten van een gedelegeerde deeltaak (met dezelfde root_id) tellen WEL mee voor de kostenlimiet.
        let mut sub_auto = briefing("dagelijks", "09:00");
        sub_auto.title = "Met deeltaak".into();
        sub_auto.max_cost_cents = Some(10);
        let b = create(&conn, &p, &sub_auto, None, utc("2026-11-09T00:00:00Z")).unwrap();
        tick(&conn, &p, utc("2026-11-09T08:00:00Z")).unwrap();
        let run_b = runs(&conn, b.id, 1).unwrap().remove(0);
        let root_b = run_b.work_id.unwrap();
        conn.execute(
            "UPDATE work_items SET input_tokens = 100, output_tokens = 40, cost_millicents = 2000, unknown_cost_calls = 0 WHERE id = ?1",
            [root_b],
        )
        .unwrap();
        let child = werk::create(&conn, &p, &NewWork { agent_id: "marketing".into(), title: "Campagne".into(), description: "Maak plan".into(), required_outputs: String::new(), acceptance_criteria: String::new(), priority: 2 }).unwrap();
        conn.execute(
            "UPDATE work_items SET parent_id = ?2, root_id = ?2, input_tokens = 900, output_tokens = 300, cost_millicents = 12000, unknown_cost_calls = 0 WHERE id = ?1",
            params![child.id, root_b],
        )
        .unwrap();
        tick(&conn, &p, utc("2026-11-09T08:01:00Z")).unwrap();
        let run_b = runs(&conn, b.id, 1).unwrap().remove(0);
        assert_eq!((run_b.state.as_str(), run_b.cost_cents), ("geblokkeerd", Some(14)));
        assert!(run_b.error.contains("Kostenlimiet"), "{}", run_b.error);

        // 3) Onbekende prijs op een deeltaak → hele uitvoering heeft onbekende kosten (None) en stopt bij limiet.
        let mut unk_auto = briefing("dagelijks", "10:00");
        unk_auto.title = "Onbekende deeltaak".into();
        unk_auto.max_cost_cents = Some(50);
        let c = create(&conn, &p, &unk_auto, None, utc("2026-11-09T00:00:00Z")).unwrap();
        tick(&conn, &p, utc("2026-11-09T09:00:00Z")).unwrap();
        let run_c = runs(&conn, c.id, 1).unwrap().remove(0);
        let root_c = run_c.work_id.unwrap();
        conn.execute("UPDATE work_items SET cost_millicents = 0, unknown_cost_calls = 0 WHERE id = ?1", [root_c]).unwrap();
        let child_c = werk::create(&conn, &p, &NewWork { agent_id: "finance".into(), title: "Analyse".into(), description: "Reken marge".into(), required_outputs: String::new(), acceptance_criteria: String::new(), priority: 2 }).unwrap();
        conn.execute(
            "UPDATE work_items SET parent_id = ?2, root_id = ?2, input_tokens = 120, unknown_cost_calls = 1 WHERE id = ?1",
            params![child_c.id, root_c],
        )
        .unwrap();
        tick(&conn, &p, utc("2026-11-09T09:01:00Z")).unwrap();
        let run_c = runs(&conn, c.id, 1).unwrap().remove(0);
        assert_eq!((run_c.state.as_str(), run_c.cost_cents), ("geblokkeerd", None));
        assert!(run_c.error.contains("onbekend"), "{}", run_c.error);
    }

    #[test]
    fn b341_terugkerende_taken_worden_voorgesteld_zonder_dubbels_en_te_negeren() {
        let (_d, p, conn) = setup();
        let now_t = utc("2026-11-27T10:00:00Z");
        // Zonder echte herhaalde taken: nul voorstellen (nooit verzonnen).
        assert!(suggest_automations(&conn, &p, "Europe/Amsterdam", now_t).unwrap().is_empty());

        // Voeg 3 echte afgeronde verkooprapporten toe op maandagen om 09:00 Amsterdam (= 08:00 UTC).
        for (i, when) in ["2026-11-09T08:00:00Z", "2026-11-16T08:00:00Z", "2026-11-23T08:00:00Z"].iter().enumerate() {
            let w = werk::create(
                &conn,
                &p,
                &NewWork {
                    agent_id: "finance".into(),
                    title: format!("Wekelijks verkooprapport (week {})", 46 + i),
                    description: "Maak een kort overzicht van omzet en bestellingen.".into(),
                    required_outputs: String::new(),
                    acceptance_criteria: String::new(),
                    priority: 2,
                },
            )
            .unwrap();
            conn.execute("UPDATE work_items SET state = 'COMPLETED', created_at = ?1 WHERE id = ?2", params![when, w.id]).unwrap();
        }
        // Een eenmalige taak telt niet mee.
        let once = werk::create(
            &conn,
            &p,
            &NewWork {
                agent_id: "ceo".into(),
                title: "Eenmalige controle".into(),
                description: "Eenmalig.".into(),
                required_outputs: String::new(),
                acceptance_criteria: String::new(),
                priority: 2,
            },
        )
        .unwrap();
        conn.execute("UPDATE work_items SET state = 'COMPLETED', created_at = '2026-11-25T09:00:00Z' WHERE id = ?1", [once.id]).unwrap();

        let sugs = suggest_automations(&conn, &p, "Europe/Amsterdam", now_t).unwrap();
        assert_eq!(sugs.len(), 1, "{sugs:?}");
        assert_eq!(sugs[0].agent_id, "finance");
        assert_eq!(sugs[0].count, 3);
        assert_eq!(sugs[0].schedule.kind, "wekelijks");
        assert_eq!(sugs[0].schedule.time, "09:00");
        assert_eq!(sugs[0].schedule.days, vec![1]);
        assert!(sugs[0].reason.contains("3× afgerond"));

        // Noodstop actief → geen voorstellen.
        crate::store::set_emergency_stop(&p, true, "test").unwrap();
        assert!(suggest_automations(&conn, &p, "Europe/Amsterdam", now_t).unwrap().is_empty());
        crate::store::set_emergency_stop(&p, false, "test").unwrap();

        // Negeren verwijdert het voorstel blijvend.
        let key = sugs[0].key.clone();
        dismiss_suggestion(&p, &key).unwrap();
        assert!(suggest_automations(&conn, &p, "Europe/Amsterdam", now_t).unwrap().is_empty());

        // Bestaande automatisering met vergelijkbare naam wordt nooit opnieuw voorgesteld.
        let mut a = briefing("wekelijks", "09:00");
        a.agent_id = "ceo".into();
        a.title = "Dagstart controle".into();
        a.schedule.days = vec![1];
        create(&conn, &p, &a, None, now_t).unwrap();
        for when in ["2026-11-24T08:00:00Z", "2026-11-25T08:00:00Z"] {
            let w = werk::create(
                &conn,
                &p,
                &NewWork {
                    agent_id: "ceo".into(),
                    title: "Dagstart controle".into(),
                    description: "Controleer open taken.".into(),
                    required_outputs: String::new(),
                    acceptance_criteria: String::new(),
                    priority: 2,
                },
            )
            .unwrap();
            conn.execute("UPDATE work_items SET state = 'COMPLETED', created_at = ?1 WHERE id = ?2", params![when, w.id]).unwrap();
        }
        assert!(suggest_automations(&conn, &p, "Europe/Amsterdam", now_t).unwrap().is_empty());
    }

    // ---- B409: concepten als routine ----

    fn herinnering(app: &str, aan: &str) -> NewAutomation {
        NewAutomation {
            title: "Herinnering open facturen".into(),
            instruction: "Schrijf een vriendelijke herinneringsmail over openstaande facturen.".into(),
            concept: ConceptKeuze { soort: CONCEPT_MAIL.into(), aan: aan.into(), app: app.into() },
            ..briefing("werkdagen", "08:00")
        }
    }

    /// Automatisering starten en de werkstroom laten slagen met `result`; geeft de uitvoering terug.
    fn laat_slagen(conn: &Connection, p: &Paths, a: &Automation, result: &str) -> Run {
        assert_eq!(tick(conn, p, utc("2026-11-09T07:00:30Z")).unwrap(), 1);
        let run = runs(conn, a.id, 1).unwrap().remove(0);
        conn.execute("UPDATE work_items SET state = 'COMPLETED', result = ?2 WHERE id = ?1", params![run.work_id.unwrap(), result]).unwrap();
        tick(conn, p, utc("2026-11-09T07:05:00Z")).unwrap();
        runs(conn, a.id, 1).unwrap().remove(0)
    }

    fn concept_kaarten(conn: &Connection) -> Vec<(String, String, String)> {
        conn.prepare("SELECT title, status, agent_id FROM approvals WHERE title LIKE 'Concept van routine%' ORDER BY id")
            .unwrap()
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap()
    }

    #[test]
    fn b409_resultaat_wordt_mailconcept_bij_goedkeuringen_en_gaat_nooit_vanzelf_weg() {
        let (_d, p, conn) = setup();
        conn.execute("INSERT INTO app_accounts(app, account, detail, connected_at) VALUES('google', 'ik@bedrijf.nl', '', 'now')", []).unwrap();
        let a = create(&conn, &p, &herinnering("google", "klant@voorbeeld.nl"), None, utc("2026-11-09T06:00:00Z")).unwrap();
        assert_eq!(get(&conn, a.id).unwrap().concept, ConceptKeuze { soort: "mail".into(), aan: "klant@voorbeeld.nl".into(), app: "google".into() });
        let run = laat_slagen(&conn, &p, &a, "**Onderwerp:** Herinnering factuur 2026-014\n\nBeste klant,\n\nFactuur 2026-014 staat nog open.\n\nGroet");
        assert_eq!(run.state, "geslaagd");
        let actie = run.concept_action_id.expect("kaart klaargezet");
        assert!(actie > 0, "{}", run.concept_note);
        assert!(run.concept_note.contains("Klaargezet bij Goedkeuringen"), "{}", run.concept_note);
        // Eén kaart, namens de agent van de automatisering, die wacht op goedkeuring (ook niets uitgevoerd).
        let kaarten = concept_kaarten(&conn);
        assert_eq!(kaarten.len(), 1);
        assert_eq!(kaarten[0].0, "Concept van routine \"Herinnering open facturen\": mail aan klant@voorbeeld.nl");
        assert_eq!((kaarten[0].1.as_str(), kaarten[0].2.as_str()), ("wacht", "ceo"));
        let (status, payload): (String, String) =
            conn.query_row("SELECT status, payload FROM app_actions WHERE id = ?1", [actie], |r| Ok((r.get(0)?, r.get(1)?))).unwrap();
        assert_eq!(status, "wacht_op_goedkeuring");
        let payload: serde_json::Value = serde_json::from_str(&payload).unwrap();
        assert_eq!(payload["to"], "klant@voorbeeld.nl");
        assert_eq!(payload["subject"], "Herinnering factuur 2026-014", "onderwerpregel uit het resultaat");
        assert!(payload["body"].as_str().unwrap().starts_with("Beste klant,"));
        // De melding zegt dat het klaarstaat en dat er niets verstuurd is.
        let meldingen: Vec<_> = crate::notify::list(&conn, 50).unwrap().into_iter().filter(|n| n.text.contains("Herinnering open facturen")).collect();
        assert_eq!(meldingen.len(), 1);
        assert!(meldingen[0].text.contains("staat klaar bij Goedkeuringen") && meldingen[0].text.contains("nog niets verstuurd"), "{}", meldingen[0].text);
        // Nog een ronde: geen tweede kaart.
        tick(&conn, &p, utc("2026-11-09T07:10:00Z")).unwrap();
        assert_eq!(concept_kaarten(&conn).len(), 1);
    }

    #[test]
    fn b409_zonder_gekoppelde_mail_of_bij_pauze_geen_kaart_maar_een_eerlijke_reden() {
        let (_d, p, conn) = setup();
        let a = create(&conn, &p, &herinnering("microsoft", "klant@voorbeeld.nl"), None, utc("2026-11-09T06:00:00Z")).unwrap();
        let run = laat_slagen(&conn, &p, &a, "Beste klant, er staat nog een factuur open.");
        assert_eq!(run.state, "geslaagd");
        assert!(run.concept_note.contains("Outlook is niet gekoppeld"), "{}", run.concept_note);
        assert!(run.concept_note.contains("Taken"), "het resultaat staat nog bij Taken: {}", run.concept_note);
        assert!(concept_kaarten(&conn).is_empty());
        let melding = crate::notify::list(&conn, 50).unwrap().into_iter().find(|n| n.text.contains("Herinnering open facturen")).unwrap();
        assert!(melding.text.contains("niet klaargezet"), "{}", melding.text);

        // Pauzeknop voor routinewerk: ook met gekoppelde mail niets klaarzetten.
        let (_d2, p2, conn2) = setup();
        conn2.execute("INSERT INTO app_accounts(app, account, detail, connected_at) VALUES('google', 'ik@bedrijf.nl', '', 'now')", []).unwrap();
        crate::bedrijfsacties::set_paused(&conn2, &p2, true).unwrap();
        let a2 = create(&conn2, &p2, &herinnering("google", "klant@voorbeeld.nl"), None, utc("2026-11-09T06:00:00Z")).unwrap();
        let run2 = laat_slagen(&conn2, &p2, &a2, "Beste klant, er staat nog een factuur open.");
        assert!(run2.concept_note.contains("op pauze"), "{}", run2.concept_note);
        assert!(concept_kaarten(&conn2).is_empty());
    }

    #[test]
    fn b409_tekst_met_haken_wordt_niet_klaargezet_en_zonder_keuze_blijft_alles_als_voorheen() {
        let (_d, p, conn) = setup();
        conn.execute("INSERT INTO app_accounts(app, account, detail, connected_at) VALUES('google', 'ik@bedrijf.nl', '', 'now')", []).unwrap();
        let a = create(&conn, &p, &herinnering("google", "klant@voorbeeld.nl"), None, utc("2026-11-09T06:00:00Z")).unwrap();
        let run = laat_slagen(&conn, &p, &a, "Beste [naam], er staat nog een factuur open.");
        assert!(run.concept_note.contains("[haken]"), "{}", run.concept_note);
        assert!(concept_kaarten(&conn).is_empty());

        // Zonder conceptkeuze: geen kaart, de gewone melding.
        let (_d2, p2, conn2) = setup();
        conn2.execute("INSERT INTO app_accounts(app, account, detail, connected_at) VALUES('google', 'ik@bedrijf.nl', '', 'now')", []).unwrap();
        let b = create(&conn2, &p2, &briefing("werkdagen", "08:00"), None, utc("2026-11-09T06:00:00Z")).unwrap();
        let run2 = laat_slagen(&conn2, &p2, &b, "Gisteren 3 bestellingen.");
        assert_eq!((run2.concept_action_id, run2.concept_note.as_str()), (None, ""));
        assert!(concept_kaarten(&conn2).is_empty());
    }

    #[test]
    fn b409_conceptkeuze_wordt_gecontroleerd_en_kan_weer_uit() {
        let ok = herinnering("google", "klant@voorbeeld.nl");
        assert!(validate(&ok).is_ok());
        assert!(validate(&herinnering("whatsapp", "klant@voorbeeld.nl")).unwrap_err().contains("Gmail of Outlook"));
        assert!(validate(&herinnering("google", "geen-adres")).unwrap_err().contains("e-mailadres"));
        let raar = NewAutomation { concept: ConceptKeuze { soort: "sms".into(), ..ConceptKeuze::default() }, ..briefing("werkdagen", "08:00") };
        assert!(validate(&raar).is_err());
        let (_d, p, conn) = setup();
        let a = create(&conn, &p, &ok, None, utc("2026-11-09T06:00:00Z")).unwrap();
        let uit = update(&conn, &p, a.id, &NewAutomation { concept: ConceptKeuze::default(), ..ok }, utc("2026-11-09T06:00:00Z")).unwrap();
        assert_eq!(uit.concept, ConceptKeuze::default());
    }

    #[test]
    fn b498_chat_vraag_automatiseringen_herkenning() {
        assert!(vraagt_automatiseringen("Welke automatiseringen lopen er?"));
        assert!(vraagt_automatiseringen("Zijn er geblokkeerde automatiseringen?"));
        assert!(vraagt_automatiseringen("Toon mijn automatiseringen"));
        assert!(vraagt_automatiseringen("Staan mijn automatische routines aan?"));
        assert!(vraagt_automatiseringen("Show my automations"));
        assert!(vraagt_automatiseringen("Which automations are blocked?"));
        // Strikt uitsluiten: aanmaken, wijzigen, suggesties, zelf-gedaan-overzicht en uitleg.
        assert!(!vraagt_automatiseringen("Maak een automatisering die elke ochtend om 8 uur mijn bestellingen controleert"));
        assert!(!vraagt_automatiseringen("Welke taken kan ik automatiseren?"));
        assert!(!vraagt_automatiseringen("Pauzeer mijn automatisering"));
        assert!(!vraagt_automatiseringen("Wat deed je zelf vandaag?"));
        assert!(!vraagt_automatiseringen("Hoe werkt een automatisering?"));
    }
}
