//! Leerbank, deel B stap 1 (B290): toestemming en opschonen, **alleen op deze computer**.
//!
//! Dit bestand verstuurt niets en bevat geen netwerkcode; versturen staat apart in
//! `leerbank_versturen.rs` (B291) en gebeurt alleen als de gebruiker er per bijdrage om vraagt.
//! Dit bestand doet drie dingen:
//! 1. de toestemming bewaken (`Settings::leerbank_delen`, standaard uit);
//! 2. een afgeronde opdracht opschonen tot een bijdrage die de computer zou mogen verlaten
//!    (`opschonen`): bovenop sleutels, e-mailadressen, telefoonnummers, IBAN's en kaartnummers ook de
//!    namen, adressen en nummers die ARNET zelf kent (relaties, facturen, klantberichten, het eigen
//!    bedrijf), postcodes, straatadressen en bestelnummers;
//! 3. de opgeschoonde bijdragen klaarzetten in een lijst die de gebruiker kan bekijken, waaruit hij
//!    er één kan weghouden en die hij in één keer kan wissen.
//!
//! Regels:
//! - **Bij twijfel niet.** Blijft er na het opschonen iets staan dat op persoonsgegevens lijkt, dan
//!   wordt de bijdrage niet klaargezet (met de reden erbij) in plaats van half opgeschoond gedeeld.
//! - **Geen AI voor het opschonen**: dan zou de tekst alsnog naar een model gaan.
//! - Uitvoer van een betaalde, gesloten AI-dienst (merk "niet voor modeltraining") gaat nooit mee:
//!   van zo'n opdracht blijft alleen de vraag van de gebruiker over, zonder het antwoord.
//! - Het privégeheugen (geheugen, gesprekken, winkelgegevens) wordt hier nergens gelezen als inhoud;
//!   namen en adressen uit de eigen administratie worden alleen gebruikt om ze **weg te strepen**.

use std::sync::LazyLock;

use regex::Regex;
use rusqlite::{params, Connection};
use serde::Serialize;
use serde_json::{json, Value};

use crate::store::{append_log, now, Paths, Settings};
use crate::{werk, werkverslag};

fn err(e: rusqlite::Error) -> String {
    format!("Database: {e}")
}

fn re(p: &str) -> Regex {
    Regex::new(p).expect("vast patroon")
}

static POSTCODE: LazyLock<Regex> = LazyLock::new(|| re(r"\b[1-9]\d{3}\s?[A-Z]{2}\b"));
static STRAAT: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?i)\b[\p{L}.'-]{3,}(?:straat|laan|weg|plein|gracht|kade|dijk|singel|steeg|hof|pad|dreef|markt|plantsoen)\s+\d{1,4}\s?[a-z]?\b"));
static BESTELLING: LazyLock<Regex> =
    LazyLock::new(|| re(r"(?i)\b(?:bestel(?:ling|nummer)?|order(?:nummer)?|factuur(?:nummer)?|offerte(?:nummer)?|track(?:ing)?(?:code)?|klantnummer)\s*(?:nr\.?|nummer)?\s*[:#]?\s*[A-Z0-9][A-Z0-9-]{3,}\b|#\d{3,}\b"));
/// Wat na het opschonen nog op persoonsgegevens lijkt: dan gaat de bijdrage niet mee.
static TWIJFEL: LazyLock<Regex> = LazyLock::new(|| {
    re(r"(?i)@|\b\d{9,}\b|\b(?:dhr|mevr|mw|t\.a\.v|geboortedatum|geboren op|bsn|burgerservicenummer|paspoort|rijbewijs|iban|cvc|cvv|pincode)\b\.?")
});

/// Namen, adressen en nummers die ARNET zelf kent, om weg te strepen: (tekst, vervanging).
/// Alleen teksten van minstens 4 tekens, langste eerst (zodat "Bakkerij De Vries" vóór "De Vries" gaat).
pub fn bekend(conn: &Connection, settings: &Settings) -> Result<Vec<(String, &'static str)>, String> {
    let mut uit: Vec<(String, &'static str)> = Vec::new();
    let mut lees = |sql: &str, als: &'static str| -> Result<(), String> {
        let mut stmt = conn.prepare(sql).map_err(err)?;
        let rows = stmt.query_map([], |r| r.get::<_, Option<String>>(0)).map_err(err)?;
        for r in rows {
            for deel in r.map_err(err)?.unwrap_or_default().split(['\n', ',', ';']) {
                let t = deel.trim();
                if t.chars().count() >= 4 {
                    uit.push((t.to_string(), als));
                }
            }
        }
        Ok(())
    };
    lees("SELECT name FROM relations", "[naam]")?;
    lees("SELECT contact FROM relations", "[naam]")?;
    lees("SELECT address FROM relations", "[adres]")?;
    lees("SELECT kvk FROM relations", "[nummer]")?;
    lees("SELECT vat_id FROM relations", "[nummer]")?;
    lees("SELECT customer_name FROM invoices", "[naam]")?;
    lees("SELECT customer_address FROM invoices", "[adres]")?;
    lees("SELECT from_name FROM support_messages", "[naam]")?;
    lees("SELECT number FROM invoices", "[nummer]")?;
    lees("SELECT number FROM quotes", "[nummer]")?;
    lees("SELECT name FROM shopify_orders", "[nummer]")?;
    for (t, als) in [
        (&settings.company_name, "[bedrijf]"),
        (&settings.company_address, "[adres]"),
        (&settings.company_kvk, "[nummer]"),
        (&settings.company_vat_id, "[nummer]"),
        (&settings.shopify_shop, "[winkel]"),
    ] {
        for deel in t.split(['\n', ',', ';']) {
            let d = deel.trim();
            if d.chars().count() >= 4 {
                uit.push((d.to_string(), als));
            }
        }
    }
    uit.sort_by(|a, b| b.0.chars().count().cmp(&a.0.chars().count()).then_with(|| a.0.cmp(&b.0)));
    uit.dedup_by(|a, b| a.0.eq_ignore_ascii_case(&b.0));
    Ok(uit)
}

/// Eén tekst opschonen voor delen. `Err` met de reden als er daarna nog iets twijfelachtigs in staat.
pub fn opschonen(text: &str, bekend: &[(String, &'static str)], sleutels: &[String], thuis: Option<&str>) -> Result<String, String> {
    let mut t = werkverslag::schoon(text, sleutels, thuis);
    for (waarde, als) in bekend {
        // Hoofdletterongevoelig, letterlijk.
        t = Regex::new(&format!("(?i){}", regex::escape(waarde))).map_err(|e| e.to_string())?.replace_all(&t, *als).into_owned();
    }
    t = BESTELLING.replace_all(&t, "[nummer]").into_owned();
    t = STRAAT.replace_all(&t, "[adres]").into_owned();
    t = POSTCODE.replace_all(&t, "[postcode]").into_owned();
    if let Some(m) = TWIJFEL.find(&t) {
        return Err(format!("er staat na het opschonen nog iets in dat op persoonsgegevens lijkt (rond \"{}\")", m.as_str().trim()));
    }
    Ok(t)
}

/// Een bijdrage in de lokale lijst.
#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Bijdrage {
    pub id: i64,
    pub work_id: i64,
    /// "voorbeeld" (vraag, stappen en resultaat) of "vraag" (alleen de vraag van de gebruiker).
    pub soort: String,
    /// "klaar" (mag gedeeld worden), "verstuurd", "weggehouden" (door de gebruiker) of "afgekeurd" (door het filter).
    pub status: String,
    /// Waarom weggehouden of afgekeurd, of waarom alleen de vraag.
    pub reden: String,
    /// De opgeschoonde inhoud zoals die gedeeld zou worden (leeg bij "afgekeurd").
    pub inhoud: Value,
    pub created_at: String,
    /// Wanneer de bijdrage bij de leerbank is aangekomen (alleen bij "verstuurd").
    pub verstuurd_op: Option<String>,
    /// Waarom de laatste poging tot versturen of intrekken mislukte (leeg = geen fout).
    pub laatste_fout: String,
    /// Er is een poging tot versturen geweest waarvan de uitkomst niet zeker is: de bijdrage kan bij de
    /// leerbank staan. Opnieuw versturen kan veilig (dezelfde bijdrage komt hooguit één keer aan).
    pub onzeker: bool,
}

/// Overzicht voor het scherm.
#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Overzicht {
    pub aan: bool,
    /// Versturen bestaat (B291), maar alleen met de hand: per bijdrage, als de gebruiker erom vraagt.
    pub versturen_bestaat: bool,
    pub bijdragen: Vec<Bijdrage>,
}

fn rij(r: &rusqlite::Row) -> rusqlite::Result<Bijdrage> {
    let inhoud: String = r.get(5)?;
    Ok(Bijdrage { id: r.get(0)?, work_id: r.get(1)?, soort: r.get(2)?, status: r.get(3)?, reden: r.get(4)?, inhoud: serde_json::from_str(&inhoud).unwrap_or(Value::Null), created_at: r.get(6)?, verstuurd_op: r.get(7)?, laatste_fout: r.get(8)?, onzeker: r.get(9)? })
}

pub fn lijst(conn: &Connection) -> Result<Vec<Bijdrage>, String> {
    let mut stmt = conn.prepare("SELECT id, work_id, soort, status, reden, inhoud, created_at, verstuurd_op, laatste_fout, status = 'klaar' AND sleutel <> '' FROM leerbank_bijdragen ORDER BY id DESC").map_err(err)?;
    let rows = stmt.query_map([], rij).map_err(err)?;
    rows.collect::<Result<_, _>>().map_err(err)
}

pub fn overzicht(conn: &Connection, settings: &Settings) -> Result<Overzicht, String> {
    Ok(Overzicht { aan: settings.leerbank_delen, versturen_bestaat: true, bijdragen: lijst(conn)? })
}

const GEEN_TOESTEMMING: &str = "Bijdragen aan de leerbank staat uit. Zet het eerst aan bij Instellingen → AI & Agents; zonder jouw toestemming wordt er niets klaargezet";

/// Afgeronde hoofdopdrachten die nog niet in de lijst staan opschonen en klaarzetten. Geeft terug hoeveel er
/// klaar staan en hoeveel het filter heeft afgekeurd. Verstuurt niets.
pub fn klaarzetten(conn: &Connection, paths: &Paths, settings: &Settings) -> Result<(usize, usize), String> {
    if !settings.leerbank_delen {
        return Err(GEEN_TOESTEMMING.into());
    }
    let roots: Vec<i64> = conn
        .prepare("SELECT id FROM work_items WHERE parent_id IS NULL AND state IN (?1, ?2, ?3) AND created_by <> ?4 AND id NOT IN (SELECT work_id FROM leerbank_bijdragen) ORDER BY id")
        .map_err(err)?
        .query_map(params![werk::COMPLETED, werk::FAILED, werk::CANCELLED, werk::PROEFRIT], |r| r.get(0))
        .map_err(err)?
        .collect::<Result<_, _>>()
        .map_err(err)?;
    let (bekend, sleutels) = (bekend(conn, settings)?, crate::gevoelig::sleutels());
    let thuis = dirs::home_dir().map(|h| h.to_string_lossy().into_owned());
    let (mut klaar, mut afgekeurd) = (0, 0);
    for id in roots {
        let v = werkverslag::build(conn, settings, id, &sleutels, thuis.as_deref())?;
        let s = |t: &str| opschonen(t, &bekend, &sleutels, thuis.as_deref());
        // Uitvoer van een gesloten dienst of een onbekend model gaat niet mee: dan alleen de vraag.
        let (soort, reden_soort) = if v.geschikt_voor_training { ("voorbeeld", String::new()) } else { ("vraag", format!("alleen de vraag, zonder antwoord: {}", v.waarom_niet)) };
        let inhoud = (|| -> Result<Value, String> {
            let hoofd = v.opdrachten.first().ok_or("lege opdracht")?;
            let mut uit = json!({
                "soort": soort,
                "vraag": s(&hoofd.titel)?,
                "omschrijving": s(&hoofd.omschrijving)?,
                "criteria": s(&hoofd.criteria)?,
                "status": v.status,
                "oordeel": hoofd.oordeel,
            });
            if soort == "voorbeeld" {
                let mut stappen = Vec::new();
                for o in &v.opdrachten {
                    for st in &o.stappen {
                        stappen.push(json!({
                            "agent": o.agent, "soort": st.soort, "gereedschap": st.gereedschap,
                            "invoer": st.invoer.as_deref().map(s).transpose()?, "uitkomst": s(&st.uitkomst)?,
                            "gelukt": st.gelukt, "aanbieder": st.aanbieder, "model": st.model,
                        }));
                    }
                }
                uit["stappen"] = json!(stappen);
                uit["resultaat"] = json!(hoofd.resultaat.as_deref().map(s).transpose()?);
                uit["toelichting"] = json!(hoofd.toelichting.as_deref().map(s).transpose()?);
            }
            Ok(uit)
        })();
        let (status, reden, tekst) = match inhoud {
            Ok(i) => {
                klaar += 1;
                ("klaar", reden_soort, i.to_string())
            }
            Err(waarom) => {
                afgekeurd += 1;
                ("afgekeurd", format!("niet klaargezet: {waarom}"), "null".to_string())
            }
        };
        conn.execute(
            "INSERT INTO leerbank_bijdragen (work_id, soort, status, reden, inhoud, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![id, soort, status, reden, tekst, now()],
        )
        .map_err(err)?;
    }
    append_log(paths, "Gebruiker", "Leerbank: bijdragen klaargezet", &format!("{klaar} klaar, {afgekeurd} afgekeurd door het filter; er is niets verstuurd"))?;
    Ok((klaar, afgekeurd))
}

/// Eén bijdrage weghouden: die wordt nooit gedeeld en de opgeschoonde inhoud wordt gewist. Alleen voor een
/// bijdrage waarvoor nog geen poging tot versturen is gedaan; daarna is het "intrekken" (dat wist hem ook bij
/// de leerbank), zodat hier nooit iets lokaal verdwijnt dat elders nog staat.
pub fn weghouden(conn: &Connection, paths: &Paths, id: i64) -> Result<(), String> {
    let n = conn
        .execute("UPDATE leerbank_bijdragen SET status = 'weggehouden', reden = 'door jou weggehouden', inhoud = 'null' WHERE id = ?1 AND status = 'klaar' AND sleutel = ''", [id])
        .map_err(err)?;
    if n == 0 {
        let bezig: bool = conn.query_row("SELECT COUNT(*) FROM leerbank_bijdragen WHERE id = ?1 AND sleutel <> ''", [id], |r| r.get::<_, i64>(0)).map_err(err)? > 0;
        return Err(if bezig { "Deze bijdrage is al (mogelijk) verstuurd; gebruik \"Intrekken\" om hem ook bij de leerbank te wissen" } else { "Deze bijdrage staat niet (meer) klaar" }.into());
    }
    append_log(paths, "Gebruiker", "Leerbank: bijdrage weggehouden", &format!("bijdrage #{id}"))?;
    Ok(())
}

/// Alles wissen wat de computer nooit heeft verlaten (toestemming ingetrokken of gewoon opruimen). Bijdragen
/// die (mogelijk) verstuurd zijn blijven staan: die wist `leerbank_versturen::alles_wissen` pas nadat ze ook
/// bij de leerbank weg zijn. Geeft terug hoeveel er zijn gewist.
pub fn wissen(conn: &Connection, paths: &Paths) -> Result<usize, String> {
    let n = conn.execute("DELETE FROM leerbank_bijdragen WHERE sleutel = ''", []).map_err(err)?;
    let over: i64 = conn.query_row("SELECT COUNT(*) FROM leerbank_bijdragen", [], |r| r.get(0)).map_err(err)?;
    let detail = if over == 0 {
        format!("{n} bijdrage(n) gewist van deze computer; er was niets verstuurd")
    } else {
        format!("{n} niet-verstuurde bijdrage(n) gewist van deze computer; {over} (mogelijk) verstuurde bijdrage(n) staan er nog")
    };
    append_log(paths, "Gebruiker", "Leerbank: lijst gewist", &detail)?;
    Ok(n)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::open_in_memory;

    fn setup() -> (tempfile::TempDir, Paths, Connection) {
        let d = tempfile::tempdir().unwrap();
        let p = Paths { config_dir: d.path().join("c"), data_dir: d.path().join("d") };
        (d, p, open_in_memory().unwrap())
    }

    fn opdracht(conn: &Connection, titel: &str, omschrijving: &str, provider: &str, uitkomst: &str) -> i64 {
        conn.execute(
            "INSERT INTO work_items (agent_id, title, description, state, created_by, created_at, updated_at) VALUES ('finance', ?1, ?2, 'COMPLETED', 'gebruiker', ?3, ?3)",
            params![titel, omschrijving, now()],
        )
        .unwrap();
        let id = conn.last_insert_rowid();
        conn.execute("UPDATE work_items SET root_id = ?1, result = ?2 WHERE id = ?1", params![id, uitkomst]).unwrap();
        conn.execute(
            "INSERT INTO work_steps (item_id, at, kind, tool, input, output, ok, provider, model) VALUES (?1, ?2, 'gereedschap', 'gegevens.vraag', '{}', ?3, 1, ?4, 'm')",
            params![id, now(), uitkomst, provider],
        )
        .unwrap();
        id
    }

    #[test]
    fn opschonen_streept_bekende_namen_adressen_en_nummers_weg_en_keurt_twijfel_af() {
        let bekend = vec![("Bakkerij De Vries".to_string(), "[naam]"), ("Jan de Vries".to_string(), "[naam]"), ("INV-2026-0042".to_string(), "[nummer]")];
        let t = opschonen(
            "Mail bakkerij de vries (Jan de Vries, Dorpsstraat 12a, 1234 AB Utrecht) over factuur INV-2026-0042 en bestelling #10432; bel 0612345678.",
            &bekend,
            &[],
            None,
        )
        .unwrap();
        for weg in ["Vries", "Dorpsstraat", "1234 AB", "INV-2026", "10432", "0612345678"] {
            assert!(!t.contains(weg), "{weg} staat er nog in: {t}");
        }
        assert!(t.contains("[naam]") && t.contains("[adres]") && t.contains("[postcode]") && t.contains("[nummer]"), "{t}");
        // Gewone zakelijke tekst blijft leesbaar.
        assert_eq!(opschonen("Maak een productbeschrijving voor een blauwe winterjas van 79,95 euro.", &bekend, &[], None).unwrap(), "Maak een productbeschrijving voor een blauwe winterjas van 79,95 euro.");
        // Bij twijfel niet: een onbekende aanhef, een lang nummer of een los apenstaartje.
        assert!(opschonen("Stuur dit t.a.v. de boekhouder", &bekend, &[], None).unwrap_err().contains("persoonsgegevens"));
        assert!(opschonen("Klant 123456789012 belde", &bekend, &[], None).is_err());
        assert!(opschonen("Zijn BSN staat in het dossier", &bekend, &[], None).is_err());
        // Sleutels gaan er al eerder uit (zelfde filter als het werkverslag).
        let s = opschonen("token ghp_abcdefghijklmnopqrstuvwxyz0123456789 gebruikt", &bekend, &[], None).unwrap();
        assert!(!s.contains("ghp_"), "{s}");
    }

    #[test]
    fn klaarzetten_alleen_met_toestemming_en_er_wordt_niets_verstuurd() {
        let (_d, p, conn) = setup();
        conn.execute("INSERT INTO relations (kind, name, contact, email, phone, address, created_at) VALUES ('klant', 'Bakkerij De Vries', 'Jan de Vries', 'jan@voorbeeld.nl', '0612345678', 'Dorpsstraat 12, 1234 AB Utrecht', ?1)", [now()]).unwrap();
        let lokaal = opdracht(&conn, "Offerte voor Bakkerij De Vries", "Reken uit wat Jan de Vries moet betalen", "ollama", "Bakkerij De Vries betaalt 120 euro");
        let gesloten = opdracht(&conn, "Schrijf een nieuwsbrief", "Voor de zomeractie", "anthropic", "Beste klant, de zomer komt eraan");
        let twijfel = opdracht(&conn, "Brief t.a.v. de directie", "Schrijf een nette brief", "ollama", "Geachte directie");
        // Zonder toestemming gebeurt er niets.
        let uit = Settings::default();
        assert!(!uit.leerbank_delen);
        assert!(klaarzetten(&conn, &p, &uit).unwrap_err().contains("staat uit"));
        assert!(lijst(&conn).unwrap().is_empty());
        let ov = overzicht(&conn, &uit).unwrap();
        assert!(!ov.aan && ov.versturen_bestaat && ov.bijdragen.is_empty());
        // Met toestemming: opgeschoond klaargezet; gesloten model alleen als vraag; twijfel afgekeurd.
        let aan = Settings { leerbank_delen: true, ..Settings::default() };
        assert_eq!(klaarzetten(&conn, &p, &aan).unwrap(), (2, 1));
        let alle = lijst(&conn).unwrap();
        let van = |id: i64| alle.iter().find(|b| b.work_id == id).unwrap().clone();
        let a = van(lokaal);
        assert_eq!((a.soort.as_str(), a.status.as_str()), ("voorbeeld", "klaar"));
        let tekst = a.inhoud.to_string();
        assert!(!tekst.contains("Vries") && tekst.contains("[naam]") && tekst.contains("120 euro"), "{tekst}");
        assert_eq!(a.inhoud["stappen"][0]["aanbieder"], "ollama");
        let b = van(gesloten);
        assert_eq!((b.soort.as_str(), b.status.as_str()), ("vraag", "klaar"));
        assert!(b.reden.contains("niet voor modeltraining"), "{}", b.reden);
        assert!(b.inhoud.get("stappen").is_none() && b.inhoud.get("resultaat").is_none() && !b.inhoud.to_string().contains("zomer komt eraan"));
        assert_eq!(b.inhoud["vraag"], "Schrijf een nieuwsbrief");
        let c = van(twijfel);
        assert_eq!(c.status, "afgekeurd");
        assert!(c.inhoud.is_null() && c.reden.contains("niet klaargezet"), "{}", c.reden);
        // Nog een keer klaarzetten voegt niets dubbel toe.
        assert_eq!(klaarzetten(&conn, &p, &aan).unwrap(), (0, 0));
        assert_eq!(lijst(&conn).unwrap().len(), 3);
        // Weghouden wist de inhoud; een afgekeurde of al weggehouden bijdrage kan niet nog eens.
        weghouden(&conn, &p, a.id).unwrap();
        let weg = lijst(&conn).unwrap().into_iter().find(|x| x.id == a.id).unwrap();
        assert!(weg.status == "weggehouden" && weg.inhoud.is_null());
        assert!(weghouden(&conn, &p, a.id).is_err() && weghouden(&conn, &p, c.id).is_err());
        // Wissen haalt alles van de computer; het logboek zegt eerlijk dat er niets verstuurd is.
        assert_eq!(wissen(&conn, &p).unwrap(), 3);
        assert!(lijst(&conn).unwrap().is_empty());
        let log = std::fs::read_to_string(p.log_file()).unwrap();
        assert!(log.contains("er is niets verstuurd") && log.contains("er was niets verstuurd") && !log.contains("Vries"), "{log}");
    }

    #[test]
    fn dit_bestand_bevat_geen_netwerkcode() {
        let bron = include_str!("leerbank.rs");
        let code = bron.split("#[cfg(test)]").next().unwrap();
        for verboden in ["http::", "ureq", "reqwest", "supabase", "TcpStream", "account::"] {
            assert!(!code.contains(verboden), "{verboden} hoort niet in dit bestand: versturen staat apart in leerbank_versturen.rs");
        }
    }
}
