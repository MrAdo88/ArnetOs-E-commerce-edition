//! Werkverslag per opdracht (ARNET-modellen fase 3): één exporteerbaar verslag van wat er bij een opdracht
//! gebeurde — doel, plan, gereedschap met invoer, rechten, uitkomsten, controle en mislukkingen.
//!
//! Dit is **geen tweede logboek of geheugen** (B208): het is een leesweergave van wat de takenmotor al
//! bewaart (`work_items` en `work_steps`). Er komt geen tabel bij en er wordt niets extra's opgeslagen tot
//! de gebruiker zelf op exporteren drukt.
//!
//! Regels:
//! - **Afgeschermd**: sleutels en wachtwoorden, e-mailadressen, telefoonnummers, IBAN's en kaartnummers
//!   worden vervangen door `••••` (`gevoelig::afschermen`), en de eigen gebruikersmap door `~`.
//!   **Niet** herkend: namen en adressen van mensen. Daarom blijft een verslag op de eigen computer en is
//!   gebruik voor training standaard uit.
//! - **Toestemming**: het verslag draagt `training_toegestaan`. Alleen als de gebruiker dat bij Instellingen
//!   heeft aangezet mag een verslag in een trainingsbestand; `export_training` weigert anders.
//! - Niets gaat naar buiten: exporteren schrijft een bestand in de gegevensmap van ARNET.

use crate::store::{append_log, Paths, Settings};
use crate::werk::{self, WorkItem};
use rusqlite::Connection;
use serde::Serialize;
use serde_json::Value;
use std::path::PathBuf;

pub const VERSIE: u32 = 3;
/// Wat er wel en niet is afgeschermd; staat in elk verslag, zodat niemand meer aanneemt dan waar is.
pub const AFGESCHERMD: &str = "sleutels en wachtwoorden, e-mailadressen, telefoonnummers, IBAN's, kaartnummers en de eigen gebruikersmap; namen en adressen van mensen NIET";
const EINDE: [&str; 3] = [werk::COMPLETED, werk::FAILED, werk::CANCELLED];

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Stap {
    pub tijd: String,
    /// plan, model, gereedschap, controle, fout, notitie, goedkeuring, delegatie, schrijfpoging, ...
    pub soort: String,
    pub gereedschap: Option<String>,
    pub invoer: Option<String>,
    pub uitkomst: String,
    pub gelukt: bool,
    /// Leerlogboek (B287): de aanbieder en het model waarvan het antwoord tot deze stap leidde (leeg: geen of onbekend).
    pub aanbieder: String,
    pub model: String,
    /// "niet voor modeltraining" bij uitvoer van een betaalde, gesloten online dienst.
    pub merk: Option<&'static str>,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Opdracht {
    pub id: i64,
    pub hoort_bij: Option<i64>,
    pub agent: String,
    pub titel: String,
    pub omschrijving: String,
    pub criteria: String,
    pub wacht_op: Vec<i64>,
    pub status: String,
    pub pogingen: i64,
    /// De rechten waarmee deze opdracht liep (zoals vastgelegd bij het werkitem).
    pub rechten: Value,
    pub goedkeuring: Option<i64>,
    pub resultaat: Option<String>,
    pub bewijs: Vec<String>,
    /// Het oordeel van de gebruiker over de hele opdracht (alleen bij de hoofdopdracht): 1 = goed, -1 = niet goed.
    pub oordeel: Option<i64>,
    pub toelichting: Option<String>,
    pub stappen: Vec<Stap>,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Verslag {
    pub versie: u32,
    pub id: i64,
    pub doel: String,
    pub status: String,
    pub gestart: String,
    pub bijgewerkt: String,
    /// Alleen waar als de gebruiker dat bij Instellingen heeft aangezet.
    pub training_toegestaan: bool,
    /// Leerlogboek (B287): mag dit verslag gebruikt worden om een model te trainen, los van de toestemming?
    /// Alleen als van elk AI-antwoord het model bekend is en geen ervan van een betaalde, gesloten dienst kwam.
    pub geschikt_voor_training: bool,
    /// Waarom niet (leeg als het wel mag).
    pub waarom_niet: String,
    pub afgeschermd: &'static str,
    /// Welk gereedschap gebruikt is, in volgorde van eerste gebruik.
    pub gereedschap: Vec<String>,
    pub mislukte_stappen: usize,
    /// De hoofdopdracht eerst, daarna de deelopdrachten (het plan).
    pub opdrachten: Vec<Opdracht>,
    /// Versie 3 (Brain Core fase 5): tijd, tokens, kosten en modellen van de hele opdracht in één overzicht.
    pub verbruik: crate::brain_core::Verbruik,
}

fn err(e: rusqlite::Error) -> String {
    format!("Database: {e}")
}

/// Tekst afschermen: geheimen, persoonsgegevens en de eigen gebruikersmap.
pub fn schoon(text: &str, sleutels: &[String], thuis: Option<&str>) -> String {
    let t = match thuis.filter(|h| h.len() > 1) {
        Some(h) => text.replace(h, "~"),
        None => text.to_string(),
    };
    crate::gevoelig::afschermen(&t, sleutels)
}

fn schoon_json(v: &Value, sleutels: &[String], thuis: Option<&str>) -> Value {
    match v {
        Value::String(s) => Value::String(schoon(s, sleutels, thuis)),
        Value::Array(a) => Value::Array(a.iter().map(|x| schoon_json(x, sleutels, thuis)).collect()),
        Value::Object(o) => Value::Object(o.iter().map(|(k, x)| (k.clone(), schoon_json(x, sleutels, thuis))).collect()),
        other => other.clone(),
    }
}

fn opdracht(conn: &Connection, w: &WorkItem, sleutels: &[String], thuis: Option<&str>) -> Result<Opdracht, String> {
    let s = |t: &str| schoon(t, sleutels, thuis);
    let stappen = werk::steps(conn, w.id)?
        .into_iter()
        .map(|x| Stap {
            tijd: x.at,
            soort: x.kind,
            gereedschap: x.tool,
            invoer: x.input.as_deref().map(s),
            uitkomst: s(&x.output),
            gelukt: x.ok,
            merk: werk::training_mark(&x.provider),
            aanbieder: x.provider,
            model: x.model,
        })
        .collect();
    let oordeel = werk::rating(conn, w.id)?;
    Ok(Opdracht {
        id: w.id,
        hoort_bij: w.parent_id,
        agent: w.agent_id.clone(),
        titel: s(&w.title),
        omschrijving: s(&w.description),
        criteria: s(&w.acceptance_criteria),
        wacht_op: w.depends_on.clone(),
        status: w.state.clone(),
        pogingen: w.attempts,
        rechten: schoon_json(&w.permissions, sleutels, thuis),
        goedkeuring: w.approval_id,
        resultaat: w.result.as_deref().map(s),
        bewijs: w.evidence.iter().map(|e| s(e)).collect(),
        oordeel: oordeel.as_ref().map(|o| o.rating),
        toelichting: oordeel.as_ref().filter(|o| !o.feedback.is_empty()).map(|o| s(&o.feedback)),
        stappen,
    })
}

/// Het verslag van één hoofdopdracht met al zijn deelopdrachten. `sleutels` = echte sleutelwaarden uit de
/// keyring (`gevoelig::sleutels()`), `thuis` = de gebruikersmap; beide alleen om af te schermen.
pub fn build(conn: &Connection, settings: &Settings, id: i64, sleutels: &[String], thuis: Option<&str>) -> Result<Verslag, String> {
    let first = werk::get(conn, id).map_err(|_| format!("Opdracht #{id} bestaat niet"))?;
    let root_id = if first.parent_id.is_some() { first.root_id } else { first.id };
    let root = werk::get(conn, root_id)?;
    let mut ids: Vec<i64> = conn
        .prepare("SELECT id FROM work_items WHERE root_id = ?1 AND id <> ?1 ORDER BY id")
        .map_err(err)?
        .query_map([root_id], |r| r.get(0))
        .map_err(err)?
        .collect::<Result<_, _>>()
        .map_err(err)?;
    ids.insert(0, root_id);
    let opdrachten = ids.iter().map(|i| opdracht(conn, &werk::get(conn, *i)?, sleutels, thuis)).collect::<Result<Vec<_>, String>>()?;
    // Volgorde van eerste gebruik over alle (deel)opdrachten heen: op het volgnummer van de stap.
    let used: Vec<String> = conn
        .prepare("SELECT s.tool FROM work_steps s JOIN work_items w ON w.id = s.item_id WHERE (w.id = ?1 OR w.root_id = ?1) AND s.tool IS NOT NULL ORDER BY s.id")
        .map_err(err)?
        .query_map([root_id], |r| r.get(0))
        .map_err(err)?
        .collect::<Result<_, _>>()
        .map_err(err)?;
    let mut gereedschap: Vec<String> = Vec::new();
    for t in used {
        if !gereedschap.contains(&t) {
            gereedschap.push(t);
        }
    }
    // B287: geschikt voor training alleen als bekend is welk model elk antwoord gaf, en geen ervan gesloten is.
    let stappen = || opdrachten.iter().flat_map(|o| &o.stappen);
    let gesloten: Vec<&str> = {
        let mut v: Vec<&str> = stappen().filter(|s| s.merk.is_some()).map(|s| s.aanbieder.as_str()).collect();
        v.sort_unstable();
        v.dedup();
        v
    };
    let waarom_niet = if !gesloten.is_empty() {
        format!("{}: uitvoer van een betaalde, gesloten AI-dienst ({})", werk::NO_TRAINING, gesloten.join(", "))
    } else if !stappen().any(|s| !s.aanbieder.is_empty()) {
        "onbekend welk AI-model het werk deed (opdracht van vóór het leerlogboek, of zonder AI-antwoord)".to_string()
    } else {
        String::new()
    };
    Ok(Verslag {
        geschikt_voor_training: waarom_niet.is_empty(),
        waarom_niet,
        versie: VERSIE,
        id: root_id,
        doel: schoon(&root.title, sleutels, thuis),
        status: root.state.clone(),
        gestart: root.created_at.clone(),
        bijgewerkt: opdrachten.iter().map(|o| o.stappen.last().map(|s| s.tijd.clone()).unwrap_or_default()).chain(std::iter::once(root.updated_at.clone())).max().unwrap_or_default(),
        training_toegestaan: settings.training_toestemming,
        afgeschermd: AFGESCHERMD,
        gereedschap,
        mislukte_stappen: opdrachten.iter().flat_map(|o| &o.stappen).filter(|s| !s.gelukt).count(),
        opdrachten,
        verbruik: {
            let mut v = crate::brain_core::verbruik(conn, root_id)?;
            v.titel = schoon(&v.titel, sleutels, thuis);
            v
        },
    })
}

fn thuis() -> Option<String> {
    dirs::home_dir().map(|h| h.to_string_lossy().into_owned())
}

pub fn dir(paths: &Paths) -> PathBuf {
    paths.data_dir.join("werkverslagen")
}

fn write(path: &PathBuf, content: &str) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| format!("Map voor werkverslagen maken lukt niet: {e}"))?;
    }
    std::fs::write(path, content).map_err(|e| format!("Werkverslag opslaan lukt niet: {e}"))
}

/// Eén verslag opslaan als leesbaar JSON-bestand in de gegevensmap (blijft op deze computer).
pub fn export(conn: &Connection, paths: &Paths, settings: &Settings, id: i64) -> Result<PathBuf, String> {
    let v = build(conn, settings, id, &crate::gevoelig::sleutels(), thuis().as_deref())?;
    let path = dir(paths).join(format!("opdracht-{}.json", v.id));
    write(&path, &serde_json::to_string_pretty(&v).map_err(|e| e.to_string())?)?;
    append_log(paths, "Gebruiker", "Werkverslag geëxporteerd", &format!("Opdracht #{} ({} stappen); bestand in de map werkverslagen", v.id, v.opdrachten.iter().map(|o| o.stappen.len()).sum::<usize>()))?;
    Ok(path)
}

/// Alle afgeronde opdrachten als trainingsbestand (één verslag per regel, JSONL). Alleen met toestemming
/// van de gebruiker; het bestand blijft op deze computer. Geeft het pad en het aantal verslagen.
pub fn export_training(conn: &Connection, paths: &Paths, settings: &Settings) -> Result<(PathBuf, usize), String> {
    if !settings.training_toestemming {
        return Err("Geen toestemming: zet eerst bij Instellingen → AI & Agents \"Mijn opdrachten mogen gebruikt worden om ARNET-modellen te trainen\" aan".into());
    }
    let roots: Vec<(i64, String)> = conn
        .prepare("SELECT id, state FROM work_items WHERE parent_id IS NULL ORDER BY id")
        .map_err(err)?
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
        .map_err(err)?
        .collect::<Result<_, _>>()
        .map_err(err)?;
    let (sleutels, thuis) = (crate::gevoelig::sleutels(), thuis());
    let mut lines = String::new();
    let mut n = 0;
    let mut overgeslagen = 0;
    for (id, _) in roots.iter().filter(|(_, state)| EINDE.contains(&state.as_str())) {
        let v = build(conn, settings, *id, &sleutels, thuis.as_deref())?;
        // B287: uitvoer van een betaalde, gesloten dienst en opdrachten zonder bekend model gaan niet mee.
        if !v.geschikt_voor_training {
            overgeslagen += 1;
            continue;
        }
        lines.push_str(&serde_json::to_string(&v).map_err(|e| e.to_string())?);
        lines.push('\n');
        n += 1;
    }
    if n == 0 {
        return Err(if overgeslagen == 0 {
            "Er zijn nog geen afgeronde opdrachten om te exporteren".to_string()
        } else {
            format!("Geen opdrachten om te exporteren: {overgeslagen} afgeronde opdracht(en) zijn gemaakt met een betaalde, gesloten AI-dienst ({}) of met een onbekend model, en gaan daarom niet mee. Opdrachten met AI op deze computer (Ollama) kunnen wel", werk::NO_TRAINING)
        });
    }
    let path = dir(paths).join("training.jsonl");
    write(&path, &lines)?;
    append_log(paths, "Gebruiker", "Trainingsbestand geëxporteerd", &format!("{n} afgeronde opdracht(en); {overgeslagen} overgeslagen (betaalde, gesloten AI-dienst of onbekend model); bestand in de map werkverslagen, blijft op deze computer"))?;
    Ok((path, n))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::open_in_memory;
    use rusqlite::params;

    fn setup() -> (tempfile::TempDir, Paths, Connection) {
        let d = tempfile::tempdir().unwrap();
        let p = Paths { config_dir: d.path().join("c"), data_dir: d.path().join("d") };
        (d, p, open_in_memory().unwrap())
    }

    fn step(conn: &Connection, item: i64, kind: &str, tool: Option<&str>, input: Option<&str>, output: &str, ok: bool) {
        conn.execute(
            "INSERT INTO work_steps (item_id, at, kind, tool, input, output, ok) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![item, crate::store::now(), kind, tool, input, output, ok],
        )
        .unwrap();
    }

    const SLEUTEL: &str = "shpat_echte_winkelsleutel_1234567890";

    /// Een hoofdopdracht met twee deelopdrachten en stappen vol gevoelige gegevens.
    fn keten(conn: &Connection, paths: &Paths) -> crate::commander::Started {
        let mut plan = crate::commander::builtin().into_iter().find(|(id, ..)| id == "product-naar-concept").unwrap().3;
        for s in plan.steps.iter_mut().chain(std::iter::empty()) {
            for (k, v) in [("[product]", "Winterjas"), ("[foto]", "/home/jan/Fotos/jas.jpg"), ("[kenmerken]", "blauw, vraag jan@voorbeeld.nl"), ("[prijs]", "79,95")] {
                s.title = s.title.replace(k, v);
                s.description = s.description.replace(k, v);
            }
        }
        plan.goal = "Winterjas als concept (bel 0612345678)".into();
        let started = crate::commander::start(conn, paths, &plan).unwrap();
        let creative = started.steps.iter().find(|w| w.agent_id == "creative").unwrap().id;
        let shop = started.steps.iter().find(|w| w.agent_id == "shopify").unwrap().id;
        step(conn, creative, "model", None, None, "ollama · qwen2.5:7b", true);
        step(conn, creative, "gereedschap", Some("studio.foto_bewerken"), Some(r#"{"foto":"/home/jan/Fotos/jas.jpg","bewerking":"opschalen"}"#), "Studio-opdracht #4 staat in de wachtrij", true);
        step(conn, creative, "gereedschap", Some("studio.opdracht"), Some(r#"{"opdracht":4}"#), "Studio-opdracht #4 is klaar. Resultaat: /home/jan/Afbeeldingen/ARNET Studio/jas-x4.png", true);
        step(conn, shop, "gereedschap", Some("shopify.product_concept"), Some(r#"{"titel":"Winterjas"}"#), &format!("Shopify weigerde: token {SLEUTEL} ongeldig; klant NL91ABNA0417164300, kaart 4111 1111 1111 1111"), false);
        step(conn, shop, "gereedschap", Some("studio.opdracht"), Some(r#"{"opdracht":4}"#), "klaar", true);
        step(conn, shop, "controle", None, None, "Eindcontrole: voorstel wacht op goedkeuring #7", true);
        started
    }

    #[test]
    fn verslag_bevat_doel_plan_stappen_en_is_afgeschermd() {
        let (_d, p, conn) = setup();
        let started = keten(&conn, &p);
        let s = Settings::default();
        let v = build(&conn, &s, started.root.id, &[SLEUTEL.to_string()], Some("/home/jan")).unwrap();
        assert_eq!((v.versie, v.id, v.opdrachten.len()), (VERSIE, started.root.id, 4), "hoofdopdracht + drie stappen van het plan");
        assert!(!v.training_toegestaan, "standaard geen toestemming voor training");
        assert_eq!(v.gereedschap, vec!["studio.foto_bewerken", "studio.opdracht", "shopify.product_concept"], "in volgorde van eerste gebruik, zonder dubbele");
        assert_eq!(v.mislukte_stappen, 1);
        // Het plan: de Shopify-stap wacht op de foto en de beschrijving.
        let shop = v.opdrachten.iter().find(|o| o.agent == "shopify").unwrap();
        assert_eq!(shop.wacht_op.len(), 2);
        assert_eq!(shop.hoort_bij, Some(started.root.id));
        assert!(shop.stappen.iter().any(|x| x.soort == "controle") && shop.stappen.iter().any(|x| !x.gelukt));
        // Niets gevoeligs in het hele verslag; wat er gebeurde blijft leesbaar.
        let json = serde_json::to_string(&v).unwrap();
        for gevoelig in [SLEUTEL, "jan@voorbeeld.nl", "0612345678", "NL91ABNA0417164300", "4111 1111 1111 1111", "/home/jan"] {
            assert!(!json.contains(gevoelig), "{gevoelig} staat nog in het verslag");
        }
        assert!(json.contains("~/Fotos/jas.jpg") && json.contains("~/Afbeeldingen/ARNET Studio/jas-x4.png") && json.contains("Winterjas") && json.contains("qwen2.5:7b"));
        assert!(v.afgeschermd.contains("namen en adressen van mensen NIET"));
        // Vanaf een deelopdracht krijg je hetzelfde hele verslag; een onbekende opdracht is een fout.
        assert_eq!(build(&conn, &s, shop.id, &[SLEUTEL.to_string()], Some("/home/jan")).unwrap(), v);
        assert!(build(&conn, &s, 9999, &[], None).unwrap_err().contains("bestaat niet"));
    }

    #[test]
    fn exporteren_blijft_op_de_computer_en_training_alleen_met_toestemming() {
        let (_d, p, conn) = setup();
        let started = keten(&conn, &p);
        let uit = Settings::default();
        // Eén verslag exporteren mag altijd (het blijft op deze computer) en staat in het logboek.
        let path = export(&conn, &p, &uit, started.root.id).unwrap();
        assert!(path.starts_with(&p.data_dir) && path.ends_with(format!("werkverslagen/opdracht-{}.json", started.root.id)));
        let text = std::fs::read_to_string(&path).unwrap();
        assert!(text.contains("\"training_toegestaan\": false") && !text.contains("jan@voorbeeld.nl") && !text.contains("0612345678"));
        let log = std::fs::read_to_string(p.data_dir.join("actielogboek.jsonl")).unwrap_or_default();
        assert!(log.contains("Werkverslag geëxporteerd") && !log.contains("jan@voorbeeld.nl"), "{log}");
        // Trainingsbestand: zonder toestemming geweigerd en er komt geen bestand.
        assert!(export_training(&conn, &p, &uit).unwrap_err().contains("Geen toestemming"));
        assert!(!dir(&p).join("training.jsonl").exists());
        // Met toestemming, maar nog niets afgerond: eerlijke melding.
        let aan = Settings { training_toestemming: true, ..Settings::default() };
        assert!(export_training(&conn, &p, &aan).unwrap_err().contains("nog geen afgeronde"));
        // Afgerond: precies één regel per afgeronde hoofdopdracht; lopend werk doet niet mee.
        conn.execute("UPDATE work_items SET state = 'COMPLETED' WHERE id = ?1", [started.root.id]).unwrap();
        // B287: zolang onbekend is welk model het werk deed gaat de opdracht niet mee, met een eerlijke melding.
        let onbekend = build(&conn, &aan, started.root.id, &[], None).unwrap();
        assert!(!onbekend.geschikt_voor_training && onbekend.waarom_niet.contains("onbekend welk AI-model"), "{}", onbekend.waarom_niet);
        assert!(export_training(&conn, &p, &aan).unwrap_err().contains("1 afgeronde opdracht(en)"));
        assert!(!dir(&p).join("training.jsonl").exists());
        // Gemaakt met AI op deze computer: gaat mee, en het verslag zegt per stap welk model het deed.
        let model = |root: i64, provider: &str, naam: &str| {
            conn.execute("UPDATE work_steps SET provider = ?2, model = ?3 WHERE kind = 'gereedschap' AND item_id IN (SELECT id FROM work_items WHERE id = ?1 OR root_id = ?1)", params![root, provider, naam]).unwrap();
        };
        model(started.root.id, "ollama", "qwen2.5:7b");
        let lokaal = build(&conn, &aan, started.root.id, &[], None).unwrap();
        assert!(lokaal.geschikt_voor_training && lokaal.waarom_niet.is_empty());
        let stap = lokaal.opdrachten.iter().flat_map(|o| &o.stappen).find(|x| x.soort == "gereedschap").unwrap();
        assert_eq!((stap.aanbieder.as_str(), stap.model.as_str(), stap.merk), ("ollama", "qwen2.5:7b", None));
        // Gemaakt met een betaalde, gesloten dienst: krijgt het merk en gaat nooit mee, ook niet met toestemming.
        let gesloten = keten(&conn, &p);
        conn.execute("UPDATE work_items SET state = 'COMPLETED' WHERE id = ?1", [gesloten.root.id]).unwrap();
        model(gesloten.root.id, "anthropic", "claude-opus-5-5");
        let v = build(&conn, &aan, gesloten.root.id, &[], None).unwrap();
        assert!(!v.geschikt_voor_training && v.waarom_niet.contains("niet voor modeltraining") && v.waarom_niet.contains("anthropic"), "{}", v.waarom_niet);
        assert!(v.opdrachten.iter().flat_map(|o| &o.stappen).any(|x| x.merk == Some("niet voor modeltraining")));
        // Het oordeel van de gebruiker staat in het verslag, afgeschermd.
        crate::werk::rate(&conn, &p, started.root.id, -1, "Prijs klopte niet, mail jan@voorbeeld.nl").unwrap();
        let met_oordeel = build(&conn, &aan, started.root.id, &[], None).unwrap();
        assert_eq!(met_oordeel.opdrachten[0].oordeel, Some(-1));
        let toelichting = met_oordeel.opdrachten[0].toelichting.clone().unwrap();
        assert!(toelichting.contains("Prijs klopte niet") && !toelichting.contains("jan@voorbeeld.nl"), "{toelichting}");
        assert!(met_oordeel.opdrachten[1..].iter().all(|o| o.oordeel.is_none()));
        let lopend = keten(&conn, &p);
        let (file, n) = export_training(&conn, &p, &aan).unwrap();
        assert_eq!(n, 1);
        assert!(std::fs::read_to_string(p.data_dir.join("actielogboek.jsonl")).unwrap().contains("1 overgeslagen"));
        let lines: Vec<String> = std::fs::read_to_string(&file).unwrap().lines().map(str::to_string).collect();
        assert_eq!(lines.len(), 1);
        let v: Value = serde_json::from_str(&lines[0]).unwrap();
        assert_eq!((v["id"].as_i64(), v["training_toegestaan"].as_bool(), v["status"].as_str()), (Some(started.root.id), Some(true), Some("COMPLETED")));
        assert!(!lines[0].contains("jan@voorbeeld.nl") && !lines[0].contains(&format!("\"id\":{},\"doel\"", lopend.root.id)));
    }
}
