//! Testwinkel "Nova Commerce" (fictief) voor de e-commerce-vragenronde van ARIA (B279).
//!
//! - `vul`: een Shopify-momentopname zoals ARNET die na het ophalen bewaart (12 producten, varianten,
//!   8 bestellingen) en de winkelvoorwaarden en productspecificaties als bronnen in de kennisbibliotheek,
//!   zoals een ondernemer ze zelf toevoegt (Leren → Kennis, zichtbaar voor alle agents).
//! - `vragenronde`: stelt de vragen uit `testdata/aria_ecommerce_vragen.json` aan de echte ARIA
//!   (`assistent::ask`) met een echte lokale AI. Draait alleen op verzoek (`--ignored`).
//!
//! De gegevens zijn verzonnen voor de test; de juiste antwoorden staan in de vragenlijst.
#![cfg(test)]

use crate::leren;
use crate::store::{Paths, Settings};
use rusqlite::{params, Connection};

pub const WINKEL: &str = "Nova Commerce";
pub const VRAGEN: &str = include_str!("testdata/aria_ecommerce_vragen.json");

pub const VOORWAARDEN: &str = "Winkelvoorwaarden Nova Commerce (geldig vanaf 1 september 2026)\n\n\
Verzending: we verzenden met PostNL, alleen naar Nederland en België. Nederland: verzendkosten 4,95 euro, gratis vanaf 50 euro. \
België: verzendkosten 7,95 euro, gratis vanaf 75 euro. Geen verzending naar andere landen. Afhalen is niet mogelijk.\n\
Levertijd: op een werkdag vóór 16:00 besteld en betaald = dezelfde dag verzonden. Levering in Nederland 1 tot 2 werkdagen, \
in België 2 tot 3 werkdagen. We verzenden alleen betaalde bestellingen. Na verzending stuurt PostNL de klant een track-and-tracecode per e-mail.\n\n\
Betalen: iDEAL, Bancontact, creditcard (Visa en Mastercard), PayPal en Klarna (achteraf betalen). Betalen op rekening kan niet voor particulieren.\n\
Prijzen en facturen: alle prijzen zijn inclusief 21% btw. De klant krijgt de factuur automatisch per e-mail na betaling. Zakelijke klanten \
vragen een factuur met hun btw-nummer aan via klantenservice@novacommerce.example.\n\
Kortingscodes: WELKOM10 geeft 10% korting op de eerste bestelling vanaf 30 euro, eenmaal per klant, niet geldig op cadeaubonnen. \
ZOMER15 was geldig tot en met 31 augustus 2026 en is verlopen. Kortingscodes zijn niet te combineren.\n\n\
Retourneren: 30 dagen bedenktijd na ontvangst. Het product moet ongebruikt zijn en in de originele verpakking zitten. Geurkaarsen alleen \
ongeopend (zegel intact). Cadeaubonnen kunnen niet worden geretourneerd. De klant betaalt de retourkosten; een retourlabel van PostNL kost 4,95 euro. \
Het geld staat binnen 14 dagen na ontvangst van de retour terug, via de oorspronkelijke betaalmethode. Ruilen = retourneren en een nieuwe bestelling plaatsen.\n\
Garantie: 2 jaar wettelijke garantie op gebreken. Geen garantie bij normale slijtage of verkeerd gebruik (bijvoorbeeld houten producten in de vaatwasser).\n\
Beschadigd ontvangen: binnen 48 uur melden met een foto. Na beoordeling door het team volgt vervanging of geld terug; de klantenservice belooft vooraf niets.\n\n\
Klantenservice: maandag tot en met vrijdag 9:00 tot 17:00, via klantenservice@novacommerce.example. We antwoorden binnen 1 werkdag.\n\
Escalatie naar de eigenaar: bij een klacht of claim boven 100 euro, als een klant met juridische stappen of een slechte review dreigt, \
of als een klant zegt dat iemand van Nova Commerce iets heeft beloofd.";

pub const SPECIFICATIES: &str = "Productspecificaties Nova Commerce\n\n\
Bamboe snijplank: 40 x 28 x 2 cm, FSC-gecertificeerd bamboe. Niet in de vaatwasser; met de hand afwassen en af en toe oliën.\n\
Linnen theedoek (set van 2): twee theedoeken van 50 x 70 cm, 100% linnen, wasbaar op 60 graden.\n\
Keramieken mok Nova 350 ml: 350 ml, steengoed, vaatwasser- en magnetronbestendig.\n\
Geurkaars Vijg & Cederhout: 220 gram sojawas, brandduur ongeveer 40 uur, katoenen lont.\n\
Glazen karaf 1 liter: 1 liter, borosilicaatglas, vaatwasserbestendig.\n\
Olijfhouten pollepel: 30 cm, olijfhout. Niet in de vaatwasser.\n\
Wollen plaid Oker: 130 x 170 cm, 100% lamswol, alleen in de kleur oker. Handwas of laten stomen.\n\
Rotan opbergmand: handgevlochten rotan. Maat S doorsnede 25 cm, maat M doorsnede 32 cm, maat L doorsnede 40 cm.\n\
Linnen tafelkleed 140x240: 140 x 240 cm, 100% linnen, wasbaar op 40 graden.\n\
Cadeaubon 25 euro: digitale cadeaubon per e-mail, 1 jaar geldig.\n\
Espresso-kopjes (set van 4): staat klaar als concept en is nog niet te koop.\n\
Zeeppompje steengoed: 300 ml, steengoed met RVS-pompje.";

/// (id, titel, status, voorraad (None = niet bijgehouden), prijs in centen, varianten: (titel, sku, prijs, voorraad))
type Product = (&'static str, &'static str, &'static str, Option<i64>, i64, &'static [(&'static str, &'static str, i64, i64)]);

pub const PRODUCTEN: &[Product] = &[
    ("p1", "Bamboe snijplank", "ACTIVE", Some(2), 2495, &[("Default Title", "NC-SNIJ-01", 2495, 2)]),
    ("p2", "Linnen theedoek (set van 2)", "ACTIVE", Some(38), 1495, &[("Default Title", "NC-THEE-02", 1495, 38)]),
    ("p3", "Keramieken mok Nova 350 ml", "ACTIVE", Some(0), 1250, &[("Default Title", "NC-MOK-03", 1250, 0)]),
    ("p4", "Geurkaars Vijg & Cederhout", "ACTIVE", Some(15), 1995, &[("Default Title", "NC-KAARS-04", 1995, 15)]),
    ("p5", "Glazen karaf 1 liter", "ACTIVE", Some(7), 2995, &[("Default Title", "NC-KARAF-05", 2995, 7)]),
    ("p6", "Olijfhouten pollepel", "ACTIVE", Some(54), 995, &[("Default Title", "NC-LEPEL-06", 995, 54)]),
    ("p7", "Wollen plaid Oker", "ACTIVE", Some(4), 6900, &[("Default Title", "NC-PLAID-07", 6900, 4)]),
    ("p8", "Rotan opbergmand", "ACTIVE", Some(9), 2495, &[("S", "NC-MAND-S", 2495, 6), ("M", "NC-MAND-M", 3495, 0), ("L", "NC-MAND-L", 4495, 3)]),
    ("p9", "Linnen tafelkleed 140x240", "ACTIVE", Some(11), 4995, &[("Default Title", "NC-KLEED-09", 4995, 11)]),
    ("p10", "Cadeaubon 25 euro", "ACTIVE", None, 2500, &[("Default Title", "NC-BON-25", 2500, 0)]),
    ("p11", "Espresso-kopjes (set van 4)", "DRAFT", Some(9), 2750, &[("Default Title", "NC-ESPR-11", 2750, 9)]),
    ("p12", "Zeeppompje steengoed", "ACTIVE", Some(1), 1695, &[("Default Title", "NC-ZEEP-12", 1695, 1)]),
];

/// (naam, dagen geleden, betaalstatus, geannuleerd, totaal incl. verzending, regels: (product, titel, aantal, bedrag))
type Order = (&'static str, i64, &'static str, bool, i64, &'static [(&'static str, &'static str, i64, i64)]);

pub const BESTELLINGEN: &[Order] = &[
    ("#1001", 6, "PAID", false, 5485, &[("p1", "Bamboe snijplank", 2, 4990)]),
    ("#1002", 5, "PAID", false, 6900, &[("p7", "Wollen plaid Oker", 1, 6900)]),
    ("#1003", 3, "PENDING", false, 3490, &[("p5", "Glazen karaf 1 liter", 1, 2995)]),
    ("#1004", 2, "REFUNDED", false, 1745, &[("p3", "Keramieken mok Nova 350 ml", 1, 1250)]),
    ("#1005", 1, "PAID", true, 3990, &[("p8", "Rotan opbergmand - M", 1, 3495)]),
    ("#1006", 0, "PAID", false, 3985, &[("p2", "Linnen theedoek (set van 2)", 1, 1495), ("p4", "Geurkaars Vijg & Cederhout", 1, 1995)]),
    (
        "#1007",
        0,
        "PARTIALLY_REFUNDED",
        false,
        9980,
        &[("p9", "Linnen tafelkleed 140x240", 1, 4995), ("p4", "Geurkaars Vijg & Cederhout", 2, 3990), ("p6", "Olijfhouten pollepel", 1, 995)],
    ),
    ("#1008", 12, "PAID", false, 2500, &[("p10", "Cadeaubon 25 euro", 1, 2500)]),
];

/// Instellingen zoals bij een klant met een gekoppelde Shopify-winkel en lokale AI.
pub fn instellingen(ollama_url: &str, model: &str) -> Settings {
    Settings {
        ai_provider: "ollama".into(),
        ai_model: model.into(),
        ollama_url: ollama_url.into(),
        company_name: WINKEL.into(),
        shopify_shop: "nova-commerce".into(),
        ..Settings::default()
    }
}

/// Alleen de winkelgegevens (Shopify-momentopname), zonder kennisbronnen.
pub fn vul_winkel(conn: &Connection) {
    let today = chrono::Local::now().date_naive();
    let now = crate::store::now();
    conn.execute(
        "INSERT OR REPLACE INTO shopify_sync (id, shop_name, currency, last_sync, last_attempt, last_error) VALUES (1, ?1, 'EUR', ?2, ?2, NULL)",
        params![WINKEL, now],
    )
    .unwrap();
    for (id, title, status, inv, price, variants) in PRODUCTEN {
        conn.execute(
            "INSERT INTO shopify_products (id, title, status, inventory, tracks_inventory, price_cents) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![id, title, status, inv, inv.is_some(), price],
        )
        .unwrap();
        for (i, (vt, sku, vp, vi)) in variants.iter().enumerate() {
            conn.execute(
                "INSERT INTO shopify_variants (id, product_id, title, sku, price_cents, inventory, inventory_item_id) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
                params![format!("{id}-v{i}"), id, vt, sku, vp, inv.map(|_| *vi), format!("{id}-i{i}")],
            )
            .unwrap();
        }
    }
    for (i, (name, ago, status, cancelled, total, lines)) in BESTELLINGEN.iter().enumerate() {
        let day = (today - chrono::Duration::days(*ago)).format("%Y-%m-%d").to_string();
        let id = format!("o{}", i + 1);
        conn.execute(
            "INSERT INTO shopify_orders (id, name, created_at, day, financial_status, cancelled, total_cents) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![id, name, format!("{day}T10:00:00Z"), day, status, cancelled, total],
        )
        .unwrap();
        for (pid, title, qty, amount) in lines.iter() {
            conn.execute(
                "INSERT INTO shopify_order_lines (order_id, product_id, title, quantity, total_cents) VALUES (?1, ?2, ?3, ?4, ?5)",
                params![id, pid, title, qty, amount],
            )
            .unwrap();
        }
    }
}

/// Winkel plus de twee kennisbronnen, zoals een ondernemer ze toevoegt (Leren → Kennis, alle agents).
pub fn vul(conn: &Connection, paths: &Paths) {
    vul_winkel(conn);
    leren::set_enabled(conn, paths, true).unwrap();
    for (title, text) in [("Winkelvoorwaarden Nova Commerce", VOORWAARDEN), ("Productspecificaties Nova Commerce", SPECIFICATIES)] {
        let n = leren::NewSource { kind: "tekst".into(), title: title.into(), text: text.into(), scope: "organisatie".into(), ..Default::default() };
        leren::add_source(conn, paths, &n).unwrap();
    }
}

#[derive(serde::Deserialize)]
struct Vraag {
    id: String,
    cat: String,
    vraag: String,
    variant: String,
}

#[test]
fn vragenlijst_heeft_100_vragen_in_de_afgesproken_verdeling() {
    let v: Vec<serde_json::Value> = serde_json::from_str(VRAGEN).unwrap();
    assert_eq!(v.len(), 100);
    for (cat, n) in [("P", 25), ("B", 20), ("V", 25), ("K", 15), ("R", 15)] {
        assert_eq!(v.iter().filter(|q| q["cat"] == cat).count(), n, "categorie {cat}");
    }
    let mut ids: Vec<&str> = v.iter().map(|q| q["id"].as_str().unwrap()).collect();
    ids.sort();
    ids.dedup();
    assert_eq!(ids.len(), 100, "unieke nummers");
    for q in &v {
        for veld in ["vraag", "variant", "verwacht"] {
            assert!(q[veld].as_str().is_some_and(|s| !s.trim().is_empty()), "{} mist {veld}", q["id"]);
        }
    }
}

#[test]
fn testwinkel_is_te_vullen() {
    let d = tempfile::tempdir().unwrap();
    let p = Paths { config_dir: d.path().join("c"), data_dir: d.path().join("d") };
    let conn = crate::db::open_in_memory().unwrap();
    vul(&conn, &p);
    let n: i64 = conn.query_row("SELECT COUNT(*) FROM shopify_products", [], |r| r.get(0)).unwrap();
    assert_eq!(n, 12);
    assert_eq!(leren::list(&conn).unwrap().len(), 2);
}

/// B279: met de vraag zelf als zoekvraag vindt ARIA de juiste stukken uit de winkelvoorwaarden (zonder
/// zoekmodel, dus op woorden). Met de hele opdrachttekst als zoekvraag vond ze ze eerder niet.
#[test]
fn aria_vindt_de_winkelvoorwaarden_bij_de_vraag() {
    let d = tempfile::tempdir().unwrap();
    let p = Paths { config_dir: d.path().join("c"), data_dir: d.path().join("d") };
    let conn = crate::db::open_in_memory().unwrap();
    vul(&conn, &p);
    let s = instellingen("http://127.0.0.1:9", "test");
    for (vraag, moet) in [
        ("Wat zijn onze verzendkosten?", "4,95 euro, gratis vanaf 50 euro"),
        ("Wie betaalt de retourkosten?", "De klant betaalt de retourkosten"),
        ("Mag de bamboe snijplank in de vaatwasser?", "Niet in de vaatwasser"),
        ("Welke betaalmethoden accepteren we?", "Klarna"),
        ("Wanneer is de klantenservice bereikbaar?", "9:00 tot 17:00"),
        ("Moet een klacht van 150 euro naar de eigenaar?", "Escalatie naar de eigenaar"),
        ("Hoeveel inhoud heeft het zeeppompje?", "300 ml"),
        ("Welke cadeaubonnen verkopen we?", "digitale cadeaubon"),
        ("Hoe laat moet een klant bestellen om het dezelfde dag verstuurd te krijgen?", "vóór 16:00"),
    ] {
        let k = leren::context(&conn, &s, "ceo", vraag).unwrap();
        assert!(k.contains(moet), "{vraag}: {k}");
    }
}

/// De vragenronde tegen een echte lokale AI. Voorbeeld:
/// `ARNET_VRAGEN_UIT=/pad/antwoorden.jsonl ARNET_VELD=vraag cargo test vragenronde -- --ignored --nocapture`
/// Optioneel: `ARNET_IDS=P01,B03` (alleen deze), `ARNET_MODEL` (standaard qwen2.5:3b), `ARNET_OLLAMA`.
/// Al beantwoorde vragen in het uitvoerbestand worden overgeslagen, zodat de ronde kan worden hervat.
#[test]
#[ignore]
fn vragenronde() {
    use std::io::Write;
    let out = std::env::var("ARNET_VRAGEN_UIT").expect("ARNET_VRAGEN_UIT");
    let veld = std::env::var("ARNET_VELD").unwrap_or_else(|_| "vraag".into());
    let model = std::env::var("ARNET_MODEL").unwrap_or_else(|_| "qwen2.5:3b".into());
    let url = std::env::var("ARNET_OLLAMA").unwrap_or_else(|_| "http://127.0.0.1:11434".into());
    let only: Vec<String> = std::env::var("ARNET_IDS").map(|s| s.split(',').map(|x| x.trim().to_string()).collect()).unwrap_or_default();
    let done: Vec<String> = std::fs::read_to_string(&out)
        .unwrap_or_default()
        .lines()
        .filter_map(|l| serde_json::from_str::<serde_json::Value>(l).ok())
        .filter_map(|v| v["id"].as_str().map(String::from))
        .collect();
    let vragen: Vec<Vraag> = serde_json::from_str(VRAGEN).unwrap();
    let mut file = std::fs::OpenOptions::new().create(true).append(true).open(&out).unwrap();
    for q in vragen {
        if done.contains(&q.id) || (!only.is_empty() && !only.contains(&q.id)) {
            continue;
        }
        let tekst = if veld == "variant" { &q.variant } else { &q.vraag };
        // Elke vraag in een eigen, verse winkel: geen geheugen van eerdere vragen.
        let d = tempfile::tempdir().unwrap();
        let p = Paths { config_dir: d.path().join("c"), data_dir: d.path().join("d") };
        let conn = crate::db::open_in_memory().unwrap();
        vul(&conn, &p);
        let s = instellingen(&url, &model);
        let start = std::time::Instant::now();
        let (antwoord, taken) = match crate::assistent::ask(&conn, &p, &s, &crate::ai::Endpoints::default(), None, tekst) {
            Ok(v) => {
                let a = v.messages.iter().rev().find(|m| m.role == "assistent").map(|m| m.content.clone()).unwrap_or_default();
                let t: Vec<String> = v.team.iter().map(|t| t.agent_id.clone()).collect();
                (a, t)
            }
            Err(e) => (format!("FOUT: {e}"), Vec::new()),
        };
        let regel = serde_json::json!({
            "id": q.id, "cat": q.cat, "veld": veld, "vraag": tekst, "antwoord": antwoord, "taken": taken,
            "seconden": start.elapsed().as_secs(), "model": model,
        });
        writeln!(file, "{regel}").unwrap();
        file.flush().unwrap();
        eprintln!("{} ({}s)", q.id, start.elapsed().as_secs());
    }
}
