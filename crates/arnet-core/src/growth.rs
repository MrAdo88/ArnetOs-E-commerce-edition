//! Growth Commander, fase 10.1 (MVP): zichtbaarheid en groei, eerst alleen als **adviseur**.
//!
//! - Producten toevoegen (uit Shopify of met de hand) met prijs, inkoop, verzending, doel en budget.
//! - Rendabiliteit: marge per verkoop, maximale advertentiekosten per verkoop en break-even-ROAS. Wat
//!   een schatting is, staat erbij; ontbreekt een gegeven, dan wordt het niet verzonnen.
//! - Analyse: bevindingen met bewijs (bron, meting, waarde, periode, tijdstip) uit de echte gegevens
//!   van Shopify en Meta (alleen lezen). Elke bevinding is "vastgesteld", "vermoeden" of "geen
//!   gegevens". Eén hoofddiagnose zegt waar het grootste probleem zit.
//! - Plan zonder budget (€0): contentideeën voor twee weken. De gebruiker plaatst zelf; ARNET
//!   plaatst niets en geeft nooit geld uit in deze fase.
//! - Elke analyse is een run met status, die bewaard blijft. Hooguit één lopende analyse per product;
//!   een analyse die bleef hangen (bijv. na een herstart) wordt "onderbroken".
//! - De noodstop houdt ook de Growth Commander tegen.

use crate::ai::Endpoints;
use crate::db::{err, money, Cents};
use crate::dropshipping::VAT_PCT;
use crate::store::{append_log, load_emergency_stop, now, Paths, Settings};
use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};

pub const AGENT_ID: &str = "growth";
/// Werkstanden (instelling growth_mode). Adviseur: alleen op jouw knop. Geassisteerd: dagelijks zelf
/// analyseren, acties blijven op goedkeuring. Autopilot: daarnaast geplande video's zelf plaatsen binnen
/// een daglimiet. Nooit iets dat geld kost.
pub const MODES: [&str; 3] = ["adviseur", "geassisteerd", "autopilot"];
/// Schatting van de betaalkosten (iDEAL, kaart) als percentage van de prijs.
pub const PAYMENT_FEE_PCT: f64 = 2.0;
/// Vanaf zoveel weergaven zegt de klikratio iets.
pub const MIN_IMPRESSIONS: i64 = 1_000;
/// Vuistregel: minder dan 1% klikken op weergaven is laag.
pub const LOW_CTR_PCT: f64 = 1.0;
/// Vanaf zoveel klikken zonder één aankoop is er een probleem na de klik.
pub const MIN_CLICKS_NO_SALE: i64 = 100;
/// Pas vanaf dit bedrag aan advertenties iets zeggen over rendement (gelijk aan de Marketing-agent).
pub const MIN_SPEND: Cents = crate::marketing::ADVICE_MIN_SPEND;
/// Vanaf zoveel sessies op de productpagina zonder verkoop ligt het probleem op de pagina of in het aanbod.
pub const MIN_SESSIONS_NO_SALE: i64 = 100;
/// Een analyse die langer "bezig" is dan dit, is onderbroken.
const STALE_MINUTES: i64 = 15;
pub(crate) const PAID_STATUS_SQL: &str = "o.financial_status IN ('PAID', 'PARTIALLY_PAID', 'PARTIALLY_REFUNDED')";

// --- Producten ---

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct GrowthProduct {
    pub id: i64,
    pub shopify_id: Option<String>,
    pub name: String,
    pub url: String,
    pub description: String,
    pub audience: String,
    pub countries: String,
    pub price_cents: Option<Cents>,
    pub cost_cents: Option<Cents>,
    pub shipping_cents: Option<Cents>,
    pub goal: String,
    pub monthly_budget_cents: Cents,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Clone, Debug, Deserialize, Default)]
pub struct ProductInput {
    #[serde(default)]
    pub shopify_id: Option<String>,
    pub name: String,
    #[serde(default)]
    pub url: String,
    #[serde(default)]
    pub description: String,
    #[serde(default)]
    pub audience: String,
    #[serde(default)]
    pub countries: String,
    #[serde(default)]
    pub price_cents: Option<Cents>,
    #[serde(default)]
    pub cost_cents: Option<Cents>,
    #[serde(default)]
    pub shipping_cents: Option<Cents>,
    #[serde(default)]
    pub goal: String,
    #[serde(default)]
    pub monthly_budget_cents: Cents,
}

const PRODUCT_COLS: &str = "id, shopify_id, name, url, description, audience, countries, price_cents, cost_cents, shipping_cents, goal, \
                            monthly_budget_cents, created_at, updated_at";

fn product_row(r: &rusqlite::Row) -> rusqlite::Result<GrowthProduct> {
    Ok(GrowthProduct {
        id: r.get(0)?,
        shopify_id: r.get(1)?,
        name: r.get(2)?,
        url: r.get(3)?,
        description: r.get(4)?,
        audience: r.get(5)?,
        countries: r.get(6)?,
        price_cents: r.get(7)?,
        cost_cents: r.get(8)?,
        shipping_cents: r.get(9)?,
        goal: r.get(10)?,
        monthly_budget_cents: r.get(11)?,
        created_at: r.get(12)?,
        updated_at: r.get(13)?,
    })
}

pub fn list_products(conn: &Connection) -> Result<Vec<GrowthProduct>, String> {
    let mut stmt = conn.prepare(&format!("SELECT {PRODUCT_COLS} FROM growth_products ORDER BY name")).map_err(err)?;
    let rows = stmt.query_map([], product_row).map_err(err)?;
    rows.collect::<Result<_, _>>().map_err(err)
}

pub fn get_product(conn: &Connection, id: i64) -> Result<GrowthProduct, String> {
    conn.query_row(&format!("SELECT {PRODUCT_COLS} FROM growth_products WHERE id = ?1"), [id], product_row)
        .optional()
        .map_err(err)?
        .ok_or_else(|| "Product niet gevonden".to_string())
}

fn clean(input: ProductInput) -> Result<ProductInput, String> {
    let name = input.name.trim().to_string();
    if name.is_empty() || name.chars().count() > 150 {
        return Err("Geef het product een naam (hooguit 150 tekens)".into());
    }
    let url = input.url.trim().to_string();
    if !url.is_empty() && !(url.starts_with("https://") || url.starts_with("http://")) {
        return Err("Een link begint met https://".into());
    }
    let goal = if input.goal.trim().is_empty() { "verkoop".to_string() } else { input.goal.trim().to_string() };
    if !["verkoop", "bekendheid", "leads"].contains(&goal.as_str()) {
        return Err("Kies als doel verkoop, bekendheid of leads".into());
    }
    for (label, v) in [("prijs", input.price_cents), ("inkoopprijs", input.cost_cents), ("verzendkosten", input.shipping_cents)] {
        if v.is_some_and(|c| c < 0) {
            return Err(format!("De {label} kan niet negatief zijn"));
        }
    }
    if input.monthly_budget_cents < 0 {
        return Err("Het budget kan niet negatief zijn".into());
    }
    let countries = if input.countries.trim().is_empty() { "NL".to_string() } else { input.countries.trim().to_uppercase() };
    Ok(ProductInput {
        shopify_id: input.shopify_id.map(|s| s.trim().to_string()).filter(|s| !s.is_empty()),
        name,
        url,
        description: input.description.trim().chars().take(2_000).collect(),
        audience: input.audience.trim().chars().take(500).collect(),
        countries,
        goal,
        ..input
    })
}

/// Nieuw product (id = None) of een bestaand product bijwerken.
pub fn save_product(conn: &Connection, paths: &Paths, id: Option<i64>, input: ProductInput) -> Result<GrowthProduct, String> {
    let p = clean(input)?;
    let t = now();
    let id = match id {
        Some(id) => {
            get_product(conn, id)?;
            conn.execute(
                "UPDATE growth_products SET shopify_id = ?1, name = ?2, url = ?3, description = ?4, audience = ?5, countries = ?6,
                 price_cents = ?7, cost_cents = ?8, shipping_cents = ?9, goal = ?10, monthly_budget_cents = ?11, updated_at = ?12 WHERE id = ?13",
                params![p.shopify_id, p.name, p.url, p.description, p.audience, p.countries, p.price_cents, p.cost_cents, p.shipping_cents, p.goal, p.monthly_budget_cents, t, id],
            )
            .map_err(unique_err)?;
            id
        }
        None => {
            conn.execute(
                "INSERT INTO growth_products (shopify_id, name, url, description, audience, countries, price_cents, cost_cents, shipping_cents, goal,
                 monthly_budget_cents, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?12)",
                params![p.shopify_id, p.name, p.url, p.description, p.audience, p.countries, p.price_cents, p.cost_cents, p.shipping_cents, p.goal, p.monthly_budget_cents, t],
            )
            .map_err(unique_err)?;
            conn.last_insert_rowid()
        }
    };
    append_log(paths, "gebruiker", "Groei: product opgeslagen", &p.name)?;
    get_product(conn, id)
}

fn unique_err(e: rusqlite::Error) -> String {
    if e.to_string().contains("UNIQUE") {
        "Dit Shopify-product staat al in de lijst".into()
    } else {
        err(e)
    }
}

pub fn delete_product(conn: &Connection, paths: &Paths, id: i64) -> Result<(), String> {
    let p = get_product(conn, id)?;
    conn.execute("DELETE FROM growth_products WHERE id = ?1", [id]).map_err(err)?;
    append_log(paths, "gebruiker", "Groei: product verwijderd", &p.name)
}

/// Voegt actieve Shopify-producten toe die nog niet in de lijst staan. Prijs, inkoop en verzending
/// komen bij elke analyse opnieuw uit Shopify, Financiën en Dropshipping (tenzij met de hand ingevuld).
pub fn import_shopify(conn: &Connection, paths: &Paths) -> Result<usize, String> {
    let mut stmt = conn
        .prepare("SELECT id, title FROM shopify_products WHERE status = 'ACTIVE' AND id NOT IN (SELECT shopify_id FROM growth_products WHERE shopify_id IS NOT NULL) ORDER BY title")
        .map_err(err)?;
    let rows: Vec<(String, String)> = stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?))).map_err(err)?.collect::<Result<_, _>>().map_err(err)?;
    let t = now();
    for (id, title) in &rows {
        conn.execute(
            "INSERT INTO growth_products (shopify_id, name, created_at, updated_at) VALUES (?1, ?2, ?3, ?3)",
            params![id, title, t],
        )
        .map_err(err)?;
    }
    if !rows.is_empty() {
        append_log(paths, "gebruiker", "Groei: producten uit Shopify toegevoegd", &rows.len().to_string())?;
    }
    Ok(rows.len())
}

// --- Rendabiliteit ---

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Economics {
    pub currency: String,
    pub price_cents: Option<Cents>,
    /// Waar de prijs vandaan komt: "shopify" of "handmatig"
    pub price_source: Option<String>,
    pub price_ex_vat_cents: Option<Cents>,
    pub cost_cents: Option<Cents>,
    pub shipping_cents: Option<Cents>,
    /// Schatting (PAYMENT_FEE_PCT van de prijs)
    pub payment_fee_cents: Option<Cents>,
    /// Wat er per verkoop overblijft vóór advertentiekosten
    pub margin_cents: Option<Cents>,
    pub margin_pct: Option<i64>,
    /// Zoveel mag één verkoop via advertenties hooguit kosten zonder verlies
    pub break_even_cpa_cents: Option<Cents>,
    /// Omzet (incl. btw) per euro advertentie die nodig is om quitte te spelen
    pub break_even_roas: Option<f64>,
    pub assumptions: Vec<String>,
    pub missing: Vec<String>,
}

fn ex_vat(price: Cents) -> Cents {
    (price * 100 + (100 + VAT_PCT) / 2) / (100 + VAT_PCT)
}

pub fn economics(price: Option<(Cents, &str)>, cost: Option<Cents>, shipping: Option<Cents>, currency: &str) -> Economics {
    let mut missing = Vec::new();
    if price.is_none() {
        missing.push("verkoopprijs".to_string());
    }
    if cost.is_none() {
        missing.push("inkoopprijs".to_string());
    }
    let price_cents = price.map(|p| p.0);
    let price_ex = price_cents.map(ex_vat);
    let fee = price_cents.map(|p| (p as f64 * PAYMENT_FEE_PCT / 100.0).round() as Cents);
    let ship = shipping.unwrap_or(0);
    let margin = match (price_ex, cost, fee) {
        (Some(px), Some(c), Some(f)) => Some(px - c - ship - f),
        _ => None,
    };
    let margin_pct = margin.zip(price_ex).filter(|(_, px)| *px > 0).map(|(m, px)| (m as f64 * 100.0 / px as f64).round() as i64);
    let break_even_roas = margin.zip(price_cents).filter(|(m, _)| *m > 0).map(|(m, p)| ((p as f64 / m as f64) * 100.0).round() / 100.0);
    let mut assumptions = vec![
        format!("Prijzen zijn inclusief {VAT_PCT}% btw; de marge rekent met de prijs zonder btw"),
        format!("Betaalkosten geschat op {PAYMENT_FEE_PCT}% van de prijs"),
    ];
    if shipping.is_none() {
        assumptions.push("Geen verzendkosten ingevuld: gerekend met €0 (vul ze in als jij de verzending betaalt)".into());
    }
    Economics {
        currency: currency.into(),
        price_cents,
        price_source: price.map(|p| p.1.to_string()),
        price_ex_vat_cents: price_ex,
        cost_cents: cost,
        shipping_cents: shipping,
        payment_fee_cents: fee,
        margin_cents: margin,
        margin_pct,
        break_even_cpa_cents: margin.filter(|m| *m > 0),
        break_even_roas,
        assumptions,
        missing,
    }
}

// --- Gegevens verzamelen ---

#[derive(Clone, Debug, Default, PartialEq)]
struct ShopData {
    status: String,
    inventory: Option<i64>,
    tracks_inventory: bool,
    description_len: i64,
    seo_title: bool,
    seo_description: bool,
    media_count: i64,
    units_30d: i64,
    revenue_30d_cents: Cents,
}

#[derive(Clone, Debug, Default, PartialEq)]
struct MetaData {
    impressions: i64,
    clicks: i64,
    spend_cents: Cents,
    purchases: i64,
    value_cents: Cents,
    first_day: String,
    last_day: String,
    currency: String,
    /// Betaalde winkelbestellingen in dezelfde dagen (alle bestellingen, niet alleen via advertenties)
    store_orders: Option<i64>,
}

#[derive(Clone, Debug, PartialEq)]
struct Inputs {
    product: GrowthProduct,
    economics: Economics,
    shop_configured: bool,
    shop_last_sync: Option<String>,
    shop_currency: String,
    /// None = niet aan Shopify gekoppeld of niet (meer) in de winkel
    shop: Option<ShopData>,
    meta_configured: bool,
    meta_last_sync: Option<String>,
    meta: Option<MetaData>,
    /// GA4/Search Console van de productpagina (None = niet gemeten)
    page: Option<PageData>,
    /// Er zijn meetgegevens (GA4/Search Console), maar het product heeft geen link
    measured_without_url: bool,
    comparison: Option<crate::measure::Comparison>,
}

#[derive(Clone, Debug, PartialEq)]
struct PageData {
    ga: Option<(i64, i64)>,
    gsc: Option<(i64, i64, f64)>,
    ga_period: Option<String>,
    gsc_period: Option<String>,
    as_of: Option<String>,
}

fn gather(conn: &Connection, settings: &Settings, product: GrowthProduct) -> Result<Inputs, String> {
    let (shop_last_sync, shop_currency): (Option<String>, Option<String>) = conn
        .query_row("SELECT last_sync, currency FROM shopify_sync WHERE id = 1", [], |r| Ok((r.get(0)?, r.get(1)?)))
        .optional()
        .map_err(err)?
        .unwrap_or((None, None));
    let shop_currency = shop_currency.unwrap_or_else(|| "EUR".into());
    let mut shop = None;
    let mut shop_price = None;
    let mut auto_cost = None;
    let mut auto_shipping = None;
    if let Some(sid) = product.shopify_id.as_deref() {
        let row = conn
            .query_row(
                "SELECT status, inventory, tracks_inventory, price_cents, description_len, seo_title IS NOT NULL, seo_description IS NOT NULL, media_count
                 FROM shopify_products WHERE id = ?1",
                [sid],
                |r| {
                    Ok((
                        ShopData {
                            status: r.get(0)?,
                            inventory: r.get(1)?,
                            tracks_inventory: r.get(2)?,
                            description_len: r.get(4)?,
                            seo_title: r.get(5)?,
                            seo_description: r.get(6)?,
                            media_count: r.get(7)?,
                            ..Default::default()
                        },
                        r.get::<_, Option<Cents>>(3)?,
                    ))
                },
            )
            .optional()
            .map_err(err)?;
        if let Some((mut data, price)) = row {
            let (units, revenue): (i64, Cents) = conn
                .query_row(
                    &format!(
                        "SELECT COALESCE(SUM(l.quantity), 0), COALESCE(SUM(l.total_cents), 0) FROM shopify_order_lines l
                         JOIN shopify_orders o ON o.id = l.order_id WHERE l.product_id = ?1 AND o.cancelled = 0 AND {PAID_STATUS_SQL}"
                    ),
                    [sid],
                    |r| Ok((r.get(0)?, r.get(1)?)),
                )
                .map_err(err)?;
            data.units_30d = units;
            data.revenue_30d_cents = revenue;
            shop = Some(data);
            shop_price = price;
        }
        auto_cost = conn.query_row("SELECT cost_cents FROM product_costs WHERE product_id = ?1", [sid], |r| r.get(0)).optional().map_err(err)?;
        auto_shipping = conn.query_row("SELECT shipping_cents FROM suppliers WHERE product_id = ?1", [sid], |r| r.get(0)).optional().map_err(err)?;
    }
    let price = match (shop_price, product.price_cents) {
        (Some(p), _) => Some((p, "shopify")),
        (None, Some(p)) => Some((p, "handmatig")),
        _ => None,
    };
    let economics = economics(price, product.cost_cents.or(auto_cost), product.shipping_cents.or(auto_shipping), &shop_currency);

    let (meta_last_sync, meta_currency): (Option<String>, Option<String>) = conn
        .query_row("SELECT last_sync, currency FROM ad_account WHERE id = 1", [], |r| Ok((r.get(0)?, r.get(1)?)))
        .optional()
        .map_err(err)?
        .unwrap_or((None, None));
    let meta_configured = crate::marketing::is_configured(settings);
    let mut meta = None;
    if meta_configured && meta_last_sync.is_some() {
        let m: (i64, i64, Cents, i64, Cents, Option<String>, Option<String>) = conn
            .query_row(
                "SELECT COALESCE(SUM(impressions), 0), COALESCE(SUM(clicks), 0), COALESCE(SUM(spend_cents), 0), COALESCE(SUM(purchases), 0),
                 COALESCE(SUM(purchase_value_cents), 0), MIN(day), MAX(day) FROM ad_insights",
                [],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?, r.get(5)?, r.get(6)?)),
            )
            .map_err(err)?;
        if let (Some(first), Some(last)) = (m.5, m.6) {
            let store_orders = if shop_last_sync.is_some() {
                Some(
                    conn.query_row(
                        &format!("SELECT COUNT(*) FROM shopify_orders o WHERE o.day BETWEEN ?1 AND ?2 AND o.cancelled = 0 AND {PAID_STATUS_SQL}"),
                        params![first, last],
                        |r| r.get(0),
                    )
                    .map_err(err)?,
                )
            } else {
                None
            };
            meta = Some(MetaData {
                impressions: m.0,
                clicks: m.1,
                spend_cents: m.2,
                purchases: m.3,
                value_cents: m.4,
                first_day: first,
                last_day: last,
                currency: meta_currency.unwrap_or_else(|| "EUR".into()),
                store_orders,
            });
        }
    }
    let measured = conn.query_row("SELECT last_sync IS NOT NULL FROM ga_sync WHERE id = 1", [], |r| r.get::<_, bool>(0)).optional().map_err(err)?.unwrap_or(false);
    let page = if product.url.is_empty() {
        None
    } else {
        crate::measure::page_stats(conn, &product.url)?.map(|p| PageData { ga: p.ga, gsc: p.gsc, ga_period: p.ga_period, gsc_period: p.gsc_period, as_of: p.as_of })
    };
    let measured_without_url = measured && product.url.is_empty();
    let comparison = crate::measure::comparison(conn)?;
    Ok(Inputs {
        page,
        measured_without_url,
        comparison,
        product,
        economics,
        shop_configured: crate::shopify::is_configured(settings),
        shop_last_sync,
        shop_currency,
        shop,
        meta_configured,
        meta_last_sync,
        meta,
    })
}

// --- Analyse ---

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct Evidence {
    pub source: String,
    pub metric: String,
    pub value: String,
    pub period: String,
    pub as_of: Option<String>,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Finding {
    pub code: String,
    /// goed | info | let_op | probleem
    pub severity: String,
    /// vastgesteld | vermoeden | geen_gegevens
    pub certainty: String,
    pub title: String,
    pub detail: String,
    pub evidence: Vec<Evidence>,
    pub recommendation: String,
}

fn ev(source: &str, metric: &str, value: impl Into<String>, period: &str, as_of: &Option<String>) -> Evidence {
    Evidence { source: source.into(), metric: metric.into(), value: value.into(), period: period.into(), as_of: as_of.clone() }
}

fn finding(code: &str, severity: &str, certainty: &str, title: &str, detail: String, evidence: Vec<Evidence>, recommendation: &str) -> Finding {
    Finding { code: code.into(), severity: severity.into(), certainty: certainty.into(), title: title.into(), detail, evidence, recommendation: recommendation.into() }
}

fn pct(v: f64) -> String {
    format!("{:.1}%", v).replace('.', ",")
}

fn pct_text(v: f64) -> String {
    format!("{:.1}%", v).replace('.', ",")
}

fn ratio(v: f64) -> String {
    format!("{:.2}", v).replace('.', ",")
}

/// Hoofddiagnoses, in volgorde van belangrijkheid: (code, tekst).
pub const DIAGNOSES: [(&str, &str); 10] = [
    ("aanbod_niet_klaar", "Het product is nog niet klaar om te promoten"),
    ("verlies_per_verkoop", "Elke verkoop kost geld: eerst prijs of kosten aanpassen"),
    ("meting_klopt_niet", "De meting klopt waarschijnlijk niet: eerst de meting repareren"),
    ("klikken_zonder_aankopen", "Mensen klikken, maar kopen niet: kijk naar de productpagina en het aanbod"),
    ("bezoek_zonder_aankoop", "Er komen bezoekers, maar er wordt niet gekocht: kijk naar het aanbod en de productpagina"),
    ("weinig_klikken", "De advertenties worden gezien, maar weinig aangeklikt: test andere beelden en teksten"),
    ("advertenties_onrendabel", "De advertenties kosten meer dan ze aan winst opleveren"),
    ("te_weinig_zichtbaarheid", "Waarschijnlijk te weinig zichtbaarheid: er komen te weinig mensen langs"),
    ("eerst_gegevens", "Te weinig gegevens om te beoordelen: koppel eerst je winkel of vul de gegevens in"),
    ("groeit", "Er wordt verkocht: tijd om te testen wat meer oplevert"),
];

pub fn diagnosis_text(code: &str) -> &'static str {
    DIAGNOSES.iter().find(|(c, _)| *c == code).map(|(_, t)| *t).unwrap_or("")
}

fn analyze(i: &Inputs) -> (String, String, Vec<Finding>) {
    let mut f = Vec::new();
    let e = &i.economics;
    let cur = e.currency.as_str();
    let shop_as_of = &i.shop_last_sync;
    let meta_as_of = &i.meta_last_sync;
    let mut not_ready = false;
    let mut loss = false;
    let mut tracking = false;
    let mut ads_unprofitable = false;
    let mut clicks_no_sale = false;
    let mut low_ctr = false;

    // 1. Rendabiliteit
    match e.margin_cents {
        Some(m) => {
            let mut evidence = vec![
                ev(e.price_source.as_deref().map(|s| if s == "shopify" { "Shopify" } else { "Ingevuld" }).unwrap_or("–"), "verkoopprijs", money(e.price_cents.unwrap_or(0), cur), "nu", if e.price_source.as_deref() == Some("shopify") { shop_as_of } else { &None }),
                ev("Ingevuld / Financiën", "inkoopprijs", money(e.cost_cents.unwrap_or(0), cur), "nu", &None),
                ev("Schatting", "betaalkosten", money(e.payment_fee_cents.unwrap_or(0), cur), "per verkoop", &None),
            ];
            if let Some(s) = e.shipping_cents {
                evidence.push(ev("Ingevuld / Dropshipping", "verzendkosten", money(s, cur), "per verkoop", &None));
            }
            if m <= 0 {
                loss = true;
                f.push(finding(
                    "marge_negatief",
                    "probleem",
                    "vastgesteld",
                    "Geen winst per verkoop",
                    format!("Na btw, inkoop, verzending en betaalkosten blijft er {} over per verkoop. Adverteren maakt het verlies alleen groter.", money(m, cur)),
                    evidence,
                    "Verhoog de prijs, verlaag de inkoop- of verzendkosten, of bundel producten, voordat je geld aan advertenties uitgeeft.",
                ));
            } else {
                f.push(finding(
                    "marge",
                    "goed",
                    "vastgesteld",
                    "Winst per verkoop berekend",
                    format!(
                        "Er blijft {} per verkoop over ({}% van de prijs zonder btw). Een verkoop via advertenties mag dus hooguit {} kosten; de advertenties moeten minstens {}× hun kosten opleveren (break-even-ROAS).",
                        money(m, cur),
                        e.margin_pct.unwrap_or(0),
                        money(m, cur),
                        e.break_even_roas.map(ratio).unwrap_or_else(|| "–".into())
                    ),
                    evidence,
                    "Gebruik deze grens bij elke advertentiebeslissing.",
                ));
            }
        }
        None => f.push(finding(
            "marge_onbekend",
            "let_op",
            "geen_gegevens",
            "Winst per verkoop onbekend",
            format!("Ontbreekt: {}. Zonder deze gegevens kan niemand zeggen of adverteren loont.", e.missing.join(" en ")),
            vec![],
            "Vul de verkoopprijs en inkoopprijs in (bij dit product, of bij Financiën).",
        )),
    }

    // 2. Klaar om te promoten? (alleen met Shopify-gegevens)
    match &i.shop {
        Some(s) => {
            let shop_ev = |metric: &str, value: String| ev("Shopify", metric, value, "nu", shop_as_of);
            if s.status != "ACTIVE" {
                not_ready = true;
                f.push(finding("niet_actief", "probleem", "vastgesteld", "Product staat niet online", format!("Status in Shopify: {}.", s.status), vec![shop_ev("status", s.status.clone())], "Zet het product op Actief voordat je het promoot."));
            }
            if s.tracks_inventory && s.inventory.is_some_and(|v| v <= 0) {
                not_ready = true;
                f.push(finding("uitverkocht", "probleem", "vastgesteld", "Uitverkocht", "Wie nu via een post of advertentie komt, kan niet kopen.".into(), vec![shop_ev("voorraad", s.inventory.unwrap_or(0).to_string())], "Vul de voorraad aan of pauzeer de promotie."));
            }
            if s.media_count == 0 {
                not_ready = true;
                f.push(finding("geen_foto", "probleem", "vastgesteld", "Geen productfoto", "Zonder foto koopt bijna niemand, en video's en advertenties hebben geen beeld.".into(), vec![shop_ev("aantal foto's/video's", "0".into())], "Voeg minstens drie foto's toe, waarvan één in gebruik."));
            } else if s.media_count < 3 {
                f.push(finding("weinig_fotos", "let_op", "vastgesteld", "Weinig beeld", format!("{} foto('s) of video's.", s.media_count), vec![shop_ev("aantal foto's/video's", s.media_count.to_string())], "Laat het product van meerdere kanten en in gebruik zien."));
            }
            if s.description_len < 150 {
                f.push(finding("korte_beschrijving", "let_op", "vastgesteld", "Korte productbeschrijving", format!("{} tekens: bezoekers missen informatie om te kopen, en Google vindt de pagina moeilijker.", s.description_len), vec![shop_ev("lengte beschrijving", format!("{} tekens", s.description_len))], "Beschrijf voor wie het is, welk probleem het oplost, maten/materiaal en levering."));
            }
            if !s.seo_title || !s.seo_description {
                f.push(finding("seo", "info", "vastgesteld", "SEO-gegevens ontbreken", "Zonder eigen SEO-titel of -omschrijving kiest Google zelf wat het toont.".into(), vec![shop_ev("SEO-titel / -omschrijving", format!("{} / {}", if s.seo_title { "ja" } else { "nee" }, if s.seo_description { "ja" } else { "nee" }))], "Vul de SEO-titel en -omschrijving in (gratis zichtbaarheid in Google)."));
            }
            let period = "laatste 30 dagen";
            if s.units_30d == 0 {
                f.push(finding("geen_verkopen", "let_op", "vastgesteld", "Geen verkopen in 30 dagen", "Er zijn in deze periode geen betaalde bestellingen met dit product.".into(), vec![ev("Shopify", "verkochte stuks", "0", period, shop_as_of)], ""));
            } else {
                f.push(finding("verkopen", "goed", "vastgesteld", "Er wordt verkocht", format!("{} stuks voor {} (betaalde bestellingen).", s.units_30d, money(s.revenue_30d_cents, cur)), vec![ev("Shopify", "verkochte stuks", s.units_30d.to_string(), period, shop_as_of), ev("Shopify", "omzet product", money(s.revenue_30d_cents, cur), period, shop_as_of)], ""));
            }
        }
        None => {
            let detail = if i.product.shopify_id.is_some() {
                if i.shop_last_sync.is_none() { "Haal eerst de winkelgegevens op bij Webshop." } else { "Dit product staat niet (meer) in de laatste momentopname van de winkel." }
            } else {
                "Dit product is niet aan Shopify gekoppeld: verkopen, voorraad en foto's zijn onbekend."
            };
            f.push(finding("winkel_onbekend", "info", "geen_gegevens", "Winkelgegevens ontbreken", detail.into(), vec![], "Koppel je Shopify-winkel bij Instellingen en voeg het product toe vanuit Shopify."));
        }
    }

    // 3. Advertenties (Meta, account-breed: ARNET weet nog niet welke advertentie bij welk product hoort)
    match &i.meta {
        Some(m) => {
            let period = format!("{} t/m {}", m.first_day, m.last_day);
            let base = vec![
                ev("Meta Ads", "weergaven", m.impressions.to_string(), &period, meta_as_of),
                ev("Meta Ads", "klikken", m.clicks.to_string(), &period, meta_as_of),
                ev("Meta Ads", "uitgaven", money(m.spend_cents, &m.currency), &period, meta_as_of),
                ev("Meta Ads", "aankopen volgens Meta", m.purchases.to_string(), &period, meta_as_of),
            ];
            let note = "Let op: dit zijn de cijfers van het hele advertentieaccount, niet alleen van dit product.";
            if m.impressions >= MIN_IMPRESSIONS {
                let ctr = m.clicks as f64 * 100.0 / m.impressions as f64;
                if ctr < LOW_CTR_PCT {
                    low_ctr = true;
                    let mut evidence = base.clone();
                    evidence.push(ev("Berekend", "klikratio (klikken / weergaven)", pct(ctr), &period, meta_as_of));
                    f.push(finding("weinig_klikken", "let_op", "vermoeden", "Gezien, maar weinig aangeklikt", format!("Klikratio {} (vuistregel: onder {} is laag). Mogelijke oorzaken: het begin van de video pakt niet, het aanbod is onduidelijk of de doelgroep past niet. {note}", pct(ctr), pct(LOW_CTR_PCT)), evidence, "Test 2–3 nieuwe openingen (eerste 2 seconden) naast elkaar, met hetzelfde budget."));
                }
            }
            if m.clicks >= MIN_CLICKS_NO_SALE && m.purchases == 0 {
                clicks_no_sale = true;
                f.push(finding("klikken_zonder_aankopen", "probleem", "vermoeden", "Klikken, maar geen aankopen gemeten", format!("{} klikken en 0 aankopen volgens Meta. Mogelijke oorzaken: productpagina, prijs, verzendkosten, vertrouwen, of de aankoopmeting (pixel) werkt niet. {note}", m.clicks), base.clone(), "Controleer eerst of een testbestelling in Meta Gebeurtenisbeheer verschijnt; bekijk daarna de productpagina op je telefoon."));
            }
            if let Some(orders) = m.store_orders {
                if m.purchases > orders {
                    tracking = true;
                    let mut evidence = base.clone();
                    evidence.push(ev("Shopify", "betaalde bestellingen (alle)", orders.to_string(), &period, shop_as_of));
                    f.push(finding("meting_dubbel", "probleem", "vermoeden", "Meta telt meer aankopen dan je winkel heeft", format!("Meta meldt {} aankopen, je winkel heeft er {} in dezelfde dagen. Waarschijnlijk telt de pixel dubbel of klopt de periode/tijdzone niet. Advertentiebeslissingen op deze cijfers zijn onbetrouwbaar.", m.purchases, orders), evidence, "Laat de pixel en de Conversions API controleren op dubbele aankoopgebeurtenissen (deduplicatie)."));
                } else if m.spend_cents >= MIN_SPEND && m.purchases == 0 && orders > 0 && m.clicks < MIN_CLICKS_NO_SALE {
                    tracking = true;
                    let mut evidence = base.clone();
                    evidence.push(ev("Shopify", "betaalde bestellingen (alle)", orders.to_string(), &period, shop_as_of));
                    f.push(finding("meting_ontbreekt", "let_op", "vermoeden", "Meta meet geen aankopen", "Er wordt geadverteerd en de winkel verkoopt, maar Meta meet geen enkele aankoop. Mogelijk is de pixel niet gekoppeld.".into(), evidence, "Koppel de Meta-pixel via de Facebook & Instagram-app in Shopify en doe een testbestelling."));
                }
            }
            if !tracking && m.spend_cents >= MIN_SPEND {
                if let (Some(be), true) = (e.break_even_roas, m.currency == e.currency) {
                    let roas = m.value_cents as f64 / m.spend_cents as f64;
                    let mut evidence = base.clone();
                    evidence.push(ev("Meta Ads", "opbrengst volgens Meta", money(m.value_cents, &m.currency), &period, meta_as_of));
                    evidence.push(ev("Berekend", "ROAS / break-even-ROAS", format!("{} / {}", ratio(roas), ratio(be)), &period, meta_as_of));
                    if roas < be {
                        ads_unprofitable = true;
                        f.push(finding("ads_onrendabel", "probleem", "vastgesteld", "Advertenties leveren minder op dan nodig", format!("ROAS {} terwijl {} nodig is om quitte te spelen met de marge van dit product. {note}", ratio(roas), ratio(be)), evidence, "Verlaag of pauzeer de duurste campagnes en test eerst andere creatives of een sterker aanbod."));
                    } else {
                        f.push(finding("ads_rendabel", "goed", "vastgesteld", "Advertenties boven de break-even", format!("ROAS {} (nodig: {}). {note}", ratio(roas), ratio(be)), evidence, "Opschalen alleen in kleine stappen (hooguit 20%) en blijf meten."));
                    }
                }
            }
        }
        None => {
            let (detail, rec) = if i.meta_configured {
                ("De advertentiecijfers zijn nog niet opgehaald.", "Haal de cijfers op bij Marketing.")
            } else {
                ("Er is geen advertentieaccount gekoppeld (of je adverteert niet). Weergaven, klikken en advertentiekosten zijn onbekend.", "Adverteer je op Meta? Koppel het account (alleen lezen) bij Instellingen → Marketing.")
            };
            f.push(finding("ads_onbekend", "info", "geen_gegevens", "Geen advertentiecijfers", detail.into(), vec![], rec));
        }
    }

    // 4. Bezoekers en zoekresultaten (GA4 en Search Console, alleen lezen)
    let zero_sales_now = i.shop.as_ref().is_some_and(|s| s.units_30d == 0);
    let mut visits_no_sale = false;
    let mut low_traffic: Option<Evidence> = None;
    match &i.page {
        Some(pg) => {
            if let (Some((views, sessions)), Some(period)) = (pg.ga, &pg.ga_period) {
                let mut evidence = vec![
                    ev("Google Analytics", "weergaven productpagina", views.to_string(), period, &pg.as_of),
                    ev("Google Analytics", "sessies met deze pagina", sessions.to_string(), period, &pg.as_of),
                ];
                let mut detail = format!("{views} weergaven in {} sessies.", sessions);
                if let (Some(s), true) = (&i.shop, sessions > 0) {
                    let pct = s.units_30d as f64 * 100.0 / sessions as f64;
                    evidence.push(ev("Berekend", "verkochte stuks per sessie (ongeveer)", pct_text(pct), "Shopify 30 dagen / GA4 28 dagen", &pg.as_of));
                    detail.push_str(&format!(" Ongeveer {} van de sessies eindigt in een verkoop (de perioden verschillen 2 dagen).", pct_text(pct)));
                }
                if zero_sales_now && sessions >= MIN_SESSIONS_NO_SALE {
                    visits_no_sale = true;
                    f.push(finding("bezoek_zonder_aankoop", "probleem", "vermoeden", "Bezoekers, maar geen aankopen", format!("{detail} Mogelijke oorzaken: prijs of verzendkosten, te weinig vertrouwen (reviews, retourbeleid), onduidelijke productpagina of een probleem in de kassa."), evidence, "Bekijk de productpagina op je telefoon, doe zelf een testbestelling en vergelijk prijs en verzending met concurrenten."));
                } else {
                    if zero_sales_now && sessions < MIN_SESSIONS_NO_SALE {
                        low_traffic = Some(evidence[1].clone());
                    }
                    f.push(finding("bezoek", "info", "vastgesteld", "Bezoek aan de productpagina", detail, evidence, ""));
                }
            }
            if let (Some((clicks, impressions, position)), Some(period)) = (pg.gsc, &pg.gsc_period) {
                f.push(finding(
                    "google_zoeken",
                    if impressions == 0 { "let_op" } else { "info" },
                    "vastgesteld",
                    "Gevonden in Google",
                    if impressions == 0 {
                        "Deze pagina verscheen in deze periode niet in de zoekresultaten van Google.".into()
                    } else {
                        format!("{impressions} keer getoond, {clicks} keer aangeklikt, gemiddelde positie {}.", format!("{position:.1}").replace('.', ","))
                    },
                    vec![
                        ev("Search Console", "vertoningen", impressions.to_string(), period, &pg.as_of),
                        ev("Search Console", "klikken", clicks.to_string(), period, &pg.as_of),
                    ],
                    if impressions == 0 { "Vul de SEO-titel en -omschrijving in en schrijf een uitgebreidere beschrijving met de woorden waarop klanten zoeken." } else { "" },
                ));
            }
        }
        None if i.measured_without_url => f.push(finding(
            "link_ontbreekt",
            "info",
            "geen_gegevens",
            "Productlink ontbreekt",
            "Google Analytics en Search Console zijn gekoppeld, maar zonder de link van de productpagina kan ARNET het bezoek niet aan dit product koppelen.".into(),
            vec![],
            "Vul bij Gegevens aanpassen de link van de productpagina in.",
        )),
        None => f.push(finding(
            "bezoekers_onbekend",
            "info",
            "geen_gegevens",
            "Bezoekers en conversieratio onbekend",
            "Google Analytics is niet gekoppeld (of nog niet opgehaald). Hoeveel mensen de pagina bekijken en welk deel koopt, is dus niet gemeten.".into(),
            vec![],
            "Koppel Google Analytics en Search Console bij Groei → Meten (alleen lezen), en vul de productlink in.",
        )),
    }
    if let Some(c) = &i.comparison {
        if !c.warnings.is_empty() {
            let period = format!("{} t/m {}", c.from, c.to);
            let mut evidence = Vec::new();
            if let Some(n) = c.store_orders {
                evidence.push(ev("Shopify", "betaalde bestellingen", n.to_string(), &period, shop_as_of));
            }
            if let Some(n) = c.meta_purchases {
                evidence.push(ev("Meta Ads", "aankopen volgens Meta", n.to_string(), &period, meta_as_of));
            }
            if let Some(n) = c.ga4_purchases {
                evidence.push(ev("Google Analytics", "aankopen volgens GA4", n.to_string(), &period, &None));
            }
            f.push(finding("meting_vergelijking", "let_op", "vermoeden", "Bronnen tellen aankopen verschillend", c.warnings.join(" "), evidence, "Gebruik de winkel als waarheid; laat de meting in Meta/GA4 controleren. Tel de bronnen nooit bij elkaar op."));
        }
    }

    let zero_sales = i.shop.as_ref().is_some_and(|s| s.units_30d == 0);
    let has_sales = i.shop.as_ref().is_some_and(|s| s.units_30d > 0);
    let diagnosis = if not_ready {
        "aanbod_niet_klaar"
    } else if loss {
        "verlies_per_verkoop"
    } else if tracking {
        "meting_klopt_niet"
    } else if clicks_no_sale {
        // Eerst de oorzaak (na de klik / vóór de klik), dan het gevolg (geen rendement)
        "klikken_zonder_aankopen"
    } else if visits_no_sale {
        "bezoek_zonder_aankoop"
    } else if low_ctr {
        "weinig_klikken"
    } else if ads_unprofitable {
        "advertenties_onrendabel"
    } else if zero_sales {
        "te_weinig_zichtbaarheid"
    } else if has_sales {
        "groeit"
    } else {
        "eerst_gegevens"
    };
    if diagnosis == "te_weinig_zichtbaarheid" {
        let rec = "Begin met het plan zonder budget: elke week korte video's en een Pinterest-pin, plus de SEO-punten hierboven.";
        match low_traffic {
            Some(e) => f.push(finding(
                "zichtbaarheid",
                "let_op",
                "vastgesteld",
                "Te weinig zichtbaarheid",
                format!("Het product is online en klaar, maar de productpagina had maar {} sessies en er is niets verkocht. Er komen te weinig mensen langs.", e.value),
                vec![e],
                rec,
            )),
            None => f.push(finding(
                "zichtbaarheid",
                "let_op",
                "vermoeden",
                "Waarschijnlijk te weinig zichtbaarheid",
                "Het product is online en klaar, maar er is in 30 dagen niets verkocht en er is geen advertentieprobleem gemeten. Het meest waarschijnlijke: te weinig mensen zien het. Zeker weten kan pas met bezoekerscijfers.".into(),
                vec![],
                rec,
            )),
        }
    }
    let problems = f.iter().filter(|x| x.severity == "probleem").count();
    let unknown = f.iter().filter(|x| x.certainty == "geen_gegevens").count();
    let summary = format!(
        "{} · {} · {} zonder gegevens",
        diagnosis_text(diagnosis),
        if problems == 1 { "1 probleem".to_string() } else { format!("{problems} problemen") },
        if unknown == 1 { "1 onderdeel".to_string() } else { format!("{unknown} onderdelen") }
    );
    (diagnosis.into(), summary, f)
}

// --- Runs ---

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Run {
    pub id: i64,
    pub product_id: i64,
    pub status: String,
    pub started_at: String,
    pub finished_at: Option<String>,
    pub diagnosis: String,
    pub diagnosis_text: String,
    pub summary: String,
    pub error: Option<String>,
    /// gebruiker | gepland
    pub trigger: String,
}

fn run_row(r: &rusqlite::Row) -> rusqlite::Result<Run> {
    let diagnosis: String = r.get(5)?;
    Ok(Run {
        id: r.get(0)?,
        product_id: r.get(1)?,
        status: r.get(2)?,
        started_at: r.get(3)?,
        finished_at: r.get(4)?,
        diagnosis_text: diagnosis_text(&diagnosis).into(),
        diagnosis,
        summary: r.get(6)?,
        error: r.get(7)?,
        trigger: r.get(8)?,
    })
}

const RUN_COLS: &str = "id, product_id, status, started_at, finished_at, diagnosis, summary, error, trigger";

pub fn runs(conn: &Connection, product_id: i64) -> Result<Vec<Run>, String> {
    let mut stmt = conn.prepare(&format!("SELECT {RUN_COLS} FROM growth_runs WHERE product_id = ?1 ORDER BY id DESC LIMIT 20")).map_err(err)?;
    let rows = stmt.query_map([product_id], run_row).map_err(err)?;
    rows.collect::<Result<_, _>>().map_err(err)
}

pub fn findings(conn: &Connection, run_id: i64) -> Result<Vec<Finding>, String> {
    let mut stmt = conn
        .prepare("SELECT code, severity, certainty, title, detail, evidence, recommendation FROM growth_findings WHERE run_id = ?1 ORDER BY id")
        .map_err(err)?;
    let rows = stmt
        .query_map([run_id], |r| {
            let evidence: String = r.get(5)?;
            Ok(Finding {
                code: r.get(0)?,
                severity: r.get(1)?,
                certainty: r.get(2)?,
                title: r.get(3)?,
                detail: r.get(4)?,
                evidence: serde_json::from_str(&evidence).unwrap_or_default(),
                recommendation: r.get(6)?,
            })
        })
        .map_err(err)?;
    rows.collect::<Result<_, _>>().map_err(err)
}

/// Analyses die te lang "bezig" staan (bijv. na een herstart midden in een analyse) → "onderbroken".
pub fn mark_stale(conn: &Connection) -> Result<usize, String> {
    let limit = (chrono::Utc::now() - chrono::Duration::minutes(STALE_MINUTES)).format("%Y-%m-%dT%H:%M:%S").to_string();
    conn.execute(
        "UPDATE growth_runs SET status = 'onderbroken', finished_at = ?1, error = 'Onderbroken (bijv. door een herstart); start de analyse opnieuw' WHERE status = 'bezig' AND started_at < ?2",
        params![now(), limit],
    )
    .map_err(err)
}

/// Eén analyse van een product, bewaard met alle bevindingen. Wijzigt niets buiten ARNET.
pub fn analyze_product(conn: &Connection, paths: &Paths, settings: &Settings, product_id: i64) -> Result<Run, String> {
    analyze_product_by(conn, paths, settings, product_id, "gebruiker")
}

/// Zoals `analyze_product`; `trigger` is "gebruiker" (knop) of "gepland" (dagelijkse analyse van de runtime).
pub fn analyze_product_by(conn: &Connection, paths: &Paths, settings: &Settings, product_id: i64, trigger: &str) -> Result<Run, String> {
    if load_emergency_stop(paths)?.active {
        return Err("Noodstop actief: de Growth Commander is gepauzeerd".into());
    }
    let product = get_product(conn, product_id)?;
    mark_stale(conn)?;
    conn.execute("INSERT INTO growth_runs (product_id, status, started_at, trigger) VALUES (?1, 'bezig', ?2, ?3)", params![product_id, now(), trigger])
        .map_err(|e| if e.to_string().contains("UNIQUE") { "Er loopt al een analyse voor dit product".to_string() } else { err(e) })?;
    let run_id = conn.last_insert_rowid();
    let name = product.name.clone();
    let result = gather(conn, settings, product).map(|i| analyze(&i));
    match result {
        Ok((diagnosis, summary, found)) => {
            let tx = conn.unchecked_transaction().map_err(err)?;
            for x in &found {
                tx.execute(
                    "INSERT INTO growth_findings (run_id, code, severity, certainty, title, detail, evidence, recommendation) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
                    params![run_id, x.code, x.severity, x.certainty, x.title, x.detail, serde_json::to_string(&x.evidence).unwrap_or_else(|_| "[]".into()), x.recommendation],
                )
                .map_err(err)?;
            }
            tx.execute(
                "UPDATE growth_runs SET status = 'klaar', finished_at = ?1, diagnosis = ?2, summary = ?3 WHERE id = ?4",
                params![now(), diagnosis, summary, run_id],
            )
            .map_err(err)?;
            tx.commit().map_err(err)?;
            let action = if trigger == "gepland" { "Geplande groei-analyse gedaan" } else { "Groei-analyse gedaan" };
            append_log(paths, AGENT_ID, action, &format!("{name}: {summary}"))?;
        }
        Err(e) => {
            conn.execute("UPDATE growth_runs SET status = 'mislukt', finished_at = ?1, error = ?2 WHERE id = ?3", params![now(), e, run_id]).map_err(err)?;
            append_log(paths, AGENT_ID, "Groei-analyse mislukt", &format!("{name}: {e}"))?;
        }
    }
    conn.query_row(&format!("SELECT {RUN_COLS} FROM growth_runs WHERE id = ?1"), [run_id], run_row).map_err(err)
}

// --- Plan zonder budget ---

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct PlanItem {
    pub id: i64,
    pub day: String,
    pub channel: String,
    pub format: String,
    pub hook: String,
    pub caption: String,
    pub cta: String,
    /// "sjabloon" of "ai:<aanbieder>"
    pub source: String,
    /// concept | geplaatst (door de gebruiker zelf) | overgeslagen
    pub status: String,
    /// Door de gebruiker aangepast ([invulplekken] ingevuld)
    pub edited: bool,
    /// Uit welk playbook dit idee komt.
    pub playbook: String,
}

const VIDEO: &str = "TikTok, Instagram Reels en YouTube Shorts (dezelfde video)";

/// Een playbook: een vast plan van twee weken voor één doel. Woorden tussen [haken] vult de gebruiker
/// zelf in; ARNET verzint geen eigenschappen, klanten of resultaten.
#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Playbook {
    pub id: &'static str,
    pub name: &'static str,
    /// Bij welk productdoel dit het standaardplan is (verkoop | bekendheid | leads), of leeg.
    pub goal: &'static str,
    pub description: &'static str,
    /// Oproep onder elk idee; {name} en {link} worden ingevuld.
    pub cta: &'static str,
    /// (dag na start, kanaal, vorm, opening)
    pub steps: &'static [(i64, &'static str, &'static str, &'static str)],
}

pub const PLAYBOOKS: [Playbook; 4] = [
    Playbook {
        id: "verkoop",
        name: "Meer verkopen",
        goal: "verkoop",
        description: "Laat zien welk probleem het product oplost, hoe het werkt en beantwoord twijfels.",
        cta: "Bekijk {name} via {link}",
        steps: &[
            (0, VIDEO, "Probleem → oplossing", "Last van [het probleem]? Zo los je het op met {name}."),
            (2, "Pinterest", "Productfoto in gebruik + korte uitleg", "{name}: [voor wie het is] in één beeld."),
            (4, VIDEO, "Demonstratie (laat het werken zien)", "Zo werkt {name} in 15 seconden."),
            (7, VIDEO, "Veelgestelde vraag beantwoorden", "[Vraag die klanten stellen]? Het eerlijke antwoord over {name}."),
            (9, "Instagram (post of carrousel)", "Uitleg in 3–5 beelden", "3 dingen die je moet weten voor je {name} koopt."),
            (11, VIDEO, "Achter de schermen", "Zo pakken we {name} voor je in."),
        ],
    },
    Playbook {
        id: "lancering",
        name: "Nieuw product lanceren",
        goal: "",
        description: "Aankondigen, onthullen, laten werken en je bestaande klanten (met toestemming) laten weten dat het er is.",
        cta: "Bekijk {name} via {link}",
        steps: &[
            (0, VIDEO, "Aankondiging (nog niet alles laten zien)", "Binnenkort: iets nieuws voor [voor wie het is]."),
            (2, VIDEO, "Onthulling", "Dit is {name}."),
            (3, "Pinterest", "Productfoto in gebruik + korte uitleg", "{name}: nieuw, voor [voor wie het is]."),
            (5, VIDEO, "Demonstratie (laat het werken zien)", "Zo werkt {name} in 15 seconden."),
            (8, VIDEO, "Veelgestelde vraag beantwoorden", "[Vraag die klanten stellen]? Het eerlijke antwoord."),
            (12, "E-mail aan klanten die toestemming gaven", "Korte mail met de link", "Nieuw bij ons: {name}."),
        ],
    },
    Playbook {
        id: "bekendheid",
        name: "Meer bekendheid",
        goal: "bekendheid",
        description: "Nuttige en eerlijke inhoud waar mensen je door leren kennen, zonder steeds te verkopen.",
        cta: "Meer van {name}: {link}",
        steps: &[
            (0, VIDEO, "Achter de schermen", "Zo maken of kiezen wij {name}."),
            (2, VIDEO, "Tip die ook zonder je product nuttig is", "[Handige tip voor je doelgroep] in 20 seconden."),
            (4, "Pinterest", "Inspiratiebeeld", "{name} in [situatie waarin het gebruikt wordt]."),
            (7, VIDEO, "Ervaring van een klant (met toestemming)", "[Naam klant] gebruikt {name} zo."),
            (9, "Instagram (post of carrousel)", "Uitleg in 3–5 beelden", "3 dingen die je moet weten over [onderwerp]."),
            (12, VIDEO, "Fabel ontkracht", "[Veelgehoorde fabel]? Zo zit het echt."),
        ],
    },
    Playbook {
        id: "leads",
        name: "Klanten werven (diensten)",
        goal: "leads",
        description: "Voor diensten en de Marketing-editie: laat zien dat je het probleem begrijpt en nodig uit voor een gesprek.",
        cta: "Plan een kennismaking via {link}",
        steps: &[
            (0, VIDEO, "Probleem herkennen", "Herken je dit? [Probleem van je klant]."),
            (2, "LinkedIn (post)", "Praktijkvoorbeeld zonder namen", "Zo hielpen we een [soort klant] met [resultaat, niet overdreven]."),
            (4, VIDEO, "Eén gratis tip", "1 tip voor [doelgroep] die je vandaag kunt gebruiken."),
            (7, "Pinterest", "Checklist als afbeelding", "Checklist: [onderwerp] in 5 stappen."),
            (9, VIDEO, "Veelgestelde vraag beantwoorden", "[Vraag die klanten stellen]? Het eerlijke antwoord."),
            (12, "LinkedIn (post)", "Uitnodiging voor een kennismaking", "Past {name} bij jou? Plan een kort gesprek."),
        ],
    },
];

pub fn playbook(id: &str) -> Result<&'static Playbook, String> {
    PLAYBOOKS.iter().find(|p| p.id == id).ok_or_else(|| format!("Onbekend playbook: {id}"))
}

/// Standaard-playbook bij het doel van het product.
pub fn default_playbook(goal: &str) -> &'static Playbook {
    PLAYBOOKS.iter().find(|p| p.goal == goal).unwrap_or(&PLAYBOOKS[0])
}

fn plan_rows(conn: &Connection, product_id: i64) -> Result<Vec<PlanItem>, String> {
    let mut stmt = conn
        .prepare("SELECT id, day, channel, format, hook, caption, cta, source, status, edited, playbook FROM growth_plan_items WHERE product_id = ?1 ORDER BY day, id")
        .map_err(err)?;
    let rows = stmt
        .query_map([product_id], |r| {
            Ok(PlanItem { id: r.get(0)?, day: r.get(1)?, channel: r.get(2)?, format: r.get(3)?, hook: r.get(4)?, caption: r.get(5)?, cta: r.get(6)?, source: r.get(7)?, status: r.get(8)?, edited: r.get(9)?, playbook: r.get(10)? })
        })
        .map_err(err)?;
    rows.collect::<Result<_, _>>().map_err(err)
}

pub fn plan(conn: &Connection, product_id: i64) -> Result<Vec<PlanItem>, String> {
    plan_rows(conn, product_id)
}

const PLAN_SYSTEM: &str = "Je bedenkt openingszinnen (hooks) voor korte productvideo's van een kleine onderneming. \
Schrijf in het Nederlands. Gebruik alleen de gegeven informatie: verzin geen eigenschappen, prijzen, kortingen, \
resultaten, keurmerken of klantervaringen. Geen clickbait, geen valse urgentie. Geef precies 6 regels, één hook per regel, \
zonder nummers of aanhalingstekens.";

/// Maakt (opnieuw) een plan zonder budget voor twee weken vanaf `start` (JJJJ-MM-DD). Concepten die al
/// geplaatst of overgeslagen zijn, blijven staan; open concepten worden vervangen. Er wordt niets geplaatst.
pub fn make_plan(conn: &Connection, paths: &Paths, settings: &Settings, endpoints: &Endpoints, product_id: i64, start: &str) -> Result<Vec<PlanItem>, String> {
    make_plan_with(conn, paths, settings, endpoints, product_id, start, None)
}

/// Zoals `make_plan`, met een gekozen playbook (`None` = het standaardplan bij het doel van het product).
pub fn make_plan_with(conn: &Connection, paths: &Paths, settings: &Settings, endpoints: &Endpoints, product_id: i64, start: &str, playbook_id: Option<&str>) -> Result<Vec<PlanItem>, String> {
    if load_emergency_stop(paths)?.active {
        return Err("Noodstop actief: de Growth Commander is gepauzeerd".into());
    }
    let p = get_product(conn, product_id)?;
    let pb = match playbook_id {
        Some(id) => playbook(id)?,
        None => default_playbook(&p.goal),
    };
    let steps = pb.steps;
    let start_day = chrono::NaiveDate::parse_from_str(start, "%Y-%m-%d").map_err(|_| "Ongeldige startdatum".to_string())?;
    let mut hooks: Vec<String> = steps.iter().map(|(_, _, _, h)| h.replace("{name}", &p.name)).collect();
    let mut source = "sjabloon".to_string();
    if settings.marketing_ai {
        // Groeigeheugen: wat eerder werkte (of niet) gaat als context mee; het model mag niets verzinnen.
        let lessons = crate::growth_memory::lessons(conn, Some(product_id))?;
        let memory = if lessons.is_empty() {
            String::new()
        } else {
            format!("\nEerder geleerd (gebruik als richting, niet als feit over het product): {}", lessons.iter().take(5).map(|l| l.title.as_str()).collect::<Vec<_>>().join("; "))
        };
        let prompt = format!(
            "Product: {}\nOmschrijving: {}\nDoelgroep: {}\nDoel: {}\nVormen (in volgorde): {}{memory}",
            p.name,
            if p.description.is_empty() { "onbekend" } else { &p.description },
            if p.audience.is_empty() { "onbekend" } else { &p.audience },
            pb.name,
            steps.iter().map(|x| x.2).collect::<Vec<_>>().join("; ")
        );
        if let Ok(text) = crate::agentconfig::generate(conn, settings, endpoints, AGENT_ID, PLAN_SYSTEM, &prompt) {
            let lines: Vec<String> = text.lines().map(|l| l.trim().trim_matches('"').to_string()).filter(|l| !l.is_empty()).collect();
            if lines.len() >= steps.len() {
                hooks = lines.into_iter().take(steps.len()).collect();
                source = format!("ai:{}", settings.ai_provider);
            }
        }
    }
    let link = if p.url.is_empty() { "de link in je bio".to_string() } else { p.url.clone() };
    let tx = conn.unchecked_transaction().map_err(err)?;
    tx.execute("DELETE FROM growth_plan_items WHERE product_id = ?1 AND status = 'concept'", [product_id]).map_err(err)?;
    let t = now();
    for ((offset, channel, format, _), hook) in steps.iter().zip(hooks) {
        let day = (start_day + chrono::Duration::days(*offset)).format("%Y-%m-%d").to_string();
        let caption = format!("{hook}\n\n[Eén zin over wat {} voor jou doet.]\n\n#{}", p.name, p.name.split_whitespace().collect::<String>().to_lowercase());
        let cta = pb.cta.replace("{name}", &p.name).replace("{link}", &link);
        tx.execute(
            "INSERT INTO growth_plan_items (product_id, day, channel, format, hook, caption, cta, source, playbook, created_at) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
            params![product_id, day, channel, format, hook, caption, cta, source, pb.id, t],
        )
        .map_err(err)?;
    }
    tx.commit().map_err(err)?;
    append_log(paths, AGENT_ID, "Plan zonder budget gemaakt", &format!("{}: playbook \"{}\", {} ideeën ({source}); niets geplaatst", p.name, pb.name, steps.len()))?;
    plan_rows(conn, product_id)
}

/// De gebruiker meldt dat hij een idee zelf heeft geplaatst of overslaat. ARNET plaatst zelf niets.
pub fn set_plan_status(conn: &Connection, paths: &Paths, item_id: i64, status: &str) -> Result<(), String> {
    if !["concept", "geplaatst", "overgeslagen"].contains(&status) {
        return Err("Onbekende status".into());
    }
    let n = conn.execute("UPDATE growth_plan_items SET status = ?1 WHERE id = ?2", params![status, item_id]).map_err(err)?;
    if n == 0 {
        return Err("Idee niet gevonden".into());
    }
    append_log(paths, "gebruiker", "Groeiplan bijgewerkt", &format!("idee {item_id}: {status}"))
}

// --- Kanalen (wat is gekoppeld, wat niet) ---

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Channel {
    pub id: String,
    pub name: String,
    /// meten | adverteren | organisch | maken
    pub kind: String,
    /// verbonden_lezen | verbonden_plaatsen | niet_gekoppeld | lokaal | handmatig | volgt
    pub status: String,
    pub note: String,
}

fn ch(id: &str, name: &str, kind: &str, status: &str, note: &str) -> Channel {
    Channel { id: id.into(), name: name.into(), kind: kind.into(), status: status.into(), note: note.into() }
}

fn measure_channel(conn: &Connection, id: &str, name: &str, configured: bool, what: &str) -> Result<Channel, String> {
    let connected = crate::measure::connected(conn)?;
    let synced: bool = conn.query_row("SELECT last_sync IS NOT NULL FROM ga_sync WHERE id = 1", [], |r| r.get(0)).optional().map_err(err)?.unwrap_or(false);
    Ok(match (configured, connected, synced) {
        (true, true, true) => ch(id, name, "meten", "verbonden_lezen", &format!("{what}; alleen lezen")),
        (true, true, false) => ch(id, name, "meten", "niet_gekoppeld", "Gekoppeld, nog niet opgehaald: klik Nu ophalen bij Meten"),
        (false, _, _) => ch(id, name, "meten", "niet_gekoppeld", "Vul de gegevens in bij Groei → Meten"),
        (true, false, _) => ch(id, name, "meten", "niet_gekoppeld", "Klik Koppelen bij Groei → Meten (alleen lezen)"),
    })
}

pub fn channels(conn: &Connection, settings: &Settings) -> Result<Vec<Channel>, String> {
    let synced = |table: &str| -> Result<bool, String> {
        Ok(conn.query_row(&format!("SELECT last_sync IS NOT NULL FROM {table} WHERE id = 1"), [], |r| r.get(0)).optional().map_err(err)?.unwrap_or(false))
    };
    let shop = if !crate::shopify::is_configured(settings) {
        ch("shopify", "Shopify", "meten", "niet_gekoppeld", "Koppel je winkel bij Instellingen (alleen lezen)")
    } else if synced("shopify_sync")? {
        ch("shopify", "Shopify", "meten", "verbonden_lezen", "Producten, voorraad en bestellingen van 30 dagen; ARNET wijzigt niets")
    } else {
        ch("shopify", "Shopify", "meten", "niet_gekoppeld", "Ingesteld, maar nog niet opgehaald: kijk bij Webshop")
    };
    let meta = if !crate::marketing::is_configured(settings) {
        ch("meta_ads", "Meta Ads (Facebook/Instagram)", "adverteren", "niet_gekoppeld", "Koppel je advertentieaccount bij Instellingen → Marketing (alleen lezen)")
    } else if synced("ad_account")? {
        ch("meta_ads", "Meta Ads (Facebook/Instagram)", "adverteren", "verbonden_lezen", "Cijfers van 7 dagen; pauzeren alleen na goedkeuring (met een aparte sleutel)")
    } else {
        ch("meta_ads", "Meta Ads (Facebook/Instagram)", "adverteren", "niet_gekoppeld", "Ingesteld, maar nog niet opgehaald: kijk bij Marketing")
    };
    Ok(vec![
        shop,
        meta,
        measure_channel(conn, "ga4", "Google Analytics 4", !settings.ga4_property_id.is_empty(), "Bezoekers per pagina en per bron (UTM), 28 dagen")?,
        measure_channel(conn, "search_console", "Google Search Console", !settings.search_console_site.is_empty(), "Vertoningen, klikken en zoekwoorden in Google")?,
        ch("google_ads", "Google Ads", "adverteren", "volgt", "Vraagt een goedgekeurde developer token van Google; volgt"),
        ch("tiktok_ads", "TikTok Ads", "adverteren", "volgt", "Vraagt goedkeuring van TikTok; volgt"),
        match crate::growth_channels::tiktok_account(conn)? {
            Some(a) => ch("tiktok", "TikTok (plaatsen)", "organisch", "verbonden_plaatsen", &format!("Account \"{}\": plaatsen alleen na jouw goedkeuring; privé zolang je TikTok-app niet gecontroleerd is", a.display_name)),
            None if settings.tiktok_client_key.trim().is_empty() => ch("tiktok", "TikTok (plaatsen)", "organisch", "niet_gekoppeld", "Maak een TikTok-app (developers.tiktok.com) en vul de client key in"),
            None => ch("tiktok", "TikTok (plaatsen)", "organisch", "niet_gekoppeld", "Klik op TikTok koppelen"),
        },
        match crate::growth_channels::pinterest_account(conn)? {
            Some(a) if a.sandbox => ch("pinterest", "Pinterest (pins)", "organisch", "verbonden_plaatsen", &format!("Account \"{}\" in de testomgeving (sandbox): niemand ziet de pins", a.username)),
            Some(a) => ch("pinterest", "Pinterest (pins)", "organisch", "verbonden_plaatsen", &format!("Account \"{}\": pins alleen na jouw goedkeuring", a.username)),
            None if settings.pinterest_app_id.trim().is_empty() => ch("pinterest", "Pinterest (pins)", "organisch", "niet_gekoppeld", "Maak een Pinterest-app (developers.pinterest.com) en vul het app-ID in"),
            None => ch("pinterest", "Pinterest (pins)", "organisch", "niet_gekoppeld", "Klik op Pinterest koppelen"),
        },
        match crate::growth_content::youtube_account(conn)? {
            Some(a) => ch("youtube", "YouTube (plaatsen)", "organisch", "verbonden_plaatsen", &format!("Kanaal \"{}\": plaatsen alleen na jouw goedkeuring", a.channel_title)),
            None if settings.youtube_client_id.is_empty() => ch("youtube", "YouTube (plaatsen)", "organisch", "niet_gekoppeld", "Vul je client-ID uit Google Cloud in en koppel YouTube"),
            None => ch("youtube", "YouTube (plaatsen)", "organisch", "niet_gekoppeld", "Klik op YouTube koppelen"),
        },
        ch("social", "Instagram, LinkedIn (plaatsen)", "organisch", "handmatig", "ARNET maakt het plan en de video; jij plaatst zelf"),
        ch("video", "ARNET Video", "maken", "lokaal", "Productvideo's (9:16) en ondertitels op je eigen pc"),
        ch("utm", "UTM-links", "maken", "lokaal", "Campagnelinks, zodat je in Shopify ziet waar bezoekers vandaan komen"),
        ch("trends", "Trendradar", "meten", "lokaal", "Stijgers en dalers uit je eigen zoekwoorden en verkopen; externe trends hebben geen gratis officiële API"),
    ])
}

// --- Overzicht van één product ---

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct ProductOverview {
    pub product: GrowthProduct,
    pub mode: String,
    pub economics: Economics,
    pub latest: Option<Run>,
    pub findings: Vec<Finding>,
    pub runs: Vec<Run>,
    pub plan: Vec<PlanItem>,
    pub assets: Vec<crate::growth_content::Asset>,
    pub publications: Vec<crate::growth_content::Publication>,
}

pub fn product_overview(conn: &Connection, settings: &Settings, product_id: i64) -> Result<ProductOverview, String> {
    let product = get_product(conn, product_id)?;
    let economics = gather(conn, settings, product.clone())?.economics;
    let runs = runs(conn, product_id)?;
    let latest = runs.iter().find(|r| r.status == "klaar").cloned();
    let findings = match &latest {
        Some(r) => findings(conn, r.id)?,
        None => vec![],
    };
    Ok(ProductOverview {
        product,
        mode: settings.growth_mode.clone(),
        economics,
        latest,
        findings,
        runs,
        plan: plan_rows(conn, product_id)?,
        assets: crate::growth_content::assets(conn, product_id)?,
        publications: crate::growth_content::publications(conn, Some(product_id))?,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::open_in_memory;
    use crate::store::{read_log, set_emergency_stop};

    fn setup() -> (tempfile::TempDir, Paths, Connection) {
        let d = tempfile::tempdir().unwrap();
        let p = Paths { config_dir: d.path().join("c"), data_dir: d.path().join("d") };
        (d, p, open_in_memory().unwrap())
    }

    fn shop(conn: &Connection, inventory: i64, media: i64, desc: i64) {
        conn.execute("INSERT INTO shopify_sync (id, shop_name, currency, last_sync) VALUES (1, 'Testwinkel', 'EUR', '2026-10-25T10:00:00')", []).unwrap();
        conn.execute(
            "INSERT INTO shopify_products (id, title, status, inventory, tracks_inventory, price_cents, description_len, media_count) VALUES ('gid://p/1', 'Bamboe borstel', 'ACTIVE', ?1, 1, 2495, ?3, ?2)",
            params![inventory, media, desc],
        )
        .unwrap();
    }

    fn order(conn: &Connection, id: &str, day: &str, qty: i64) {
        conn.execute(
            "INSERT INTO shopify_orders (id, name, created_at, day, financial_status, cancelled, total_cents, tax_cents, tax_lines) VALUES (?1, ?1, ?2, ?2, 'PAID', 0, 2495, 433, '')",
            params![id, day],
        )
        .unwrap();
        conn.execute("INSERT INTO shopify_order_lines (order_id, product_id, title, quantity, total_cents) VALUES (?1, 'gid://p/1', 'Bamboe borstel', ?2, 2495)", params![id, qty]).unwrap();
    }

    fn settings() -> Settings {
        Settings { shopify_shop: "testwinkel".into(), ..Default::default() }
    }

    fn linked(conn: &Connection, paths: &Paths) -> i64 {
        save_product(conn, paths, None, ProductInput { shopify_id: Some("gid://p/1".into()), name: "Bamboe borstel".into(), cost_cents: Some(800), ..Default::default() }).unwrap().id
    }

    fn codes(f: &[Finding]) -> Vec<&str> {
        f.iter().map(|x| x.code.as_str()).collect()
    }

    #[test]
    fn product_opslaan_controleert_invoer() {
        let (_d, p, conn) = setup();
        assert!(save_product(&conn, &p, None, ProductInput { name: " ".into(), ..Default::default() }).is_err());
        assert!(save_product(&conn, &p, None, ProductInput { name: "X".into(), url: "ftp://x".into(), ..Default::default() }).is_err());
        assert!(save_product(&conn, &p, None, ProductInput { name: "X".into(), goal: "viraal".into(), ..Default::default() }).is_err());
        assert!(save_product(&conn, &p, None, ProductInput { name: "X".into(), cost_cents: Some(-1), ..Default::default() }).is_err());
        let g = save_product(&conn, &p, None, ProductInput { name: "  Lamp ".into(), countries: "nl, be".into(), ..Default::default() }).unwrap();
        assert_eq!((g.name.as_str(), g.goal.as_str(), g.countries.as_str()), ("Lamp", "verkoop", "NL, BE"));
        assert!(read_log(&p, 100).unwrap().iter().any(|e| e.action == "Groei: product opgeslagen"));
    }

    #[test]
    fn rendabiliteit_met_aannames() {
        // €24,95 incl. btw → €20,62; − €8 inkoop − €2,50 verzending − €0,50 betaalkosten (2%) = €9,62
        let e = economics(Some((2_495, "shopify")), Some(800), Some(250), "EUR");
        assert_eq!((e.price_ex_vat_cents, e.payment_fee_cents, e.margin_cents), (Some(2_062), Some(50), Some(962)));
        assert_eq!(e.margin_pct, Some(47));
        assert_eq!(e.break_even_cpa_cents, Some(962));
        assert_eq!(e.break_even_roas, Some(2.59));
        assert!(e.missing.is_empty());
        // Zonder inkoopprijs: niets verzinnen
        let e = economics(Some((2_495, "handmatig")), None, None, "EUR");
        assert_eq!((e.margin_cents, e.break_even_roas), (None, None));
        assert_eq!(e.missing, vec!["inkoopprijs".to_string()]);
        assert!(e.assumptions.iter().any(|a| a.contains("verzendkosten")));
        // Verlies: geen break-even
        let e = economics(Some((1_000, "handmatig")), Some(900), None, "EUR");
        assert!(e.margin_cents.unwrap() < 0);
        assert_eq!((e.break_even_cpa_cents, e.break_even_roas), (None, None));
    }

    #[test]
    fn zonder_gegevens_wordt_niets_verzonnen() {
        let (_d, p, conn) = setup();
        let id = save_product(&conn, &p, None, ProductInput { name: "Los product".into(), ..Default::default() }).unwrap().id;
        let run = analyze_product(&conn, &p, &Settings::default(), id).unwrap();
        assert_eq!((run.status.as_str(), run.diagnosis.as_str()), ("klaar", "eerst_gegevens"));
        assert!(run.summary.ends_with("· 0 problemen · 4 onderdelen zonder gegevens"), "{}", run.summary);
        let f = findings(&conn, run.id).unwrap();
        for code in ["marge_onbekend", "winkel_onbekend", "ads_onbekend", "bezoekers_onbekend"] {
            let x = f.iter().find(|x| x.code == code).unwrap_or_else(|| panic!("{code}"));
            assert_eq!(x.certainty, "geen_gegevens");
            assert!(x.evidence.is_empty(), "{code} mag geen bewijs verzinnen");
        }
        assert!(!f.iter().any(|x| x.severity == "goed"));
    }

    #[test]
    fn uitverkocht_en_zonder_foto_is_niet_klaar() {
        let (_d, p, conn) = setup();
        shop(&conn, 0, 0, 400);
        let id = linked(&conn, &p);
        let run = analyze_product(&conn, &p, &settings(), id).unwrap();
        assert_eq!(run.diagnosis, "aanbod_niet_klaar");
        let f = findings(&conn, run.id).unwrap();
        assert!(codes(&f).contains(&"uitverkocht") && codes(&f).contains(&"geen_foto"));
        let x = f.iter().find(|x| x.code == "uitverkocht").unwrap();
        assert_eq!(x.evidence[0], Evidence { source: "Shopify".into(), metric: "voorraad".into(), value: "0".into(), period: "nu".into(), as_of: Some("2026-10-25T10:00:00".into()) });
    }

    #[test]
    fn verlies_per_verkoop_gaat_voor_zichtbaarheid() {
        let (_d, p, conn) = setup();
        shop(&conn, 20, 4, 400);
        let id = save_product(&conn, &p, None, ProductInput { shopify_id: Some("gid://p/1".into()), name: "Bamboe borstel".into(), cost_cents: Some(2_100), ..Default::default() }).unwrap().id;
        let run = analyze_product(&conn, &p, &settings(), id).unwrap();
        assert_eq!(run.diagnosis, "verlies_per_verkoop");
        assert!(codes(&findings(&conn, run.id).unwrap()).contains(&"marge_negatief"));
    }

    #[test]
    fn klaar_maar_geen_verkopen_is_zichtbaarheid_als_vermoeden() {
        let (_d, p, conn) = setup();
        shop(&conn, 20, 4, 400);
        let id = linked(&conn, &p);
        let run = analyze_product(&conn, &p, &settings(), id).unwrap();
        assert_eq!(run.diagnosis, "te_weinig_zichtbaarheid");
        let f = findings(&conn, run.id).unwrap();
        assert_eq!(f.iter().find(|x| x.code == "zichtbaarheid").unwrap().certainty, "vermoeden");
        assert_eq!(f.iter().find(|x| x.code == "geen_verkopen").unwrap().certainty, "vastgesteld");
        assert!(codes(&f).contains(&"seo"));
    }

    #[test]
    fn verkopen_uit_betaalde_bestellingen() {
        let (_d, p, conn) = setup();
        shop(&conn, 20, 4, 400);
        order(&conn, "o1", "2026-10-20", 2);
        order(&conn, "o2", "2026-10-21", 1);
        conn.execute("UPDATE shopify_orders SET cancelled = 1 WHERE id = 'o2'", []).unwrap();
        let id = linked(&conn, &p);
        let run = analyze_product(&conn, &p, &settings(), id).unwrap();
        assert_eq!(run.diagnosis, "groeit");
        let f = findings(&conn, run.id).unwrap();
        let x = f.iter().find(|x| x.code == "verkopen").unwrap();
        assert_eq!(x.evidence[0].value, "2", "geannuleerde bestelling telt niet");
    }

    fn meta(conn: &Connection, impressions: i64, clicks: i64, spend: Cents, purchases: i64, value: Cents) {
        conn.execute("INSERT INTO ad_account (id, account_id, name, currency, last_sync) VALUES (1, 'act_12345', 'Test', 'EUR', '2026-10-25T09:00:00')", []).unwrap();
        conn.execute(
            "INSERT INTO ad_insights (day, campaign_id, campaign_name, spend_cents, impressions, clicks, purchases, purchase_value_cents) VALUES ('2026-10-19', 'c1', 'Test', ?1, ?2, ?3, ?4, ?5)",
            params![spend, impressions, clicks, purchases, value],
        )
        .unwrap();
    }

    fn meta_settings() -> Settings {
        Settings { meta_ad_account_id: "act_12345".into(), ..settings() }
    }

    #[test]
    fn veel_weergaven_weinig_klikken() {
        let (_d, p, conn) = setup();
        shop(&conn, 20, 4, 400);
        order(&conn, "o1", "2026-10-19", 1);
        meta(&conn, 10_000, 50, 1_500, 1, 2_495);
        let id = linked(&conn, &p);
        let run = analyze_product(&conn, &p, &meta_settings(), id).unwrap();
        assert_eq!(run.diagnosis, "weinig_klikken");
        let f = findings(&conn, run.id).unwrap();
        let x = f.iter().find(|x| x.code == "weinig_klikken").unwrap();
        assert_eq!(x.certainty, "vermoeden");
        assert!(x.evidence.iter().any(|e| e.value == "0,5%"));
        assert!(x.detail.contains("hele advertentieaccount"));
    }

    #[test]
    fn klikken_zonder_aankopen() {
        let (_d, p, conn) = setup();
        shop(&conn, 20, 4, 400);
        meta(&conn, 5_000, 150, 3_000, 0, 0);
        let id = linked(&conn, &p);
        let run = analyze_product(&conn, &p, &meta_settings(), id).unwrap();
        assert_eq!(run.diagnosis, "klikken_zonder_aankopen");
    }

    #[test]
    fn meta_telt_meer_dan_de_winkel() {
        let (_d, p, conn) = setup();
        shop(&conn, 20, 4, 400);
        order(&conn, "o1", "2026-10-19", 1);
        meta(&conn, 5_000, 90, 3_000, 4, 9_980);
        let id = linked(&conn, &p);
        let run = analyze_product(&conn, &p, &meta_settings(), id).unwrap();
        assert_eq!(run.diagnosis, "meting_klopt_niet");
        let f = findings(&conn, run.id).unwrap();
        // Geen ROAS-oordeel op onbetrouwbare cijfers
        assert!(!codes(&f).contains(&"ads_onrendabel") && !codes(&f).contains(&"ads_rendabel"));
    }

    #[test]
    fn roas_onder_break_even() {
        let (_d, p, conn) = setup();
        shop(&conn, 20, 4, 400);
        order(&conn, "o1", "2026-10-19", 1);
        // €40 uitgegeven, €24,95 opgebracht: ROAS 0,62. Break-even met €8 inkoop, zonder verzending: €24,95 / €12,12 = 2,06
        meta(&conn, 5_000, 90, 4_000, 1, 2_495);
        let id = linked(&conn, &p);
        let run = analyze_product(&conn, &p, &meta_settings(), id).unwrap();
        assert_eq!(run.diagnosis, "advertenties_onrendabel");
        let f = findings(&conn, run.id).unwrap();
        let x = f.iter().find(|x| x.code == "ads_onrendabel").unwrap();
        assert!(x.detail.contains("ROAS 0,62 terwijl 2,06 nodig is"), "{}", x.detail);
    }

    fn ga(conn: &Connection, sessions: i64) {
        conn.execute("INSERT INTO ga_sync (id, connected_at, last_sync, period_from, period_to, gsc_from, gsc_to) VALUES (1, 'x', '2026-10-25T08:00:00', '2026-09-27', '2026-10-24', '2026-09-24', '2026-10-21')", []).unwrap();
        conn.execute("INSERT INTO ga_pages (path, views, sessions) VALUES ('/products/borstel', ?1, ?2)", params![sessions * 2, sessions]).unwrap();
    }

    fn with_url(conn: &Connection, p: &Paths, url: &str) -> i64 {
        save_product(conn, p, None, ProductInput { shopify_id: Some("gid://p/1".into()), name: "Bamboe borstel".into(), url: url.into(), cost_cents: Some(800), ..Default::default() }).unwrap().id
    }

    #[test]
    fn bezoekers_maar_geen_aankopen() {
        let (_d, p, conn) = setup();
        shop(&conn, 20, 4, 400);
        ga(&conn, 150);
        let id = with_url(&conn, &p, "https://winkel.nl/products/borstel?x=1");
        let run = analyze_product(&conn, &p, &settings(), id).unwrap();
        assert_eq!(run.diagnosis, "bezoek_zonder_aankoop");
        let f = findings(&conn, run.id).unwrap();
        let x = f.iter().find(|x| x.code == "bezoek_zonder_aankoop").unwrap();
        assert_eq!(x.evidence[1].value, "150");
        assert!(!codes(&f).contains(&"bezoekers_onbekend"));
        // Search Console gekoppeld maar pagina nooit getoond
        let g = f.iter().find(|x| x.code == "google_zoeken").unwrap();
        assert_eq!(g.severity, "let_op");
        // Wel getoond: positie met komma, zin eindigt op een punt
        conn.execute("INSERT INTO gsc_pages VALUES ('https://winkel.nl/products/borstel', 14, 900, 11.25)", []).unwrap();
        let run = analyze_product(&conn, &p, &settings(), id).unwrap();
        let g2 = findings(&conn, run.id).unwrap().into_iter().find(|x| x.code == "google_zoeken").unwrap();
        assert_eq!(g2.detail, "900 keer getoond, 14 keer aangeklikt, gemiddelde positie 11,2.");
    }

    #[test]
    fn weinig_bezoek_maakt_zichtbaarheid_vastgesteld() {
        let (_d, p, conn) = setup();
        shop(&conn, 20, 4, 400);
        ga(&conn, 12);
        let id = with_url(&conn, &p, "https://winkel.nl/products/borstel");
        let run = analyze_product(&conn, &p, &settings(), id).unwrap();
        assert_eq!(run.diagnosis, "te_weinig_zichtbaarheid");
        let f = findings(&conn, run.id).unwrap();
        let z = f.iter().find(|x| x.code == "zichtbaarheid").unwrap();
        assert_eq!((z.certainty.as_str(), z.evidence[0].value.as_str()), ("vastgesteld", "12"));
    }

    #[test]
    fn gemeten_maar_zonder_link() {
        let (_d, p, conn) = setup();
        shop(&conn, 20, 4, 400);
        ga(&conn, 12);
        let id = linked(&conn, &p);
        let run = analyze_product(&conn, &p, &settings(), id).unwrap();
        let f = findings(&conn, run.id).unwrap();
        assert_eq!(f.iter().find(|x| x.code == "link_ontbreekt").unwrap().certainty, "geen_gegevens");
        assert_eq!(f.iter().find(|x| x.code == "zichtbaarheid").unwrap().certainty, "vermoeden");
    }

    #[test]
    fn noodstop_en_dubbele_analyse() {
        let (_d, p, conn) = setup();
        let id = save_product(&conn, &p, None, ProductInput { name: "X".into(), ..Default::default() }).unwrap().id;
        conn.execute("INSERT INTO growth_runs (product_id, status, started_at) VALUES (?1, 'bezig', ?2)", params![id, now()]).unwrap();
        assert_eq!(analyze_product(&conn, &p, &Settings::default(), id).unwrap_err(), "Er loopt al een analyse voor dit product");
        // Een oude lopende analyse wordt onderbroken, daarna kan het weer
        conn.execute("UPDATE growth_runs SET started_at = '2020-01-01T00:00:00'", []).unwrap();
        assert_eq!(analyze_product(&conn, &p, &Settings::default(), id).unwrap().status, "klaar");
        assert_eq!(runs(&conn, id).unwrap().iter().filter(|r| r.status == "onderbroken").count(), 1);
        set_emergency_stop(&p, true, "test").unwrap();
        assert!(analyze_product(&conn, &p, &Settings::default(), id).unwrap_err().contains("Noodstop"));
        assert!(make_plan(&conn, &p, &Settings::default(), &Endpoints::default(), id, "2026-10-27").unwrap_err().contains("Noodstop"));
    }

    #[test]
    fn plan_zonder_budget_plaatst_niets() {
        let (_d, p, conn) = setup();
        let id = save_product(&conn, &p, None, ProductInput { name: "Bamboe borstel".into(), url: "https://winkel.nl/borstel".into(), ..Default::default() }).unwrap().id;
        let items = make_plan(&conn, &p, &Settings::default(), &Endpoints::default(), id, "2026-10-27").unwrap();
        assert_eq!(items.len(), 6);
        assert_eq!((items[0].day.as_str(), items[5].day.as_str()), ("2026-10-27", "2026-11-07"));
        assert!(items.iter().all(|i| i.status == "concept" && i.source == "sjabloon"));
        assert!(items[0].hook.contains("Bamboe borstel") && items[0].cta.contains("https://winkel.nl/borstel"));
        // Zelf geplaatst blijft staan bij een nieuw plan; open concepten worden vervangen
        set_plan_status(&conn, &p, items[0].id, "geplaatst").unwrap();
        let again = make_plan(&conn, &p, &Settings::default(), &Endpoints::default(), id, "2026-11-10").unwrap();
        assert_eq!(again.len(), 7);
        assert_eq!(again.iter().filter(|i| i.status == "geplaatst").count(), 1);
        assert!(set_plan_status(&conn, &p, items[1].id, "gepubliceerd_door_arnet").is_err());
        let log = read_log(&p, 100).unwrap();
        assert!(log.iter().any(|e| e.action == "Plan zonder budget gemaakt" && e.detail.contains("niets geplaatst")));
    }

    #[test]
    fn kanalen_eerlijk_gelabeld() {
        let (_d, _p, conn) = setup();
        let c = channels(&conn, &Settings::default()).unwrap();
        let status = |id: &str| c.iter().find(|x| x.id == id).unwrap().status.clone();
        assert_eq!((status("shopify"), status("meta_ads"), status("ga4"), status("social")), ("niet_gekoppeld".into(), "niet_gekoppeld".into(), "niet_gekoppeld".into(), "handmatig".into()));
        shop(&conn, 1, 1, 1);
        assert_eq!(channels(&conn, &settings()).unwrap().iter().find(|x| x.id == "shopify").unwrap().status, "verbonden_lezen");
        assert!(!c.iter().any(|x| x.status == "verbonden_schrijven"));
    }

    #[test]
    fn shopify_import_zonder_dubbelen() {
        let (_d, p, conn) = setup();
        shop(&conn, 1, 1, 1);
        assert_eq!(import_shopify(&conn, &p).unwrap(), 1);
        assert_eq!(import_shopify(&conn, &p).unwrap(), 0);
        let err = save_product(&conn, &p, None, ProductInput { shopify_id: Some("gid://p/1".into()), name: "dubbel".into(), ..Default::default() }).unwrap_err();
        assert_eq!(err, "Dit Shopify-product staat al in de lijst");
        let o = product_overview(&conn, &settings(), list_products(&conn).unwrap()[0].id).unwrap();
        assert_eq!((o.mode.as_str(), o.economics.price_source.as_deref()), ("adviseur", Some("shopify")));
    }
}
