//! Ontwikkelactiviteit (ARIA Autonome ontwikkelaar, fase 9, B172): wat de agents **echt** aan
//! ontwikkelwerk doen, voor de rechterbalk (tabblad Team) van het Command Center.
//!
//! Alleen lezen, alleen echte gegevens: de stappen die de takenmotor al bewaart (`work_steps`), de
//! werkkopieën en `gh-`-downloads op schijf, en het vaardighedenregister. Niets wordt bedacht of
//! nagebootst; is er niets, dan zijn de lijsten leeg. Uitkomsten worden ingekort en tekst die op een
//! sleutel lijkt wordt niet getoond.

use crate::geheugen::looks_secret;
use crate::store::Paths;
use rusqlite::Connection;
use serde::Serialize;
use serde_json::Value;
use std::path::Path;

const MAX_STEPS: i64 = 40;

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct DevStap {
    pub item_id: i64,
    pub titel: String,
    pub agent: String,
    pub tool: String,
    /// onderzoek, repository, download, analyse, wijziging, voorstel, test, vaardigheid, akkoord, fout
    pub soort: String,
    /// Waar het over gaat (repository, project en pad, zoekwoorden of naam).
    pub wat: String,
    pub ok: bool,
    /// Een geslaagde stap direct na een mislukte poging met hetzelfde gereedschap (zelfde opdracht).
    pub herstel: bool,
    pub uitkomst: String,
    pub at: String,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct DevTaak {
    pub id: i64,
    pub titel: String,
    pub agent: String,
    pub state: String,
    pub laatste: String,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Download {
    pub project: String,
    pub repo: String,
    pub licentie: String,
    pub opgehaald: String,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct VaardigheidKort {
    pub naam: String,
    pub versie: i64,
    pub status: String,
    pub uitslag: String,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Overzicht {
    pub stappen: Vec<DevStap>,
    pub actief: Vec<DevTaak>,
    pub werkkopieen: Vec<String>,
    pub downloads: Vec<Download>,
    pub vaardigheden: Vec<VaardigheidKort>,
    pub wacht_op_akkoord: usize,
    /// Downloads die nu lopen, met voortgang (B182).
    pub downloads_bezig: Vec<crate::broncode::Bezig>,
}

/// Map met de voortgangsbestanden van lopende downloads.
pub fn bezig_dir(paths: &Paths) -> std::path::PathBuf {
    paths.data_dir.join("downloads-bezig")
}

/// Is dit ontwikkelgereedschap?
pub fn is_dev(tool: &str) -> bool {
    ["github.", "kopie.", "code.", "vaardigheid.", "project.", "arnet."].iter().any(|p| tool.starts_with(p)) || tool == "web.zoeken"
}

/// Soort stap voor het overzicht.
pub fn soort(kind: &str, tool: &str, ok: bool) -> &'static str {
    if kind == "goedkeuring" {
        return "akkoord";
    }
    if !ok {
        return "fout";
    }
    match tool {
        "github.zoeken" | "web.zoeken" | "vaardigheid.zoeken" => "onderzoek",
        "github.downloaden" => "download",
        "kopie.maken" | "kopie.vervangen" | "kopie.schrijven" | "arnet.wijzigen" | "arnet.terugzetten" => "wijziging",
        "kopie.verschil" | "kopie.voorstel" | "project.voorstel" | "arnet.diff" => "voorstel",
        "kopie.testen" | "project.testen" | "arnet.testen" => "test",
        t if t.starts_with("github.") => "repository",
        t if t.starts_with("vaardigheid.") => "vaardigheid",
        _ => "analyse",
    }
}

fn clip(s: &str, n: usize) -> String {
    let s = s.split_whitespace().collect::<Vec<_>>().join(" ");
    if s.chars().count() <= n {
        s
    } else {
        format!("{}…", s.chars().take(n).collect::<String>())
    }
}

/// Waar de stap over gaat, uit de invoer (nooit de hele invoer).
pub fn wat(input: &str) -> String {
    let v: Value = serde_json::from_str(input).unwrap_or(Value::Null);
    let s = |k: &str| v[k].as_str().unwrap_or("").trim().to_string();
    let (repo, project, pad, tekst, naam) = (s("repo"), s("project"), s("pad"), s("tekst"), s("naam"));
    let out = if !repo.is_empty() {
        repo
    } else if !project.is_empty() {
        if pad.is_empty() { project } else { format!("{project}: {pad}") }
    } else if !naam.is_empty() {
        naam
    } else if !tekst.is_empty() {
        format!("\"{tekst}\"")
    } else {
        s("wens")
    };
    if looks_secret(&out) { String::new() } else { clip(&out, 80) }
}

/// Eerste zinvolle regel van de uitkomst (zonder kopregels zoals "[Inhoud van GitHub …]").
pub fn uitkomst(output: &str) -> String {
    let line = output.lines().map(str::trim).find(|l| !l.is_empty() && !l.starts_with('[')).unwrap_or("");
    if looks_secret(line) { "(niet getoond)".into() } else { clip(line, 160) }
}

pub fn overzicht(conn: &Connection, paths: &Paths, projects: &Path) -> Result<Overzicht, String> {
    let mut st = conn
        .prepare(
            "SELECT s.item_id, w.title, COALESCE(a.name, w.agent_id), s.kind, COALESCE(s.tool, ''), COALESCE(s.input, ''), s.output, s.ok, s.at, s.id
             FROM work_steps s JOIN work_items w ON w.id = s.item_id LEFT JOIN agents a ON a.id = w.agent_id
             WHERE s.tool IS NOT NULL AND (s.tool LIKE 'github.%' OR s.tool LIKE 'kopie.%' OR s.tool LIKE 'code.%' OR s.tool LIKE 'vaardigheid.%' OR s.tool LIKE 'project.%' OR s.tool = 'web.zoeken')
             ORDER BY s.id DESC LIMIT ?1",
        )
        .map_err(crate::db::err)?;
    type Row = (i64, String, String, String, String, String, String, bool, String, i64);
    let rows: Vec<Row> = st
        .query_map([MAX_STEPS], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?, r.get(5)?, r.get(6)?, r.get(7)?, r.get(8)?, r.get(9)?)))
        .map_err(crate::db::err)?
        .collect::<Result<_, _>>()
        .map_err(crate::db::err)?;
    let mut stappen = Vec::new();
    for (i, (item_id, titel, agent, kind, tool, input, output, ok, at, _)) in rows.iter().enumerate() {
        // Herstel: de vorige stap (ouder, dus verder in de lijst) van dezelfde opdracht met hetzelfde gereedschap mislukte.
        let herstel = *ok && kind != "goedkeuring" && rows[i + 1..].iter().find(|r| r.0 == *item_id && r.4 == *tool).is_some_and(|r| !r.7);
        stappen.push(DevStap {
            item_id: *item_id,
            titel: clip(titel, 80),
            agent: agent.clone(),
            tool: tool.clone(),
            soort: soort(kind, tool, *ok).into(),
            wat: wat(input),
            ok: *ok,
            herstel,
            uitkomst: uitkomst(output),
            at: at.clone(),
        });
    }
    let mut st = conn
        .prepare(
            "SELECT w.id, w.title, COALESCE(a.name, w.agent_id), w.state,
                    (SELECT s.tool FROM work_steps s WHERE s.item_id = w.id AND s.tool IS NOT NULL ORDER BY s.id DESC LIMIT 1)
             FROM work_items w LEFT JOIN agents a ON a.id = w.agent_id
             WHERE w.state IN ('QUEUED', 'RUNNING', 'VERIFYING', 'APPROVAL_REQUIRED', 'BLOCKED') ORDER BY w.id DESC LIMIT 50",
        )
        .map_err(crate::db::err)?;
    let actief: Vec<DevTaak> = st
        .query_map([], |r| Ok(DevTaak { id: r.get(0)?, titel: r.get(1)?, agent: r.get(2)?, state: r.get(3)?, laatste: r.get::<_, Option<String>>(4)?.unwrap_or_default() }))
        .map_err(crate::db::err)?
        .collect::<Result<Vec<_>, _>>()
        .map_err(crate::db::err)?
        .into_iter()
        .filter(|t| is_dev(&t.laatste))
        .collect();
    let wacht_op_akkoord = actief.iter().filter(|t| t.state == "APPROVAL_REQUIRED").count();
    let mut werkkopieen: Vec<String> = std::fs::read_dir(crate::werkkopie::base(paths))
        .map(|rd| rd.flatten().filter(|e| e.path().is_dir()).map(|e| e.file_name().to_string_lossy().into_owned()).filter(|n| !n.starts_with('.')).collect())
        .unwrap_or_default();
    werkkopieen.sort();
    let mut downloads: Vec<Download> = std::fs::read_dir(projects)
        .map(|rd| {
            rd.flatten()
                .filter(|e| e.file_name().to_string_lossy().starts_with(crate::broncode::PREFIX))
                .filter_map(|e| {
                    let h = crate::broncode::herkomst(&e.path())?;
                    Some(Download { project: e.file_name().to_string_lossy().into_owned(), repo: h.repo, licentie: h.licentie, opgehaald: h.opgehaald })
                })
                .collect()
        })
        .unwrap_or_default();
    downloads.sort_by(|a, b| b.opgehaald.cmp(&a.opgehaald));
    let vaardigheden = crate::vaardigheden::list(conn)?
        .into_iter()
        .map(|v| VaardigheidKort { naam: v.naam, versie: v.versie, status: v.status, uitslag: v.uitslag })
        .collect();
    Ok(Overzicht { stappen, actief, werkkopieen, downloads, vaardigheden, wacht_op_akkoord, downloads_bezig: crate::broncode::bezig(&bezig_dir(paths)) })
}

// ---------------------------------------------------------------- computer- en appbediening voor ontwikkelaars (fase 8)

/// Projectwerkruimtes (gereedschap `project.werkruimtes`): projecten met git-stand, gedownloade projecten met
/// licentie, werkkopieën en (optioneel) de aanwezige ontwikkeltools met versie. Alleen lezen.
pub fn werkruimtes_text(paths: &Paths, projects: &Path, met_tools: bool) -> String {
    let list = crate::devtools::projects(projects);
    let mut out = format!("Projecten in {} ({}):\n", projects.display(), list.len());
    if list.is_empty() {
        out.push_str("(geen)\n");
    }
    for p in &list {
        let herkomst = crate::broncode::herkomst(Path::new(&p.path)).map(|h| format!(" | gedownload van {} (licentie {})", h.repo, if h.licentie.is_empty() { "geen" } else { &h.licentie })).unwrap_or_default();
        let git = match (&p.branch, p.changes) {
            (Some(b), Some(c)) => format!(" | git: {b}, {c} gewijzigde bestand(en)"),
            (None, Some(c)) => format!(" | git: {c} gewijzigde bestand(en)"),
            _ => String::new(),
        };
        out.push_str(&format!("- {}{git}{herkomst}\n", p.name));
    }
    let copies: Vec<String> = std::fs::read_dir(crate::werkkopie::base(paths))
        .map(|rd| rd.flatten().map(|e| e.file_name().to_string_lossy().into_owned()).filter(|n| !n.starts_with('.')).collect())
        .unwrap_or_default();
    out.push_str(&format!("Werkkopieën: {}\n", if copies.is_empty() { "(geen)".into() } else { copies.join(", ") }));
    if met_tools {
        let tools: Vec<String> = crate::devtools::tools().into_iter().map(|t| format!("{} {}", t.name, t.version.unwrap_or_else(|| "niet gevonden".into()))).collect();
        out.push_str(&format!("Ontwikkeltools: {}\n", tools.join("; ")));
    }
    out
}

/// Recente fouten (gereedschap `app.fouten`): mislukte stappen van de takenmotor en foutregels uit het
/// actielogboek, ingekort; tekst die op een sleutel lijkt wordt niet getoond.
pub fn fouten_text(conn: &Connection, paths: &Paths) -> Result<String, String> {
    let mut st = conn
        .prepare(
            "SELECT s.item_id, w.title, COALESCE(a.name, w.agent_id), COALESCE(s.tool, ''), s.output, s.at
             FROM work_steps s JOIN work_items w ON w.id = s.item_id LEFT JOIN agents a ON a.id = w.agent_id
             WHERE s.ok = 0 ORDER BY s.id DESC LIMIT 15",
        )
        .map_err(crate::db::err)?;
    let rows: Vec<(i64, String, String, String, String, String)> = st
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?, r.get(5)?)))
        .map_err(crate::db::err)?
        .collect::<Result<_, _>>()
        .map_err(crate::db::err)?;
    let mut out = String::from("Mislukte stappen (nieuwste eerst):\n");
    if rows.is_empty() {
        out.push_str("(geen)\n");
    }
    for (id, titel, agent, tool, output, at) in rows {
        out.push_str(&format!("- {at} #{id} {} ({agent}){}: {}\n", clip(&titel, 60), if tool.is_empty() { String::new() } else { format!(" {tool}") }, uitkomst(&output)));
    }
    let woorden = ["mislukt", "fout", "geweigerd", "tegengehouden", "niet bereikbaar", "afgebroken"];
    let log: Vec<String> = crate::store::read_log(paths, 300)?
        .into_iter()
        .rev()
        .filter(|e| {
            let t = format!("{} {}", e.action, e.detail).to_lowercase();
            woorden.iter().any(|w| t.contains(w))
        })
        .take(10)
        .map(|e| format!("- {} {}: {} — {}", e.time, e.actor, e.action, if looks_secret(&e.detail) { "(niet getoond)".into() } else { clip(&e.detail, 160) }))
        .collect();
    out.push_str("Foutregels in het actielogboek (nieuwste eerst):\n");
    out.push_str(&if log.is_empty() { "(geen)".to_string() } else { log.join("\n") });
    Ok(out)
}

// ---------------------------------------------------------------- AI-proef (B189)

/// Naam van het proefproject in de projectmap.
pub const PROEF_PROJECT: &str = "arnet-proef";
const PROEF_MERK: &str = ".arnet-proef";
const PROEF_BUG: &str = "function som(a, b) {\n  return a - b;\n}\n\nmodule.exports = { som };\n";

/// Of Node.js op deze computer staat (nodig om de tests van het proefproject te draaien).
pub fn node_versie() -> Option<String> {
    let out = crate::proces::stil("node").arg("--version").stdin(std::process::Stdio::null()).output().ok()?;
    out.status.success().then(|| String::from_utf8_lossy(&out.stdout).trim().to_string()).filter(|v| !v.is_empty())
}

/// Het proefproject (opnieuw) klaarzetten: een klein JavaScript-project met één fout (som geeft a - b) en een test
/// die dat ziet. Alleen een eigen proefmap (met merkbestand) wordt overschreven, nooit een project van de gebruiker.
pub fn proef_project(base: &Path) -> Result<std::path::PathBuf, String> {
    let root = base.join(PROEF_PROJECT);
    if root.exists() && !root.join(PROEF_MERK).is_file() {
        return Err(format!("Er staat al een eigen map \"{PROEF_PROJECT}\" in je projectmap; die laat ARNET ongemoeid. Hernoem die map om de proef te doen."));
    }
    std::fs::create_dir_all(&root).map_err(|e| format!("Proefproject maken mislukt: {e}"))?;
    let files: [(&str, &str); 4] = [
        (PROEF_MERK, "Proefproject van ARNET (AI-proef, B189). Mag weg.\n"),
        ("package.json", "{\n  \"name\": \"arnet-proef\",\n  \"private\": true,\n  \"scripts\": { \"test\": \"node --test\" }\n}\n"),
        ("som.js", PROEF_BUG),
        ("som.test.js", "const test = require(\"node:test\");\nconst assert = require(\"node:assert\");\nconst { som } = require(\"./som\");\n\ntest(\"optellen\", () => {\n  assert.strictEqual(som(2, 3), 5);\n});\n"),
    ];
    for (name, text) in files {
        std::fs::write(root.join(name), text).map_err(|e| format!("Proefproject maken mislukt ({name}): {e}"))?;
    }
    Ok(root)
}

/// AI-proef (B189): zet het proefproject klaar en geeft de QA-agent de opdracht de fout te repareren in een
/// werkkopie. Tests draaien vraagt (zoals altijd) jouw goedkeuring; het origineel blijft ongewijzigd. Of de echte
/// AI het kan, zie je in de werkstroom; ARNET meldt niets als geslaagd zonder echte testuitslag (criterium).
pub fn proef_starten(conn: &Connection, paths: &Paths, settings: &crate::store::Settings) -> Result<crate::werk::WorkItem, String> {
    if node_versie().is_none() {
        return Err("Node.js ontbreekt op deze computer. Installeer de LTS-versie van nodejs.org en start ARNET opnieuw; daarna kan de proef.".into());
    }
    proef_project(&crate::engineering::projects_dir(settings))?;
    let n = crate::werk::NewWork {
        agent_id: "eng_qa".into(),
        title: "AI-proef: repareer de functie som in project arnet-proef".into(),
        description: format!(
            "In project \"{PROEF_PROJECT}\" (projectmap) faalt de test: som(2, 3) geeft -1 in plaats van 5. Werk zo: 1) kopie.maken met project {PROEF_PROJECT}; 2) kopie.lezen van som.js; 3) kopie.vervangen met oud \"a - b\" en nieuw \"a + b\"; 4) kopie.testen; 5) kopie.voorstel met een korte titel; 6) klaar. Pas nooit het origineel aan."
        ),
        required_outputs: String::new(),
        acceptance_criteria: "kopie.testen geeft GESLAAGD in de werkkopie".into(),
        priority: 2,
    };
    // Brain Core: via de regisseur; een tweede klik terwijl de proef nog loopt start niets dubbel.
    let item = crate::brain_core::opdracht_of_melding(conn, paths, &n, crate::agentconfig::USER)?;
    crate::store::append_log(paths, crate::agentconfig::USER, "AI-proef gestart", &format!("#{} QA-agent repareert {PROEF_PROJECT}", item.id))?;
    Ok(item)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::open_in_memory;
    use rusqlite::params;

    fn item(conn: &Connection, agent: &str, title: &str, state: &str) -> i64 {
        conn.execute(
            "INSERT INTO work_items (agent_id, title, description, required_outputs, acceptance_criteria, priority, state, created_by, created_at, updated_at) VALUES (?1, ?2, '', '', '', 2, ?3, 'gebruiker', ?4, ?4)",
            params![agent, title, state, crate::store::now()],
        )
        .unwrap();
        let id = conn.last_insert_rowid();
        conn.execute("UPDATE work_items SET root_id = ?1 WHERE id = ?1", params![id]).unwrap();
        id
    }

    fn step(conn: &Connection, id: i64, kind: &str, tool: &str, input: &str, output: &str, ok: bool) {
        conn.execute("INSERT INTO work_steps (item_id, at, kind, tool, input, output, ok) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)", params![id, crate::store::now(), kind, tool, input, output, ok]).unwrap();
    }

    #[test]
    fn soorten_en_omschrijving() {
        assert_eq!(soort("gereedschap", "github.zoeken", true), "onderzoek");
        assert_eq!(soort("gereedschap", "github.commits", true), "repository");
        assert_eq!(soort("gereedschap", "kopie.vervangen", true), "wijziging");
        assert_eq!(soort("gereedschap", "kopie.testen", true), "test");
        assert_eq!(soort("gereedschap", "code.gebruik", true), "analyse");
        assert_eq!(soort("goedkeuring", "kopie.testen", true), "akkoord");
        assert_eq!(soort("fout", "kopie.lezen", false), "fout");
        assert_eq!(wat(r#"{"project": "winkel", "pad": "src/lib.rs"}"#), "winkel: src/lib.rs");
        assert_eq!(wat(r#"{"repo": "a/b"}"#), "a/b");
        assert_eq!(wat(r#"{"tekst": "toml parser"}"#), "\"toml parser\"");
        assert_eq!(wat(r#"{"tekst": "ghp_abcdefghijklmnopqrstuvwxyz0123456789"}"#), "");
        assert_eq!(uitkomst("[Inhoud van GitHub: informatie]\n- a/b ★5"), "- a/b ★5");
        assert!(is_dev("kopie.testen") && is_dev("web.zoeken") && !is_dev("web.lezen") && !is_dev("groei.plan"));
    }

    #[test]
    fn overzicht_toont_alleen_echte_ontwikkelstappen() {
        let conn = open_in_memory().unwrap();
        let d = tempfile::tempdir().unwrap();
        let p = Paths { config_dir: d.path().join("c"), data_dir: d.path().join("d") };
        let projects = d.path().join("Projecten");
        // Leeg: lege lijsten, geen verzonnen activiteit
        let leeg = overzicht(&conn, &p, &projects).unwrap();
        assert_eq!(leeg, Overzicht::default());
        let a = item(&conn, "eng_qa", "Optellen klopt niet", "APPROVAL_REQUIRED");
        step(&conn, a, "gereedschap", "kopie.maken", r#"{"project": "rekenen"}"#, "Werkkopie \"rekenen-w1\" gemaakt", true);
        step(&conn, a, "fout", "kopie.vervangen", r#"{"project": "rekenen", "pad": "src/lib.rs"}"#, "De te vervangen tekst staat niet", false);
        step(&conn, a, "gereedschap", "kopie.vervangen", r#"{"project": "rekenen", "pad": "src/lib.rs"}"#, "Vervangen in de werkkopie: src/lib.rs", true);
        step(&conn, a, "goedkeuring", "kopie.testen", r#"{"project": "rekenen"}"#, "Wacht op jouw goedkeuring (#1)", true);
        let b = item(&conn, "marketing", "Campagne", "RUNNING");
        step(&conn, b, "gereedschap", "groei.plan", "{}", "plan", true);
        std::fs::create_dir_all(crate::werkkopie::base(&p).join("rekenen-w1")).unwrap();
        std::fs::create_dir_all(crate::werkkopie::base(&p).join(".bezig-x")).unwrap();
        let gh = projects.join("gh-a-b-abc1234/.arnet");
        std::fs::create_dir_all(&gh).unwrap();
        std::fs::write(gh.join("herkomst.json"), r#"{"bron":"https://github.com/a/b","repo":"a/b","versie":"a-b-abc1234","tak":"main","licentie":"MIT","gearchiveerd":false,"sha256":"x","archief_bytes":1,"uitgepakt_bytes":1,"bestanden":1,"overgeslagen":0,"opgehaald":"2026-11-18T10:00:00Z"}"#).unwrap();
        std::fs::create_dir_all(projects.join("gh-zonder-herkomst")).unwrap();
        let o = overzicht(&conn, &p, &projects).unwrap();
        assert_eq!(o.stappen.len(), 4, "groei.plan is geen ontwikkelwerk");
        assert_eq!(o.stappen[0].soort, "akkoord");
        assert!(o.stappen[1].herstel && o.stappen[1].soort == "wijziging" && o.stappen[1].wat == "rekenen: src/lib.rs");
        assert_eq!(o.stappen[2].soort, "fout");
        assert!(!o.stappen[3].herstel);
        assert_eq!(o.stappen[0].agent, "QA- en testspecialist");
        assert_eq!(o.actief.len(), 1);
        assert_eq!((o.actief[0].laatste.as_str(), o.wacht_op_akkoord), ("kopie.testen", 1));
        assert_eq!(o.werkkopieen, vec!["rekenen-w1".to_string()]);
        assert_eq!(o.downloads.len(), 1);
        assert_eq!((o.downloads[0].repo.as_str(), o.downloads[0].licentie.as_str()), ("a/b", "MIT"));
    }

    #[test]
    fn werkruimtes_en_fouten_alleen_echt_en_zonder_sleutels() {
        let conn = open_in_memory().unwrap();
        let d = tempfile::tempdir().unwrap();
        let p = Paths { config_dir: d.path().join("c"), data_dir: d.path().join("d") };
        let projects = d.path().join("Projecten");
        assert!(werkruimtes_text(&p, &projects, false).contains("(geen)"));
        std::fs::create_dir_all(projects.join("winkel")).unwrap();
        std::fs::create_dir_all(crate::werkkopie::base(&p).join("winkel-w3")).unwrap();
        let w = werkruimtes_text(&p, &projects, false);
        assert!(w.contains("- winkel") && w.contains("Werkkopieën: winkel-w3"), "{w}");
        let f = fouten_text(&conn, &p).unwrap();
        assert!(f.contains("Mislukte stappen") && f.contains("(geen)"));
        let a = item(&conn, "eng_qa", "Bouwen", "FAILED");
        step(&conn, a, "fout", "kopie.testen", "{}", "cargo test: MISLUKT (code 101)\nerror[E0425]", false);
        step(&conn, a, "fout", "web.lezen", "{}", "token = ghp_abcdefghijklmnopqrstuvwxyz0123456789", false);
        step(&conn, a, "gereedschap", "kopie.lezen", "{}", "ok", true);
        crate::store::append_log(&p, "eng_qa", "Werkstroom mislukt", "#1 Bouwen: tests rood").unwrap();
        crate::store::append_log(&p, "gebruiker", "Instellingen gewijzigd", "thema").unwrap();
        let f = fouten_text(&conn, &p).unwrap();
        assert!(f.contains("kopie.testen: cargo test: MISLUKT (code 101)") && f.contains("(niet getoond)"), "{f}");
        assert!(!f.contains("ghp_") && !f.contains("kopie.lezen"));
        assert!(f.contains("Werkstroom mislukt") && !f.contains("Instellingen gewijzigd"), "{f}");
    }

    #[test]
    fn ai_proef_project_alleen_eigen_map_en_echte_test() {
        let d = tempfile::tempdir().unwrap();
        let root = proef_project(d.path()).unwrap();
        assert_eq!(std::fs::read_to_string(root.join("som.js")).unwrap(), PROEF_BUG);
        // Opnieuw klaarzetten zet de fout terug (eigen proefmap)
        std::fs::write(root.join("som.js"), "gerepareerd").unwrap();
        proef_project(d.path()).unwrap();
        assert_eq!(std::fs::read_to_string(root.join("som.js")).unwrap(), PROEF_BUG);
        // Een eigen map met dezelfde naam blijft ongemoeid
        let e = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(e.path().join(PROEF_PROJECT)).unwrap();
        std::fs::write(e.path().join(PROEF_PROJECT).join("som.js"), "van mij").unwrap();
        assert!(proef_project(e.path()).unwrap_err().contains("ongemoeid"));
        assert_eq!(std::fs::read_to_string(e.path().join(PROEF_PROJECT).join("som.js")).unwrap(), "van mij");
        // Met Node.js: de test van het proefproject faalt echt (fout erin), en slaagt na de reparatie
        if node_versie().is_some() {
            assert_eq!(crate::engineering::check_command(&root).map(|c| c.1), Some(vec!["test".to_string()]));
            assert!(crate::engineering::run_checks_at(&root, true).unwrap().contains("MISLUKT"));
            std::fs::write(root.join("som.js"), PROEF_BUG.replace("a - b", "a + b")).unwrap();
            assert!(crate::engineering::run_checks_at(&root, true).unwrap().contains("GESLAAGD"));
        }
    }

    #[test]
    fn ai_proef_start_een_taak_voor_de_qa_agent() {
        if node_versie().is_none() {
            return;
        }
        let conn = crate::db::open_in_memory().unwrap();
        let d = tempfile::tempdir().unwrap();
        let p = Paths { config_dir: d.path().join("c"), data_dir: d.path().join("d") };
        let settings = crate::store::Settings { projects_dir: d.path().join("Projecten").to_string_lossy().into_owned(), ..Default::default() };
        let item = proef_starten(&conn, &p, &settings).unwrap();
        assert_eq!(item.agent_id, "eng_qa");
        assert!(item.title.contains("AI-proef") && item.acceptance_criteria.contains("GESLAAGD"));
        assert!(d.path().join("Projecten").join(PROEF_PROJECT).join("som.test.js").is_file());
    }

}
