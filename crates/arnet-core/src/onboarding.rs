//! Openingswizard (B100, teams fase D): taal, account, bedrijf, doelen, team, AI en starten.
//!
//! - De wizard bewaart na elke stap een **concept** (`onboarding.json` in de map van de workspace),
//!   zodat hij na een onderbreking verdergaat waar de gebruiker was. Geen sleutels of wachtwoorden in
//!   het concept: die gaan via de keyring (Instellingen of het accountscherm).
//! - **"Start mijn team"** (`finish`) is veilig te herhalen: elk gekozen teamlid heeft een vaste
//!   plek (`slot`); wat al gemaakt is, wordt niet opnieuw gemaakt, ook niet na een fout halverwege
//!   of een dubbele klik. Automatiseringen krijgen een vaste sleutel bij de planner.
//! - Een **nieuwe** gebruiker krijgt alleen zijn gekozen team (plus de CEO, die ARIA haar
//!   AI-instellingen levert); de overige meegeleverde agents worden weer template. Een
//!   **bestaande** gebruiker ("Mijn team personaliseren") verliest niets: er komt alleen bij.
//! - Voorstellen voor het team komen uit vaste regels (werkt zonder AI-model); niets wordt
//!   aangezet omdat het als voorstel verschijnt.

use crate::{agentconfig, agents};
use crate::planner;
use crate::store::{append_log, load_settings, now, read_json, save_settings, write_json, Paths};
use crate::team::{self, Profile};
use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::sync::Mutex;

/// Aantal stappen: taal, account, bedrijf, doelen, team, AI, controleren.
pub const STEPS: u8 = 7;
/// Wat de gebruiker wil bereiken (meerdere tegelijk).
pub const GOALS: [&str; 8] = ["verkopen", "klanten", "marketing", "content", "administratie", "software", "onderzoek", "planning"];
pub const ROUTES: [&str; 3] = ["voorstel", "startteam", "zelf"];
pub const AI_CHOICES: [&str; 4] = ["", "lokaal", "aanbieder", "later"];
/// De coördinator: blijft altijd in het team (ARIA gebruikt zijn AI-instellingen).
pub const COORDINATOR: &str = "ceo";

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Slot {
    /// Vaste plek in het concept ("s1", "s2" …); bepaalt of een agent al is gemaakt.
    pub slot: String,
    pub template_id: String,
    pub profile: Profile,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Draft {
    /// 0 = taal … 6 = controleren.
    pub step: u8,
    pub company: String,
    pub about: String,
    pub aim: String,
    /// "alleen", "samen" of "".
    pub works: String,
    pub time_sinks: String,
    pub kinds: Vec<String>,
    pub goals: Vec<String>,
    pub route: String,
    pub preset: String,
    pub team: Vec<Slot>,
    pub ai: String,
    /// Gekozen automatiseringen (ID's uit `automation_suggestions`).
    pub automations: Vec<String>,
    /// Vaste sleutel van deze wizardronde (tegen dubbel aanmaken).
    pub key: String,
    /// Werkwijze van het team (B113): "" = niets wijzigen, "voorzichtig" (autonomie 1: alles eerst
    /// voorleggen), "gewoon" (2: lezen en concepten zelf, versturen na goedkeuring) of "zelfstandig"
    /// (3). Nooit 4 (zelf delegeren) via de wizard: dat zet de gebruiker bewust per agent aan.
    pub work_mode: String,
    /// Bij geld altijd eerst vragen: automatische limiet 0 voor het hele team. None = niets wijzigen.
    pub money_ask: Option<bool>,
    /// Meldingen: "" = niets wijzigen, "alles", "belangrijk" (goedkeuringen en budget) of "geen".
    pub notify: String,
    /// Stille uren (van, tot; lokale tijd, 0–23). None = niets wijzigen.
    pub quiet: Option<[u8; 2]>,
}

pub const WORK_MODES: [(&str, u8); 3] = [("voorzichtig", 1), ("gewoon", 2), ("zelfstandig", 3)];
const NOTIFY_CHOICES: [&str; 4] = ["", "alles", "belangrijk", "geen"];

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
struct Applied {
    key: String,
    /// slot → agent-ID
    agents: BTreeMap<String, String>,
    finished_at: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq)]
#[serde(default)]
struct File {
    draft: Draft,
    applied: Applied,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct State {
    pub draft: Draft,
    /// Deze wizardronde is afgerond (er is een team gestart).
    pub finished: bool,
    pub finished_at: String,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Suggestion {
    pub template_id: String,
    /// Waarom deze agent (gewone taal, Nederlands; de app vertaalt via `template_id`).
    pub why: String,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Preset {
    pub id: String,
    pub templates: Vec<String>,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct AutomationIdea {
    pub id: String,
    pub title: String,
    pub instruction: String,
    /// Template van de verantwoordelijke agent.
    pub template_id: String,
    pub schedule: planner::Schedule,
    /// Wat er nodig is (koppelingen of gegevens), in gewone taal.
    pub needs: String,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Finished {
    pub agents: Vec<agents::Agent>,
    pub automations: Vec<planner::Automation>,
    /// Wat nog ingesteld moet worden (koppelingen), in gewone taal.
    pub missing: Vec<String>,
    /// Meegeleverde agents die niet gekozen zijn en daarom weer template werden.
    pub set_aside: Vec<String>,
}

fn file_path(paths: &Paths) -> std::path::PathBuf {
    paths.config_dir.join("onboarding.json")
}

fn read(paths: &Paths) -> File {
    read_json::<File>(&file_path(paths)).unwrap_or_default()
}

pub fn load(paths: &Paths) -> State {
    let f = read(paths);
    let finished = !f.applied.finished_at.is_empty() && f.applied.key == f.draft.key;
    State { draft: f.draft, finished, finished_at: f.applied.finished_at }
}

fn plain(s: &str, max: usize) -> bool {
    s.chars().count() <= max && !s.chars().any(|c| c.is_control() && c != '\n')
}

pub fn validate(d: &Draft) -> Result<(), String> {
    if d.step >= STEPS {
        return Err("Onbekende stap".into());
    }
    if !plain(&d.company, 60) || d.company.contains('\n') {
        return Err("De naam van je bedrijf of project is hooguit 60 tekens".into());
    }
    for (text, max) in [(&d.about, 1000), (&d.aim, 1000), (&d.time_sinks, 1000)] {
        if !plain(text, max) {
            return Err(format!("Een antwoord is hooguit {max} tekens"));
        }
    }
    if !["", "alleen", "samen"].contains(&d.works.as_str()) {
        return Err("Kies alleen of samen".into());
    }
    if let Some(k) = d.kinds.iter().find(|k| !crate::werkruimte::KINDS.contains(&k.as_str())) {
        return Err(format!("Onbekende soort: {k}"));
    }
    if let Some(g) = d.goals.iter().find(|g| !GOALS.contains(&g.as_str())) {
        return Err(format!("Onbekend doel: {g}"));
    }
    if !d.route.is_empty() && !ROUTES.contains(&d.route.as_str()) {
        return Err("Onbekende route".into());
    }
    if !AI_CHOICES.contains(&d.ai.as_str()) {
        return Err("Kies lokaal, een aanbieder of later".into());
    }
    if d.team.len() > team::MAX_TEAM {
        return Err(format!("Een team heeft hooguit {} agents", team::MAX_TEAM));
    }
    let mut slots = std::collections::HashSet::new();
    for s in &d.team {
        if s.slot.is_empty() || s.slot.len() > 20 || !s.slot.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') || !slots.insert(&s.slot) {
            return Err("Ongeldige plek in het team".into());
        }
        if s.template_id.is_empty() || s.template_id.len() > 40 {
            return Err("Kies een rol voor elk teamlid".into());
        }
        team::validate(&s.profile)?;
    }
    if d.automations.len() > 10 || !plain(&d.key, 80) || !plain(&d.preset, 40) {
        return Err("Ongeldig concept".into());
    }
    if !d.work_mode.is_empty() && !WORK_MODES.iter().any(|(m, _)| *m == d.work_mode) {
        return Err("Kies voorzichtig, gewoon of zelfstandig".into());
    }
    if !NOTIFY_CHOICES.contains(&d.notify.as_str()) {
        return Err("Kies alle meldingen, alleen belangrijke of geen".into());
    }
    if d.quiet.is_some_and(|[a, b]| a > 23 || b > 23) {
        return Err("Stille uren zijn tussen 0 en 23 uur".into());
    }
    Ok(())
}

/// Concept bewaren (na elke stap). Krijgt een vaste sleutel als die er nog niet is.
pub fn save_draft(paths: &Paths, draft: &Draft) -> Result<State, String> {
    validate(draft)?;
    let mut f = read(paths);
    let mut d = draft.clone();
    if d.key.is_empty() {
        d.key = if f.draft.key.is_empty() || f.applied.key == f.draft.key && !f.applied.finished_at.is_empty() {
            crate::youtube::random_token(24)
        } else {
            f.draft.key.clone()
        };
    }
    f.draft = d;
    write_json(&file_path(paths), &f)?;
    Ok(load(paths))
}

/// Vaste startteams (werken zonder AI).
pub fn presets() -> Vec<Preset> {
    let p = |id: &str, t: &[&str]| Preset { id: id.into(), templates: t.iter().map(|s| s.to_string()).collect() };
    vec![
        p("webshop", &["shopify", "marketing", "klantenservice", "facturatie", "finance"]),
        p("marketing", &["marketing", "creative", "video"]),
        p("creators", &["video", "creative", "stream", "marketing"]),
        p("developer", &["eng_lead", "eng_frontend", "eng_backend", "eng_qa"]),
        p("klein", &["assistent", "marketing", "klantenservice"]),
    ]
}

/// Een passend team uit bedrijfssoort en doelen (vaste regels, geen AI nodig).
pub fn suggest(kinds: &[String], goals: &[String]) -> Vec<Suggestion> {
    let has = |list: &[String], x: &str| list.iter().any(|v| v == x);
    let mut out: Vec<Suggestion> = Vec::new();
    let mut add = |id: &str, why: &str| {
        if !out.iter().any(|s| s.template_id == id) {
            out.push(Suggestion { template_id: id.into(), why: why.into() });
        }
    };
    if has(kinds, "webshop") || has(goals, "verkopen") {
        add("shopify", "Houdt je bestellingen, producten en voorraad bij");
    }
    if has(goals, "klanten") || has(kinds, "webshop") || has(kinds, "dienstverlening") {
        add("klantenservice", "Bereidt antwoorden op klantvragen voor");
    }
    if has(goals, "marketing") || has(kinds, "marketing") || has(kinds, "webshop") {
        add("marketing", "Advertenties, social media en SEO");
    }
    if has(goals, "content") || has(kinds, "content") {
        add("creative", "Maakt beelden en storyboards");
        add("video", "Knipt video's en maakt ondertitels");
    }
    if has(goals, "administratie") || has(kinds, "dienstverlening") || has(kinds, "webshop") {
        add("facturatie", "Facturen en herinneringen");
        add("finance", "Cashflow en winst in één overzicht");
    }
    if has(goals, "software") || has(kinds, "software") {
        add("eng_lead", "Verdeelt softwarewerk en bewaakt de samenhang");
        add("eng_frontend", "Schermen en gebruiksgemak");
        add("eng_backend", "Servers en bedrijfslogica");
        add("eng_qa", "Tests en kwaliteit");
    }
    if has(goals, "onderzoek") || has(kinds, "onderzoek") {
        add("assistent", "Zoekt informatie op en vat samen");
    }
    let none_yet = !(has(kinds, "webshop") || has(goals, "verkopen") || has(goals, "klanten") || has(kinds, "dienstverlening") || has(goals, "marketing") || has(kinds, "marketing") || has(goals, "content") || has(kinds, "content") || has(goals, "administratie") || has(goals, "software") || has(kinds, "software") || has(goals, "onderzoek") || has(kinds, "onderzoek"));
    if has(goals, "planning") || has(kinds, "persoonlijk") || none_yet {
        add("assistent", "Dagelijkse briefing en planning");
    }
    out
}

/// Voorstellen voor terugkerende taken, alleen voor agents in het gekozen team.
pub fn automation_suggestions(templates: &[String]) -> Vec<AutomationIdea> {
    let has = |t: &str| templates.iter().any(|x| x == t);
    let at = |kind: &str, time: &str, days: Vec<u8>| planner::Schedule { kind: kind.into(), time: time.into(), days, ..planner::Schedule::default() };
    let mut out = Vec::new();
    let brief = if has("assistent") { "assistent" } else { COORDINATOR };
    out.push(AutomationIdea {
        id: "dagbriefing".into(),
        title: "Dagelijkse bedrijfsbriefing".into(),
        instruction: "Maak een korte briefing van vandaag: wat er openstaat, wat er wacht op goedkeuring en wat opvalt.".into(),
        template_id: brief.into(),
        schedule: at("werkdagen", "08:00", Vec::new()),
        needs: "Alleen gegevens uit ARNET".into(),
    });
    if has("finance") || has("shopify") {
        out.push(AutomationIdea {
            id: "verkoopanalyse".into(),
            title: "Wekelijkse verkoopanalyse".into(),
            instruction: "Vat de verkoop van de afgelopen week samen en vergelijk met de week ervoor, alleen met echte cijfers.".into(),
            template_id: if has("finance") { "finance" } else { "shopify" }.into(),
            schedule: at("wekelijks", "09:00", vec![1]),
            needs: "Shopify gekoppeld (alleen lezen)".into(),
        });
    }
    if has("klantenservice") {
        out.push(AutomationIdea {
            id: "klantmail".into(),
            title: "Klantmailconcepten voorbereiden".into(),
            instruction: "Bereid concepten voor op nieuwe klantvragen. Niets versturen zonder goedkeuring.".into(),
            template_id: "klantenservice".into(),
            schedule: at("werkdagen", "09:30", Vec::new()),
            needs: "Gmail, Outlook of e-mail gekoppeld".into(),
        });
    }
    if has("marketing") {
        out.push(AutomationIdea {
            id: "contentplanning".into(),
            title: "Contentplanning voor de week".into(),
            instruction: "Stel posts voor de komende week voor in de contentkalender. Plaatsen alleen na goedkeuring.".into(),
            template_id: "marketing".into(),
            schedule: at("wekelijks", "10:00", vec![1]),
            needs: "Instagram/Facebook alleen nodig om te plaatsen".into(),
        });
    }
    if has("eng_lead") {
        out.push(AutomationIdea {
            id: "projectvoortgang".into(),
            title: "Projectvoortgang samenvatten".into(),
            instruction: "Vat de voortgang van de lopende projecten samen: wat is af, wat loopt vast.".into(),
            template_id: "eng_lead".into(),
            schedule: at("wekelijks", "16:00", vec![5]),
            needs: "Alleen gegevens uit ARNET".into(),
        });
    }
    out
}

fn missing_connections(settings: &crate::store::Settings, templates: &[String]) -> Vec<String> {
    let has = |t: &str| templates.iter().any(|x| x == t);
    let mut out = Vec::new();
    if (has("shopify") || has("finance")) && settings.shopify_shop.trim().is_empty() {
        out.push("Shopify: nog niet gekoppeld (Apps → Koppelingen)".to_string());
    }
    if (has("klantenservice") || has("facturatie")) && settings.smtp_host.trim().is_empty() {
        out.push("E-mail: nog niet ingesteld; mails worden pas verstuurd als dit klaar is (en na goedkeuring)".to_string());
    }
    out
}

static FINISHING: Mutex<()> = Mutex::new(());

fn workspace_id(paths: &Paths) -> String {
    match paths.config_dir.parent() {
        Some(parent) if parent.file_name().is_some_and(|n| n == "werkruimtes") => {
            paths.config_dir.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_else(|| crate::werkruimte::DEFAULT.into())
        }
        _ => crate::werkruimte::DEFAULT.into(),
    }
}

/// "Start mijn team": maakt het team en de gekozen automatiseringen aan, zonder duplicaten.
/// `timezone` = de tijdzone van de gebruiker (IANA) voor de automatiseringen.
pub fn finish(conn: &Connection, paths: &Paths, draft: &Draft, timezone: &str, at: chrono::DateTime<chrono::Utc>) -> Result<Finished, String> {
    let _guard = FINISHING.lock().unwrap_or_else(|e| e.into_inner());
    validate(draft)?;
    if draft.key.is_empty() {
        return Err("Bewaar eerst het concept".into());
    }
    if draft.team.is_empty() {
        return Err("Kies minstens één agent voor je team (ARIA coördineert ze)".into());
    }
    let templates = team::templates(conn)?;
    if let Some(s) = draft.team.iter().find(|s| !templates.iter().any(|t| t.id == s.template_id)) {
        return Err(format!("Onbekende rol: {}", s.template_id));
    }
    let mut settings = load_settings(paths)?;
    let fresh = !settings.welcome_done;

    let mut f = read(paths);
    if f.applied.key != draft.key {
        f.applied = Applied { key: draft.key.clone(), ..Applied::default() };
    }
    f.draft = draft.clone();

    // Workspace: naam en soort.
    if !draft.company.trim().is_empty() {
        crate::werkruimte::update_details(paths, &workspace_id(paths), draft.company.trim(), &draft.kinds)?;
    }

    let mut team_ids = Vec::new();
    for s in &draft.team {
        let existing = f.applied.agents.get(&s.slot).and_then(|id| agents::get(conn, id).ok()).filter(|a| a.status != "sjabloon");
        let agent = match existing {
            Some(a) => team::update_profile(conn, paths, &a.id, &s.profile)?,
            None => {
                let claimed: Vec<&String> = f.applied.agents.values().collect();
                let bundled = agents::get(conn, &s.template_id)?;
                if fresh && bundled.status == "actief" && !claimed.contains(&&bundled.id) {
                    team::update_profile(conn, paths, &bundled.id, &s.profile)?
                } else {
                    team::add(conn, paths, &s.template_id, &s.profile)?
                }
            }
        };
        f.applied.agents.insert(s.slot.clone(), agent.id.clone());
        // Na elk teamlid bewaren: een fout halverwege maakt bij opnieuw proberen niets dubbel.
        write_json(&file_path(paths), &f)?;
        team_ids.push(agent.id);
    }

    // Nieuwe gebruiker: alleen het gekozen team (plus de coördinator); de rest weer template.
    let mut set_aside = Vec::new();
    if fresh {
        for a in agents::list(conn)? {
            if a.personal || a.id == COORDINATOR || team_ids.contains(&a.id) {
                continue;
            }
            let (t, w) = team::open_work(conn, &a.id)?;
            if t + w == 0 && team::to_template(conn, &a.id).is_ok() {
                set_aside.push(a.name.clone());
            }
        }
        if !set_aside.is_empty() {
            append_log(paths, "gebruiker", "Niet gekozen agents weer template", &set_aside.join(", "))?;
        }
    }

    // Werkwijze en geld (B113): alleen wat de gebruiker in de wizard koos, voor het gekozen team.
    if let Some((mode, level)) = WORK_MODES.iter().find(|(m, _)| *m == draft.work_mode) {
        for id in &team_ids {
            let mut cfg = agentconfig::get(conn, id)?.config;
            if cfg.autonomy != *level {
                cfg.autonomy = *level;
                agentconfig::save(conn, paths, id, &cfg, agentconfig::USER, &format!("wizard: werkwijze {mode}"))?;
            }
        }
    }
    if draft.money_ask == Some(true) {
        for id in &team_ids {
            let a = agents::get(conn, id)?;
            if a.auto_limit_cents != 0 {
                agents::set_limits(conn, paths, id, 0, a.hard_limit_cents)?;
            }
        }
    }

    // Automatiseringen (alleen wat de gebruiker koos; vaste sleutel tegen dubbel aanmaken).
    let chosen_templates: Vec<String> = draft.team.iter().map(|s| s.template_id.clone()).collect();
    let mut automations = Vec::new();
    for idea in automation_suggestions(&chosen_templates).into_iter().filter(|i| draft.automations.contains(&i.id)) {
        let agent_id = draft
            .team
            .iter()
            .find(|s| s.template_id == idea.template_id)
            .and_then(|s| f.applied.agents.get(&s.slot).cloned())
            .unwrap_or_else(|| COORDINATOR.to_string());
        let n = planner::NewAutomation {
            title: idea.title.clone(),
            instruction: idea.instruction.clone(),
            agent_id,
            schedule: idea.schedule.clone(),
            timezone: if timezone.is_empty() { planner::local_timezone() } else { timezone.to_string() },
            catch_up: "een_keer".into(),
            max_cost_cents: Some(0),
            concept: Default::default(),
        };
        automations.push(planner::create(conn, paths, &n, Some(&format!("onboarding:{}:{}", draft.key, idea.id)), at)?);
    }

    if (fresh || settings.company_name.trim().is_empty()) && !draft.company.trim().is_empty() {
        settings.company_name = draft.company.trim().to_string();
    }
    // Meldingen (B113): goedkeuringen blijven altijd zichtbaar in de app, ook bij "geen".
    match draft.notify.as_str() {
        "alles" => {
            settings.notify_desktop = true;
            settings.notify_approvals = true;
            settings.notify_budget = true;
            settings.notify_sales = true;
            settings.notify_stock = true;
            settings.notify_briefing = true;
        }
        "belangrijk" => {
            settings.notify_desktop = true;
            settings.notify_approvals = true;
            settings.notify_budget = true;
            settings.notify_sales = false;
            settings.notify_stock = false;
            settings.notify_briefing = false;
        }
        "geen" => settings.notify_desktop = false,
        _ => {}
    }
    if let Some([from, until]) = draft.quiet {
        settings.quiet_from = from;
        settings.quiet_until = until;
    }
    let before = load_settings(paths)?;
    if !settings.welcome_done || settings != before {
        settings.welcome_done = true;
        save_settings(paths, &settings)?;
    }
    if !draft.work_mode.is_empty() || draft.money_ask.is_some() || !draft.notify.is_empty() || draft.quiet.is_some() {
        append_log(paths, "gebruiker", "Werkwijze ingesteld via de wizard", &format!(
            "werkwijze {}, geld {}, meldingen {}, stille uren {}",
            if draft.work_mode.is_empty() { "ongewijzigd" } else { &draft.work_mode },
            match draft.money_ask { Some(true) => "altijd vragen", Some(false) => "ongewijzigd (eigen limieten)", None => "ongewijzigd" },
            if draft.notify.is_empty() { "ongewijzigd" } else { &draft.notify },
            draft.quiet.map(|[a, b]| format!("{a}:00–{b}:00")).unwrap_or_else(|| "ongewijzigd".into()),
        ))?;
    }
    if f.applied.finished_at.is_empty() {
        f.applied.finished_at = now();
        append_log(paths, "gebruiker", "Team gestart via de wizard", &format!("{} agents, {} automatiseringen", team_ids.len(), automations.len()))?;
    }
    write_json(&file_path(paths), &f)?;
    let mut agents_out = Vec::new();
    for id in &team_ids {
        agents_out.push(agents::get(conn, id)?);
    }
    Ok(Finished { agents: agents_out, automations, missing: missing_connections(&settings, &chosen_templates), set_aside })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn setup() -> (tempfile::TempDir, Paths, Connection) {
        let d = tempfile::tempdir().unwrap();
        let p = Paths { config_dir: d.path().join("c"), data_dir: d.path().join("d") };
        let conn = crate::db::open(&p).unwrap();
        (d, p, conn)
    }

    fn slot(n: &str, t: &str, name: &str) -> Slot {
        Slot { slot: n.into(), template_id: t.into(), profile: Profile { name: name.into(), ..Profile::default() } }
    }

    fn draft() -> Draft {
        Draft {
            step: 6,
            company: "Groene Tanden".into(),
            kinds: vec!["webshop".into()],
            goals: vec!["verkopen".into(), "marketing".into()],
            route: "zelf".into(),
            team: vec![slot("s1", "marketing", "Mila"), slot("s2", "marketing", "Sam"), slot("s3", "klantenservice", "Kim")],
            automations: vec!["dagbriefing".into(), "contentplanning".into()],
            ..Draft::default()
        }
    }

    fn at() -> chrono::DateTime<chrono::Utc> {
        "2026-11-06T10:00:00Z".parse().unwrap()
    }

    #[test]
    fn concept_wordt_hervat_en_krijgt_een_vaste_sleutel() {
        let (_d, p, _c) = setup();
        assert_eq!(load(&p).draft, Draft::default());
        let s = save_draft(&p, &Draft { step: 2, company: "Groene".into(), ..Draft::default() }).unwrap();
        assert!(!s.draft.key.is_empty() && !s.finished);
        let key = s.draft.key.clone();
        let again = save_draft(&p, &Draft { step: 3, company: "Groene Tanden".into(), ..Draft::default() }).unwrap();
        assert_eq!((again.draft.step, again.draft.key.as_str()), (3, key.as_str()), "zelfde ronde, zelfde sleutel");
        assert_eq!(load(&p).draft.company, "Groene Tanden", "na een herstart weer terug");
        assert!(save_draft(&p, &Draft { step: 9, ..Draft::default() }).is_err());
        assert!(save_draft(&p, &Draft { goals: vec!["hacken".into()], ..Draft::default() }).is_err());
    }

    #[test]
    fn start_maakt_team_zonder_duplicaten_ook_bij_herhalen() {
        let (_d, p, conn) = setup();
        let d = save_draft(&p, &draft()).unwrap().draft;
        let a = finish(&conn, &p, &d, "Europe/Amsterdam", at()).unwrap();
        assert_eq!(a.agents.len(), 3);
        assert_eq!(a.agents[0].id, "marketing", "eerste marketeer = de meegeleverde agent");
        assert!(a.agents[1].personal && a.agents[1].template_id == "marketing", "tweede marketeer = eigen agent");
        assert_eq!(a.automations.len(), 2);
        // Alleen het gekozen team plus de coördinator is actief.
        let active: Vec<String> = agents::list(&conn).unwrap().into_iter().filter(|x| x.status == "actief").map(|x| x.id).collect();
        assert_eq!(active.len(), 4, "{active:?}");
        assert!(active.contains(&COORDINATOR.to_string()));
        assert!(!a.set_aside.is_empty());
        let n_agents = conn.query_row("SELECT COUNT(*) FROM agents", [], |r| r.get::<_, i64>(0)).unwrap();
        // Nog eens (dubbele klik, of hervatten na een netwerkfout): niets dubbel.
        let b = finish(&conn, &p, &d, "Europe/Amsterdam", at()).unwrap();
        assert_eq!(b.agents.iter().map(|x| &x.id).collect::<Vec<_>>(), a.agents.iter().map(|x| &x.id).collect::<Vec<_>>());
        assert_eq!(conn.query_row("SELECT COUNT(*) FROM agents", [], |r| r.get::<_, i64>(0)).unwrap(), n_agents);
        assert_eq!(planner::list(&conn).unwrap().len(), 2);
        assert!(load(&p).finished && load_settings(&p).unwrap().welcome_done);
        // Na de wizard deelt de CEO-agent geen voorbeeldwerk meer uit (UX-007); ervoor nog wel.
        assert!(!crate::runtime::demo_work_allowed(true, true, load(&p).finished));
        // Wizard overgeslagen: voorbeeldwerk mag. Wizard nog open, of demo-modus uit: niet.
        assert!(crate::runtime::demo_work_allowed(true, true, false));
        assert!(!crate::runtime::demo_work_allowed(true, false, false) && !crate::runtime::demo_work_allowed(false, true, false));
        assert_eq!(load_settings(&p).unwrap().company_name, "Groene Tanden");
        assert_eq!(crate::werkruimte::list(&p)[0].name, "Groene Tanden");
    }

    #[test]
    fn fout_halverwege_maakt_bij_opnieuw_niets_dubbel() {
        let (_d, p, conn) = setup();
        let mut d = draft();
        d.team.push(slot("s4", "bestaat-niet", "X"));
        let d = save_draft(&p, &d).unwrap().draft;
        assert!(finish(&conn, &p, &d, "", at()).unwrap_err().contains("Onbekende rol"));
        let mut ok = d.clone();
        ok.team.pop();
        let r = finish(&conn, &p, &ok, "", at()).unwrap();
        assert_eq!(r.agents.len(), 3);
        // Simuleer: eerste twee gemaakt, toen een fout (bijv. budget vol); daarna opnieuw.
        let (_d2, p2, conn2) = setup();
        let d2 = save_draft(&p2, &draft()).unwrap().draft;
        let mut partial = d2.clone();
        partial.team.truncate(2);
        partial.automations.clear();
        finish(&conn2, &p2, &partial, "", at()).unwrap();
        let before = conn2.query_row("SELECT COUNT(*) FROM agents WHERE personal = 1", [], |r| r.get::<_, i64>(0)).unwrap();
        finish(&conn2, &p2, &d2, "", at()).unwrap();
        let after = conn2.query_row("SELECT COUNT(*) FROM agents WHERE personal = 1", [], |r| r.get::<_, i64>(0)).unwrap();
        assert_eq!(before, after, "Sam (s2) is niet opnieuw gemaakt");
    }

    #[test]
    fn bestaande_gebruiker_verliest_niets() {
        let (_d, p, conn) = setup();
        let mut s = load_settings(&p).unwrap();
        s.welcome_done = true;
        s.company_name = "Bestaand BV".into();
        save_settings(&p, &s).unwrap();
        let before = agents::list(&conn).unwrap().len();
        crate::tasks::create(&conn, "finance", "Lopende taak", "", false).unwrap();
        let d = save_draft(&p, &Draft { team: vec![slot("s1", "marketing", "Tweede marketeer")], ..draft() }).unwrap().draft;
        let r = finish(&conn, &p, &d, "", at()).unwrap();
        assert!(r.set_aside.is_empty());
        assert_eq!(agents::list(&conn).unwrap().len(), before + 1, "alleen erbij");
        assert!(r.agents[0].personal, "bestaande marketing-agent blijft wie hij was");
        assert_eq!(load_settings(&p).unwrap().company_name, "Bestaand BV");
    }

    #[test]
    fn voorstellen_werken_zonder_ai() {
        let s = suggest(&["webshop".to_string()], &[]);
        let ids: Vec<&str> = s.iter().map(|x| x.template_id.as_str()).collect();
        assert!(ids.contains(&"shopify") && ids.contains(&"klantenservice") && ids.contains(&"marketing"));
        assert_eq!(suggest(&[], &[])[0].template_id, "assistent", "altijd een bruikbaar begin");
        let dev = suggest(&[], &["software".to_string()]);
        assert!(dev.iter().any(|x| x.template_id == "eng_lead"));
        assert!(presets().iter().all(|p| !p.templates.is_empty()));
        let ideas = automation_suggestions(&["klantenservice".to_string()]);
        assert!(ideas.iter().any(|i| i.id == "klantmail") && !ideas.iter().any(|i| i.id == "contentplanning"));
    }

    #[test]
    fn werkwijze_geld_en_meldingen_uit_de_wizard() {
        let (_d, p, conn) = setup();
        let mut d = draft();
        d.key = "k-regels".into();
        d.work_mode = "voorzichtig".into();
        d.money_ask = Some(true);
        d.notify = "belangrijk".into();
        d.quiet = Some([22, 7]);
        let done = finish(&conn, &p, &d, "Europe/Amsterdam", chrono::Utc::now()).unwrap();
        for a in &done.agents {
            assert_eq!(agentconfig::get(&conn, &a.id).unwrap().config.autonomy, 1, "{}", a.id);
            assert_eq!(agents::get(&conn, &a.id).unwrap().auto_limit_cents, 0, "{}", a.id);
        }
        let s = load_settings(&p).unwrap();
        assert!(s.notify_desktop && s.notify_approvals && s.notify_budget && !s.notify_sales && !s.notify_briefing);
        assert_eq!((s.quiet_from, s.quiet_until), (22, 7));
        assert!(crate::store::read_log(&p, 30).unwrap().iter().any(|l| l.action == "Werkwijze ingesteld via de wizard" && l.detail.contains("voorzichtig")));
        // Nooit autonomie 4 via de wizard; onbekende keuzes worden geweigerd.
        for bad in [
            Draft { work_mode: "alles-zelf".into(), ..d.clone() },
            Draft { notify: "soms".into(), ..d.clone() },
            Draft { quiet: Some([24, 7]), ..d.clone() },
        ] {
            assert!(validate(&bad).is_err(), "{bad:?}");
        }
        assert!(WORK_MODES.iter().all(|(_, n)| *n < 4));
    }

    #[test]
    fn zonder_keuzes_blijft_alles_zoals_het_was() {
        let (_d, p, conn) = setup();
        let before = load_settings(&p).unwrap();
        let mut d = draft();
        d.key = "k-leeg".into();
        let limits: Vec<(String, i64, u8)> = d.team.iter().map(|s| {
            let a = agents::get(&conn, &s.template_id).unwrap();
            (a.id.clone(), a.auto_limit_cents, agentconfig::get(&conn, &a.id).unwrap().config.autonomy)
        }).collect();
        let done = finish(&conn, &p, &d, "Europe/Amsterdam", chrono::Utc::now()).unwrap();
        let s = load_settings(&p).unwrap();
        assert_eq!((s.notify_desktop, s.notify_sales, s.quiet_from), (before.notify_desktop, before.notify_sales, before.quiet_from));
        let (_, auto, autonomy) = &limits[0];
        let first = &done.agents[0];
        assert_eq!(agentconfig::get(&conn, &first.id).unwrap().config.autonomy, *autonomy);
        assert_eq!(agents::get(&conn, &first.id).unwrap().auto_limit_cents, *auto);
        assert!(!crate::store::read_log(&p, 30).unwrap().iter().any(|l| l.action == "Werkwijze ingesteld via de wizard"));
    }
}
