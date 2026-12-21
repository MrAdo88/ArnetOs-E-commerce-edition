//! Stille week ook voor WooCommerce en bol.com (B565, vervolg fase D / B558, die alleen Shopify deed).
//!
//! Zelfde regels als `shopify::week_stand`: geen bestellingen vandaag en de 6 lokale dagen ervoor, terwijl de 4 weken
//! daarvóór gemiddeld minstens `STILLE_WEEK_MIN_PER_WEEK` per week en in minstens 3 van die 4 weken bestellingen. Eerst
//! de koppeling: stuk, niet meer ingesteld of langer dan `KOPPELING_VEROUDERD_UUR` uur geen bestellingen gelezen →
//! "Koppeling controleren". Alleen lezen uit wat ARNET al bewaart (`channel_sales`, B223); niets naar buiten.
//!
//! Een bestelling telt als er minstens één regel met een aantal boven 0 is (geannuleerd, terugbetaald of mislukt telt
//! niet, zie `verkopen`). bol.com toont afgehandelde bestellingen maar 48 uur: ARNET bewaart elke ronde wat het ziet, maar
//! was ARNET langer dan 2 dagen uit, dan kan er iets ontbreken. Daarom noemt de regel voor bol.com dat er eerlijk bij.
//! Amazon (B566): sinds ARNET Amazon-bestellingen leest (35 dagen terug, Orders API) telt Amazon ook mee. Zolang de rol
//! "Inventory and Order Tracking" ontbreekt, zijn er geen bestellingen gelezen: dan geen gegevens, geen melding.

use crate::db::err;
use crate::shopify::{WeekStand, KOPPELING_VEROUDERD_UUR, STILLE_WEEK_MIN_PER_WEEK};
use rusqlite::{params, Connection, OptionalExtension};

/// Een winkel waarvan ARNET de bestellingen bewaart: kanaal in `channel_sales`, sync-tabel en naam in de regel.
pub struct Kanaal {
    pub kanaal: &'static str,
    pub sync_tabel: &'static str,
    pub naam: &'static str,
}

pub const WOO: Kanaal = Kanaal { kanaal: "woo", sync_tabel: "woo_sync", naam: "je WooCommerce-winkel" };
pub const BOL: Kanaal = Kanaal { kanaal: "bol", sync_tabel: "bol_sync", naam: "bol.com" };
/// B566: sinds ARNET Amazon-bestellingen leest (Orders API, `amazon::orders`).
pub const AMAZON: Kanaal = Kanaal { kanaal: "amazon", sync_tabel: "amazon_sync", naam: "Amazon" };

/// De stand van de afgelopen week voor één kanaal. `ingesteld`: is de koppeling nog ingesteld (sleutels aanwezig)?
pub fn kanaal_stand(conn: &Connection, k: &Kanaal, ingesteld: bool, vandaag: chrono::NaiveDate, nu: chrono::DateTime<chrono::Utc>) -> Result<WeekStand, String> {
    let Some(gelezen) = crate::verkopen::last_read(conn, k.kanaal)? else { return Ok(WeekStand::GeenGegevens) };
    let dag = |terug: i64| (vandaag - chrono::Duration::days(terug)).format("%Y-%m-%d").to_string();
    let tel = |van: &str, tot: &str| -> Result<i64, String> {
        conn.query_row(
            "SELECT COUNT(DISTINCT order_id) FROM channel_sales WHERE channel = ?1 AND day >= ?2 AND day <= ?3 AND quantity > 0",
            params![k.kanaal, van, tot],
            |r| r.get(0),
        )
        .map_err(err)
    };
    let recent = tel(&dag(6), &dag(0))?;
    let ervoor = tel(&dag(34), &dag(7))?;
    let weken_met = (0..4).map(|w| tel(&dag(13 + 7 * w), &dag(7 + 7 * w))).collect::<Result<Vec<_>, _>>()?.into_iter().filter(|n| *n > 0).count();
    if ervoor < STILLE_WEEK_MIN_PER_WEEK * 4 || weken_met < 3 {
        return Ok(WeekStand::GeenGegevens);
    }
    if recent > 0 {
        return Ok(WeekStand::Gewoon);
    }
    let fout: Option<String> = conn
        .query_row(&format!("SELECT last_error FROM {} WHERE id = 1", k.sync_tabel), [], |r| r.get(0))
        .optional()
        .map_err(err)?
        .flatten();
    let gelukt = chrono::DateTime::parse_from_rfc3339(&gelezen).ok().map(|t| t.with_timezone(&chrono::Utc));
    let lokaal = |t: chrono::DateTime<chrono::Utc>| t.with_timezone(&chrono::Local).format("%d-%m-%Y %H:%M").to_string();
    let reden = if !ingesteld {
        Some("staat niet meer ingesteld (de cijfers zijn van de laatste keer)".to_string())
    } else if let Some(e) = fout.filter(|e| !e.trim().is_empty()) {
        let kort: String = e.chars().take(80).collect();
        Some(format!("gaf een fout bij de laatste poging (\"{kort}\")"))
    } else {
        match gelukt {
            None => Some("heeft geen leesbaar tijdstip van het laatste ophalen van de bestellingen".to_string()),
            Some(t) if (nu - t).num_hours() >= KOPPELING_VEROUDERD_UUR => Some(format!("haalde de bestellingen voor het laatst op {} op", lokaal(t))),
            Some(_) => None,
        }
    };
    let winkel = k.naam.to_string();
    Ok(match (reden, gelukt) {
        (Some(reden), _) => WeekStand::KoppelingControleren { winkel, reden },
        (None, Some(t)) => WeekStand::Stil { winkel, per_week_tiende: (ervoor * 10 + 2) / 4, laatst: lokaal(t) },
        (None, None) => WeekStand::GeenGegevens,
    })
}

/// De briefingregel voor één kanaal, met een eigen sleutel per kanaal ("stille_week:woo") zodat elke winkel zijn eigen
/// "één keer per week" heeft. Voor bol.com met de eerlijke kanttekening over de 48 uur.
pub fn kanaal_regel(k: &Kanaal, stand: &WeekStand) -> Option<(String, String)> {
    let (sleutel, regel) = crate::shopify::week_regel(stand)?;
    let regel = if k.kanaal == BOL.kanaal && matches!(stand, WeekStand::Stil { .. }) {
        format!("{regel}. bol.com toont afgehandelde bestellingen maar 48 uur; was ARNET langer uit, dan kan er iets ontbreken")
    } else {
        regel
    };
    Some((format!("{sleutel}:{}", k.kanaal), regel))
}

/// Alle kanalen met hun regel (alleen de kanalen waar iets te melden is). Een fout bij één kanaal laat de andere staan.
pub fn regels(conn: &Connection, vandaag: chrono::NaiveDate, nu: chrono::DateTime<chrono::Utc>) -> Vec<(String, String)> {
    [(WOO, crate::woo::is_configured()), (BOL, crate::bol::is_configured()), (AMAZON, crate::amazon::is_configured())]
        .into_iter()
        .filter_map(|(k, ingesteld)| kanaal_stand(conn, &k, ingesteld, vandaag, nu).ok().and_then(|s| kanaal_regel(&k, &s)))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::apps::tests::setup;

    fn bestelling(conn: &Connection, kanaal: &str, nr: i64, dagen_terug: i64, aantal: i64) {
        let dag = (chrono::Local::now().date_naive() - chrono::Duration::days(dagen_terug)).format("%Y-%m-%d").to_string();
        conn.execute(
            "INSERT INTO channel_sales (channel, line_id, order_id, at, day, sku, ean, quantity, seen_at) VALUES (?1, ?2, ?3, ?4, ?5, 'HOES-1', '', ?6, ?4)",
            params![kanaal, format!("r{nr}"), format!("o{nr}"), format!("{dag}T12:00:00Z"), dag, aantal],
        )
        .unwrap();
    }

    fn gelezen(conn: &Connection, kanaal: &str, uur_geleden: i64) {
        let t = (chrono::Utc::now() - chrono::Duration::hours(uur_geleden)).to_rfc3339_opts(chrono::SecondsFormat::Secs, true);
        conn.execute(
            "INSERT INTO kanaal_pogingen (kanaal, last_attempt) VALUES (?1, ?2) ON CONFLICT(kanaal) DO UPDATE SET last_attempt = ?2",
            params![format!("{kanaal}:bestellingen"), t],
        )
        .unwrap();
    }

    /// Normaal 3 per week in alle 4 weken ervoor (12 bestellingen, met twee regels per bestelling bij de eerste).
    fn normaal(conn: &Connection, kanaal: &str) {
        for nr in 0..12 {
            bestelling(conn, kanaal, nr, 8 + nr * 2, 1);
        }
        conn.execute(
            "INSERT INTO channel_sales (channel, line_id, order_id, at, day, quantity, seen_at) SELECT channel, 'extra', order_id, at, day, 2, seen_at FROM channel_sales WHERE channel = ?1 AND line_id = 'r0'",
            [kanaal],
        )
        .unwrap();
    }

    #[test]
    fn b565_woo_stille_week_eerst_de_koppeling() {
        let (_d, _p, conn) = setup();
        let vandaag = chrono::Local::now().date_naive();
        let nu = chrono::Utc::now();
        let stand = |ingesteld: bool| kanaal_stand(&conn, &WOO, ingesteld, vandaag, nu).unwrap();
        // Nooit bestellingen gelezen: geen gegevens.
        normaal(&conn, "woo");
        assert_eq!(stand(true), WeekStand::GeenGegevens);
        // Gelezen, normaal 3 per week (twee regels van één bestelling tellen één keer), deze week niets: stil.
        gelezen(&conn, "woo", 1);
        match stand(true) {
            WeekStand::Stil { winkel, per_week_tiende, .. } => {
                assert_eq!(winkel, "je WooCommerce-winkel");
                assert_eq!(per_week_tiende, 30);
            }
            s => panic!("{s:?}"),
        }
        let (sleutel, regel) = kanaal_regel(&WOO, &stand(true)).unwrap();
        assert_eq!(sleutel, "stille_week:woo");
        assert!(regel.starts_with("Stille week bij je WooCommerce-winkel: de afgelopen 7 dagen geen bestellingen"), "{regel}");
        // Een geannuleerde bestelling deze week (aantal 0) blijft stil; een echte niet.
        bestelling(&conn, "woo", 50, 2, 0);
        assert!(matches!(stand(true), WeekStand::Stil { .. }));
        // Bestellingen niet meer opgehaald (meer dan 24 uur): eerst de koppeling.
        gelezen(&conn, "woo", 30);
        let k = stand(true);
        assert!(matches!(&k, WeekStand::KoppelingControleren { reden, .. } if reden.starts_with("haalde de bestellingen voor het laatst op")), "{k:?}");
        assert_eq!(kanaal_regel(&WOO, &k).unwrap().0, "stille_week_koppeling:woo");
        // Fout bij de laatste poging en niet meer ingesteld.
        gelezen(&conn, "woo", 1);
        conn.execute("INSERT INTO woo_sync (id, last_error) VALUES (1, 'HTTP 401') ON CONFLICT(id) DO UPDATE SET last_error = 'HTTP 401'", []).unwrap();
        assert!(matches!(stand(true), WeekStand::KoppelingControleren { reden, .. } if reden.contains("HTTP 401")));
        assert!(matches!(stand(false), WeekStand::KoppelingControleren { reden, .. } if reden.starts_with("staat niet meer ingesteld")));
        // Een echte bestelling deze week: gewoon.
        bestelling(&conn, "woo", 51, 1, 1);
        assert_eq!(stand(true), WeekStand::Gewoon);
    }

    #[test]
    fn b565_bol_met_kanttekening_en_weinig_bestellingen_is_geen_stille_week() {
        let (_d, _p, conn) = setup();
        let vandaag = chrono::Local::now().date_naive();
        let nu = chrono::Utc::now();
        gelezen(&conn, "bol", 1);
        // Normaal weinig (4 in 4 weken): geen gegevens.
        for (nr, terug) in [(1, 9), (2, 15), (3, 22), (4, 30)] {
            bestelling(&conn, "bol", nr, terug, 1);
        }
        assert_eq!(kanaal_stand(&conn, &BOL, true, vandaag, nu).unwrap(), WeekStand::GeenGegevens);

        // Verspreid over de weken: stil, met de kanttekening over 48 uur. Woo telt niet mee voor bol.
        for nr in 20..26 {
            bestelling(&conn, "bol", nr, 8 + (nr - 20) * 4, 1);
        }
        normaal(&conn, "woo");
        let s = kanaal_stand(&conn, &BOL, true, vandaag, nu).unwrap();
        let (sleutel, regel) = kanaal_regel(&BOL, &s).unwrap();
        assert_eq!(sleutel, "stille_week:bol");
        assert!(regel.starts_with("Stille week bij bol.com:") && regel.ends_with("dan kan er iets ontbreken"), "{regel}");
        // Woo zonder gelezen bestellingen geeft niets; `regels` leest alleen ingestelde kanalen (hier geen sleutels).
        assert_eq!(kanaal_stand(&conn, &WOO, true, vandaag, nu).unwrap(), WeekStand::GeenGegevens);
    }

    #[test]
    fn b566_amazon_telt_mee_voor_de_stille_week() {
        let (_d, _p, conn) = setup();
        let vandaag = chrono::Local::now().date_naive();
        normaal(&conn, "amazon");
        // Nog nooit bestellingen gelezen (bijv. rol ontbreekt): geen gegevens.
        assert_eq!(kanaal_stand(&conn, &AMAZON, true, vandaag, chrono::Utc::now()).unwrap(), WeekStand::GeenGegevens);
        gelezen(&conn, "amazon", 1);
        let (sleutel, regel) = kanaal_regel(&AMAZON, &kanaal_stand(&conn, &AMAZON, true, vandaag, chrono::Utc::now()).unwrap()).unwrap();
        assert_eq!(sleutel, "stille_week:amazon");
        assert!(regel.starts_with("Stille week bij Amazon: de afgelopen 7 dagen geen bestellingen"), "{regel}");
    }
}