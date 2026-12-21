//! ARIA leert van wat je doet (ARIA-interview ronde 3, optie A): een reden bij het afwijzen van een goedkeuring,
//! en bij een duidelijk patroon één geheugenvoorstel voor die agent.
//!
//! - Bij afwijzen kiest de gebruiker met één tik een reden (mag ook overslaan). De reden staat bij de goedkeuring
//!   (`approvals.reject_reason` / `reject_note`) en in het actielogboek.
//! - Patroon: binnen `PATROON_DAGEN` dagen `PATROON_AANTAL` keer dezelfde **inhoudelijke** reden bij hetzelfde soort
//!   werk (zelfde agent, zelfde soort goedkeuring, zelfde platform; demo telt nooit mee). Dan stelt ARNET via de
//!   bestaande weg (`brain_core::verzoek` → `geheugen::propose`, één brein: B208) één herinnering voor die agent voor.
//!   Die wacht altijd op de gebruiker; er wordt nooit iets vanzelf opgeslagen of goedgekeurd.
//! - "Niet nu" zegt iets over het moment, niet over het werk, en "Anders…" is vrije tekst die ARNET niet betrouwbaar
//!   kan groeperen: die twee maken nooit een patroon.
//! - Eén voorstel per patroon, ooit: een markering in `afwijs_patronen` houdt bij dat het al is voorgesteld. Wist of
//!   negeert de gebruiker het voorstel (of vervalt het), dan komt het niet terug. Staat hetzelfde al in het geheugen
//!   (`geheugen::propose` weigert dubbele), dan ook niet.

use crate::approvals::{Approval, AFGEWEZEN};
use crate::db::err;
use crate::geheugen::{looks_secret, Memory, NewMemory};
use crate::store::{append_log, now, Paths};
use rusqlite::{params, Connection, OptionalExtension};

/// Vaste afwijsredenen: code (opgeslagen) en tekst (getoond en in het logboek).
pub const REDENEN: [(&str, &str); 6] = [
    ("te_streng", "Toon te streng"),
    ("te_lang", "Te lang"),
    ("te_kort", "Te kort"),
    ("klopt_niet", "Klopt niet / verkeerde gegevens"),
    ("niet_nu", "Niet nu"),
    ("anders", "Anders"),
];

/// Alleen deze redenen zeggen iets over hoe het werk gedaan moet worden, en kunnen dus een patroon vormen.
pub const PATROON_REDENEN: [&str; 4] = ["te_streng", "te_lang", "te_kort", "klopt_niet"];
/// Zo vaak dezelfde reden voordat ARNET een herinnering voorstelt.
pub const PATROON_AANTAL: usize = 3;
/// Binnen zoveel dagen (gerekend vanaf het moment van afwijzen).
pub const PATROON_DAGEN: i64 = 30;
/// Een eigen toelichting bij "Anders…" is kort.
pub const TOELICHTING_MAX: usize = 120;

pub fn label(code: &str) -> Option<&'static str> {
    REDENEN.iter().find(|(c, _)| *c == code).map(|(_, l)| *l)
}

/// Controleert reden en toelichting en geeft ze netjes terug. Alleen een toelichting zonder reden telt als "Anders…".
pub fn controleer(reden: Option<&str>, toelichting: Option<&str>) -> Result<(Option<String>, Option<String>), String> {
    let reden = reden.map(str::trim).filter(|r| !r.is_empty());
    let toelichting = toelichting.map(|t| t.split_whitespace().collect::<Vec<_>>().join(" ")).filter(|t| !t.is_empty());
    if let Some(t) = &toelichting {
        if t.chars().count() > TOELICHTING_MAX {
            return Err(format!("Houd de toelichting kort (hooguit {TOELICHTING_MAX} tekens)"));
        }
        if looks_secret(t) {
            return Err("Dit lijkt op een sleutel of wachtwoord. Dat wordt nooit bewaard; laat het weg uit de toelichting".into());
        }
    }
    let reden = match (reden, &toelichting) {
        (Some(r), _) if label(r).is_none() => return Err(format!("Onbekende afwijsreden: {r}")),
        (Some(r), _) => Some(r.to_string()),
        (None, Some(_)) => Some("anders".to_string()),
        (None, None) => None,
    };
    Ok((reden, toelichting))
}

/// De reden zoals die in het actielogboek komt ("reden: Te lang", "reden: Anders: …").
pub fn log_tekst(reden: Option<&str>, toelichting: Option<&str>) -> Option<String> {
    let l = label(reden?)?;
    Some(match toelichting {
        Some(t) => format!("reden: {l}: {t}"),
        None => format!("reden: {l}"),
    })
}

fn sleutel(a: &Approval, reden: &str) -> String {
    format!("{}|{}|{}|{}", a.agent_id, a.kind, a.platform.as_deref().unwrap_or(""), reden)
}

/// Zoveel afgewezen momenten noemt de bron hooguit; de rest wordt "en nog N".
const BRON_MOMENTEN: usize = 8;
/// De bron van een herinnering is hooguit zoveel tekens (`geheugen::insert` knipt daar af).
pub const BRON_MAX: usize = 300;
const MAANDEN: [&str; 12] = ["jan", "feb", "mrt", "apr", "mei", "jun", "jul", "aug", "sep", "okt", "nov", "dec"];

/// De bron van een voorstel: alleen de dagen (lokale tijd) en de nummers van de afgewezen goedkeuringen, nooit de
/// titels. De bron gaat mee in elke vraag aan de AI waarin de herinnering gebruikt wordt; titels kunnen klantnamen of
/// bedragen bevatten. Voorbeeld: "Afwijsredenen bij Goedkeuringen: afgewezen op 3, 5 en 8 dec (#12, #15, #19)".
/// `momenten`: (id, decided_at in UTC), in willekeurige volgorde.
pub fn bron(momenten: &[(i64, String)]) -> String {
    use chrono::{Datelike, TimeZone};
    let mut lijst: Vec<(i64, chrono::DateTime<chrono::Local>)> = momenten
        .iter()
        .filter_map(|(id, d)| chrono::DateTime::parse_from_rfc3339(d).ok().map(|t| (*id, chrono::Local.from_utc_datetime(&t.naive_utc()))))
        .collect();
    lijst.sort_by_key(|(id, t)| (*t, *id));
    // De nieuwste momenten tellen het zwaarst; de oudste vallen eerst weg.
    let weg = lijst.len().saturating_sub(BRON_MOMENTEN);
    let getoond = &lijst[weg..];
    let dagen: Vec<String> = getoond
        .iter()
        .enumerate()
        .map(|(i, (_, t))| {
            let volgende_zelfde_maand = getoond.get(i + 1).is_some_and(|(_, v)| v.month() == t.month() && v.year() == t.year());
            if volgende_zelfde_maand { t.day().to_string() } else { format!("{} {}", t.day(), MAANDEN[t.month0() as usize]) }
        })
        .collect();
    let dagen = match dagen.split_last() {
        Some((laatste, rest)) if !rest.is_empty() => format!("{} en {laatste}", rest.join(", ")),
        Some((laatste, _)) => laatste.clone(),
        None => String::new(),
    };
    let ids: Vec<String> = getoond.iter().map(|(id, _)| format!("#{id}")).collect();
    let meer = if weg > 0 { format!(" en nog {weg} eerder") } else { String::new() };
    let tekst = format!("Afwijsredenen bij Goedkeuringen: afgewezen op {dagen} ({}){meer}", ids.join(", "));
    tekst.chars().take(BRON_MAX).collect()
}

/// Wat de agent voortaan anders doet, in gewone taal. Kort en per reden duidelijk anders, zodat de dubbel-controle
/// van het geheugen (`lijkt_op`, 80% dezelfde woorden) twee verschillende patronen niet als hetzelfde ziet. Zonder
/// getallen en ontkenningen, zodat een gelijke herinnering die de gebruiker zelf schreef wél als dubbel telt.
/// Geeft soort herinnering, korte titel en inhoud.
fn regel(reden: &str, agent: &str, soort: &str) -> (&'static str, &'static str, String) {
    match reden {
        "te_streng" => ("voorkeur", "toon vriendelijker", format!("{agent}, {soort}: houd de toon vriendelijk en minder streng (eerder afgewezen als te streng).")),
        "te_lang" => ("voorkeur", "korter schrijven", format!("{agent}, {soort}: houd het kort en bondig (eerder afgewezen als te lang).")),
        "te_kort" => ("voorkeur", "meer uitleg geven", format!("{agent}, {soort}: geef meer uitleg en details (eerder afgewezen als te kort).")),
        _ => (
            "les",
            "gegevens extra nakijken",
            format!("{agent}, {soort}: controleer bedragen, namen en datums extra goed voordat je iets ter goedkeuring voorlegt (eerder afgewezen wegens fouten in de gegevens)."),
        ),
    }
}

/// Kijk na een afwijzing met reden of er een patroon is, en stel dan (één keer) een herinnering voor.
/// Geeft het nieuwe voorstel terug, of `None` als er (nog) niets voor te stellen valt.
///
/// Demo-goedkeuringen tellen nooit mee: een voorbeeld uit de demo-modus is geen echt werk en mag geen echte
/// herinnering opleveren.
pub fn leer(conn: &Connection, paths: &Paths, a: &Approval) -> Result<Option<Memory>, String> {
    let Some(reden) = a.reject_reason.as_deref() else { return Ok(None) };
    if a.demo || a.status != AFGEWEZEN || !PATROON_REDENEN.contains(&reden) {
        return Ok(None);
    }
    let key = sleutel(a, reden);
    let al: Option<String> = conn
        .query_row("SELECT sleutel FROM afwijs_patronen WHERE sleutel = ?1", [&key], |r| r.get(0))
        .optional()
        .map_err(err)?;
    if al.is_some() {
        return Ok(None);
    }
    let grens = (chrono::Utc::now() - chrono::Duration::days(PATROON_DAGEN)).to_rfc3339_opts(chrono::SecondsFormat::Secs, true);
    let mut stmt = conn
        .prepare(
            "SELECT ap.id, ap.decided_at FROM approvals ap LEFT JOIN tasks t ON t.id = ap.task_id \
             WHERE ap.status = ?1 AND ap.agent_id = ?2 AND ap.kind = ?3 AND IFNULL(ap.platform, '') = ?4 AND ap.reject_reason = ?5 \
             AND COALESCE(t.demo, 0) = 0 AND ap.decided_at >= ?6",
        )
        .map_err(err)?;
    let momenten: Vec<(i64, String)> = stmt
        .query_map(params![AFGEWEZEN, a.agent_id, a.kind, a.platform.as_deref().unwrap_or(""), reden, grens], |r| Ok((r.get(0)?, r.get(1)?)))
        .map_err(err)?
        .collect::<Result<_, _>>()
        .map_err(err)?;
    if momenten.len() < PATROON_AANTAL {
        return Ok(None);
    }
    let soort = match (a.kind.as_str(), a.platform_label.as_deref()) {
        ("uitgave", Some(p)) => format!("uitgaven op {p}"),
        ("uitgave", None) => "uitgaven".to_string(),
        (_, Some(p)) => format!("acties op {p}"),
        _ => "acties".to_string(),
    };
    let (kind, kort, content) = regel(reden, &a.agent_name, &soort);
    let n = momenten.len();
    let wat = label(reden).unwrap_or(reden).to_lowercase();
    let herinnering = NewMemory {
        agent_id: Some(a.agent_id.clone()),
        kind: kind.into(),
        // Het soort werk als onderscheid: twee patronen bij ander werk zijn nooit dubbel (`geheugen::dubbel`).
        project: format!("Goedkeuringen: {soort}"),
        title: format!("{} · {soort}: {kort} ({n}× afgewezen als {wat})", a.agent_name),
        content,
        source: bron(&momenten),
        checked_at: None,
        geldig_tot: None,
    };
    let markeer = |memory_id: Option<i64>| {
        conn.execute(
            "INSERT OR IGNORE INTO afwijs_patronen (sleutel, agent_id, memory_id, created_at) VALUES (?1, ?2, ?3, ?4)",
            params![key, a.agent_id, memory_id, now()],
        )
        .map_err(err)
    };
    match crate::brain_core::verzoek(conn, paths, crate::brain_core::Verzoek::StelHerinneringVoor { herinnering: &herinnering, door: "ARNET" }) {
        Ok(crate::brain_core::Antwoord::Herinnering(m)) => {
            markeer(Some(m.id))?;
            append_log(paths, "ARNET", "Patroon in afwijzingen herkend", &format!("{} ({n}× {wat}): herinnering voorgesteld, wacht op jou", a.agent_name))?;
            Ok(Some(m))
        }
        Ok(_) => Ok(None),
        // Staat (bijna) hetzelfde al in het geheugen: niet nog eens voorstellen, ook later niet.
        Err(e) if e.starts_with("Dit staat al in het geheugen") => {
            markeer(None)?;
            Ok(None)
        }
        Err(e) => Err(e),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::approvals::{self, Request, ACTIE, GOEDGEKEURD};
    use crate::db::open_in_memory;
    use crate::store::{read_log, set_emergency_stop};
    use crate::{geheugen, tasks};
    use chrono::TimeZone;

    fn setup() -> (tempfile::TempDir, Paths, Connection) {
        let d = tempfile::tempdir().unwrap();
        let p = Paths { config_dir: d.path().join("c"), data_dir: d.path().join("d") };
        (d, p, open_in_memory().unwrap())
    }

    fn vraag(conn: &Connection, p: &Paths, agent: &str, titel: &str) -> Approval {
        let t = tasks::create(conn, agent, "Taak", "", false).unwrap().id;
        approvals::request(conn, p, Request { task_id: t, agent_id: agent, kind: ACTIE, title: titel, detail: "geheim detail", amount_cents: None, platform: None }).unwrap()
    }

    fn wijs_af(conn: &Connection, p: &Paths, agent: &str, titel: &str, reden: Option<&str>) -> Approval {
        let a = vraag(conn, p, agent, titel);
        approvals::decide_met_reden(conn, p, a.id, false, "gebruiker", reden, None).unwrap()
    }

    fn voorstellen(conn: &Connection) -> Vec<Memory> {
        geheugen::voorstellen(conn).unwrap()
    }

    #[test]
    fn reden_wordt_bewaard_en_staat_in_het_logboek() {
        let (_d, p, conn) = setup();
        let a = wijs_af(&conn, &p, "facturatie", "Herinnering factuur", Some("te_streng"));
        assert_eq!(a.status, AFGEWEZEN);
        assert_eq!((a.reject_reason.as_deref(), a.reject_note.as_deref()), (Some("te_streng"), None));
        assert_eq!(approvals::get(&conn, a.id).unwrap().reject_reason.as_deref(), Some("te_streng"));
        let log = &read_log(&p, 1).unwrap()[0];
        assert_eq!(log.action, "Afgewezen");
        assert!(log.detail.contains("reden: Toon te streng"), "{}", log.detail);
        // "Anders…" met een korte eigen toelichting.
        let b = vraag(&conn, &p, "facturatie", "Nog een");
        let b = approvals::decide_met_reden(&conn, &p, b.id, false, "gebruiker", Some("anders"), Some("  verkeerde   klant ")).unwrap();
        assert_eq!((b.reject_reason.as_deref(), b.reject_note.as_deref()), (Some("anders"), Some("verkeerde klant")));
        assert!(read_log(&p, 1).unwrap()[0].detail.contains("reden: Anders: verkeerde klant"));
        // Zonder reden (overslaan) kan ook; dan staat er niets bij.
        let c = wijs_af(&conn, &p, "facturatie", "Derde", None);
        assert_eq!((c.reject_reason, c.reject_note), (None, None));
        assert!(!read_log(&p, 1).unwrap()[0].detail.contains("reden:"));
    }

    #[test]
    fn onjuiste_of_gevoelige_reden_wordt_geweigerd_en_er_verandert_niets() {
        let (_d, p, conn) = setup();
        let a = vraag(&conn, &p, "facturatie", "Mail");
        assert!(approvals::decide_met_reden(&conn, &p, a.id, false, "gebruiker", Some("boos"), None).unwrap_err().contains("Onbekende afwijsreden"));
        let lang = "x".repeat(TOELICHTING_MAX + 1);
        assert!(approvals::decide_met_reden(&conn, &p, a.id, false, "gebruiker", Some("anders"), Some(&lang)).unwrap_err().contains("kort"));
        assert!(approvals::decide_met_reden(&conn, &p, a.id, false, "gebruiker", Some("anders"), Some("wachtwoord: hunter2")).unwrap_err().contains("sleutel of wachtwoord"));
        assert_eq!(approvals::get(&conn, a.id).unwrap().status, approvals::WACHT, "na een geweigerde reden wacht hij nog");
        // Goedkeuren met een reden: de reden telt niet.
        let g = approvals::decide_met_reden(&conn, &p, a.id, true, "gebruiker", Some("te_streng"), None).unwrap();
        assert_eq!((g.status.as_str(), g.reject_reason), (GOEDGEKEURD, None));
    }

    #[test]
    fn drie_keer_dezelfde_reden_geeft_precies_een_voorstel_met_de_momenten() {
        let (_d, p, conn) = setup();
        let a1 = wijs_af(&conn, &p, "facturatie", "Herinnering aan jan@voorbeeld.nl", Some("te_streng"));
        let a2 = wijs_af(&conn, &p, "facturatie", "Herinnering Jansen BV €1.234,56", Some("te_streng"));
        assert!(voorstellen(&conn).is_empty(), "2× is nog geen patroon");
        assert_eq!(a2.memory_proposal, None);
        let a3 = wijs_af(&conn, &p, "facturatie", "Herinnering Pietersen", Some("te_streng"));
        let v = voorstellen(&conn);
        assert_eq!(v.len(), 1, "3× = één voorstel");
        let m = &v[0];
        assert_eq!(a3.memory_proposal, Some(m.id), "de uitkomst van de afwijzing noemt het voorstel");
        assert!(!m.approved, "nooit vanzelf goedgekeurd");
        assert_eq!((m.agent_id.as_deref(), m.kind.as_str(), m.created_by.as_str()), (Some("facturatie"), "voorkeur", "ARNET"));
        assert!(m.title.contains("Facturatie") && m.title.contains("3× afgewezen als toon te streng"), "{}", m.title);
        assert!(m.content.contains("toon vriendelijk"), "{}", m.content);
        // De momenten: alleen dag (lokale tijd) en nummer, nooit de titels.
        let vandaag = chrono::Local::now();
        let dag = format!("{} {}", chrono::Datelike::day(&vandaag), MAANDEN[chrono::Datelike::month0(&vandaag) as usize]);
        assert!(m.source.contains(&dag), "lokale dag van de momenten: {}", m.source);
        assert!(m.source.contains(&format!("(#{}, #{}, #{})", a1.id, a2.id, a3.id)), "{}", m.source);
        for geheim in ["Pietersen", "Jansen", "1.234", "1234", "voorbeeld.nl", "Herinnering", "geheim detail"] {
            for veld in [&m.title, &m.content, &m.source] {
                assert!(!veld.contains(geheim), "{geheim} mag niet in het voorstel: {veld}");
            }
        }
        assert!(read_log(&p, 3).unwrap().iter().any(|l| l.action == "Patroon in afwijzingen herkend"));
        // Een vierde keer: niet nog een voorstel.
        let a4 = wijs_af(&conn, &p, "facturatie", "Herinnering vier", Some("te_streng"));
        assert_eq!((voorstellen(&conn).len(), a4.memory_proposal), (1, None));
    }

    #[test]
    fn demo_afwijzingen_maken_nooit_een_echt_voorstel() {
        let (_d, p, conn) = setup();
        for i in 0..4 {
            let t = tasks::create(&conn, "facturatie", "Voorbeeld", "", true).unwrap().id;
            let a = approvals::request(&conn, &p, Request { task_id: t, agent_id: "facturatie", kind: ACTIE, title: &format!("Demo {i}"), detail: "", amount_cents: None, platform: None }).unwrap();
            assert!(a.demo);
            let d = approvals::decide_met_reden(&conn, &p, a.id, false, "gebruiker", Some("te_streng"), None).unwrap();
            assert_eq!(d.reject_reason.as_deref(), Some("te_streng"), "de reden wordt wel bewaard");
        }
        assert!(voorstellen(&conn).is_empty());
        // Twee echte afwijzingen erbij: de demo telt niet mee, dus nog steeds geen patroon.
        wijs_af(&conn, &p, "facturatie", "Echt 1", Some("te_streng"));
        wijs_af(&conn, &p, "facturatie", "Echt 2", Some("te_streng"));
        assert!(voorstellen(&conn).is_empty());
        let marks: i64 = conn.query_row("SELECT COUNT(*) FROM afwijs_patronen", [], |r| r.get(0)).unwrap();
        assert_eq!(marks, 0);
    }

    #[test]
    fn ander_patroon_bij_dezelfde_agent_geeft_een_tweede_voorstel() {
        let (_d, p, conn) = setup();
        for i in 0..3 {
            wijs_af(&conn, &p, "marketing", &format!("Lang {i}"), Some("te_lang"));
        }
        for i in 0..3 {
            wijs_af(&conn, &p, "marketing", &format!("Kort {i}"), Some("te_kort"));
        }
        assert_eq!(voorstellen(&conn).len(), 2, "te lang en te kort zijn verschillende patronen");
        // Zelfde reden, ander soort werk (uitgaven op Meta Ads): ook een eigen voorstel.
        for i in 0..3 {
            let t = tasks::create(&conn, "marketing", "Taak", "", false).unwrap().id;
            let u = approvals::request(&conn, &p, Request { task_id: t, agent_id: "marketing", kind: approvals::UITGAVE, title: &format!("Budget {i}"), detail: "", amount_cents: Some(100), platform: Some("meta_ads") }).unwrap();
            assert_eq!(u.status, approvals::WACHT);
            approvals::decide_met_reden(&conn, &p, u.id, false, "gebruiker", Some("te_lang"), None).unwrap();
        }
        let v = voorstellen(&conn);
        assert_eq!(v.len(), 3, "{v:#?}");
        assert!(v.iter().any(|m| m.title.contains("uitgaven op Meta Ads") && m.content.contains("uitgaven op Meta Ads")));
        // Een eigen herinnering met dezelfde strekking (zonder onderwerp) telt nog steeds als dubbel; zie
        // `staat_het_al_in_het_geheugen_dan_geen_voorstel`. Koppelingsvoorkeuren blijven zonder deze voorstellen.
        assert!(geheugen::list_connector_preferences(&conn, None).unwrap().is_empty());
    }

    #[test]
    fn bron_past_altijd_en_noemt_de_rest() {
        let momenten: Vec<(i64, String)> = (1..=40)
            .map(|i| (100_000 + i, (chrono::Utc::now() - chrono::Duration::hours(40 - i)).to_rfc3339_opts(chrono::SecondsFormat::Secs, true)))
            .collect();
        let b = bron(&momenten);
        assert!(b.chars().count() <= BRON_MAX, "{} tekens: {b}", b.chars().count());
        assert!(b.contains("en nog 32 eerder") && b.contains("#100040") && !b.contains("#100032,"), "{b}");
        assert!(bron(&momenten[..3]).starts_with("Afwijsredenen bij Goedkeuringen: afgewezen op "));
        // Zelfde maand: de maand één keer, aan het eind.
        let drie = vec![(12, "2026-12-03T10:00:00Z".to_string()), (15, "2026-12-05T10:00:00Z".to_string()), (19, "2026-12-08T10:00:00Z".to_string())];
        assert_eq!(bron(&drie), "Afwijsredenen bij Goedkeuringen: afgewezen op 3, 5 en 8 dec (#12, #15, #19)");
    }

    #[test]
    fn bron_gebruikt_de_lokale_dag() {
        // 23:30 UTC is in Amsterdam (en elke tijdzone ten oosten van UTC) al de volgende dag.
        let m = vec![(1, "2026-12-03T23:30:00Z".to_string())];
        let lokaal = chrono::Local.from_utc_datetime(&chrono::NaiveDate::from_ymd_opt(2026, 12, 3).unwrap().and_hms_opt(23, 30, 0).unwrap());
        let verwacht = format!("op {} dec", chrono::Datelike::day(&lokaal));
        assert!(bron(&m).contains(&verwacht), "{} verwacht {verwacht}", bron(&m));
    }

    #[test]
    fn andere_agent_of_soort_telt_apart() {
        let (_d, p, conn) = setup();
        wijs_af(&conn, &p, "marketing", "A", Some("te_lang"));
        wijs_af(&conn, &p, "marketing", "B", Some("te_lang"));
        // Andere agent, zelfde reden.
        wijs_af(&conn, &p, "facturatie", "C", Some("te_lang"));
        // Zelfde agent, andere soort goedkeuring (uitgave in plaats van actie).
        let t = tasks::create(&conn, "marketing", "Taak", "", false).unwrap().id;
        let u = approvals::request(&conn, &p, Request { task_id: t, agent_id: "marketing", kind: approvals::UITGAVE, title: "D", detail: "", amount_cents: Some(100), platform: None }).unwrap();
        assert_eq!(u.status, approvals::WACHT);
        approvals::decide_met_reden(&conn, &p, u.id, false, "gebruiker", Some("te_lang"), None).unwrap();
        // Zelfde agent en soort, andere reden.
        wijs_af(&conn, &p, "marketing", "E", Some("te_kort"));
        assert!(voorstellen(&conn).is_empty());
        wijs_af(&conn, &p, "marketing", "F", Some("te_lang"));
        let v = voorstellen(&conn);
        assert_eq!(v.len(), 1);
        assert_eq!(v[0].agent_id.as_deref(), Some("marketing"));
        assert!(v[0].content.contains("Marketing, acties:"), "{}", v[0].content);
    }

    #[test]
    fn ouder_dan_dertig_dagen_telt_niet() {
        let (_d, p, conn) = setup();
        let a = wijs_af(&conn, &p, "facturatie", "Oud", Some("klopt_niet"));
        let oud = (chrono::Utc::now() - chrono::Duration::days(PATROON_DAGEN + 1)).to_rfc3339_opts(chrono::SecondsFormat::Secs, true);
        conn.execute("UPDATE approvals SET decided_at = ?1 WHERE id = ?2", params![oud, a.id]).unwrap();
        wijs_af(&conn, &p, "facturatie", "Nieuw 1", Some("klopt_niet"));
        wijs_af(&conn, &p, "facturatie", "Nieuw 2", Some("klopt_niet"));
        assert!(voorstellen(&conn).is_empty(), "de oude telt niet mee");
        wijs_af(&conn, &p, "facturatie", "Nieuw 3", Some("klopt_niet"));
        let v = voorstellen(&conn);
        assert_eq!(v.len(), 1);
        assert_eq!(v[0].kind, "les");
        assert!(!v[0].source.contains("Oud"), "{}", v[0].source);
    }

    #[test]
    fn niet_nu_anders_en_zonder_reden_maken_geen_patroon() {
        let (_d, p, conn) = setup();
        for i in 0..4 {
            wijs_af(&conn, &p, "facturatie", &format!("Niet nu {i}"), Some("niet_nu"));
            let a = vraag(&conn, &p, "facturatie", &format!("Anders {i}"));
            approvals::decide_met_reden(&conn, &p, a.id, false, "gebruiker", Some("anders"), Some("te duur")).unwrap();
            wijs_af(&conn, &p, "facturatie", &format!("Zonder {i}"), None);
        }
        assert!(voorstellen(&conn).is_empty());
    }

    #[test]
    fn goedkeuren_maakt_geen_patroon() {
        let (_d, p, conn) = setup();
        for i in 0..3 {
            let a = vraag(&conn, &p, "facturatie", &format!("G {i}"));
            approvals::decide_met_reden(&conn, &p, a.id, true, "gebruiker", Some("te_streng"), None).unwrap();
        }
        assert!(voorstellen(&conn).is_empty());
    }

    #[test]
    fn na_wissen_niet_opnieuw_voorstellen() {
        let (_d, p, conn) = setup();
        for i in 0..3 {
            wijs_af(&conn, &p, "facturatie", &format!("H {i}"), Some("te_streng"));
        }
        let m = voorstellen(&conn).pop().unwrap();
        geheugen::delete(&conn, &p, m.id).unwrap();
        for i in 3..7 {
            wijs_af(&conn, &p, "facturatie", &format!("H {i}"), Some("te_streng"));
        }
        assert!(voorstellen(&conn).is_empty(), "gewist = niet opnieuw voorstellen");
    }

    #[test]
    fn staat_het_al_in_het_geheugen_dan_geen_voorstel() {
        let (_d, p, conn) = setup();
        geheugen::add(
            &conn,
            &p,
            &NewMemory { agent_id: Some("facturatie".into()), kind: "voorkeur".into(), project: String::new(), title: "Toon".into(), content: "Houd de toon vriendelijk en minder streng".into(), source: String::new(), checked_at: None, geldig_tot: None },
        )
        .unwrap();
        for i in 0..3 {
            wijs_af(&conn, &p, "facturatie", &format!("H {i}"), Some("te_streng"));
        }
        assert!(voorstellen(&conn).is_empty());
        let marks: i64 = conn.query_row("SELECT COUNT(*) FROM afwijs_patronen WHERE memory_id IS NULL", [], |r| r.get(0)).unwrap();
        assert_eq!(marks, 1, "gemarkeerd, zodat het later ook niet komt");
    }

    #[test]
    fn bij_de_noodstop_blijft_de_afwijzing_staan_en_komt_het_voorstel_later() {
        let (_d, p, conn) = setup();
        let a = vraag(&conn, &p, "facturatie", "1");
        let b = vraag(&conn, &p, "facturatie", "2");
        let c = vraag(&conn, &p, "facturatie", "3");
        approvals::decide_met_reden(&conn, &p, a.id, false, "gebruiker", Some("te_kort"), None).unwrap();
        approvals::decide_met_reden(&conn, &p, b.id, false, "gebruiker", Some("te_kort"), None).unwrap();
        set_emergency_stop(&p, true, "test").unwrap();
        let c = approvals::decide_met_reden(&conn, &p, c.id, false, "gebruiker", Some("te_kort"), None).unwrap();
        assert_eq!(c.status, AFGEWEZEN);
        assert!(voorstellen(&conn).is_empty());
        set_emergency_stop(&p, false, "test").unwrap();
        wijs_af(&conn, &p, "facturatie", "4", Some("te_kort"));
        assert_eq!(voorstellen(&conn).len(), 1);
    }
}
