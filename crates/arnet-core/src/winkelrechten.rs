//! Rechten per winkel ontdekken (B321, fase 3 van het plan Autonomous Business OS).
//!
//! Wat ARNET per gekoppelde winkel echt mag, vóórdat je iets probeert:
//! - **Shopify:** de toegekende rechten lezen (`currentAppInstallation { accessScopes }`, alleen lezen) en per
//!   handeling zeggen of het recht er is (`write_products`, `write_inventory`, …) en hoe je het aanzet.
//! - **bol.com, WooCommerce, Amazon** geven geen lijst met rechten. Daar zegt ARNET eerlijk "onbekend tot de eerste
//!   wijziging", behalve als lezen al werkte (dan "ja") of een eerdere wijziging werd geweigerd om rechten (dan "nee").
//! - Schrijft niets naar een winkel.

use crate::store::{now, Settings};
use rusqlite::{params, Connection, OptionalExtension};
use serde::Serialize;
use serde_json::json;

fn err(e: rusqlite::Error) -> String {
    e.to_string()
}

pub const JA: &str = "ja";
pub const NEE: &str = "nee";
pub const ONBEKEND: &str = "onbekend";

/// Eén handeling in één winkel.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Right {
    /// lezen, prijs, voorraad, publiceren.
    pub action: String,
    /// ja, nee of onbekend.
    pub state: String,
    /// Uitleg of wat je moet doen.
    pub hint: String,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct ShopRights {
    pub platform: String,
    pub name: String,
    pub connected: bool,
    pub rights: Vec<Right>,
    /// Wanneer de rechten voor het laatst echt zijn gecontroleerd (alleen Shopify).
    pub checked_at: Option<String>,
    pub note: String,
}

fn r(action: &str, state: &str, hint: &str) -> Right {
    Right { action: action.into(), state: state.into(), hint: hint.into() }
}

/// Shopify: de toegekende rechten (alleen lezen).
pub fn shopify_scopes(base: &str, token: &str) -> Result<Vec<String>, String> {
    let d = crate::shopify::graphql(base, token, "query ArnetRechten { currentAppInstallation { accessScopes { handle } } }", json!({}))?;
    Ok(d["currentAppInstallation"]["accessScopes"].as_array().into_iter().flatten().filter_map(|s| s["handle"].as_str().map(str::to_string)).collect())
}

/// Bewaart de uitkomst van een controle (lijst rechten of een fout).
pub fn store(conn: &Connection, platform: &str, scopes: Result<&[String], &str>) -> Result<(), String> {
    let (list, error) = match scopes {
        Ok(s) => (serde_json::to_string(s).unwrap_or_default(), None),
        Err(e) => (String::new(), Some(e.to_string())),
    };
    conn.execute(
        "INSERT INTO shop_caps (platform, scopes, error, checked_at) VALUES (?1, ?2, ?3, ?4)
         ON CONFLICT(platform) DO UPDATE SET scopes = CASE WHEN ?3 IS NULL THEN ?2 ELSE scopes END, error = ?3, checked_at = ?4",
        params![platform, list, error, now()],
    )
    .map_err(err)?;
    Ok(())
}

/// B517: welke Shopify-rechten een winkelactie nodig heeft (soort uit `app_actions.kind`).
pub fn shopify_nodig(kind: &str) -> &'static [&'static str] {
    match kind {
        crate::shopify_schrijven::KIND | "prijs" | "status" => &["write_products"],
        "voorraad" => &["write_inventory"],
        _ => &[],
    }
}

/// B517: rechten die volgens de laatst gelukte controle zeker ontbreken. Leeg = aanwezig, of (nog) onbekend.
pub fn bekend_ontbrekend(conn: &Connection, nodig: &[&str]) -> Result<Vec<String>, String> {
    let Some((Some(scopes), _, _)) = stored(conn, "shopify")? else {
        return Ok(Vec::new());
    };
    Ok(nodig.iter().filter(|n| !scopes.iter().any(|s| s == *n)).map(|n| n.to_string()).collect())
}

/// B517: wanneer de Shopify-rechten het laatst gecontroleerd zijn (gelukt of niet).
pub fn laatst_gecontroleerd(conn: &Connection) -> Result<Option<String>, String> {
    Ok(stored(conn, "shopify")?.map(|(_, _, at)| at))
}

/// B517 stap 3: Shopify-rechten die ARIA mag laten aanzetten (alleen wat ARNET zelf gebruikt).
pub const SHOPIFY_REGELBAAR: [&str; 5] = ["read_products", "read_orders", "read_inventory", "write_products", "write_inventory"];

/// B517 stap 3: een opdracht om ontbrekende Shopify-rechten aan te zetten in het Dev Dashboard.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct RechtOpdracht {
    pub agent_id: String,
    pub agent: String,
    pub rechten: Vec<String>,
    pub titel: String,
    pub beschrijving: String,
}

/// B517 stap 3: maakt de opdracht (nog geen werk). Kiest de Shopify-agent als die programma's mag bedienen, anders
/// een andere agent die dat mag. Rechten buiten [`SHOPIFY_REGELBAAR`] worden geweigerd; leeg = wat volgens de laatste
/// controle ontbreekt van write_products en write_inventory.
pub fn shopify_recht_opdracht(conn: &Connection, settings: &Settings, gevraagd: &[String]) -> Result<RechtOpdracht, String> {
    if !crate::shopify::is_configured(settings) {
        return Err("Koppel eerst je Shopify-winkel bij Instellingen → Webshop".into());
    }
    let mut rechten: Vec<String> = Vec::new();
    for r in gevraagd.iter().map(|r| r.trim().to_ascii_lowercase()).filter(|r| !r.is_empty()) {
        if !SHOPIFY_REGELBAAR.contains(&r.as_str()) {
            return Err(format!("Het recht {r} zet ARIA niet aan; ARNET gebruikt alleen {}", SHOPIFY_REGELBAAR.join(", ")));
        }
        if !rechten.contains(&r) {
            rechten.push(r);
        }
    }
    if rechten.is_empty() {
        rechten = bekend_ontbrekend(conn, &["write_products", "write_inventory"])?;
    }
    if rechten.is_empty() {
        return Err("Volgens de laatste controle ontbreekt er geen Shopify-recht. Zeg 'controleer mijn koppelingen' om het opnieuw te lezen".into());
    }
    if !crate::volledige_toegang::bedienen_mag(settings) {
        return Err("Programma's bedienen staat uit. Zet het aan bij Instellingen → Computertoegang; daarna kan ARIA het recht in Shopify voor je aanzetten".into());
    }
    let kan = |id: &str| crate::agentconfig::get(conn, id).map(|c| crate::werk::mag_bedienen(&c.config)).unwrap_or(false);
    let team = crate::agents::list(conn)?;
    let agent = team
        .iter()
        .find(|a| a.id == crate::shopify_schrijven::AGENT_ID && kan(&a.id))
        .or_else(|| team.iter().find(|a| kan(&a.id)))
        .ok_or("Geen agent in je team mag programma's bedienen. Zeg bijvoorbeeld: 'geef de Shopify-agent het recht bestanden uitvoeren' en vraag het daarna opnieuw")?;
    let winkel = settings.shopify_shop.trim().trim_end_matches(".myshopify.com");
    let lijst = rechten.join(", ");
    let beschrijving = format!(
        "Zet in het Shopify Dev Dashboard de rechten {lijst} aan voor de app van ARNET op winkel {winkel}.myshopify.com. Werkwijze:\n\
1. Open https://dev.shopify.com/dashboard met computer.website. Vraagt Shopify om in te loggen, log dan zelf in met de opgeslagen login voor Shopify (computer.bedienen met \"inlog\" en {{gebruikersnaam}}, {{wachtwoord}} en {{code}}; B545). Is er geen login, blokkeer dan met 'Inloggen nodig bij Shopify'. Typ nooit zelf een wachtwoord of code.\n\
2. Kies bij Apps de app die ARNET gebruikt (meestal 'ARNET OS'). Twijfel je welke app het is, blokkeer dan en vraag het.\n\
3. Ga naar Versions → Create version. Laat alle rechten die er al staan staan en zet er alleen {lijst} bij. Verander verder niets (geen adressen, geen naam).\n\
4. Klik op Release.\n\
5. Vraagt Shopify daarna om de app van ARNET op de winkel bij te werken of de nieuwe rechten goed te keuren, klik dan zelf op bijwerken of goedkeuren (Update/Install): dat valt onder de goedkeuring voor deze opdracht (B545, besluit van de founder). Staat er een bedrag, abonnement of betaalvenster bij, stop dan en blokkeer.\n\
Kijk na elke stap met computer.kijken of het gelukt is. Maak geen nieuwe app, maak geen sleutels aan, betaal niets en accepteer geen voorwaarden. Klaar is pas als de nieuwe versie met {lijst} is vrijgegeven; ARNET controleert daarna zelf de rechten en zet de wachtende voorstellen door."
    );
    Ok(RechtOpdracht { agent_id: agent.id.clone(), agent: agent.name.clone(), titel: format!("Shopify-recht {lijst} aanzetten"), beschrijving, rechten })
}

/// Controleert nu de rechten waar dat kan (Shopify). Geeft het overzicht terug.
pub fn check(conn: &Connection, settings: &Settings) -> Result<Vec<ShopRights>, String> {
    if crate::shopify::is_configured(settings) {
        let res = crate::shopify::access_token(settings).and_then(|t| shopify_scopes(&crate::shopify::shop_url(settings)?, &t));
        match &res {
            Ok(s) => store(conn, "shopify", Ok(s))?,
            Err(e) => store(conn, "shopify", Err(e))?,
        }
    }
    overview(conn, settings)
}

/// Opgeslagen controle: (rechten als die gelezen konden worden, laatste fout, tijdstip).
type Stored = (Option<Vec<String>>, Option<String>, String);

fn stored(conn: &Connection, platform: &str) -> Result<Option<Stored>, String> {
    conn.query_row("SELECT scopes, error, checked_at FROM shop_caps WHERE platform = ?1", [platform], |r| Ok((r.get::<_, String>(0)?, r.get::<_, Option<String>>(1)?, r.get::<_, String>(2)?)))
        .optional()
        .map_err(err)
        .map(|o| o.map(|(s, e, at)| (serde_json::from_str::<Vec<String>>(&s).ok(), e, at)))
}

/// Laatste fout van een winkelactie bij deze app die over rechten ging (geweigerd), als die er is.
fn denied(conn: &Connection, app: &str, kind: &str) -> Result<Option<String>, String> {
    let e: Option<String> = conn
        .query_row(
            "SELECT error FROM app_actions WHERE app = ?1 AND kind = ?2 AND status IN ('mislukt', 'wacht_op_recht') AND error IS NOT NULL ORDER BY id DESC LIMIT 1",
            params![app, kind],
            |r| r.get(0),
        )
        .optional()
        .map_err(err)?;
    Ok(e.filter(|t| {
        let l = t.to_lowercase();
        l.contains("geen toegang") || l.contains("weigert de sleutels") || l.contains("access denied") || l.contains("rechten")
    }))
}

fn last_sync(conn: &Connection, table: &str) -> Result<(Option<String>, Option<String>), String> {
    Ok(conn.query_row(&format!("SELECT last_sync, last_error FROM {table} WHERE id = 1"), [], |r| Ok((r.get(0)?, r.get(1)?))).optional().map_err(err)?.unwrap_or((None, None)))
}

/// Lezen: "ja" als het laatst lukte, "nee" bij een inlog- of rechtenfout, anders onbekend.
fn read_right(last: (Option<String>, Option<String>)) -> Right {
    match last {
        (_, Some(e)) if e.contains("weigert") || e.contains("geen toegang") => r("lezen", NEE, &e),
        (Some(_), None) => r("lezen", JA, "Gegevens zijn gelezen"),
        _ => r("lezen", ONBEKEND, "Klik op Nu ophalen om het te controleren"),
    }
}

/// Schrijven zonder rechtenlijst: "nee" als een eerdere wijziging om rechten werd geweigerd, anders onbekend.
fn write_right(conn: &Connection, app: &str, action: &str, kind: &str, unknown: &str) -> Result<Right, String> {
    Ok(match denied(conn, app, kind)? {
        Some(e) => r(action, NEE, &e),
        None => r(action, ONBEKEND, unknown),
    })
}

fn shopify(conn: &Connection, settings: &Settings) -> Result<ShopRights, String> {
    let connected = crate::shopify::is_configured(settings);
    let s = stored(conn, "shopify")?;
    let how = "het Shopify Dev Dashboard (dev.shopify.com) → je app → Versions → Create version (recht aanzetten) → Release; daarna de app op je winkel bijwerken";
    let (rights, checked_at, note) = match (&s, connected) {
        (_, false) => (vec![], None, "Niet gekoppeld".to_string()),
        (Some((Some(scopes), err_now, at)), true) => {
            let has = |x: &str| scopes.iter().any(|h| h == x);
            let need = |action: &str, want: &[&str]| {
                let missing: Vec<&str> = want.iter().copied().filter(|w| !has(w)).collect();
                if missing.is_empty() { r(action, JA, "Recht aanwezig") } else { r(action, NEE, &format!("Ontbreekt: {}. Zet het aan bij {how}", missing.join(", "))) }
            };
            // Shopify: een write_-recht geeft ook het bijbehorende read_-recht.
            let read = has("read_products") || has("write_products");
            let orders = has("read_orders") || has("write_orders");
            let lezen = if read && orders { r("lezen", JA, "Recht aanwezig") } else { r("lezen", NEE, &format!("Ontbreekt: read_products en/of read_orders. Zet het aan bij {how}")) };
            let note = match err_now {
                Some(e) => format!("Laatste controle mislukt ({e}); dit is de stand van daarvoor"),
                None => String::new(),
            };
            (vec![lezen, need("prijs", &["write_products"]), need("voorraad", &["write_inventory"]), need("publiceren", &["write_products"])], Some(at.clone()), note)
        }
        (Some((None, Some(e), at)), true) => (vec![], Some(at.clone()), format!("Controle mislukt: {e}")),
        _ => (vec![], None, "Nog niet gecontroleerd: klik op Rechten controleren".into()),
    };
    Ok(ShopRights { platform: "shopify".into(), name: "Shopify".into(), connected, rights, checked_at, note })
}

/// Overzicht van alle winkels (schrijft niets, ook niet naar een winkel).
pub fn overview(conn: &Connection, settings: &Settings) -> Result<Vec<ShopRights>, String> {
    let mut out = vec![shopify(conn, settings)?];
    let none_list = "geeft geen lijst met rechten; ARNET weet het pas bij de eerste wijziging en zegt dan precies wat er ontbreekt";
    let bol = crate::bol::is_configured();
    out.push(ShopRights {
        platform: "bol".into(),
        name: "bol.com".into(),
        connected: bol,
        rights: if bol {
            vec![
                read_right(last_sync(conn, "bol_sync")?),
                write_right(conn, "bol", "prijs", "prijs", &format!("bol.com {none_list}"))?,
                write_right(conn, "bol", "voorraad", "voorraad", &format!("bol.com {none_list}"))?,
                r("publiceren", NEE, "Kan ARNET op bol.com niet"),
            ]
        } else {
            vec![]
        },
        checked_at: None,
        note: if bol { String::new() } else { "Niet gekoppeld".into() },
    });
    let woo = crate::woo::is_configured();
    out.push(ShopRights {
        platform: "woo".into(),
        name: "WooCommerce".into(),
        connected: woo,
        rights: if woo {
            let hint = "WooCommerce geeft geen lijst met rechten; de sleutel moet \"Lezen/Schrijven\" hebben (WooCommerce → Instellingen → Geavanceerd → REST API)";
            vec![
                read_right(last_sync(conn, "woo_sync")?),
                write_right(conn, "woo", "prijs", "prijs", hint)?,
                write_right(conn, "woo", "voorraad", "voorraad", hint)?,
                write_right(conn, "woo", "publiceren", "status", hint)?,
            ]
        } else {
            vec![]
        },
        checked_at: None,
        note: if woo { String::new() } else { "Niet gekoppeld".into() },
    });
    let amz = crate::amazon::is_configured();
    out.push(ShopRights {
        platform: "amazon".into(),
        name: "Amazon".into(),
        connected: amz,
        rights: if amz {
            let hint = "Amazon geeft geen lijst met rechten; Amazon controleert elke wijziging eerst (voorcontrole) en zegt dan wat er ontbreekt";
            vec![
                read_right(last_sync(conn, "amazon_sync")?),
                write_right(conn, "amazon", "prijs", "prijs", hint)?,
                write_right(conn, "amazon", "voorraad", "voorraad", hint)?,
                r("publiceren", NEE, "Kan ARNET op Amazon niet"),
            ]
        } else {
            vec![]
        },
        checked_at: None,
        note: if amz { String::new() } else { "Niet gekoppeld".into() },
    });
    Ok(out)
}

/// Tekst voor ARIA en de agents (gereedschap `winkel.rechten`).
pub fn text(conn: &Connection, settings: &Settings) -> Result<String, String> {
    let mut lines = Vec::new();
    for s in overview(conn, settings)? {
        if !s.connected {
            continue;
        }
        let parts: Vec<String> = s.rights.iter().map(|r| format!("{} {}", r.action, r.state)).collect();
        let missing: Vec<String> = s.rights.iter().filter(|r| r.state == NEE).map(|r| format!("{}: {}", r.action, r.hint)).collect();
        lines.push(format!(
            "- {}: {}{}{}",
            s.name,
            if parts.is_empty() { "nog niet gecontroleerd".into() } else { parts.join(", ") },
            if missing.is_empty() { String::new() } else { format!(". Ontbreekt → {}", missing.join("; ")) },
            if s.note.is_empty() { String::new() } else { format!(" ({})", s.note) }
        ));
    }
    Ok(if lines.is_empty() { "Er is nog geen winkel gekoppeld.".into() } else { format!("Rechten per gekoppelde winkel (onbekend = de winkel geeft geen lijst):\n{}", lines.join("\n")) })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::apps::tests::setup;

    fn shop() -> Settings {
        Settings { shopify_shop: "mijnwinkel".into(), ..Settings::default() }
    }

    #[test]
    fn b517_opdracht_om_een_shopify_recht_aan_te_zetten() {
        let (_d, p, conn) = setup();
        let mut s = Settings { computer_control: true, ..shop() };
        store(&conn, "shopify", Ok(&["read_products".to_string(), "write_inventory".to_string()])).unwrap();
        // De Shopify-agent mag nog niet bedienen: een andere agent die dat wel mag (standaard de creative-agent).
        assert_ne!(shopify_recht_opdracht(&conn, &s, &[]).unwrap().agent_id, "shopify");
        // Mag niemand bedienen, dan zeggen hoe het wel kan (stap 2 via de chat).
        for a in crate::agents::list(&conn).unwrap() {
            crate::aria_instellingen::toepassen(&conn, &p, &a.id, &crate::aria_instellingen::Wijziging::Recht { gereedschap: "bestanden".into(), handeling: "uitvoeren".into(), aan: false }).unwrap();
        }
        assert!(shopify_recht_opdracht(&conn, &s, &[]).unwrap_err().contains("bestanden uitvoeren"));
        crate::aria_instellingen::toepassen(&conn, &p, "shopify", &crate::aria_instellingen::Wijziging::Recht { gereedschap: "bestanden".into(), handeling: "lezen".into(), aan: true }).unwrap();
        crate::aria_instellingen::toepassen(&conn, &p, "shopify", &crate::aria_instellingen::Wijziging::Recht { gereedschap: "bestanden".into(), handeling: "uitvoeren".into(), aan: true }).unwrap();
        let o = shopify_recht_opdracht(&conn, &s, &[]).unwrap();
        assert_eq!((o.agent_id.as_str(), o.rechten.clone()), ("shopify", vec!["write_products".to_string()]), "alleen wat volgens de controle ontbreekt");
        assert!(o.beschrijving.contains("dev.shopify.com") && o.beschrijving.contains("Release") && o.beschrijving.contains("mijnwinkel.myshopify.com"));
        assert!(o.beschrijving.contains("klik dan zelf op bijwerken of goedkeuren") && o.beschrijving.contains("{wachtwoord}") && o.beschrijving.contains("Typ nooit zelf een wachtwoord"));
        // Alleen rechten die ARNET gebruikt.
        assert!(shopify_recht_opdracht(&conn, &s, &["write_orders".into()]).unwrap_err().contains("zet ARIA niet aan"));
        assert_eq!(shopify_recht_opdracht(&conn, &s, &["WRITE_PRODUCTS".into(), "write_products".into()]).unwrap().rechten, vec!["write_products"]);
        // Niets ontbreekt.
        store(&conn, "shopify", Ok(&["write_products".to_string(), "write_inventory".to_string()])).unwrap();
        assert!(shopify_recht_opdracht(&conn, &s, &[]).unwrap_err().contains("ontbreekt er geen"));
        // Bedienen uit.
        s.computer_control = false;
        assert!(shopify_recht_opdracht(&conn, &s, &["write_products".into()]).unwrap_err().contains("Computertoegang") || crate::volledige_toegang::bedienen_mag(&s));
    }

    #[test]
    fn shopify_rechten_uitlezen_en_per_handeling() {
        let (url, h) = crate::ai::tests::serve(vec![(
            "200 OK",
            json!({ "data": { "currentAppInstallation": { "accessScopes": [{ "handle": "write_products" }, { "handle": "read_orders" }, { "handle": "read_inventory" }] } } }).to_string(),
        )]);
        let scopes = shopify_scopes(&url, "tok").unwrap();
        let reqs = h.join().unwrap();
        assert!(reqs[0].contains("accessScopes") && !reqs[0].contains("mutation"), "alleen lezen");
        let (_d, _p, conn) = setup();
        store(&conn, "shopify", Ok(&scopes)).unwrap();
        let s = &overview(&conn, &shop()).unwrap()[0];
        let st: Vec<(&str, &str)> = s.rights.iter().map(|r| (r.action.as_str(), r.state.as_str())).collect();
        assert_eq!(st, vec![("lezen", JA), ("prijs", JA), ("voorraad", NEE), ("publiceren", JA)]);
        assert!(s.rights[2].hint.contains("write_inventory") && s.rights[2].hint.contains("Dev Dashboard"));
        // Een latere mislukte controle wist de bekende stand niet, maar meldt het eerlijk.
        store(&conn, "shopify", Err("Shopify is niet bereikbaar")).unwrap();
        let s = &overview(&conn, &shop()).unwrap()[0];
        assert_eq!(s.rights.len(), 4);
        assert!(s.note.contains("Laatste controle mislukt"));
        let t = text(&conn, &shop()).unwrap();
        assert!(t.contains("voorraad nee") && t.contains("write_inventory"), "{t}");
    }

    #[test]
    fn niet_gekoppeld_of_nog_niet_gecontroleerd_is_geen_ja() {
        let (_d, _p, conn) = setup();
        let all = overview(&conn, &Settings::default()).unwrap();
        assert_eq!(all.len(), 4);
        assert!(all.iter().all(|s| !s.connected && s.rights.is_empty()));
        assert_eq!(text(&conn, &Settings::default()).unwrap(), "Er is nog geen winkel gekoppeld.");
        let s = &overview(&conn, &shop()).unwrap()[0];
        assert!(s.connected && s.rights.is_empty() && s.note.contains("Nog niet gecontroleerd"));
    }

    #[test]
    fn eerdere_weigering_om_rechten_geeft_nee() {
        let (_d, p, conn) = setup();
        assert!(denied(&conn, "woo", "voorraad").unwrap().is_none());
        let fail = |kind: &str, error: &str| {
            let a = crate::apps::propose(&conn, &p, "shopify", "woo", kind, "t", "", &json!({}), None).unwrap();
            conn.execute("UPDATE app_actions SET status = 'mislukt', error = ?1 WHERE id = ?2", params![error, a.id]).unwrap();
        };
        fail("voorraad", "Aanpassen: WooCommerce geeft geen toegang (geef de sleutel de rechten Lezen/Schrijven)");
        let r = write_right(&conn, "woo", "voorraad", "voorraad", "onbekend").unwrap();
        assert_eq!(r.state, NEE);
        assert!(r.hint.contains("Lezen/Schrijven"));
        // Een gewone fout (intussen veranderd) zegt niets over rechten.
        fail("prijs", "De prijs is intussen veranderd");
        assert_eq!(write_right(&conn, "woo", "prijs", "prijs", "onbekend").unwrap().state, ONBEKEND);
        assert_eq!(read_right((Some("x".into()), None)).state, JA);
        assert_eq!(read_right((None, Some("Inloggen: bol.com weigert de inlog".into()))).state, NEE);
    }
}
