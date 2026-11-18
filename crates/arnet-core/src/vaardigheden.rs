//! Gecontroleerde zelfuitbreiding (ARIA Autonome ontwikkelaar, fase 6, B167).
//!
//! Mist een agent een vaardigheid, dan:
//! 1. `vaardigheid.zoeken`: bestaat er al gereedschap of een (actieve) vaardigheid voor? Dan die gebruiken.
//! 2. `vaardigheid.voorstellen`: een **vaardigheid** = een benoemde reeks bestaand **lees**-gereedschap
//!    met parameters (`{{naam}}`) en een testgeval. Geen nieuwe code, geen nieuwe rechten.
//! 3. `vaardigheid.testen`: het testgeval echt uitvoeren met de rechten van de agent; uitslag bewaard.
//! 4. `vaardigheid.activeren`: alleen een geslaagde versie, en **altijd met goedkeuring** van de gebruiker
//!    (handeling "uitvoeren"). Activeren van versie N zet de andere versies uit.
//! 5. `vaardigheid.gebruiken`: elke stap gaat opnieuw door de gewone controles van de takenmotor
//!    (recht van de uitvoerende agent, gevoelige gegevens, noodstop, logboek). Een agent zonder recht
//!    op een stap kan die dus ook niet via een vaardigheid uitvoeren.
//!
//! Terugdraaien: een eerdere geslaagde versie opnieuw activeren, of `vaardigheid.uitzetten`.
//!
//! Grenzen (bewust): alleen lees-gereedschap (iets dat schrijft, uitvoert, betaalt of publiceert kan geen
//! vaardigheid worden; daarvoor is er het codevoorstel in een werkkopie, fase 5); geen vaardigheden in
//! vaardigheden (geen lussen); max. 6 stappen; de lus kan nooit rechten, noodstop, sleutels of de
//! updater wijzigen — die zitten niet in het gereedschap.

use crate::store::{append_log, now, Paths};
use rusqlite::{params, Connection, OptionalExtension};
use serde::Serialize;
use serde_json::{json, Value};

pub const MAX_STEPS: usize = 6;
const MAX_OUTPUT: usize = 8_000;
const MAX_PARAM: usize = 300;

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Vaardigheid {
    pub id: i64,
    pub naam: String,
    pub versie: i64,
    pub omschrijving: String,
    pub parameters: Vec<String>,
    pub stappen: Value,
    pub test: Value,
    /// concept, geslaagd, mislukt, actief, uit
    pub status: String,
    pub uitslag: String,
    pub gemaakt_door: String,
    pub updated_at: String,
}

fn from_row(r: &rusqlite::Row) -> rusqlite::Result<Vaardigheid> {
    let params: String = r.get(4)?;
    let stappen: String = r.get(5)?;
    let test: String = r.get(6)?;
    Ok(Vaardigheid {
        id: r.get(0)?,
        naam: r.get(1)?,
        versie: r.get(2)?,
        omschrijving: r.get(3)?,
        parameters: serde_json::from_str(&params).unwrap_or_default(),
        stappen: serde_json::from_str(&stappen).unwrap_or(Value::Null),
        test: serde_json::from_str(&test).unwrap_or(Value::Null),
        status: r.get(7)?,
        uitslag: r.get(8)?,
        gemaakt_door: r.get(9)?,
        updated_at: r.get(10)?,
    })
}

const COLS: &str = "id, naam, versie, omschrijving, parameters, stappen, test, status, uitslag, gemaakt_door, updated_at";

pub fn list(conn: &Connection) -> Result<Vec<Vaardigheid>, String> {
    let mut st = conn.prepare(&format!("SELECT {COLS} FROM vaardigheden ORDER BY naam, versie")).map_err(crate::db::err)?;
    let rows = st.query_map([], from_row).map_err(crate::db::err)?;
    rows.collect::<Result<_, _>>().map_err(crate::db::err)
}

pub fn active(conn: &Connection) -> Result<Vec<Vaardigheid>, String> {
    Ok(list(conn)?.into_iter().filter(|v| v.status == "actief").collect())
}

fn get(conn: &Connection, naam: &str, versie: Option<i64>) -> Result<Vaardigheid, String> {
    let naam = naam.trim();
    let row = match versie {
        Some(v) => conn.query_row(&format!("SELECT {COLS} FROM vaardigheden WHERE naam = ?1 AND versie = ?2"), params![naam, v], from_row).optional(),
        None => conn.query_row(&format!("SELECT {COLS} FROM vaardigheden WHERE naam = ?1 ORDER BY versie DESC LIMIT 1"), params![naam], from_row).optional(),
    }
    .map_err(crate::db::err)?;
    row.ok_or_else(|| format!("Vaardigheid \"{naam}\"{} bestaat niet", versie.map(|v| format!(" versie {v}")).unwrap_or_default()))
}

fn set_status(conn: &Connection, id: i64, status: &str, uitslag: Option<&str>) -> Result<(), String> {
    match uitslag {
        Some(u) => conn.execute("UPDATE vaardigheden SET status = ?1, uitslag = ?2, updated_at = ?3 WHERE id = ?4", params![status, u, now(), id]),
        None => conn.execute("UPDATE vaardigheden SET status = ?1, updated_at = ?2 WHERE id = ?3", params![status, now(), id]),
    }
    .map_err(crate::db::err)?;
    Ok(())
}

fn valid_name(n: &str) -> bool {
    let n = n.trim();
    (3..=40).contains(&n.len()) && n.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_' || c == '-') && n.starts_with(|c: char| c.is_ascii_lowercase())
}

/// Stappen controleren: bestaand lees-gereedschap, geen vaardigheden in vaardigheden, alleen bekende parameters.
pub fn check_steps(steps: &Value, parameters: &[String]) -> Result<(), String> {
    let list = steps.as_array().ok_or("Geef \"stappen\" als lijst van {\"naam\": gereedschap, \"invoer\": {...}}")?;
    if list.is_empty() || list.len() > MAX_STEPS {
        return Err(format!("Een vaardigheid heeft 1 tot {MAX_STEPS} stappen"));
    }
    for s in list {
        let name = s["naam"].as_str().unwrap_or("");
        if name.starts_with("vaardigheid.") {
            return Err("Een vaardigheid kan geen andere vaardigheid aanroepen (geen lussen)".into());
        }
        let t = crate::werk::tool(name).ok_or_else(|| format!("Onbekend gereedschap \"{name}\""))?;
        if t.op != "lezen" {
            return Err(format!("{name} {} (\"{}\"); een vaardigheid mag alleen lezen. Iets dat wijzigt of uitvoert hoort in een codevoorstel (werkkopie)", if t.op == "schrijven" { "wijzigt iets" } else { "voert iets uit" }, t.op));
        }
        if !s["invoer"].is_object() {
            return Err(format!("Stap {name}: geef \"invoer\" als object"));
        }
        let text = s["invoer"].to_string();
        let mut rest = text.as_str();
        while let Some(i) = rest.find("{{") {
            let after = &rest[i + 2..];
            let end = after.find("}}").ok_or("Een {{parameter}} is niet afgesloten")?;
            let p = &after[..end];
            if !parameters.iter().any(|x| x == p) {
                return Err(format!("Stap {name} gebruikt {{{{{p}}}}}, maar die parameter is niet opgegeven"));
            }
            rest = &after[end + 2..];
        }
    }
    Ok(())
}

/// `{{naam}}` in alle tekstwaarden vervangen door de opgegeven parameters.
pub fn fill(v: &Value, values: &serde_json::Map<String, Value>) -> Value {
    match v {
        Value::String(s) => {
            let mut out = s.clone();
            for (k, val) in values {
                let text = val.as_str().map(str::to_string).unwrap_or_else(|| val.to_string());
                out = out.replace(&format!("{{{{{k}}}}}"), &text);
            }
            Value::String(out)
        }
        Value::Array(a) => Value::Array(a.iter().map(|x| fill(x, values)).collect()),
        Value::Object(o) => Value::Object(o.iter().map(|(k, x)| (k.clone(), fill(x, values))).collect()),
        other => other.clone(),
    }
}

fn check_values(declared: &[String], values: &Value) -> Result<serde_json::Map<String, Value>, String> {
    let map = values.as_object().cloned().unwrap_or_default();
    for p in declared {
        let v = map.get(p).and_then(|v| v.as_str().map(str::to_string).or_else(|| (!v.is_null()).then(|| v.to_string()))).unwrap_or_default();
        if v.trim().is_empty() {
            return Err(format!("Parameter \"{p}\" ontbreekt"));
        }
        if v.chars().count() > MAX_PARAM {
            return Err(format!("Parameter \"{p}\" is te lang (max. {MAX_PARAM} tekens)"));
        }
    }
    if let Some(k) = map.keys().find(|k| !declared.contains(k)) {
        return Err(format!("Onbekende parameter \"{k}\""));
    }
    Ok(map)
}

/// Nieuwe vaardigheid (of nieuwe versie) als concept.
pub fn propose(conn: &Connection, paths: &Paths, by: &str, input: &Value) -> Result<String, String> {
    let naam = input["naam"].as_str().unwrap_or("").trim().to_string();
    if !valid_name(&naam) {
        return Err("Geef de vaardigheid een naam van 3–40 tekens: kleine letters, cijfers, - of _ (bijv. repo_vergelijken)".into());
    }
    let omschrijving = input["omschrijving"].as_str().unwrap_or("").trim().to_string();
    if omschrijving.is_empty() || omschrijving.chars().count() > 300 {
        return Err("Geef een korte omschrijving (max. 300 tekens)".into());
    }
    let parameters: Vec<String> = input["parameters"].as_array().into_iter().flatten().filter_map(|p| p.as_str().map(|s| s.trim().to_string())).collect();
    let param_ok = |p: &String| (1..=30).contains(&p.len()) && p.chars().all(|c| c.is_ascii_lowercase() || c == '_');
    if parameters.len() > 5 || !parameters.iter().all(param_ok) {
        return Err("Max. 5 parameters, namen met kleine letters en _".into());
    }
    check_steps(&input["stappen"], &parameters)?;
    let test = &input["test"];
    if test["verwacht"].as_str().unwrap_or("").trim().is_empty() {
        return Err("Geef een testgeval: {\"parameters\": {...}, \"verwacht\": \"tekst die in de uitkomst moet staan\"}".into());
    }
    check_values(&parameters, &test["parameters"])?;
    if crate::geheugen::looks_secret(&input.to_string()) {
        return Err("De vaardigheid bevat iets dat op een sleutel lijkt; niet opgeslagen".into());
    }
    let versie: i64 = conn.query_row("SELECT COALESCE(MAX(versie), 0) + 1 FROM vaardigheden WHERE naam = ?1", params![naam], |r| r.get(0)).map_err(crate::db::err)?;
    conn.execute(
        "INSERT INTO vaardigheden (naam, versie, omschrijving, parameters, stappen, test, status, gemaakt_door, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, 'concept', ?7, ?8, ?8)",
        params![naam, versie, omschrijving, json!(parameters).to_string(), input["stappen"].to_string(), test.to_string(), by, now()],
    )
    .map_err(crate::db::err)?;
    append_log(paths, by, "Vaardigheid voorgesteld", &format!("{naam} v{versie}: {omschrijving}"))?;
    Ok(format!("Vaardigheid \"{naam}\" versie {versie} opgeslagen als concept. Volgende stap: vaardigheid.testen"))
}

/// Stappen uitvoeren via `exec` (de takenmotor, met al zijn controles). Uitkomst begrensd.
pub fn run(v: &Vaardigheid, values: &Value, exec: &mut dyn FnMut(&str, &Value) -> Result<String, String>) -> Result<String, String> {
    let map = check_values(&v.parameters, values)?;
    check_steps(&v.stappen, &v.parameters)?;
    let mut out = String::new();
    for (i, s) in v.stappen.as_array().into_iter().flatten().enumerate() {
        let name = s["naam"].as_str().unwrap_or("");
        let input = fill(&s["invoer"], &map);
        let r = exec(name, &input).map_err(|e| format!("Stap {} ({name}) mislukt: {e}", i + 1))?;
        out.push_str(&format!("## Stap {} — {name}\n{r}\n", i + 1));
    }
    if out.chars().count() > MAX_OUTPUT {
        out = format!("{}\n(… afgekapt)", out.chars().take(MAX_OUTPUT).collect::<String>());
    }
    Ok(out)
}

/// Het testgeval echt uitvoeren; status wordt "geslaagd" of "mislukt".
pub fn test(conn: &Connection, paths: &Paths, by: &str, naam: &str, exec: &mut dyn FnMut(&str, &Value) -> Result<String, String>) -> Result<String, String> {
    let v = get(conn, naam, None)?;
    let expected = v.test["verwacht"].as_str().unwrap_or("").to_string();
    let (status, uitslag) = match run(&v, &v.test["parameters"], exec) {
        Ok(out) if out.to_lowercase().contains(&expected.to_lowercase()) => ("geslaagd", format!("GESLAAGD: \"{expected}\" gevonden")),
        Ok(out) => ("mislukt", format!("MISLUKT: \"{expected}\" niet in de uitkomst ({} tekens)", out.chars().count())),
        Err(e) => ("mislukt", format!("MISLUKT: {e}")),
    };
    // Een actieve vaardigheid blijft actief tot een andere versie wordt geactiveerd; de test van een nieuwe versie raakt hem niet.
    if v.status != "actief" {
        set_status(conn, v.id, status, Some(&uitslag))?;
    }
    append_log(paths, by, "Vaardigheid getest", &format!("{} v{}: {uitslag}", v.naam, v.versie))?;
    Ok(format!("{} versie {}: {uitslag}{}", v.naam, v.versie, if status == "geslaagd" { ". Activeren vraagt goedkeuring (vaardigheid.activeren)" } else { "" }))
}

/// Een geslaagde versie activeren (de takenmotor vraagt hiervoor altijd goedkeuring). Zet andere versies uit.
pub fn activate(conn: &Connection, paths: &Paths, by: &str, naam: &str, versie: Option<i64>) -> Result<String, String> {
    let v = get(conn, naam, versie)?;
    if !v.uitslag.starts_with("GESLAAGD") {
        return Err(format!("{} versie {} is niet (geslaagd) getest; test eerst met vaardigheid.testen", v.naam, v.versie));
    }
    check_steps(&v.stappen, &v.parameters)?;
    conn.execute("UPDATE vaardigheden SET status = 'uit', updated_at = ?1 WHERE naam = ?2 AND status = 'actief'", params![now(), v.naam]).map_err(crate::db::err)?;
    set_status(conn, v.id, "actief", None)?;
    append_log(paths, by, "Vaardigheid geactiveerd", &format!("{} v{}", v.naam, v.versie))?;
    Ok(format!("Vaardigheid \"{}\" versie {} is actief; andere versies staan uit (terugdraaien = een eerdere versie activeren)", v.naam, v.versie))
}

pub fn deactivate(conn: &Connection, paths: &Paths, by: &str, naam: &str) -> Result<String, String> {
    let n = conn.execute("UPDATE vaardigheden SET status = 'uit', updated_at = ?1 WHERE naam = ?2 AND status = 'actief'", params![now(), naam.trim()]).map_err(crate::db::err)?;
    if n == 0 {
        return Err(format!("\"{}\" is niet actief", naam.trim()));
    }
    append_log(paths, by, "Vaardigheid uitgezet", naam.trim())?;
    Ok(format!("Vaardigheid \"{}\" staat uit", naam.trim()))
}

/// Een actieve vaardigheid ophalen voor gebruik.
pub fn active_one(conn: &Connection, naam: &str) -> Result<Vaardigheid, String> {
    active(conn)?.into_iter().find(|v| v.naam == naam.trim()).ok_or_else(|| format!("Er is geen actieve vaardigheid \"{}\" (zoek met vaardigheid.zoeken)", naam.trim()))
}

fn words(s: &str) -> Vec<String> {
    s.to_lowercase().split(|c: char| !c.is_alphanumeric()).filter(|w| w.chars().count() >= 4).map(str::to_string).collect()
}

/// Bestaat er al gereedschap of een vaardigheid voor deze wens? (woordovereenkomst, eerlijk benoemd)
pub fn search(conn: &Connection, wens: &str) -> Result<String, String> {
    let w = words(wens);
    if w.is_empty() {
        return Err("Beschrijf in een paar woorden wat je nodig hebt".into());
    }
    let score = |text: &str| {
        let t = text.to_lowercase();
        w.iter().filter(|x| t.contains(x.as_str()) || t.contains(&x[..x.len().min(5)])).count()
    };
    let mut tools: Vec<(usize, String)> = crate::werk::TOOLS
        .iter()
        .filter(|t| !t.id.starts_with("vaardigheid."))
        .map(|t| (score(&format!("{} {}", t.id, t.description)), format!("gereedschap {} ({} {}): {}", t.id, t.category, t.op, t.description)))
        .filter(|(s, _)| *s > 0)
        .collect();
    for v in list(conn)? {
        let s = score(&format!("{} {}", v.naam, v.omschrijving));
        if s > 0 {
            tools.push((s + 1, format!("vaardigheid {} v{} [{}]: {}", v.naam, v.versie, v.status, v.omschrijving)));
        }
    }
    tools.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
    tools.truncate(8);
    if tools.is_empty() {
        return Ok("Niets gevonden dat hierop lijkt. Als het met lees-gereedschap kan: stel een vaardigheid voor (vaardigheid.voorstellen). Moet er iets gewijzigd of uitgevoerd worden: maak een codevoorstel in een werkkopie.".into());
    }
    Ok(format!("Misschien bestaat het al (woordovereenkomst, controleer zelf):\n{}", tools.into_iter().map(|(_, t)| format!("- {t}")).collect::<Vec<_>>().join("\n")))
}

pub fn list_text(conn: &Connection) -> Result<String, String> {
    let all = list(conn)?;
    if all.is_empty() {
        return Ok("Nog geen vaardigheden".into());
    }
    Ok(all.iter().map(|v| format!("- {} v{} [{}] ({}): {}{}", v.naam, v.versie, v.status, v.parameters.join(", "), v.omschrijving, if v.uitslag.is_empty() { String::new() } else { format!(" — {}", v.uitslag) })).collect::<Vec<_>>().join("\n"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::open_in_memory;

    fn paths() -> (tempfile::TempDir, Paths) {
        let d = tempfile::tempdir().unwrap();
        let p = Paths { config_dir: d.path().join("c"), data_dir: d.path().join("d") };
        (d, p)
    }

    fn voorstel(naam: &str) -> Value {
        json!({
            "naam": naam, "omschrijving": "Projecten vergelijken op licentie", "parameters": ["onderwerp"],
            "stappen": [{"naam": "github.zoeken", "invoer": {"tekst": "{{onderwerp}} parser"}}, {"naam": "agents.lijst", "invoer": {}}],
            "test": {"parameters": {"onderwerp": "toml"}, "verwacht": "licentie"}
        })
    }

    #[test]
    fn alleen_lees_gereedschap_geen_lussen_bekende_parameters() {
        let p = vec!["x".to_string()];
        assert!(check_steps(&json!([{"naam": "web.zoeken", "invoer": {"tekst": "{{x}}"}}]), &p).is_ok());
        assert!(check_steps(&json!([{"naam": "kopie.schrijven", "invoer": {}}]), &p).unwrap_err().contains("mag alleen lezen"));
        assert!(check_steps(&json!([{"naam": "kopie.testen", "invoer": {}}]), &p).unwrap_err().contains("voert iets uit"));
        assert!(check_steps(&json!([{"naam": "vaardigheid.gebruiken", "invoer": {}}]), &p).unwrap_err().contains("geen lussen"));
        assert!(check_steps(&json!([{"naam": "bestaat.niet", "invoer": {}}]), &p).unwrap_err().contains("Onbekend"));
        assert!(check_steps(&json!([{"naam": "web.zoeken", "invoer": {"tekst": "{{y}}"}}]), &p).unwrap_err().contains("niet opgegeven"));
        assert!(check_steps(&json!([]), &p).is_err());
        let seven: Vec<Value> = (0..7).map(|_| json!({"naam": "agents.lijst", "invoer": {}})).collect();
        assert!(check_steps(&json!(seven), &p).is_err());
        let filled = fill(&json!({"a": "{{x}} en {{x}}", "b": ["{{x}}"], "c": 3}), json!({"x": "toml"}).as_object().unwrap());
        assert_eq!(filled, json!({"a": "toml en toml", "b": ["toml"], "c": 3}));
    }

    #[test]
    fn levensloop_voorstellen_testen_activeren_versies_terugdraaien() {
        let (_d, p) = paths();
        let conn = open_in_memory().unwrap();
        assert!(propose(&conn, &p, "eng_architect", &voorstel("Fout Naam")).is_err());
        assert!(propose(&conn, &p, "eng_architect", &voorstel("repo_vergelijken")).unwrap().contains("versie 1"));
        // Activeren zonder geslaagde test: geweigerd
        assert!(activate(&conn, &p, "gebruiker", "repo_vergelijken", None).unwrap_err().contains("niet (geslaagd) getest"));
        // Test met echte uitvoering via een nagebootste takenmotor
        let mut calls = Vec::new();
        let mut exec = |n: &str, i: &Value| -> Result<String, String> {
            calls.push((n.to_string(), i.clone()));
            Ok(if n == "github.zoeken" { "- a/toml ★5 | licentie: MIT".into() } else { "agents".into() })
        };
        let out = test(&conn, &p, "eng_architect", "repo_vergelijken", &mut exec).unwrap();
        assert!(out.contains("GESLAAGD"), "{out}");
        assert_eq!(calls[0], ("github.zoeken".to_string(), json!({"tekst": "toml parser"})));
        assert!(activate(&conn, &p, "gebruiker", "repo_vergelijken", None).unwrap().contains("versie 1 is actief"));
        // Versie 2 die faalt: blijft concept/mislukt, versie 1 blijft actief
        propose(&conn, &p, "eng_architect", &voorstel("repo_vergelijken")).unwrap();
        let mut fail = |_: &str, _: &Value| -> Result<String, String> { Err("Geen recht: web lezen".into()) };
        assert!(test(&conn, &p, "eng_architect", "repo_vergelijken", &mut fail).unwrap().contains("MISLUKT: Stap 1 (github.zoeken) mislukt: Geen recht"));
        assert!(activate(&conn, &p, "gebruiker", "repo_vergelijken", Some(2)).is_err());
        assert_eq!(active_one(&conn, "repo_vergelijken").unwrap().versie, 1);
        // Uitzetten en terug activeren (terugdraaien)
        deactivate(&conn, &p, "gebruiker", "repo_vergelijken").unwrap();
        assert!(active_one(&conn, "repo_vergelijken").is_err());
        activate(&conn, &p, "gebruiker", "repo_vergelijken", Some(1)).unwrap();
        assert_eq!(active(&conn).unwrap().len(), 1);
        // Gebruiken: parameters gecontroleerd
        let v = active_one(&conn, "repo_vergelijken").unwrap();
        let mut ok = |_: &str, _: &Value| -> Result<String, String> { Ok("x".into()) };
        assert!(run(&v, &json!({}), &mut ok).unwrap_err().contains("ontbreekt"));
        assert!(run(&v, &json!({"onderwerp": "a", "extra": "b"}), &mut ok).unwrap_err().contains("Onbekende parameter"));
        assert!(run(&v, &json!({"onderwerp": "json"}), &mut ok).unwrap().contains("## Stap 2 — agents.lijst"));
        // Logboek
        let log = std::fs::read_to_string(p.log_file()).unwrap_or_default();
        assert!(log.contains("Vaardigheid voorgesteld") && log.contains("Vaardigheid geactiveerd") && log.contains("Vaardigheid uitgezet"), "{log}");
    }

    #[test]
    fn zoeken_vindt_bestaand_gereedschap_eerst() {
        let conn = open_in_memory().unwrap();
        let out = search(&conn, "openbare github repository zoeken").unwrap();
        assert!(out.lines().nth(1).unwrap_or("").contains("github."), "{out}");
        assert!(search(&conn, "zzzz qqqq").unwrap().contains("Niets gevonden"));
        assert!(search(&conn, "a b").is_err());
    }
}
