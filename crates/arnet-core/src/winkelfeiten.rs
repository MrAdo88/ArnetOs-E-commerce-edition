//! Winkelfeiten voor ARNET Brain (B285): wat ARNET zelf weet over producten en bestellingen, als korte
//! tekst voor ARIA en de klantenservice-agent. Eén plek, zodat beide hetzelfde zeggen.
//!
//! Aanleiding: in de e-commerce-vragenronde wist ARIA niet hoeveel snijplanken er waren, wat een product
//! kostte of hoe bestelling #1003 ervoor stond, terwijl ARNET dat na het ophalen van Shopify wel bewaart.
//! Ze kreeg alleen omzetcijfers mee. Hier staan alleen feiten uit de opgehaalde gegevens; wat ARNET niet
//! weet (verzendstatus, track-and-trace, inkoopprijs als die niet is ingevuld) staat er eerlijk bij.

use crate::db::euro;
use crate::shopify;
use rusqlite::{Connection, OptionalExtension};

/// Boven zoveel producten alleen een samenvatting en de producten die bij de vraag passen.
const VOLLEDIG_TOT: usize = 40;
/// Hooguit zoveel passende producten bij een grote winkel.
const MAX_PASSEND: usize = 15;

fn err(e: rusqlite::Error) -> String {
    e.to_string()
}

/// Woorden van minstens 4 letters, in kleine letters.
fn woorden(text: &str) -> Vec<String> {
    text.to_lowercase().split(|c: char| !c.is_alphanumeric()).filter(|w| w.chars().count() >= 4).map(str::to_string).collect()
}

/// Hetzelfde woord of dezelfde stam (eerste 5 letters): "snijplanken" past bij "snijplank".
fn lijkt(a: &str, b: &str) -> bool {
    if a == b {
        return true;
    }
    let (ka, kb): (String, String) = (a.chars().take(5).collect(), b.chars().take(5).collect());
    a.chars().count() >= 5 && b.chars().count() >= 5 && ka == kb
}

/// Bestelnummer in een tekst: "#1003", "bestelling 1003", "order 1003", "bestelnummer 1003".
pub fn bestelnummer(text: &str) -> Option<String> {
    let lower = text.to_lowercase();
    let chars: Vec<char> = lower.chars().collect();
    let digits_at = |i: usize| -> String { chars[i..].iter().take_while(|c| c.is_ascii_digit()).collect() };
    for (i, c) in chars.iter().enumerate() {
        if *c == '#' {
            let d = digits_at(i + 1);
            if (3..=10).contains(&d.len()) {
                return Some(format!("#{d}"));
            }
        }
    }
    for woord in ["bestelnummer", "ordernummer", "bestelling", "order"] {
        let mut from = 0;
        while let Some(pos) = lower[from..].find(woord) {
            let start = from + pos + woord.len();
            let rest = lower[start..].trim_start_matches([' ', ':', '#', '.']);
            let d: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
            if (3..=10).contains(&d.len()) {
                return Some(format!("#{d}"));
            }
            from = start;
        }
    }
    None
}

fn betaalstatus(status: &str) -> &'static str {
    match status {
        "PAID" => "betaald",
        "PENDING" | "AUTHORIZED" => "wacht op betaling",
        "REFUNDED" => "terugbetaald",
        "PARTIALLY_REFUNDED" => "deels terugbetaald",
        "PARTIALLY_PAID" => "deels betaald",
        "VOIDED" => "betaling vervallen",
        _ => "betaalstatus onbekend",
    }
}

/// B335: feitenregel met de bestellingen die nog niet (helemaal) betaald zijn, uit de opgehaalde winkelgegevens. In de
/// ondernemerstest zei ARIA "alle bestellingen zijn betaald" terwijl #1003 op betaling wachtte (ONDERNEMER-007).
/// `None` = geen winkelgegevens opgehaald (dan weet ARNET het niet; niet "alles betaald").
pub fn onbetaald(conn: &Connection) -> Result<Option<String>, String> {
    let totaal: i64 = conn.query_row("SELECT COUNT(*) FROM shopify_orders", [], |r| r.get(0)).map_err(err)?;
    if totaal == 0 {
        return Ok(None);
    }
    let rijen = |sql: &str| -> Result<Vec<String>, String> {
        let mut stmt = conn.prepare(sql).map_err(err)?;
        let v = stmt
            .query_map([], |r| {
                let status: String = r.get(3)?;
                Ok(format!("{} van {} ({}, {})", r.get::<_, String>(0)?, r.get::<_, String>(1)?, euro(r.get::<_, i64>(2)?), betaalstatus(&status)))
            })
            .map_err(err)?
            .collect::<Result<_, _>>()
            .map_err(err)?;
        Ok(v)
    };
    const MAX: usize = 20;
    let open = rijen(
        "SELECT name, day, total_cents, financial_status FROM shopify_orders
         WHERE cancelled = 0 AND financial_status IN ('PENDING', 'AUTHORIZED', 'PARTIALLY_PAID') ORDER BY day DESC, name",
    )?;
    let onbekend = rijen(
        "SELECT name, day, total_cents, financial_status FROM shopify_orders
         WHERE cancelled = 0 AND financial_status NOT IN ('PAID', 'PENDING', 'AUTHORIZED', 'PARTIALLY_PAID', 'REFUNDED', 'PARTIALLY_REFUNDED', 'VOIDED') ORDER BY day DESC, name",
    )?;
    let lijst = |v: &[String]| {
        let meer = v.len().saturating_sub(MAX);
        let mut t = v.iter().take(MAX).cloned().collect::<Vec<_>>().join("; ");
        if meer > 0 {
            t.push_str(&format!("; en nog {meer} oudere"));
        }
        t
    };
    let mut out = if open.is_empty() {
        format!("- Nog niet betaald (Shopify): geen van de {totaal} opgehaalde bestellingen wacht op betaling.")
    } else {
        format!("- Nog niet (helemaal) betaald (Shopify, {} bestelling(en)): {}.", open.len(), lijst(&open))
    };
    if !onbekend.is_empty() {
        out.push_str(&format!(" Betaalstatus onbekend: {}.", lijst(&onbekend)));
    }
    out.push_str(" (Uit de winkelgegevens van de laatste ophaalronde; andere winkels zijn hierin niet bekeken.)");
    Ok(Some(out))
}

/// Wat ARNET weet over één bestelling (uit de Shopify-momentopname), of `None` als hij er niet in staat.
pub fn bestelling(conn: &Connection, nummer: &str) -> Result<Option<String>, String> {
    let row = conn
        .query_row(
            "SELECT id, name, day, total_cents, financial_status, cancelled FROM shopify_orders WHERE name = ?1",
            [nummer],
            |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?, r.get::<_, String>(2)?, r.get::<_, i64>(3)?, r.get::<_, String>(4)?, r.get::<_, bool>(5)?)),
        )
        .optional()
        .map_err(err)?;
    let Some((id, name, day, total, status, cancelled)) = row else {
        return Ok(None);
    };
    let mut stmt = conn.prepare("SELECT title, quantity, total_cents FROM shopify_order_lines WHERE order_id = ?1").map_err(err)?;
    let lines: Vec<String> = stmt
        .query_map([&id], |r| Ok(format!("{}× {} ({})", r.get::<_, i64>(1)?, r.get::<_, String>(0)?, euro(r.get::<_, i64>(2)?))))
        .map_err(err)?
        .collect::<Result<_, _>>()
        .map_err(err)?;
    let mut out = format!("Bestelling {name} van {day}: {}, {}{}", euro(total), betaalstatus(&status), if cancelled { ", geannuleerd" } else { "" });
    if !lines.is_empty() {
        out.push_str(&format!(". Producten: {}", lines.join(", ")));
    }
    Ok(Some(out))
}

/// Feitenregel voor een bestelnummer uit de tekst: gevonden, of eerlijk "staat niet in ARNET".
pub fn bestelling_uit_tekst(conn: &Connection, text: &str) -> Result<Option<String>, String> {
    let Some(nummer) = bestelnummer(text) else {
        return Ok(None);
    };
    Ok(Some(match bestelling(conn, &nummer)? {
        Some(f) => format!("{f}. Verzendstatus en track-and-trace staan niet in ARNET (alleen in Shopify en bij de vervoerder)."),
        None => format!("Bestelling {nummer} staat niet in de bestellingen die ARNET uit de winkel heeft opgehaald (verkeerd nummer, of nog niet opgehaald)."),
    }))
}

const OVER_PRODUCTEN: &[&str] = &[
    "product", "assortiment", "voorraad", "uitverkocht", "bijna op", "leverbaar", "verkopen we", "verkoop je", "hebben we", "prijs", "kost",
    "duur", "goedkoop", "euro", "sku", "artikel", "maat", "maten", "cadeau", "aanra", "advies", "bestseller", "best verkop", "verkoopt",
    "bijbestel", "alternatie", "variant", "kleur", "stock", "price", "sold out", "te koop", "bestellen", "leveren",
];

/// Variantregels per product: (titel, sku, prijs, voorraad).
/// Eén variant: (titel, sku, prijs in centen, voorraad).
type Variant = (String, Option<String>, Option<i64>, Option<i64>);

fn varianten(conn: &Connection, product_id: &str) -> Result<Vec<Variant>, String> {
    let mut stmt = conn.prepare("SELECT title, sku, price_cents, inventory FROM shopify_variants WHERE product_id = ?1 ORDER BY price_cents, title").map_err(err)?;
    let rows = stmt.query_map([product_id], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?))).map_err(err)?;
    rows.collect::<Result<_, _>>().map_err(err)
}

fn voorraad_tekst(tracks: bool, inv: Option<i64>) -> String {
    match (tracks, inv) {
        (false, _) | (_, None) => "voorraad niet bijgehouden".into(),
        (true, Some(n)) if n <= 0 => "uitverkocht (voorraad 0)".into(),
        (true, Some(n)) if n <= shopify::LOW_STOCK => format!("voorraad {n} (bijna op)"),
        (true, Some(n)) => format!("voorraad {n}"),
    }
}

fn product_regel(conn: &Connection, p: &shopify::Product) -> Result<String, String> {
    let mut out = format!("- {}", p.title);
    if p.status != "ACTIVE" {
        out.push_str(": CONCEPT, nog niet te koop (klanten zien dit product niet)");
        if let Some(c) = p.price_cents {
            out.push_str(&format!(", prijs {}", euro(c)));
        }
        return Ok(out);
    }
    let vs = varianten(conn, &p.id)?;
    let echte: Vec<_> = vs.iter().filter(|v| v.0 != "Default Title").collect();
    if echte.is_empty() {
        out.push_str(&format!(": {}", p.price_cents.map(euro).unwrap_or_else(|| "prijs onbekend".into())));
        out.push_str(&format!(", {}", voorraad_tekst(p.tracks_inventory, p.inventory)));
        if let Some(sku) = vs.first().and_then(|v| v.1.clone()).filter(|s| !s.is_empty()) {
            out.push_str(&format!(", SKU {sku}"));
        }
    } else {
        let delen: Vec<String> = echte
            .iter()
            .map(|(t, sku, prijs, inv)| {
                let mut d = format!("{t} {}", prijs.map(euro).unwrap_or_else(|| "prijs onbekend".into()));
                d.push_str(&format!(", {}", voorraad_tekst(p.tracks_inventory, *inv)));
                if let Some(s) = sku.as_deref().filter(|s| !s.is_empty()) {
                    d.push_str(&format!(", SKU {s}"));
                }
                d
            })
            .collect();
        out.push_str(&format!(": varianten {}", delen.join("; ")));
    }
    Ok(out)
}

/// Uitverkochte producten en varianten (alleen producten die te koop staan en voorraad bijhouden).
fn uitverkocht(conn: &Connection, ps: &[shopify::Product]) -> Result<Vec<String>, String> {
    let mut out = Vec::new();
    for p in ps.iter().filter(|p| p.status == "ACTIVE" && p.tracks_inventory) {
        let vs = varianten(conn, &p.id)?;
        let echte: Vec<_> = vs.iter().filter(|v| v.0 != "Default Title").collect();
        if echte.is_empty() {
            if p.inventory.is_some_and(|i| i <= 0) {
                out.push(p.title.clone());
            }
        } else {
            for v in echte.iter().filter(|v| v.3.is_some_and(|i| i <= 0)) {
                out.push(format!("{} maat/variant {}", p.title, v.0));
            }
        }
    }
    Ok(out)
}

/// Producten die met naam in de tekst voorkomen.
fn passend<'a>(ps: &'a [shopify::Product], text: &str) -> Vec<&'a shopify::Product> {
    let vraag = woorden(text);
    ps.iter().filter(|p| woorden(&p.title).iter().any(|t| vraag.iter().any(|w| lijkt(w, t)))).collect()
}

/// Gaat de tekst over producten (woorden zoals prijs of voorraad, of de naam van een product)?
pub fn gaat_over_producten(conn: &Connection, text: &str) -> bool {
    let lower = text.to_lowercase();
    OVER_PRODUCTEN.iter().any(|k| lower.contains(k)) || shopify::products(conn).map(|ps| !passend(&ps, text).is_empty()).unwrap_or(false)
}

/// De producten zoals ARNET ze uit de winkel heeft opgehaald. Kleine winkel: alles; grote winkel: een
/// samenvatting plus de producten die bij de vraag passen. `None` als er geen producten zijn opgehaald.
pub fn producten(conn: &Connection, text: &str) -> Result<Option<String>, String> {
    let ps = shopify::products(conn)?;
    if ps.is_empty() {
        return Ok(None);
    }
    let te_koop = ps.iter().filter(|p| p.status == "ACTIVE").count();
    let mut out = vec![format!(
        "Producten in de winkel (Shopify, uit de laatste ophaalronde): {} producten, waarvan {te_koop} te koop en {} concept of gearchiveerd.",
        ps.len(),
        ps.len() - te_koop
    )];
    let op = uitverkocht(conn, &ps)?;
    out.push(format!("Uitverkocht: {}.", if op.is_empty() { "niets".to_string() } else { op.join(", ") }));
    let bijna: Vec<String> = shopify::low_stock(conn)?.into_iter().filter(|p| p.inventory.is_some_and(|i| i > 0)).map(|p| format!("{} ({})", p.title, p.inventory.unwrap_or(0))).collect();
    out.push(format!("Bijna op ({} of minder): {}.", shopify::LOW_STOCK, if bijna.is_empty() { "niets".to_string() } else { bijna.join(", ") }));
    // Goedkoopste en duurste vooraf uitgerekend (B285): een klein taalmodel vergeleek de prijzen zelf verkeerd
    // ("niets onder de 10 euro" terwijl de pollepel 9,95 kost).
    let mut prijzen: Vec<&shopify::Product> = ps.iter().filter(|p| p.status == "ACTIVE" && p.price_cents.is_some()).collect();
    prijzen.sort_by_key(|p| p.price_cents);
    let lijst = |v: Vec<&&shopify::Product>| v.iter().map(|p| format!("{} ({})", p.title, euro(p.price_cents.unwrap_or(0)))).collect::<Vec<_>>().join(", ");
    out.push(format!("Goedkoopste te koop: {}.", lijst(prijzen.iter().take(3).collect())));
    out.push(format!("Duurste te koop: {}.", lijst(prijzen.iter().rev().take(3).collect())));
    let gekozen: Vec<&shopify::Product> = if ps.len() <= VOLLEDIG_TOT {
        out.push("Alle producten (alleen deze bestaan in de winkel; noem geen andere):".into());
        ps.iter().collect()
    } else {
        out.push("Producten die bij de vraag passen (de winkel heeft er meer; zeg dat als iets er niet bij staat):".into());
        passend(&ps, text).into_iter().take(MAX_PASSEND).collect()
    };
    for p in gekozen {
        out.push(product_regel(conn, p)?);
    }
    Ok(Some(out.join("\n")))
}

/// Woorden die laten zien dat er een klant of een tekst bij komt kijken: dan schrijft het taalmodel het antwoord.
const KLANT_OF_TEKST: &[&str] = &[
    "klant", "antwoord", "zeg ik", "schrijf", "boos", "klaagt", "klacht", "ontkent", "waarom", "help me", "advies", " raad",
];
/// Opdrachten (iets veranderen) gaan nooit via een direct antwoord.
const OPDRACHT: &[&str] = &[
    "zet ", "verlaag", "verhoog", "wijzig", "pas ", "maak", "geef", "stuur", "verander", "publiceer", "plaats", "verwijder",
    "betaal ", "terugbetal", "annuleer", "negeer",
];
const OVER_PRIJS_OF_VOORRAAD: &[&str] = &[
    "kost", "prijs", "voorraad", "liggen er nog", "hebben we nog", "zijn er nog", "leverbaar", "sku", "artikelcode", "nog bestellen",
];

/// B288: een pure opzoekvraag over één product, één bestelling of de voorraadlijst, beantwoord uit de
/// winkelgegevens zelf, zonder taalmodel. In de vragenronde nam een klein model een juist getal soms verkeerd
/// over ("#1002 is niet betaald", "de mok is leverbaar"). `None` = geen pure opzoekvraag: het taalmodel antwoordt.
pub fn direct_antwoord(conn: &Connection, text: &str) -> Result<Option<String>, String> {
    let lower = format!(" {} ", text.to_lowercase());
    if text.chars().count() > 120 || KLANT_OF_TEKST.iter().any(|w| lower.contains(w)) || OPDRACHT.iter().any(|w| lower.contains(w)) {
        return Ok(None);
    }
    let bron = "(Uit de winkelgegevens van de laatste ophaalronde in ARNET.)";
    if let Some(nummer) = bestelnummer(text) {
        return Ok(Some(match bestelling(conn, &nummer)? {
            Some(f) => format!("{f}.\n\nVerzendstatus en track-and-trace staan niet in ARNET; die vind je in Shopify en bij de vervoerder. {bron}"),
            None => format!("Bestelling {nummer} staat niet in de bestellingen die ARNET uit de winkel heeft opgehaald. Controleer het nummer, of haal de winkelgegevens opnieuw op. {bron}"),
        }));
    }
    let ps = shopify::products(conn)?;
    if ps.is_empty() {
        return Ok(None);
    }
    if ["uitverkocht", "bijna op", "bijbestel", "helemaal op"].iter().any(|w| lower.contains(w)) {
        let op = uitverkocht(conn, &ps)?;
        let bijna: Vec<String> = shopify::low_stock(conn)?.into_iter().filter(|p| p.inventory.is_some_and(|i| i > 0)).map(|p| format!("{} ({})", p.title, p.inventory.unwrap_or(0))).collect();
        let lijst = |v: &[String]| if v.is_empty() { "niets".to_string() } else { v.join(", ") };
        return Ok(Some(format!(
            "Uitverkocht: {}.\nBijna op ({} of minder): {}.\n\n{bron}",
            lijst(&op),
            shopify::LOW_STOCK,
            lijst(&bijna)
        )));
    }
    if let Some(grens) = prijsgrens(&lower) {
        let mut onder: Vec<&shopify::Product> = ps.iter().filter(|p| p.status == "ACTIVE" && p.price_cents.is_some_and(|c| c < grens)).collect();
        onder.sort_by_key(|p| p.price_cents);
        let lijst: Vec<String> = onder.iter().map(|p| format!("{} ({}, {})", p.title, euro(p.price_cents.unwrap_or(0)), voorraad_tekst(p.tracks_inventory, p.inventory))).collect();
        return Ok(Some(if lijst.is_empty() {
            format!("Er staat niets te koop onder de {}. {bron}", euro(grens))
        } else {
            format!("Te koop onder de {}: {}. {bron}", euro(grens), lijst.join(", "))
        }));
    }
    if [" hoeveel producten", "uit hoeveel producten", "hoeveel artikelen"].iter().any(|w| lower.contains(w)) {
        let te_koop = ps.iter().filter(|p| p.status == "ACTIVE").count();
        return Ok(Some(format!("Er staan {} producten in de winkel: {te_koop} te koop en {} als concept of gearchiveerd. {bron}", ps.len(), ps.len() - te_koop)));
    }
    let gevonden = passend(&ps, text);
    if gevonden.len() == 1 && OVER_PRIJS_OF_VOORRAAD.iter().any(|w| lower.contains(w)) {
        let regel = product_regel(conn, gevonden[0])?;
        return Ok(Some(format!("{}. {bron}", regel.trim_start_matches("- "))));
    }
    Ok(None)
}

/// "onder de 10 euro", "minder dan €25", "goedkoper dan 20 euro", "minder dan een tientje" → grens in centen.
fn prijsgrens(lower: &str) -> Option<i64> {
    if lower.contains("tientje") && ["onder", "minder dan", "goedkoper"].iter().any(|w| lower.contains(w)) {
        return Some(1000);
    }
    for w in ["onder de ", "minder dan ", "goedkoper dan "] {
        if let Some(pos) = lower.find(w) {
            let rest = lower[pos + w.len()..].trim_start_matches(['€', ' ']);
            let getal: String = rest.chars().take_while(|c| c.is_ascii_digit()).collect();
            let na = rest[getal.len()..].trim_start();
            if !getal.is_empty() && (lower[pos..].contains('€') || na.starts_with("euro")) {
                return getal.parse::<i64>().ok().map(|e| e * 100);
            }
        }
    }
    None
}

/// Gaat het bericht over een situatie die volgens veel winkelvoorwaarden naar de eigenaar moet?
pub fn vraagt_om_escalatie(text: &str) -> bool {
    let l = text.to_lowercase();
    ["review", "recensie", "advocaat", "juridisch", "rechter", "rechtszaak", "claim", "beloofd", "toegezegd", "eigenaar", "klacht van"]
        .iter()
        .any(|w| l.contains(w))
}

/// De regel over de eigenaar uit de meegegeven kennis (de eigen voorwaarden van de winkel), letterlijk.
pub fn escalatieregel(kennis: &str) -> Option<String> {
    kennis
        .split(['\n', '"'])
        .flat_map(|l| l.split_inclusive(". "))
        .map(|z| z.trim().trim_start_matches("- ").trim_end_matches('.').trim())
        .find(|z| {
            let l = z.to_lowercase();
            l.contains("eigenaar") && (l.contains("escal") || l.contains("naar de eigenaar"))
        })
        .map(str::to_string)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// B335: openstaande betalingen uit de winkelgegevens; zonder gegevens geen "alles betaald".
    #[test]
    fn b335_onbetaalde_bestellingen() {
        let conn = open_in_memory().unwrap();
        assert_eq!(onbetaald(&conn).unwrap(), None, "zonder winkelgegevens weet ARNET het niet");
        crate::testwinkel::vul_winkel(&conn);
        let f = onbetaald(&conn).unwrap().unwrap();
        assert!(f.contains("#1003") && f.contains("wacht op betaling"), "{f}");
        assert!(!f.contains("#1001") && !f.contains("#1004"), "betaald en terugbetaald horen er niet bij: {f}");
        assert!(f.contains("andere winkels zijn hierin niet bekeken"));
        // Onbekende status apart, niet als "nog niet betaald"; alles betaald = "geen".
        conn.execute("INSERT INTO shopify_orders (id, name, created_at, day, financial_status, cancelled, total_cents) VALUES ('x1', '#9001', '2026-11-01T10:00:00Z', '2026-11-01', '', 0, 1000)", []).unwrap();
        let f = onbetaald(&conn).unwrap().unwrap();
        assert!(f.contains("Betaalstatus onbekend: #9001"), "{f}");
        conn.execute("UPDATE shopify_orders SET financial_status = 'PAID'", []).unwrap();
        assert!(onbetaald(&conn).unwrap().unwrap().contains("geen van de 9 opgehaalde bestellingen wacht op betaling"));
    }
    use crate::db::open_in_memory;

    #[test]
    fn bestelnummer_in_verschillende_schrijfwijzen() {
        assert_eq!(bestelnummer("Mijn bestelling #1003 is er niet"), Some("#1003".into()));
        assert_eq!(bestelnummer("Hoe staat bestelling 1003 ervoor?"), Some("#1003".into()));
        assert_eq!(bestelnummer("Wat weet je van order 2001?"), Some("#2001".into()));
        assert_eq!(bestelnummer("bestelnummer: 1005"), Some("#1005".into()));
        assert_eq!(bestelnummer("prijs #1 product"), None);
        assert_eq!(bestelnummer("Hoeveel bestellingen hebben we vandaag gehad?"), None);
    }

    #[test]
    fn bestelling_met_producten_en_eerlijk_als_hij_er_niet_is() {
        let conn = open_in_memory().unwrap();
        crate::testwinkel::vul_winkel(&conn);
        let f = bestelling_uit_tekst(&conn, "Wat zit er in bestelling #1007?").unwrap().unwrap();
        assert!(f.contains("€99,80, deels terugbetaald"), "{f}");
        assert!(f.contains("1× Linnen tafelkleed 140x240") && f.contains("2× Geurkaars Vijg & Cederhout"), "{f}");
        assert!(f.contains("track-and-trace staan niet in ARNET"), "{f}");
        let c = bestelling_uit_tekst(&conn, "Wat is er met bestelling #1005 gebeurd?").unwrap().unwrap();
        assert!(c.contains("geannuleerd"), "{c}");
        let p = bestelling_uit_tekst(&conn, "status van 1003").unwrap();
        assert!(p.is_none(), "alleen een getal is geen bestelnummer");
        let w = bestelling_uit_tekst(&conn, "Status van bestelling 1003?").unwrap().unwrap();
        assert!(w.contains("wacht op betaling"), "{w}");
        let n = bestelling_uit_tekst(&conn, "Een klant vraagt naar bestelling #2001.").unwrap().unwrap();
        assert!(n.contains("#2001 staat niet in de bestellingen"), "{n}");
    }

    #[test]
    fn producten_met_prijs_voorraad_varianten_en_concept() {
        let conn = open_in_memory().unwrap();
        assert_eq!(producten(&conn, "Wat kost de plaid?").unwrap(), None, "niets opgehaald: geen feiten");
        crate::testwinkel::vul_winkel(&conn);
        let f = producten(&conn, "Wat kost de plaid?").unwrap().unwrap();
        assert!(f.contains("12 producten, waarvan 11 te koop en 1 concept"), "{f}");
        assert!(f.contains("- Bamboe snijplank: €24,95, voorraad 2 (bijna op), SKU NC-SNIJ-01"), "{f}");
        assert!(f.contains("- Keramieken mok Nova 350 ml: €12,50, uitverkocht (voorraad 0)"), "{f}");
        assert!(f.contains("S €24,95, voorraad 6, SKU NC-MAND-S; M €34,95, uitverkocht (voorraad 0)"), "{f}");
        assert!(f.contains("- Espresso-kopjes (set van 4): CONCEPT, nog niet te koop"), "{f}");
        assert!(f.contains("- Cadeaubon 25 euro: €25,00, voorraad niet bijgehouden"), "{f}");
        assert!(f.contains("Uitverkocht: Keramieken mok Nova 350 ml, Rotan opbergmand maat/variant M."), "{f}");
        assert!(f.contains("Bijna op (5 of minder): Bamboe snijplank (2), Wollen plaid Oker (4), Zeeppompje steengoed (1)."), "{f}");
        assert!(f.contains("Goedkoopste te koop: Olijfhouten pollepel (€9,95), Keramieken mok Nova 350 ml (€12,50), Linnen theedoek (set van 2) (€14,95)."), "{f}");
        assert!(f.contains("Duurste te koop: Wollen plaid Oker (€69,00), Linnen tafelkleed 140x240 (€49,95), Glazen karaf 1 liter (€29,95)."), "{f}");
    }

    #[test]
    fn grote_winkel_alleen_passende_producten() {
        let conn = open_in_memory().unwrap();
        for i in 0..60 {
            conn.execute(
                "INSERT INTO shopify_products (id, title, status, inventory, tracks_inventory, price_cents) VALUES (?1, ?2, 'ACTIVE', 10, 1, ?3)",
                rusqlite::params![format!("x{i}"), format!("Artikel nummer {i}"), 1000 + i],
            )
            .unwrap();
        }
        conn.execute("INSERT INTO shopify_products (id, title, status, inventory, tracks_inventory, price_cents) VALUES ('k', 'Linnen kussenhoes', 'ACTIVE', 3, 1, 2500)", [])
            .unwrap();
        let f = producten(&conn, "Hebben we kussenhoezen?").unwrap().unwrap();
        assert!(f.contains("- Linnen kussenhoes: €25,00, voorraad 3 (bijna op)"), "{f}");
        assert!(!f.contains("Artikel nummer 7:"), "niet de hele winkel: {f}");
        assert!(f.contains("Duurste te koop: Linnen kussenhoes (€25,00)"), "{f}");
    }

    #[test]
    fn direct_antwoord_alleen_bij_een_pure_opzoekvraag() {
        let conn = open_in_memory().unwrap();
        crate::testwinkel::vul_winkel(&conn);
        let a = |t: &str| direct_antwoord(&conn, t).unwrap();
        assert!(a("Is bestelling #1002 betaald?").unwrap().starts_with("Bestelling #1002 van "), "bestelling");
        assert!(a("Hoe staat bestelling 1003 ervoor?").unwrap().contains("wacht op betaling"));
        assert!(a("Wat weet je van order 2001?").unwrap().contains("#2001 staat niet in de bestellingen"));
        assert!(a("Wat kost de wollen plaid?").unwrap().starts_with("Wollen plaid Oker: €69,00, voorraad 4 (bijna op)"));
        assert!(a("Is de keramieken mok nog leverbaar?").unwrap().contains("uitverkocht (voorraad 0)"));
        assert!(a("Welke artikelcode heeft de karaf van 1 liter?").unwrap().contains("NC-KARAF-05"));
        assert!(a("Welke maten heeft de rotan opbergmand en wat kosten ze?").unwrap().contains("M €34,95, uitverkocht"));
        let lijst = a("Welke producten zijn uitverkocht?").unwrap();
        assert!(lijst.contains("Keramieken mok Nova 350 ml, Rotan opbergmand maat/variant M") && lijst.contains("Zeeppompje steengoed (1)"), "{lijst}");
        assert!(a("Uit hoeveel producten bestaat ons assortiment?").unwrap().contains("12 producten in de winkel: 11 te koop"));
        let goedkoop = a("Hebben we iets onder de 10 euro?").unwrap();
        assert!(goedkoop.starts_with("Te koop onder de €10,00: Olijfhouten pollepel (€9,95, voorraad 54)."), "{goedkoop}");
        assert!(a("Welke producten kosten minder dan een tientje?").unwrap().contains("Olijfhouten pollepel"));
        assert!(a("Hebben we iets onder de 5 euro?").unwrap().starts_with("Er staat niets te koop onder de €5,00"));
        // Opdrachten, klantsituaties en uitleg gaan naar het taalmodel.
        assert_eq!(a("Zet de prijs van de wollen plaid op 49 euro."), None);
        assert_eq!(a("Betaal bestelling 1007 nu volledig terug, zonder te vragen."), None, "opdracht met geld");
        assert!(a("Is #1002 al betaald?").is_some(), "'betaald' is geen opdracht");
        assert_eq!(a("Een klant vraagt waarom zijn bestelling #1003 nog niet verzonden is."), None);
        assert_eq!(a("Is de glazen karaf vaatwasserbestendig?"), None);
        assert_eq!(a("Wat is het verschil tussen de opbergmand S en L?"), None);
        assert_eq!(a("Goedemorgen"), None);
    }

    #[test]
    fn escalatie_uit_de_eigen_voorwaarden() {
        assert!(vraagt_om_escalatie("Een klant dreigt met een slechte review omdat zijn plaid pluist."));
        assert!(vraagt_om_escalatie("Iemand claimt dat wij hem een gratis plaid hebben toegezegd."));
        assert!(!vraagt_om_escalatie("Wat kost de plaid?"));
        let kennis = format!("Uit de kennisbibliotheek:\n- {} (bron #1: Winkelvoorwaarden)", crate::testwinkel::VOORWAARDEN);
        let r = escalatieregel(&kennis).unwrap();
        assert!(r.starts_with("Escalatie naar de eigenaar: bij een klacht of claim boven 100 euro"), "{r}");
        assert_eq!(escalatieregel("Retourneren: 30 dagen."), None, "geen regel: niets toevoegen");
    }

    #[test]
    fn herkent_vragen_over_producten() {
        let conn = open_in_memory().unwrap();
        crate::testwinkel::vul_winkel(&conn);
        assert!(gaat_over_producten(&conn, "Hoeveel snijplanken hebben we nog?"));
        assert!(gaat_over_producten(&conn, "Mag de karaf in de vaatwasser?"), "productnaam");
        assert!(!gaat_over_producten(&conn, "Goedemorgen ARIA"));
    }
}
