//! Wat kan ARIA met welke app? (B133, ARIA Computer Control v4 fase D: CapabilityRegistry.)
//!
//! Eén overzicht per koppeling: wat ARIA ermee kan (lezen of schrijven), welke rechten daarvoor aan
//! moeten staan, wat eerst bevestiging vraagt, grenzen en kosten, en de **echte** stand.
//!
//! Eerlijkheid (CLAUDE.md §3):
//! - "verbonden" alleen als er een account is gekoppeld **én** de sleutel in de keyring staat;
//! - alleen een sleutel: "sleutel_aanwezig" (niet gecontroleerd of hij nog werkt);
//! - een koppeling die alleen in de code bestaat, is "niet_gekoppeld", nooit "verbonden";
//! - staat de noodstop aan, dan is alles wat ARNET verlaat "geblokkeerd".
//!
//! Dit bestand leest alleen instellingen en of een sleutel bestaat (nooit de waarde).

use crate::store::Settings;
use serde::Serialize;

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Operation {
    pub name: String,
    /// Verandert dit iets (op je computer of bij een dienst)?
    pub write: bool,
    /// Vraagt dit per keer jouw bevestiging of goedkeuring?
    pub confirm: bool,
    /// Instelling die aan moet staan (bijv. "ARIA-acties niveau 4"), leeg als er geen is.
    pub needs: String,
    /// Mag het nu (instelling aan en koppeling klaar)?
    pub allowed: bool,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Capability {
    pub id: String,
    pub name: String,
    /// "lokaal", "koppeling" of "intern".
    pub kind: String,
    /// "lokaal", "verbonden", "sleutel_aanwezig", "niet_gekoppeld", "uit" of "geblokkeerd".
    pub status: String,
    pub detail: String,
    pub operations: Vec<Operation>,
    /// Grenzen en kosten in gewone taal.
    pub limits: String,
    /// Kan een lopende actie gestopt worden (Stop-knop of noodstop)?
    pub cancel: bool,
    /// Wat de gebruiker moet doen om het te gebruiken (leeg als het al kan).
    pub next: String,
    /// Kan deze koppeling hier worden ingetrokken (account en sleutels weg)? (B150)
    pub kan_intrekken: bool,
}

/// Wat het register nodig heeft om de stand te bepalen (los van keyring en database, voor tests).
pub struct Inputs<'a> {
    pub settings: &'a Settings,
    pub emergency: bool,
    /// Staat deze sleutel in de keyring? (Nooit de waarde.)
    pub has_secret: &'a dyn Fn(&str) -> bool,
    /// Apps met een gekoppeld account (apps::accounts).
    pub accounts: Vec<String>,
}

fn op(name: &str, write: bool, confirm: bool, needs: &str, allowed: bool) -> Operation {
    Operation { name: name.into(), write, confirm, needs: needs.into(), allowed }
}

const L1: &str = "ARIA-acties niveau 1 (openen en navigeren)";
const L2: &str = "ARIA-acties niveau 2 (lezen via koppelingen)";
const L3: &str = "ARIA-acties niveau 3 (opdrachten aan agents)";
const L4: &str = "ARIA-acties niveau 4 (bestanden beheren, sluiten, formulieren)";

/// Stand van een koppeling: account + sleutel = verbonden; alleen sleutel = sleutel_aanwezig.
fn link_status(account: bool, secret: bool) -> &'static str {
    match (account, secret) {
        (true, true) => "verbonden",
        (false, true) => "sleutel_aanwezig",
        _ => "niet_gekoppeld",
    }
}

fn detail_for(status: &str, what: &str) -> String {
    match status {
        "verbonden" => format!("{what} is gekoppeld."),
        "sleutel_aanwezig" => format!("Er staat een sleutel voor {what}, maar ARNET heeft niet gecontroleerd of hij nog werkt."),
        _ => format!("{what} is niet gekoppeld."),
    }
}

pub fn registry(i: &Inputs) -> Vec<Capability> {
    let s = i.settings;
    let (l1, l2, l3, l4) = (s.aria_navigeren, s.aria_lezen, s.aria_opdrachten, s.aria_beheren);
    let has = |n: &str| (i.has_secret)(n);
    let acc = |a: &str| i.accounts.iter().any(|x| x == a);
    let mut out = Vec::new();

    // --- Op je eigen computer ---
    let apps_n = s.aria_apps_allowed.len();
    out.push(Capability {
        id: "programmas".into(),
        name: "Programma's op je computer (bijv. Blender, VS Code)".into(),
        kind: "lokaal".into(),
        status: if l1 { "lokaal" } else { "uit" }.into(),
        detail: format!("{apps_n} programma('s) toegestaan. ARIA bedient alleen programma's die jij toestaat."),
        operations: vec![
            op("Starten en een bestand erin openen", false, false, L1, l1 && apps_n > 0),
            op("Venster naar voren halen", false, false, L1, l1 && apps_n > 0),
            op("Zien welke programma's draaien", false, false, L1, l1),
            op("Netjes sluiten", true, true, L4, l4 && apps_n > 0),
        ],
        limits: "Gratis. Nooit geforceerd sluiten. Klikken en typen doet een specialist, met één goedkeuring per opdracht.".into(),
        cancel: true,
        kan_intrekken: false,
        next: if !l1 { "Zet ARIA-acties niveau 1 aan.".into() } else if apps_n == 0 { "Zeg \"open <programma>\" en klik op Toestaan.".into() } else { String::new() },
    });
    out.push(Capability {
        id: "bestanden".into(),
        name: "Bestanden en mappen".into(),
        kind: "lokaal".into(),
        status: if l1 { "lokaal" } else { "uit" }.into(),
        detail: "Alleen je bekende mappen (Bureaublad, Documenten, Downloads, …) en de ARNET-map.".into(),
        operations: vec![
            op("Zoeken, nieuwste vinden en openen", false, false, L1, l1),
            op("Nieuw bestand aanmaken (nooit stilzwijgend overschrijven)", true, false, L4, l4),
            op("Projectmap maken en kopiëren", true, false, L4, l4),
            op("Verplaatsen en hernoemen (met Ongedaan maken)", true, true, L4, l4),
        ],
        limits: "Gratis. Verwijderen kan ARIA niet; geen uitvoerbare bestanden; nooit stilzwijgend overschrijven.".into(),
        cancel: true,
        kan_intrekken: false,
        next: if !l1 { "Zet ARIA-acties niveau 1 aan.".into() } else if !l4 { "Voor bestanden aanmaken, kopiëren en verplaatsen: zet niveau 4 aan.".into() } else { String::new() },
    });
    out.push(Capability {
        id: "hardware".into(),
        name: "Hardware-detectie".into(),
        kind: "lokaal".into(),
        status: if l1 { "lokaal" } else { "uit" }.into(),
        detail: "Leest OS, processor, rekenkernen, RAM, videokaart(en) met VRAM en vrije schijfruimte.".into(),
        operations: vec![op("Systeemspecificaties en AI-klasse opvragen", false, false, L1, l1)],
        limits: "Gratis en alleen lezen; blijft op je eigen computer.".into(),
        cancel: true,
        kan_intrekken: false,
        next: if !l1 { "Zet ARIA-acties niveau 1 aan.".into() } else { String::new() },
    });
    out.push(Capability {
        id: "arnet-broncode".into(),
        name: "ArnetOS eigen broncode".into(),
        kind: "lokaal".into(),
        status: if l1 { "lokaal" } else { "uit" }.into(),
        detail: "Lezen, doorzoeken en (na goedkeuring, met automatische back-up en diff) direct aanpassen van de lokale ArnetOS-broncode.".into(),
        operations: vec![
            op("Overzicht, bestanden lezen, zoeken en git-diff", false, false, L1, l1),
            op("Broncode direct aanpassen (met back-up en terugzetten)", true, true, L4, l4),
        ],
        limits: "Gratis. Altijd goedkeuring en automatische back-up vóór schrijven; nooit sleutels of GitHub Workflows.".into(),
        cancel: true,
        kan_intrekken: false,
        next: if !l1 { "Zet ARIA-acties niveau 1 aan.".into() } else if !l4 { "Voor broncode aanpassen: zet niveau 4 aan.".into() } else { String::new() },
    });
    out.push(Capability {
        id: "browser".into(),
        name: "ARNET Browser".into(),
        kind: "lokaal".into(),
        status: if l1 { "lokaal" } else { "uit" }.into(),
        detail: "Officiële én vrije openbare websites openen, pagina's en links lezen en velden invullen. Tekst van websites is nooit een opdracht.".into(),
        operations: vec![
            op("Officiële of vrije openbare website openen en inlogpagina herkennen", false, false, L1, l1),
            op("Pagina en veilige links lezen (openbare versie)", false, false, L1, l1),
            op("Velden invullen (nooit wachtwoorden of betaalgegevens)", true, false, L4, l4),
            op("Formulier versturen", true, true, L4, l4),
        ],
        limits: "Gratis. Geen lokale netwerkadressen, geen CAPTCHA's omzeilen, geen aankopen of betalingen.".into(),
        cancel: true,
        kan_intrekken: false,
        next: if !l1 { "Zet ARIA-acties niveau 1 aan.".into() } else { String::new() },
    });

    // --- Intern ---
    out.push(Capability {
        id: "agents".into(),
        name: "Je ARNET-agents".into(),
        kind: "intern".into(),
        status: if l3 { "lokaal" } else { "uit" }.into(),
        detail: "ARIA geeft opdrachten aan je agents; die werken met hun eigen rechten, budget en goedkeuringen.".into(),
        operations: vec![op("Opdracht geven, stand opvragen, dagoverzicht", true, false, L3, l3)],
        limits: "Kosten alleen als een agent een betaalde AI gebruikt die jij hebt ingesteld.".into(),
        cancel: true,
        kan_intrekken: false,
        next: if l3 { String::new() } else { "Zet ARIA-acties niveau 3 aan.".into() },
    });
    out.push(Capability {
        id: "ai-koppeling".into(),
        name: "AI-koppeling (ChatGPT, Claude, Claude Code, Codex, VS Code, Cursor)".into(),
        kind: "intern".into(),
        status: if s.mcp_enabled { "lokaal" } else { "uit" }.into(),
        detail: if s.mcp_enabled { "Andere AI-apps kunnen je team bevragen en opdrachten geven (na jouw Toestaan per app).".into() } else { "Staat uit.".into() },
        operations: vec![op("Teamstatus opvragen, opdrachten geven en stoppen", true, false, "AI-koppeling aan", s.mcp_enabled)],
        limits: "Goedkeuren kan alleen in ARNET zelf.".into(),
        cancel: true,
        kan_intrekken: false,
        next: if s.mcp_enabled { String::new() } else { "Zet de AI-koppeling aan bij Instellingen → AI-koppelingen.".into() },
    });

    // --- Koppelingen met diensten ---
    let meta_status = link_status(!s.meta_ad_account_id.is_empty(), has("meta_access_token"));
    out.push(Capability {
        id: "meta-ads".into(),
        name: "Meta Ads (Facebook en Instagram advertenties)".into(),
        kind: "koppeling".into(),
        status: meta_status.into(),
        detail: detail_for(meta_status, "Meta Ads"),
        operations: vec![
            op("Lopende campagnes en cijfers lezen", false, false, L2, l2 && meta_status != "niet_gekoppeld"),
            op("Campagne pauzeren", true, true, "Meta-sleutel om te pauzeren + goedkeuring", has("meta_manage_token")),
            op("Budget wijzigen", true, true, "Altijd jouw goedkeuring (geld)", false),
        ],
        limits: "Bij te veel verzoeken wacht ARNET 60 minuten. Advertenties kosten geld: budget nooit zonder jouw goedkeuring.".into(),
        cancel: true,
        kan_intrekken: false,
        next: match meta_status {
            "niet_gekoppeld" => "Koppel Meta bij Instellingen → Apps & Accounts.".into(),
            "sleutel_aanwezig" => "Kies je advertentieaccount bij Instellingen → Apps & Accounts (knop Verbinding controleren).".into(),
            _ => String::new(),
        },
    });
    let shop_key = (!s.shopify_client_id.is_empty() && has("shopify_client_secret")) || has("shopify_access_token");
    let shop_status = link_status(!s.shopify_shop.is_empty() && shop_key, shop_key);
    out.push(Capability {
        id: "shopify".into(),
        name: "Shopify (webwinkel)".into(),
        kind: "koppeling".into(),
        status: shop_status.into(),
        detail: detail_for(shop_status, "Shopify"),
        operations: vec![
            op("Bestellingen en producten lezen", false, false, L2, l2 && shop_status != "niet_gekoppeld"),
            op("Prijs, voorraad en publiceren aanpassen (gecontroleerd)", true, true, "Jouw goedkeuring, of routine die jij aanzet (Webshop → Winkelacties); Shopify-recht write_products/write_inventory", shop_status == "verbonden"),
            op("Nieuw product als concept", true, true, "Jouw goedkeuring; Shopify-recht write_products", shop_status == "verbonden"),
        ],
        limits: "Wijzigingen in je winkel alleen met jouw goedkeuring, of als routine binnen grenzen die jij instelt (autonomie 3, regel aan, pauzeknop). Geld, terugbetalen en verwijderen nooit als routine.".into(),
        cancel: true,
        kan_intrekken: false,
        next: if shop_status == "verbonden" { String::new() } else { "Vul je winkel en sleutel in bij Instellingen → Apps & Accounts.".into() },
    });
    for (id, name, secret) in [("google", "Google (Gmail, Agenda, Drive)", "google_workspace_refresh_token"), ("microsoft", "Microsoft (Outlook, Agenda, OneDrive)", "microsoft_refresh_token")] {
        let st = link_status(acc(id), has(secret));
        out.push(Capability {
            id: id.into(),
            name: name.into(),
            kind: "koppeling".into(),
            status: st.into(),
            detail: detail_for(st, name),
            operations: vec![
                op("Mail, agenda en bestanden lezen", false, false, L2, l2 && st == "verbonden"),
                op("Concept-mail maken", true, false, "", st == "verbonden"),
                op("Mail versturen of afspraak maken", true, true, "Jouw goedkeuring per keer", st == "verbonden"),
            ],
            limits: "Versturen nooit zonder jouw goedkeuring.".into(),
            cancel: true,
            kan_intrekken: false,
            next: if st == "verbonden" { String::new() } else { "Koppel bij Instellingen → Apps & Accounts.".into() },
        });
    }
    let posts = link_status(acc("meta"), has("meta_page_token"));
    out.push(Capability {
        id: "meta-posts".into(),
        name: "Instagram en Facebook (posts)".into(),
        kind: "koppeling".into(),
        status: posts.into(),
        detail: detail_for(posts, "Instagram en Facebook"),
        operations: vec![op("Post plannen of plaatsen", true, true, "Jouw goedkeuring per post", posts == "verbonden")],
        limits: "Publiceren nooit zonder jouw goedkeuring.".into(),
        cancel: true,
        kan_intrekken: false,
        next: if posts == "verbonden" { String::new() } else { "Koppel bij Instellingen → Apps & Accounts.".into() },
    });
    let notion = link_status(acc("notion"), has("notion_token"));
    out.push(Capability {
        id: "notion".into(),
        name: "Notion".into(),
        kind: "koppeling".into(),
        status: notion.into(),
        detail: detail_for(notion, "Notion"),
        operations: vec![op("Pagina's lezen", false, false, L2, l2 && notion == "verbonden"), op("Pagina maken", true, true, "Jouw goedkeuring", notion == "verbonden")],
        limits: "Gratis (je eigen Notion).".into(),
        cancel: true,
        kan_intrekken: false,
        next: if notion == "verbonden" { String::new() } else { "Koppel bij Instellingen → Apps & Accounts.".into() },
    });
    let hooks = (1..=5).any(|n| has(&format!("webhook_url_{n}"))) || (has("n8n_base_url") && has("n8n_api_key"));
    let auto = link_status(acc("webhook") || has("n8n_api_key"), hooks);
    out.push(Capability {
        id: "automatisering".into(),
        name: "n8n, Zapier of Make".into(),
        kind: "koppeling".into(),
        status: auto.into(),
        detail: detail_for(auto, "n8n/Zapier/Make"),
        operations: vec![op("Een automatisering starten", true, true, "Jouw goedkeuring per keer", hooks)],
        limits: "Wat de automatisering daarna doet, bepaal je in n8n/Zapier/Make zelf.".into(),
        cancel: false,
        kan_intrekken: false,
        next: if hooks { String::new() } else { "Voeg een webhook of n8n toe bij Instellingen → Apps & Accounts.".into() },
    });

    // Intrekken kan ook tijdens de noodstop: het haalt alleen toegang weg (B150).
    for c in out.iter_mut() {
        c.kan_intrekken = plan(&c.id).is_some() && (c.status == "verbonden" || c.status == "sleutel_aanwezig");
    }
    if i.emergency {
        for c in out.iter_mut().filter(|c| c.id != "agents") {
            c.status = "geblokkeerd".into();
            c.detail = format!("Noodstop staat aan. {}", c.detail);
            for o in &mut c.operations {
                o.allowed = false;
            }
        }
    }
    out
}

/// Korte samenvatting voor ARIA ("wat kun je?").
/// B340: wat ARNET kan, als feit voor ARIA. In de ondernemerstest verzon ARIA koppelingen die niet bestaan (Twitch,
/// CJ Dropshipping, TikTok-statistieken, urenregistratie) en ontkende ze wat ARNET wél kan (op Instagram posten,
/// automatiseringen, de eigen facturatie). Daarom: de echte lijst met de stand nu, de vaste functies in één zin, en
/// uitdrukkelijk wat er niet is. `kanalen`: extra kanalen (naam, gekoppeld?) buiten het register (Growth, winkels).
pub fn aria_feit(caps: &[Capability], kanalen: &[(&str, bool)]) -> String {
    let label = |s: &str| match s {
        "lokaal" => "klaar",
        "verbonden" => "gekoppeld",
        "sleutel_aanwezig" => "sleutel aanwezig, nog niet gecontroleerd",
        "uit" => "staat uit",
        "geblokkeerd" => "geblokkeerd door de noodstop",
        _ => "niet gekoppeld",
    };
    let mut regels = vec![
        "- Wat ARNET kan (koppelingen en functies met de stand van nu). Noem alleen wat hier staat; wat hier niet staat, \
kan ARNET niet: zeg dat eerlijk en verzin geen koppeling, scherm of instelling."
            .to_string(),
    ];
    for c in caps.iter().filter(|c| c.kind == "koppeling") {
        let ops: Vec<String> = c
            .operations
            .iter()
            .map(|o| if o.confirm { format!("{} (na goedkeuring)", o.name) } else { o.name.clone() })
            .collect();
        let next = if c.next.is_empty() { String::new() } else { format!(" Om te gebruiken: {}", c.next) };
        regels.push(format!("  • {}: {}. Kan: {}.{next}", c.name, label(&c.status), ops.join("; ")));
    }
    for (naam, gekoppeld) in kanalen {
        regels.push(format!("  • {naam}: {}.", if *gekoppeld { "gekoppeld" } else { "niet gekoppeld" }));
    }
    regels.extend(
        [
            "  • Plaatsen via Growth (YouTube, TikTok, Pinterest): een video of pin plaatsen, altijd pas na jouw goedkeuring; \
een TikTok-app die TikTok nog niet heeft goedgekeurd plaatst alleen privé. Koppelen bij Growth.",
            "  • Webwinkels: Shopify (producten, bestellingen en voorraad), WooCommerce en bol.com (producten/aanbiedingen, \
bestellingen en voorraad) en Amazon (listings, prijs en voorraad; geen bestellingen). Prijs en voorraad aanpassen na \
goedkeuring of via een routine binnen jouw grenzen. Koppelen bij Instellingen → Webshop.",
            "  • Voorraad gelijk houden: je kiest één leidende winkel; elk kwartier zet ARNET de voorraad in de andere winkels \
gelijk aan die van de leidende winkel (koppeling op SKU), via goedkeuring of een routine. Standaard één richting: een \
verkoop op bol.com gaat dan niet vanzelf van de voorraad in de leidende winkel af. Met de optie 'Verkopen in andere winkels \
ook van de leidende voorraad afhalen' (Webshop, standaard uit) zet ARNET bij nieuwe verkopen op bol.com of WooCommerce ook \
een voorraadwijziging in de leidende winkel klaar (goedkeuring of routine). Verkopen in Shopify en Amazon telt die optie niet, \
en een later geannuleerde bestelling komt niet vanzelf terug op de voorraad.",
            "  • Automatiseringen: terugkerend werk door een specialist inplannen, bijvoorbeeld 'elke maandag om 9 uur een \
verkooprapport door Finance'. De gebruiker zegt wat, wie en wanneer; het staat daarna bij Automatiseringen en draait zolang \
ARNET aanstaat.",
            "  • Administratie in ARNET zelf: relaties (klanten en leveranciers), offertes en facturen maken en per e-mail \
versturen via je eigen mailserver (na goedkeuring), betalingsherinneringen, inkoopfacturen, bankafschriften inlezen \
(CAMT.053, ING- en Rabobank-CSV; ARNET maakt nooit geld over), transacties en btw-overzicht. Staat er nog niets in, zeg \
dat en wijs naar Facturen of Boekhouding.",
            "  • Meldingen: via WhatsApp (CallMeBot) en het bureaublad, bijvoorbeeld bij goedkeuringen, budgetten en dalingen.",
            "  • Meten: Google Analytics 4 en Search Console voor je website (bij Growth).",
            "  • Cijfers lezen (B350, alleen lezen): TikTok (volgers, likes, en weergaven, likes, reacties en keren gedeeld per \
video) en Instagram (volgers, aantal posts, likes en reacties per post), op verzoek met de knop Cijfers ophalen bij Groei en \
één keer per dag als het kanaal gekoppeld is. Bereik en vertoningen van Instagram leest ARNET niet.",
            "  • Niet in ARNET: statistieken van Twitch lezen; een Twitch-koppeling; CJ Dropshipping \
of AliExpress; automatisch DM's beantwoorden; volgers of reviews kopen.",
        ]
        .map(String::from),
    );
    regels.join("\n")
}

pub fn summary(caps: &[Capability]) -> String {
    let label = |s: &str| match s {
        "lokaal" => "klaar",
        "verbonden" => "verbonden",
        "sleutel_aanwezig" => "sleutel aanwezig, niet gecontroleerd",
        "uit" => "staat uit",
        "geblokkeerd" => "geblokkeerd door de noodstop",
        _ => "niet gekoppeld",
    };
    caps.iter().map(|c| format!("• {}: {} ({} van {} acties mogen nu)", c.name, label(&c.status), c.operations.iter().filter(|o| o.allowed).count(), c.operations.len())).collect::<Vec<_>>().join("\n")
}

/// Wat er bij intrekken van een koppeling weg moet (B150, AUIC fase 5). Lokale onderdelen (programma's,
/// bestanden, browser, agents, AI-koppeling) gaan via hun eigen schakelaar en staan hier niet in.
pub enum Intrekken {
    /// Een app met eigen ontkoppelfunctie (account én sleutels; Google trekt ook de toegang bij Google in).
    App(&'static str),
    /// Alleen sleutels in de keyring.
    Sleutels(&'static [&'static str]),
    /// Een app-account plus deze sleutels.
    AppEnSleutels(&'static str, &'static [&'static str]),
}

pub fn plan(id: &str) -> Option<Intrekken> {
    Some(match id {
        "google" => Intrekken::App("google"),
        "microsoft" => Intrekken::App("microsoft"),
        "meta-posts" => Intrekken::App("meta"),
        "notion" => Intrekken::App("notion"),
        "meta-ads" => Intrekken::Sleutels(&["meta_access_token", "meta_manage_token"]),
        "shopify" => Intrekken::Sleutels(&["shopify_access_token", "shopify_client_secret"]),
        "automatisering" => Intrekken::AppEnSleutels(
            "webhook",
            &["webhook_url_1", "webhook_url_2", "webhook_url_3", "webhook_url_4", "webhook_url_5", "n8n_api_key", "n8n_base_url"],
        ),
        _ => return None,
    })
}

/// Trek een koppeling in vanuit één scherm. Gebruikt de bestaande ontkoppelfuncties; staat in het logboek.
pub fn intrekken(conn: &rusqlite::Connection, paths: &crate::store::Paths, endpoints: &crate::ai::Endpoints, id: &str) -> Result<(), String> {
    match plan(id).ok_or_else(|| format!("{id} kan hier niet worden ingetrokken"))? {
        Intrekken::App("google") => crate::google_werk::disconnect(conn, paths, endpoints),
        Intrekken::App("microsoft") => crate::microsoft::disconnect(conn, paths),
        Intrekken::App("meta") => crate::meta_posts::disconnect(conn, paths),
        Intrekken::App("notion") => crate::notion::disconnect(conn, paths),
        Intrekken::App(other) => Err(format!("Onbekende app: {other}")),
        Intrekken::Sleutels(keys) => sleutels_wissen(paths, id, keys, crate::secrets::delete),
        Intrekken::AppEnSleutels(app, keys) => crate::apps::disconnect(conn, paths, app, keys),
    }
}

fn sleutels_wissen(paths: &crate::store::Paths, id: &str, keys: &[&str], mut delete: impl FnMut(&str) -> Result<(), String>) -> Result<(), String> {
    let failed = keys.iter().filter(|k| delete(k).is_err()).count();
    crate::store::append_log(paths, "gebruiker", if failed == 0 { "Koppeling ingetrokken" } else { "Koppeling ingetrokken (keyring onvolledig)" }, id)?;
    if failed > 0 {
        return Err(format!("{failed} sleutel(s) konden niet uit de keyring worden gewist"));
    }
    Ok(())
}

// --- B234 (Harness 2.0): één register van al het gereedschap ---

/// Eén regel in het gereedschapsregister. Het gereedschap zelf blijft in zijn eigen module
/// (`werk::TOOLS` voor agents, `mcp::tools` voor de AI-koppeling, `connector_tools` voor externe
/// koppelingen); dit is de ene plek om te vragen wat er is, wat het mag en wat het riskeert.
#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct ToolEntry {
    /// Uniek over alle bronnen: "web.lezen", "mcp:arnet_get_tasks", "connector:Notion/search".
    pub id: String,
    /// "agents" (werkstromen), "ai_koppeling" (Claude-app en andere AI's via MCP) of "connector".
    pub source: String,
    pub name: String,
    pub description: String,
    /// laag, midden of hoog (zie `werk::ToolProfile`).
    pub risk: String,
    /// Verandert iets buiten ARNET (en wordt dus nooit dubbel uitgevoerd, B230).
    pub external_write: bool,
    /// Welk recht of welke instelling nodig is, in gewone taal.
    pub permission: String,
    /// Mag het nu gebruikt worden (instelling aan / recht gegeven)? Agentgereedschap: per agent.
    pub available: bool,
    pub verification: String,
}

pub fn tool_registry(conn: &rusqlite::Connection, settings: &Settings) -> Result<Vec<ToolEntry>, String> {
    let mut out: Vec<ToolEntry> = crate::werk::tool_profiles()
        .into_iter()
        .map(|p| ToolEntry {
            id: p.id.to_string(),
            source: "agents".into(),
            name: p.id.to_string(),
            description: crate::werk::TOOLS.iter().find(|t| t.id == p.id).map(|t| t.description.to_string()).unwrap_or_default(),
            risk: p.risk.into(),
            external_write: p.external_write,
            permission: if p.id == "rekenen.zakelijk" {
                "voor elke agent (lokaal rekenen)".into()
            } else {
                format!("per agent: recht \"{} {}\"", p.category, p.op)
            },
            available: true,
            verification: p.verification.into(),
        })
        .collect();
    for t in crate::mcp::tools() {
        out.push(ToolEntry {
            id: format!("mcp:{}", t.name),
            source: "ai_koppeling".into(),
            name: t.name.into(),
            description: t.description.into(),
            risk: if matches!(t.scope, "lezen" | "altijd") { "laag" } else { "midden" }.into(),
            external_write: false,
            permission: if t.scope == "altijd" { "altijd (alleen informatie over ARNET)".into() } else { format!("AI-koppeling aan met recht \"{}\"", t.scope) },
            available: crate::mcp::allowed(settings, t.scope),
            verification: if t.scope == "voorstellen" { "Wacht op jouw goedkeuring bij Goedkeuringen".into() } else { "De uitkomst is het resultaat".into() },
        });
    }
    for s in crate::connector::servers(conn)? {
        for t in s.tools {
            out.push(ToolEntry {
                id: format!("connector:{}/{}", s.name, t.name),
                source: "connector".into(),
                name: t.name.clone(),
                description: t.description.clone(),
                risk: if t.read_only { "laag" } else { "hoog" }.into(),
                external_write: !t.read_only,
                permission: match t.permission.as_str() {
                    "lezen" => "aan (alleen lezen)".into(),
                    "akkoord" => "aan, elke keer met jouw goedkeuring".into(),
                    _ => "uit".into(),
                },
                available: t.permission != "uit",
                verification: if t.read_only { "Opgave van de dienst: alleen lezen (ARNET kan dat niet controleren)".into() } else { "Goedkeuring vooraf; uitkomst in het logboek".into() },
            });
        }
    }
    // Brain Core fase 4: ARIA's eigen handelingen, met de poort van Brain Core.
    for h in crate::brain_core::aria_handelingen() {
        out.push(ToolEntry {
            id: format!("aria:{}", h.soort),
            source: "aria".into(),
            name: h.soort.into(),
            description: h.beschrijving.into(),
            risk: h.risico.into(),
            external_write: h.verandert,
            permission: if h.bevestiging { "ARIA, na jouw bevestiging".into() } else { "ARIA, via Brain Core (niet bij de noodstop)".into() },
            available: crate::brain_core::handeling(h.soort).is_ok(),
            verification: "De interface toont de echte uitkomst".into(),
        });
    }
    Ok(out)
}

/// Gereedschap opzoeken op id (ook met een andere schrijfwijze van hoofdletters). `None` = bestaat niet.
pub fn find_tool<'a>(registry: &'a [ToolEntry], id: &str) -> Option<&'a ToolEntry> {
    registry.iter().find(|t| t.id.eq_ignore_ascii_case(id.trim()))
}

#[cfg(test)]
mod tests {
    #[test]
    fn b234_een_register_voor_al_het_gereedschap() {
        let conn = crate::db::open_in_memory().unwrap();
        conn.execute("INSERT INTO connector_servers (id, name, kind, command, args, url, created_at, updated_at) VALUES (1, 'Notion', 'programma', 'x', '[]', '', '2026-01-01T00:00:00Z', '2026-01-01T00:00:00Z')", []).unwrap();
        crate::connector::store_tools(&conn, 1, &[("search".into(), "Zoeken".into(), true, "{}".into()), ("create_page".into(), "Pagina maken".into(), false, "{}".into())]).unwrap();
        let reg = super::tool_registry(&conn, &Settings::default()).unwrap();
        // Alle drie de bronnen, met unieke ids
        assert_eq!(reg.iter().filter(|t| t.source == "agents").count(), crate::werk::TOOLS.len());
        assert_eq!(reg.iter().filter(|t| t.source == "ai_koppeling").count(), crate::mcp::tools().len());
        let mut ids: Vec<&str> = reg.iter().map(|t| t.id.as_str()).collect();
        ids.sort_unstable();
        let n = ids.len();
        ids.dedup();
        assert_eq!(ids.len(), n, "geen dubbele ids");
        // Zelfde velden en eerlijke stand
        let web = super::find_tool(&reg, "WEB.LEZEN").unwrap();
        assert_eq!((web.risk.as_str(), web.external_write), ("laag", false));
        assert!(super::find_tool(&reg, "winkel.prijs").unwrap().external_write);
        let create = super::find_tool(&reg, "connector:Notion/create_page").unwrap();
        assert!(create.external_write && create.risk == "hoog" && !create.available, "nieuw connectorgereedschap staat uit");
        // AI-koppeling uit: alleen "altijd"-gereedschap beschikbaar
        assert!(reg.iter().filter(|t| t.source == "ai_koppeling").all(|t| t.available == t.permission.starts_with("altijd")));
        assert!(super::find_tool(&reg, "bestaat.niet").is_none());
    }

    use super::*;

    fn caps(settings: &Settings, secrets: &[&str], accounts: &[&str], emergency: bool) -> Vec<Capability> {
        let has = |n: &str| secrets.contains(&n);
        registry(&Inputs { settings, emergency, has_secret: &has, accounts: accounts.iter().map(|s| s.to_string()).collect() })
    }

    fn get<'a>(c: &'a [Capability], id: &str) -> &'a Capability {
        c.iter().find(|x| x.id == id).unwrap()
    }

    /// B340: het feit voor ARIA noemt de echte koppelingen met hun stand, welke handelingen goedkeuring vragen, de
    /// vaste functies, en uitdrukkelijk wat ARNET niet heeft.
    #[test]
    fn b340_feit_wat_arnet_kan_voor_aria() {
        let c = caps(&Settings::default(), &[], &[], false);
        let f = aria_feit(&c, &[("TikTok (plaatsen)", true), ("bol.com", false)]);
        assert!(f.contains("Instagram en Facebook (posts): niet gekoppeld. Kan: Post plannen of plaatsen (na goedkeuring)"), "{f}");
        assert!(f.contains("Shopify (webwinkel): niet gekoppeld"));
        assert!(f.contains("• TikTok (plaatsen): gekoppeld.") && f.contains("• bol.com: niet gekoppeld."));
        assert!(f.contains("Automatiseringen") && f.contains("Administratie in ARNET zelf") && f.contains("bankafschriften") && f.contains("WhatsApp") && f.contains("Voorraad gelijk houden"));
        assert!(f.contains("Niet in ARNET") && f.contains("Twitch") && f.contains("CJ Dropshipping"));
        // B350: cijfers van TikTok en Instagram lezen kan wel; dat staat niet meer onder "Niet in ARNET".
        assert!(f.contains("Cijfers lezen (B350") && !f.contains("statistieken van TikTok"), "{f}");
        // B345: urenregistratie bestaat wel (pagina Uren); dat staat per editie in het brein-feit van ARIA.
        assert!(!f.contains("urenregistratie"), "{f}");
        assert!(f.contains("verzin geen koppeling"));
        assert!(!f.contains("Hardware-detectie"), "alleen koppelingen, geen lokale onderdelen");
    }

    #[test]
    fn nooit_verbonden_zonder_account_en_sleutel() {
        let s = Settings::default();
        let c = caps(&s, &[], &[], false);
        for id in ["meta-ads", "shopify", "google", "microsoft", "meta-posts", "notion", "automatisering"] {
            assert_eq!(get(&c, id).status, "niet_gekoppeld", "{id}");
            assert!(!get(&c, id).next.is_empty(), "{id}: zegt wat je moet doen");
        }
        // Alleen een sleutel: eerlijk "sleutel aanwezig", niet "verbonden".
        let c = caps(&s, &["meta_access_token", "google_workspace_refresh_token"], &[], false);
        assert_eq!(get(&c, "meta-ads").status, "sleutel_aanwezig");
        assert!(get(&c, "meta-ads").detail.contains("niet gecontroleerd"));
        assert_eq!(get(&c, "google").status, "sleutel_aanwezig");
        assert!(!get(&c, "google").operations[0].allowed, "lezen pas als echt verbonden");
        // Account + sleutel: verbonden.
        let s2 = Settings { meta_ad_account_id: "act_123".into(), ..Default::default() };
        let c = caps(&s2, &["meta_access_token", "google_workspace_refresh_token"], &["google"], false);
        assert_eq!(get(&c, "meta-ads").status, "verbonden");
        assert_eq!(get(&c, "google").status, "verbonden");
        assert!(get(&c, "meta-ads").operations[0].allowed);
    }

    #[test]
    fn geld_en_versturen_vragen_altijd_bevestiging() {
        let c = caps(&Settings::default(), &[], &[], false);
        for cap in &c {
            for o in &cap.operations {
                let lower = o.name.to_lowercase();
                if lower.contains("budget") || lower.contains("versturen") || lower.contains("prijzen") || lower.contains("plaatsen") || lower.contains("verplaatsen") || lower.contains("sluiten") {
                    assert!(o.confirm, "{}: {}", cap.id, o.name);
                }
            }
        }
        assert!(!get(&c, "meta-ads").operations.iter().find(|o| o.name.contains("Budget")).unwrap().allowed, "budget nooit zomaar");
    }

    #[test]
    fn instellingen_en_noodstop_bepalen_wat_mag() {
        let s = Settings::default();
        let c = caps(&s, &[], &[], false);
        assert_eq!(get(&c, "bestanden").status, "lokaal");
        assert!(get(&c, "bestanden").operations[0].allowed);
        assert!(!get(&c, "bestanden").operations[1].allowed, "niveau 4 staat standaard uit");
        assert!(!get(&c, "programmas").operations[0].allowed, "nog geen programma toegestaan");
        let s4 = Settings { aria_beheren: true, aria_apps_allowed: vec!["linux:blender".into()], ..Default::default() };
        let c = caps(&s4, &[], &[], false);
        assert!(get(&c, "bestanden").operations[2].allowed && get(&c, "programmas").operations[3].allowed);
        let c = caps(&s4, &[], &[], true);
        assert!(c.iter().filter(|x| x.id != "agents").all(|x| x.status == "geblokkeerd" && x.operations.iter().all(|o| !o.allowed)));
        let txt = summary(&c);
        assert!(txt.contains("geblokkeerd door de noodstop"));
        let off = Settings { aria_navigeren: false, ..Default::default() };
        assert_eq!(get(&caps(&off, &[], &[], false), "browser").status, "uit");
    }

    #[test]
    fn intrekken_alleen_voor_koppelingen_met_toegang() {
        // B150: alleen echte koppelingen met een account of sleutel krijgen een knop; ook tijdens de noodstop.
        let s = Settings { meta_ad_account_id: "act_1".into(), ..Default::default() };
        for emergency in [false, true] {
            let c = caps(&s, &["meta_access_token", "notion_token"], &["notion"], emergency);
            let get = |id: &str| c.iter().find(|x| x.id == id).unwrap().kan_intrekken;
            assert!(get("meta-ads") && get("notion"), "gekoppeld: intrekken kan");
            assert!(!get("shopify") && !get("google"), "niet gekoppeld: geen knop");
            assert!(!get("programmas") && !get("bestanden") && !get("agents"), "lokaal: eigen schakelaar");
        }
    }

    #[test]
    fn sleutels_wissen_logt_en_meldt_mislukking() {
        let d = tempfile::tempdir().unwrap();
        let p = crate::store::Paths { config_dir: d.path().join("c"), data_dir: d.path().join("d") };
        let mut gewist = Vec::new();
        sleutels_wissen(&p, "meta-ads", &["a", "b"], |k| { gewist.push(k.to_string()); Ok(()) }).unwrap();
        assert_eq!(gewist, ["a", "b"]);
        let err = sleutels_wissen(&p, "shopify", &["a", "b"], |k| if k == "a" { Err("x".into()) } else { Ok(()) }).unwrap_err();
        assert!(err.contains("1 sleutel"));
        let log = crate::store::read_log(&p, 10).unwrap();
        assert!(log.iter().any(|e| e.action == "Koppeling ingetrokken" && e.detail == "meta-ads"));
        assert!(log.iter().any(|e| e.action == "Koppeling ingetrokken (keyring onvolledig)"));
    }
}
