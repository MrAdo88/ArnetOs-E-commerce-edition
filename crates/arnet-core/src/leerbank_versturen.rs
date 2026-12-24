//! Leerbank: versturen (B291). Het enige bestand dat een bijdrage de computer laat verlaten.
//!
//! Regels:
//! - **Alleen met de hand.** Er gaat niets vanzelf: elke bijdrage wordt apart verstuurd omdat de gebruiker
//!   daar op dat moment om vraagt, nadat hij de opgeschoonde tekst heeft kunnen bekijken. Er is geen
//!   achtergrondtaak en geen agent die dit aanroept.
//! - **Alleen met toestemming en ingelogd.** "Bijdragen aan de leerbank" moet aan staan en de gebruiker
//!   moet zijn ingelogd bij zijn ARNET-account. De bijdrage komt op zijn eigen naam te staan; de database
//!   vult de eigenaar zelf in.
//! - **Alleen de publieke sleutel van het project.** Er staat geen beheersleutel in de app; de
//!   toegangsregels van de database bepalen dat iemand alleen zijn eigen bijdragen ziet en wist.
//! - **Hooguit één keer.** Elke bijdrage krijgt vóór het versturen een eigen sleutel die lokaal wordt
//!   bewaard. Opnieuw versturen na een verbroken verbinding gebruikt dezelfde sleutel; de database weigert
//!   een tweede rij met die sleutel en dat telt als "al aangekomen".
//! - **Eerlijk.** Pas na een bevestiging van de server heet een bijdrage "verstuurd" of "gewist". Is de
//!   uitkomst onzeker, dan blijft de bijdrage "klaar" met de fout erbij, en kan hij niet lokaal verdwijnen
//!   zonder dat hij ook bij de leerbank is gewist.
//! - In het actielogboek staat alleen welke bijdrage, nooit de inhoud en nooit een sleutel.

use std::time::Duration;

use rusqlite::{params, Connection, OptionalExtension};
use serde_json::{json, Value};

use crate::account::{self, Project, TokenStore};
use crate::leerbank;
use crate::store::{append_log, now, Paths, Settings};

const TABEL: &str = "rest/v1/leerbank_bijdragen";
/// De database weigert een bijdrage boven 32 KB; de app houdt een marge aan.
pub const MAX_BYTES: usize = 30_000;

const GEEN_TOESTEMMING: &str = "Bijdragen aan de leerbank staat uit. Zet het eerst aan bij Instellingen → AI & Agents; zonder jouw toestemming wordt er niets verstuurd";

fn err(e: rusqlite::Error) -> String {
    format!("Database: {e}")
}

fn agent() -> crate::http::Http {
    crate::http::agent(Duration::from_secs(20))
}

fn adres(project: &Project, query: &str) -> String {
    format!("{}/{TABEL}{query}", project.url.trim_end_matches('/'))
}

/// Hoe een verzoek aan de leerbank afliep.
enum Afloop {
    Gelukt,
    /// De server heeft duidelijk nee gezegd: er is niets aangekomen of veranderd.
    Geweigerd(String),
    /// Geen (volledig) antwoord: onbekend of het verzoek is aangekomen.
    Onzeker(String),
}

fn afloop(res: Result<ureq::Response, ureq::Error>, dubbel_is_goed: bool) -> Afloop {
    match res {
        Ok(_) => Afloop::Gelukt,
        Err(ureq::Error::Status(code, r)) => {
            let body: Value = r.into_json().unwrap_or(Value::Null);
            let (pg, bericht) = (body["code"].as_str().unwrap_or(""), body["message"].as_str().unwrap_or(""));
            match code {
                // Dezelfde sleutel staat er al: de bijdrage is bij een eerdere poging aangekomen.
                409 if dubbel_is_goed && pg == "23505" => Afloop::Gelukt,
                401 | 403 => Afloop::Geweigerd(format!("De leerbank weigerde de toegang (foutcode {code}); log opnieuw in bij je ARNET-account")),
                429 => Afloop::Geweigerd("Te veel verzoeken aan de leerbank; probeer het later opnieuw".into()),
                // Een eigen controle van de database (bijv. de grens per dag) geeft een leesbare reden mee.
                400 if pg == "P0001" && !bericht.is_empty() => Afloop::Geweigerd(format!("De leerbank weigerde dit: {}", bericht.chars().take(200).collect::<String>())),
                500..=599 => Afloop::Onzeker(format!("De leerbank gaf foutcode {code}")),
                _ => Afloop::Geweigerd(format!("De leerbank gaf foutcode {code}")),
            }
        }
        Err(_) => Afloop::Onzeker("De leerbank is niet bereikbaar — controleer je internet".into()),
    }
}

/// De gebruikers-ID gaat in een adres mee: alleen letters, cijfers en streepjes.
fn veilig(id: &str) -> Result<&str, String> {
    if !id.is_empty() && id.len() <= 64 && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-') {
        Ok(id)
    } else {
        Err("Onverwacht antwoord van Supabase (gebruikers-ID)".into())
    }
}

fn noteer(conn: &Connection, id: i64, fout: &str) -> Result<(), String> {
    conn.execute("UPDATE leerbank_bijdragen SET laatste_fout = ?2 WHERE id = ?1", params![id, fout]).map(|_| ()).map_err(err)
}

/// Eén bijdrage versturen, omdat de gebruiker daar nu om vraagt.
pub fn verstuur(conn: &Connection, paths: &Paths, settings: &Settings, project: &Project, store: &dyn TokenStore, app_versie: &str, id: i64) -> Result<(), String> {
    if !settings.leerbank_delen {
        return Err(GEEN_TOESTEMMING.into());
    }
    let rij: Option<(i64, String, String, String, String, String)> = conn
        .query_row("SELECT work_id, soort, status, inhoud, sleutel, eigenaar FROM leerbank_bijdragen WHERE id = ?1", [id], |r| {
            Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?, r.get(5)?))
        })
        .optional()
        .map_err(err)?;
    let Some((work_id, soort, status, tekst, sleutel, eigenaar)) = rij else {
        return Err("Deze bijdrage bestaat niet (meer)".into());
    };
    match status.as_str() {
        "klaar" => {}
        "verstuurd" => return Err("Deze bijdrage is al verstuurd".into()),
        _ => return Err("Deze bijdrage staat niet klaar en wordt niet verstuurd".into()),
    }
    let inhoud: Value = serde_json::from_str(&tekst).unwrap_or(Value::Null);
    if !inhoud.is_object() {
        return Err("Deze bijdrage heeft geen inhoud en wordt niet verstuurd".into());
    }
    if tekst.len() > MAX_BYTES {
        return Err(format!("Deze bijdrage is te groot voor de leerbank ({} KB; de grens is {} KB)", tekst.len() / 1000, MAX_BYTES / 1000));
    }
    let versie: String = app_versie.chars().take(20).collect();
    let (toegang, uid) = account::toegang(paths, project, store).inspect_err(|e| {
        let _ = noteer(conn, id, e);
    })?;
    let uid = veilig(&uid)?.to_string();
    // Een eerdere poging met een ander account: die rij kan daar staan en is van hieruit niet te wissen.
    if !sleutel.is_empty() && eigenaar != uid {
        return Err("Voor deze bijdrage is eerder een poging gedaan met een ander account. Log met dat account in om hem in te trekken".into());
    }
    // De sleutel staat vast vóór het verzoek vertrekt: een herhaling na een verbroken verbinding gebruikt dezelfde.
    let sleutel = if sleutel.is_empty() {
        let nieuw = crate::youtube::random_token(32);
        conn.execute("UPDATE leerbank_bijdragen SET sleutel = ?2, eigenaar = ?3 WHERE id = ?1", params![id, nieuw, uid]).map_err(err)?;
        nieuw
    } else {
        sleutel
    };
    let oordeel = inhoud["oordeel"].as_i64().filter(|o| *o == 1 || *o == -1);
    let res = agent()
        .post(&adres(project, ""))
        .set("apikey", project.anon_key)
        .set("Authorization", &format!("Bearer {toegang}"))
        .set("Prefer", "return=minimal")
        .send_json(json!({ "sleutel": sleutel, "app_versie": versie, "soort": soort, "inhoud": inhoud, "oordeel": oordeel }));
    match afloop(res, true) {
        Afloop::Gelukt => {
            conn.execute("UPDATE leerbank_bijdragen SET status = 'verstuurd', verstuurd_op = ?2, laatste_fout = '' WHERE id = ?1", params![id, now()]).map_err(err)?;
            append_log(paths, "Gebruiker", "Leerbank: bijdrage verstuurd", &format!("bijdrage #{id} van opdracht #{work_id} ({soort}), op verzoek van de gebruiker"))?;
            Ok(())
        }
        Afloop::Geweigerd(e) => {
            // Niets aangekomen: de sleutel vervalt, zodat de bijdrage gewoon weer "klaar" is.
            conn.execute("UPDATE leerbank_bijdragen SET sleutel = '', eigenaar = '', laatste_fout = ?2 WHERE id = ?1", params![id, e]).map_err(err)?;
            append_log(paths, "Gebruiker", "Leerbank: versturen mislukt", &format!("bijdrage #{id}: {e}"))?;
            Err(format!("{e}. Er is niets verstuurd; de bijdrage staat nog klaar"))
        }
        Afloop::Onzeker(e) => {
            noteer(conn, id, &e)?;
            append_log(paths, "Gebruiker", "Leerbank: versturen onzeker", &format!("bijdrage #{id}: {e}"))?;
            Err(format!("{e}. Het is niet zeker of de bijdrage is aangekomen; hij staat nog klaar en je kunt hem veilig opnieuw versturen (hij komt hooguit één keer aan)"))
        }
    }
}

fn wis_bij_leerbank(project: &Project, toegang: &str, query: &str) -> Result<(), String> {
    let res = agent()
        .delete(&adres(project, query))
        .set("apikey", project.anon_key)
        .set("Authorization", &format!("Bearer {toegang}"))
        .set("Prefer", "return=minimal")
        .call();
    match afloop(res, false) {
        Afloop::Gelukt => Ok(()),
        Afloop::Geweigerd(e) | Afloop::Onzeker(e) => Err(e),
    }
}

/// Eén (mogelijk) verstuurde bijdrage intrekken: eerst wissen bij de leerbank, pas daarna hier.
pub fn intrekken(conn: &Connection, paths: &Paths, project: &Project, store: &dyn TokenStore, id: i64) -> Result<(), String> {
    let rij: Option<(String, String)> = conn
        .query_row("SELECT sleutel, eigenaar FROM leerbank_bijdragen WHERE id = ?1 AND sleutel <> '' AND status IN ('klaar', 'verstuurd')", [id], |r| Ok((r.get(0)?, r.get(1)?)))
        .optional()
        .map_err(err)?;
    let Some((sleutel, eigenaar)) = rij else {
        return Err("Deze bijdrage is niet verstuurd; er valt niets in te trekken".into());
    };
    let gedaan = (|| {
        let (toegang, uid) = account::toegang(paths, project, store)?;
        if veilig(&uid)? != eigenaar {
            return Err("Deze bijdrage is verstuurd met een ander account. Log met dat account in om hem in te trekken".to_string());
        }
        wis_bij_leerbank(project, &toegang, &format!("?sleutel=eq.{sleutel}&eigenaar=eq.{uid}"))
    })();
    if let Err(e) = gedaan {
        noteer(conn, id, &e)?;
        return Err(format!("{e}. Er is niets gewist: de bijdrage staat nog bij de leerbank en hier in de lijst. Probeer het opnieuw"));
    }
    conn.execute(
        "UPDATE leerbank_bijdragen SET status = 'weggehouden', reden = 'door jou ingetrokken en gewist bij de leerbank', inhoud = 'null', sleutel = '', eigenaar = '', verstuurd_op = NULL, laatste_fout = '' WHERE id = ?1",
        [id],
    )
    .map_err(err)?;
    append_log(paths, "Gebruiker", "Leerbank: bijdrage ingetrokken", &format!("bijdrage #{id} gewist bij de leerbank en op deze computer"))?;
    Ok(())
}

/// Alles wissen. Wat de computer nooit verliet gaat altijd weg. Wat (mogelijk) verstuurd is gaat eerst weg
/// bij de leerbank en pas daarna hier; lukt dat niet, dan blijft het hier staan en is het antwoord een fout.
/// `project` is leeg als het Supabase-project niet (meer) is ingesteld. Geeft terug hoeveel er hier is gewist.
pub fn alles_wissen(conn: &Connection, paths: &Paths, project: Option<&Project>, store: &dyn TokenStore) -> Result<usize, String> {
    let eigenaren: Vec<String> = conn
        .prepare("SELECT DISTINCT eigenaar FROM leerbank_bijdragen WHERE sleutel <> ''")
        .map_err(err)?
        .query_map([], |r| r.get(0))
        .map_err(err)?
        .collect::<Result<_, _>>()
        .map_err(err)?;
    if eigenaren.is_empty() {
        return leerbank::wissen(conn, paths);
    }
    let gedaan = (|| {
        let project = project.ok_or("Het Supabase-project is niet ingesteld (Instellingen → Account)")?;
        let (toegang, uid) = account::toegang(paths, project, store)?;
        let uid = veilig(&uid)?;
        if eigenaren.iter().any(|e| e != uid) {
            return Err("Er zijn bijdragen verstuurd met een ander account. Log met dat account in om ze te wissen".to_string());
        }
        wis_bij_leerbank(project, &toegang, &format!("?eigenaar=eq.{uid}"))
    })();
    match gedaan {
        Ok(()) => {
            let n = conn.execute("DELETE FROM leerbank_bijdragen", []).map_err(err)?;
            append_log(paths, "Gebruiker", "Leerbank: alles gewist", &format!("{n} bijdrage(n) gewist van deze computer; je bijdragen bij de leerbank zijn ook gewist"))?;
            Ok(n)
        }
        Err(e) => {
            let n = leerbank::wissen(conn, paths)?;
            let over = conn.execute("UPDATE leerbank_bijdragen SET laatste_fout = ?1", [&e]).map_err(err)?;
            Err(format!(
                "{e}. {n} bijdrage(n) die nooit verstuurd waren zijn van deze computer gewist, maar {over} (mogelijk) verstuurde bijdrage(n) zijn NIET gewist bij de leerbank en blijven hier staan. Probeer het opnieuw"
            ))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::open_in_memory;
    use crate::youtube::tests::server;
    use std::cell::RefCell;

    #[derive(Default)]
    struct Memory(RefCell<Option<String>>);
    impl TokenStore for Memory {
        fn get(&self) -> Result<Option<String>, String> {
            Ok(self.0.borrow().clone())
        }
        fn set(&self, token: &str) -> Result<(), String> {
            *self.0.borrow_mut() = Some(token.to_string());
            Ok(())
        }
        fn delete(&self) -> Result<(), String> {
            *self.0.borrow_mut() = None;
            Ok(())
        }
    }

    const DICHT: &str = "http://127.0.0.1:9";

    fn sessie(uid: &str) -> String {
        json!({ "access_token": "toegang-1", "refresh_token": "vernieuw-x", "user": { "id": uid, "email": "eigenaar@winkel.nl" } }).to_string()
    }

    fn setup() -> (tempfile::TempDir, Paths, Connection, Memory) {
        let d = tempfile::tempdir().unwrap();
        let p = Paths { config_dir: d.path().join("c"), data_dir: d.path().join("d") };
        (d, p, open_in_memory().unwrap(), Memory::default())
    }

    fn inloggen(p: &Paths, store: &Memory, uid: &str) {
        let (url, _) = server(vec![("200 OK", vec![], sessie(uid)), ("200 OK", vec![], "[]".into())]);
        account::sign_in(p, &Project { url: &url, anon_key: "anon" }, store, "eigenaar@winkel.nl", "geheim-wachtwoord").unwrap();
    }

    fn bijdrage(conn: &Connection, work_id: i64, status: &str, inhoud: &str) -> i64 {
        conn.execute("INSERT INTO leerbank_bijdragen (work_id, soort, status, inhoud, created_at) VALUES (?1, 'voorbeeld', ?2, ?3, ?4)", params![work_id, status, inhoud, now()]).unwrap();
        conn.last_insert_rowid()
    }

    fn van(conn: &Connection, id: i64) -> leerbank::Bijdrage {
        leerbank::lijst(conn).unwrap().into_iter().find(|b| b.id == id).unwrap()
    }

    fn sleutel(conn: &Connection, id: i64) -> String {
        conn.query_row("SELECT sleutel FROM leerbank_bijdragen WHERE id = ?1", [id], |r| r.get(0)).unwrap()
    }

    const INHOUD: &str = r#"{"soort":"voorbeeld","vraag":"Schrijf een productbeschrijving voor [naam]","oordeel":1}"#;

    #[test]
    fn versturen_alleen_met_toestemming_ingelogd_en_op_verzoek_en_hooguit_een_keer() {
        let (_d, p, conn, store) = setup();
        let (uit, aan) = (Settings::default(), Settings { leerbank_delen: true, ..Settings::default() });
        let dicht = Project { url: DICHT, anon_key: "anon" };
        let id = bijdrage(&conn, 1, "klaar", INHOUD);
        // Zonder toestemming of zonder inlog vertrekt er niets en wordt er geen sleutel gemaakt.
        assert!(verstuur(&conn, &p, &uit, &dicht, &store, "0.24.39", id).unwrap_err().contains("staat uit"));
        assert!(verstuur(&conn, &p, &aan, &dicht, &store, "0.24.39", id).unwrap_err().contains("Log eerst in"));
        assert_eq!(sleutel(&conn, id), "");
        // Weggehouden, afgekeurd of te groot gaat nooit.
        let weg = bijdrage(&conn, 2, "weggehouden", "null");
        let afgekeurd = bijdrage(&conn, 3, "afgekeurd", "null");
        let groot = bijdrage(&conn, 4, "klaar", &json!({ "vraag": "x".repeat(MAX_BYTES) }).to_string());
        assert!(verstuur(&conn, &p, &aan, &dicht, &store, "0.24.39", weg).unwrap_err().contains("staat niet klaar"));
        assert!(verstuur(&conn, &p, &aan, &dicht, &store, "0.24.39", afgekeurd).unwrap_err().contains("staat niet klaar"));
        assert!(verstuur(&conn, &p, &aan, &dicht, &store, "0.24.39", groot).unwrap_err().contains("te groot"));
        assert!(verstuur(&conn, &p, &aan, &dicht, &store, "0.24.39", 999).unwrap_err().contains("bestaat niet"));

        inloggen(&p, &store, "u-1");
        // De verbinding valt weg na het inloggen: onzeker, de bijdrage blijft klaar en houdt zijn sleutel.
        let (url, _) = server(vec![("200 OK", vec![], sessie("u-1"))]);
        let e = verstuur(&conn, &p, &aan, &Project { url: &url, anon_key: "anon" }, &store, "0.24.39", id).unwrap_err();
        assert!(e.contains("niet zeker") && e.contains("hooguit één keer"), "{e}");
        let b = van(&conn, id);
        assert!(b.status == "klaar" && b.onzeker && b.verstuurd_op.is_none() && b.laatste_fout.contains("niet bereikbaar"));
        let eerste = sleutel(&conn, id);
        assert_eq!(eerste.len(), 32);
        // Zolang het onzeker is kan de bijdrage niet lokaal verdwijnen via "niet delen".
        assert!(leerbank::weghouden(&conn, &p, id).unwrap_err().contains("Intrekken"));

        // Opnieuw: de server zegt "deze sleutel staat er al". Dat is aangekomen, niet dubbel.
        let (url, seen) = server(vec![("200 OK", vec![], sessie("u-1")), ("409 Conflict", vec![], r#"{"code":"23505","message":"duplicate key"}"#.into())]);
        verstuur(&conn, &p, &aan, &Project { url: &url, anon_key: "anon" }, &store, "0.24.39", id).unwrap();
        let b = van(&conn, id);
        assert!(b.status == "verstuurd" && !b.onzeker && b.verstuurd_op.is_some() && b.laatste_fout.is_empty());
        {
            let seen = seen.lock().unwrap();
            assert_eq!((seen[1].0.as_str(), seen[1].1.as_str()), ("POST", "/rest/v1/leerbank_bijdragen"));
            let verzoek = &seen[1].2;
            assert!(verzoek.to_lowercase().contains("apikey: anon") && verzoek.contains("Bearer toegang-1"), "{verzoek}");
            // Dezelfde sleutel als bij de eerste poging; de app stuurt geen eigenaar en geen e-mailadres mee.
            assert!(verzoek.contains(&format!("\"sleutel\":\"{eerste}\"")), "{verzoek}");
            assert!(verzoek.contains("\"app_versie\":\"0.24.39\"") && verzoek.contains("\"soort\":\"voorbeeld\"") && verzoek.contains("\"oordeel\":1"));
            assert!(!verzoek.contains("eigenaar") && !verzoek.contains("winkel.nl") && !verzoek.contains("vernieuw"), "{verzoek}");
        }
        // Al verstuurd: geen tweede verzoek (de server hieronder zou niet antwoorden).
        assert!(verstuur(&conn, &p, &aan, &dicht, &store, "0.24.39", id).unwrap_err().contains("al verstuurd"));

        // Een duidelijke weigering (de grens per dag): niets aangekomen, de sleutel vervalt, gewoon weer klaar.
        let tweede = bijdrage(&conn, 5, "klaar", INHOUD);
        let (url, _) = server(vec![("200 OK", vec![], sessie("u-1")), ("400 Bad Request", vec![], r#"{"code":"P0001","message":"Daglimiet bereikt"}"#.into())]);
        let e = verstuur(&conn, &p, &aan, &Project { url: &url, anon_key: "anon" }, &store, "0.24.39", tweede).unwrap_err();
        assert!(e.contains("Daglimiet bereikt") && e.contains("Er is niets verstuurd"), "{e}");
        let b = van(&conn, tweede);
        assert!(b.status == "klaar" && !b.onzeker && b.laatste_fout.contains("Daglimiet"));
        assert_eq!(sleutel(&conn, tweede), "");
        // Gewoon gelukt (201).
        let (url, _) = server(vec![("200 OK", vec![], sessie("u-1")), ("201 Created", vec![], String::new())]);
        verstuur(&conn, &p, &aan, &Project { url: &url, anon_key: "anon" }, &store, "0.24.39", tweede).unwrap();
        assert_eq!(van(&conn, tweede).status, "verstuurd");

        // Het logboek noemt de bijdrage, nooit de inhoud of een sleutel.
        let log = std::fs::read_to_string(p.log_file()).unwrap();
        assert!(log.contains("Leerbank: bijdrage verstuurd") && log.contains("Leerbank: versturen onzeker") && log.contains("Leerbank: versturen mislukt"));
        assert!(!log.contains("productbeschrijving") && !log.contains(&eerste) && !log.contains("toegang-1"), "{log}");
    }

    #[test]
    fn intrekken_en_alles_wissen_zeggen_pas_gewist_als_de_leerbank_het_bevestigt() {
        let (_d, p, conn, store) = setup();
        let aan = Settings { leerbank_delen: true, ..Settings::default() };
        let dicht = Project { url: DICHT, anon_key: "anon" };
        inloggen(&p, &store, "u-1");
        let stuur = |id: i64| {
            let (url, _) = server(vec![("200 OK", vec![], sessie("u-1")), ("201 Created", vec![], String::new())]);
            verstuur(&conn, &p, &aan, &Project { url: &url, anon_key: "anon" }, &store, "0.24.39", id).unwrap();
        };
        let (a, b, lokaal) = (bijdrage(&conn, 1, "klaar", INHOUD), bijdrage(&conn, 2, "klaar", INHOUD), bijdrage(&conn, 3, "klaar", INHOUD));
        stuur(a);
        stuur(b);
        // Een bijdrage die nooit is verstuurd valt niet in te trekken (die houd je gewoon weg).
        assert!(intrekken(&conn, &p, &dicht, &store, lokaal).unwrap_err().contains("niet verstuurd"));

        // Intrekken zonder verbinding: niets gewist, de bijdrage blijft "verstuurd" met inhoud.
        let e = intrekken(&conn, &p, &dicht, &store, a).unwrap_err();
        assert!(e.contains("Er is niets gewist"), "{e}");
        assert!(van(&conn, a).status == "verstuurd" && van(&conn, a).inhoud.is_object());
        // Met verbinding: eerst weg bij de leerbank (op de eigen sleutel en de eigen naam), dan hier.
        let sl = sleutel(&conn, a);
        let (url, seen) = server(vec![("200 OK", vec![], sessie("u-1")), ("204 No Content", vec![], String::new())]);
        intrekken(&conn, &p, &Project { url: &url, anon_key: "anon" }, &store, a).unwrap();
        {
            let seen = seen.lock().unwrap();
            assert_eq!(seen[1].0, "DELETE");
            assert_eq!(seen[1].1, format!("/rest/v1/leerbank_bijdragen?sleutel=eq.{sl}&eigenaar=eq.u-1"));
        }
        let na = van(&conn, a);
        assert!(na.status == "weggehouden" && na.inhoud.is_null() && na.verstuurd_op.is_none() && na.reden.contains("gewist bij de leerbank"));

        // Alles wissen zonder verbinding: wat nooit verstuurd was gaat weg, wat verstuurd is blijft staan, en het is een fout.
        let e = alles_wissen(&conn, &p, Some(&dicht), &store).unwrap_err();
        assert!(e.contains("NIET gewist bij de leerbank"), "{e}");
        let over = leerbank::lijst(&conn).unwrap();
        assert_eq!(over.iter().map(|x| (x.id, x.status.as_str())).collect::<Vec<_>>(), vec![(b, "verstuurd")]);
        assert!(over[0].laatste_fout.contains("niet bereikbaar"));
        // Zonder ingesteld project: ook een fout, niets weg.
        assert!(alles_wissen(&conn, &p, None, &store).unwrap_err().contains("niet ingesteld"));
        assert_eq!(leerbank::lijst(&conn).unwrap().len(), 1);

        // Een ander account kan de bijdragen van het eerste niet wissen: de app zegt dat, in plaats van "gewist".
        let (url, _) = server(vec![("200 OK", vec![], sessie("u-2"))]);
        assert!(alles_wissen(&conn, &p, Some(&Project { url: &url, anon_key: "anon" }), &store).unwrap_err().contains("ander account"));
        let (url, _) = server(vec![("200 OK", vec![], sessie("u-2"))]);
        assert!(intrekken(&conn, &p, &Project { url: &url, anon_key: "anon" }, &store, b).unwrap_err().contains("ander account"));
        assert_eq!(van(&conn, b).status, "verstuurd");

        // Met verbinding en het juiste account: alles van de eigen naam weg bij de leerbank, daarna hier.
        let (url, seen) = server(vec![("200 OK", vec![], sessie("u-1")), ("204 No Content", vec![], String::new())]);
        assert_eq!(alles_wissen(&conn, &p, Some(&Project { url: &url, anon_key: "anon" }), &store).unwrap(), 1);
        assert_eq!(seen.lock().unwrap()[1].1, "/rest/v1/leerbank_bijdragen?eigenaar=eq.u-1");
        assert!(leerbank::lijst(&conn).unwrap().is_empty());
        // Niets verstuurd: wissen doet geen enkel verzoek (het adres hieronder antwoordt niet).
        bijdrage(&conn, 9, "klaar", INHOUD);
        assert_eq!(alles_wissen(&conn, &p, Some(&dicht), &store).unwrap(), 1);
        let log = std::fs::read_to_string(p.log_file()).unwrap();
        assert!(log.contains("Leerbank: bijdrage ingetrokken") && log.contains("je bijdragen bij de leerbank zijn ook gewist") && !log.contains(&sl), "{log}");
    }

    #[test]
    fn er_staat_geen_beheersleutel_en_geen_achtergrondtaak_in_dit_bestand() {
        let bron = include_str!("leerbank_versturen.rs");
        let code = bron.split("#[cfg(test)]").next().unwrap();
        for verboden in ["service_role", "thread::spawn", "run_loop", "secrets::get"] {
            assert!(!code.contains(verboden), "{verboden} hoort niet in het versturen van de leerbank");
        }
        // Versturen wordt alleen aangeroepen vanuit de app (op verzoek van de gebruiker), niet vanuit de takenmotor of de runtime.
        for (naam, bron) in [("werk.rs", concat!(include_str!("werk/deel_1.rs"), "
", include_str!("werk/deel_2.rs"), "
", include_str!("werk/deel_3.rs"), "
", include_str!("werk.rs"))), ("runtime.rs", include_str!("runtime.rs"))] {
            assert!(!bron.contains("leerbank_versturen"), "{naam} mag de leerbank niet zelf versturen");
        }
    }
}
