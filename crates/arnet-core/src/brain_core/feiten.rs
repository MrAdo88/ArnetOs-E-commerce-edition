//! Brain Core: de feiten die ARIA bij een vraag meekrijgt (winkelstand, bestellingen, producten, cijfers,
//! wat ARNET kan en hoe ARNET Brain zelf werkt). Verhuisd uit `assistent.rs`: ARIA (het loket) bepaalt
//! welke onderwerpen een vraag raakt ([`Onderwerpen`]); hier (de bank) worden de feiten opgehaald.
//! Alleen lezen. De tekst van elk feit is ongewijzigd overgenomen.

use crate::agentconfig;
use crate::agents;
use crate::store::{emergency_active, Paths, Settings};
use rusqlite::Connection;

/// Welke onderwerpen een vraag raakt; ARIA vult dit in, Brain Core haalt de bijbehorende feiten op.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Onderwerpen {
    pub verkoop: bool,
    pub facturen: bool,
    pub goedkeuringen: bool,
    pub taken: bool,
    /// B392: opdrachten die nu bij de gebruiker liggen.
    pub bij_gebruiker: bool,
    pub logboek: bool,
    pub automatiseringen: bool,
    /// B391: echte workflow-voorstellen (bij automatiseren of optimaliseren).
    pub workflow_voorstellen: bool,
    pub woo: bool,
    pub bol: bool,
    /// Verzendstatus / track-and-trace (als er geen bestelling bij gevonden is).
    pub verzending: bool,
    /// Openstaande betalingen.
    pub betaling: bool,
    /// Wat ARNET kan (koppelingen met de stand van nu).
    pub arnet: bool,
    pub sociale_cijfers: bool,
    pub bedrijfscontext: bool,
    pub bestverkocht: bool,
    pub broncode: bool,
    pub hardware: bool,
    /// Programma's op de computer bedienen met muis en toetsenbord.
    pub bediening: bool,
}

/// De echte stand van een verkoopkanaal in één zin: niet gekoppeld, laatste poging mislukt (met de
/// reden), bijgewerkt, of ingesteld maar nog niet opgehaald. Nooit "werkt" zonder dat er iets gelezen is.
pub fn channel_fact(configured: bool, last_sync: Option<&str>, last_error: Option<&str>, count: usize, unit: &str) -> String {
    match (configured, last_error.filter(|e| !e.trim().is_empty()), last_sync) {
        (false, _, _) => "niet gekoppeld (sleutels invullen bij Instellingen → Webshop)".into(),
        (true, Some(e), _) => format!("ingesteld, maar de laatste poging mislukte: {e}"),
        (true, None, Some(at)) => format!("gekoppeld, laatst bijgewerkt {at} (UTC), {count} {unit}"),
        (true, None, None) => "ingesteld, maar nog niet opgehaald; er zijn dus nog geen gegevens".into(),
    }
}


/// Feiten die ARNET zelf uitrekent (alleen lezen), alleen over de onderwerpen van het gesprek: kleine
/// modellen gaan anders over oude taken praten. Een onderdeel dat niet lukt, heet "niet beschikbaar".
pub fn verzamel(conn: &Connection, paths: &Paths, settings: &Settings, o: &Onderwerpen, context: &str, text: &str) -> String {
    let fact = |label: &str, topic: &str, period: &str| {
        let text = crate::brain_core::tekst(conn, paths, crate::brain_core::Verzoek::DataVraag { settings, onderwerp: topic, periode: period })
            .unwrap_or_else(|e| format!("niet beschikbaar ({e})"));
        format!("- {label}: {text}")
    };
    let mut out = Vec::new();
    // B285: bestellingen op nummer en producten met prijs, voorraad en varianten, uit de opgehaalde winkelgegevens.
    // Eerst het nieuwe bericht, anders een nummer uit de vorige berichten (vervolgvraag "en is die betaald?").
    let bestelling = match crate::winkelfeiten::bestelling_uit_tekst(conn, text) {
        Ok(None) => crate::winkelfeiten::bestelling_uit_tekst(conn, context),
        other => other,
    };
    match bestelling {
        Ok(Some(f)) => out.push(format!("- {f}")),
        Ok(None) => {
            if o.verzending {
                out.push("- Verzendstatus en track-and-trace: staan niet in ARNET (alleen in Shopify en bij de vervoerder).".into());
            }
        }
        Err(e) => out.push(format!("- Bestelling: niet beschikbaar ({e})")),
    }
    // B340: openstaande betalingen uit de winkelgegevens bij een vraag over (niet) betaald zijn.
    if o.betaling {
        if let Ok(Some(f)) = crate::winkelfeiten::onbetaald(conn) {
            out.push(f);
        }
    }
    if crate::winkelfeiten::gaat_over_producten(conn, context) {
        match crate::winkelfeiten::producten(conn, context) {
            Ok(Some(p)) => out.push(p),
            Ok(None) => out.push("- Producten: er zijn nog geen producten uit een winkel opgehaald.".into()),
            Err(e) => out.push(format!("- Producten: niet beschikbaar ({e})")),
        }
    }
    if o.woo {
        out.push(match crate::woo::status(conn) {
            Ok(s) => format!("- WooCommerce: {}", channel_fact(s.configured, s.last_sync.as_deref(), s.last_error.as_deref(), s.items, "product(en)")),
            Err(e) => format!("- WooCommerce: niet beschikbaar ({e})"),
        });
    }
    if o.bol {
        out.push(match crate::bol::status(conn) {
            Ok(s) => format!("- bol.com: {}", channel_fact(s.configured, s.last_sync.as_deref(), s.last_error.as_deref(), s.offers, "aanbieding(en)")),
            Err(e) => format!("- bol.com: niet beschikbaar ({e})"),
        });
    }
    // B340: wat ARNET echt kan (koppelingen met de stand van nu en de vaste functies), zodat ARIA geen koppeling
    // verzint en niet ontkent wat er wél is (ondernemerstest ONDERNEMER-001 t/m 003).
    if o.arnet {
        out.push(arnet_kan_feit(conn, paths, settings));
    }
    // B350: de bewaarde cijfers van TikTok en Instagram (met ophaaldatum; "nog niet opgehaald" is geen 0).
    if o.sociale_cijfers {
        out.push(crate::sociale_cijfers::feit(conn, paths));
    }
    // B322: bij advies, doelen of een vraag over alle winkels krijgt ARIA de bedrijfscontext per winkel.
    if o.bedrijfscontext {
        out.push(match crate::bedrijfscontext::text(conn, settings) {
            Ok(t) => format!("- {t}"),
            Err(e) => format!("- Bedrijfscontext per winkel: niet beschikbaar ({e})"),
        });
    }
    // B248: bij een doel als "verhoog de verkoop van mijn best verkopende product" krijgt ARIA de echte top 5.
    if o.bestverkocht {
        out.push(fact("Best verkopende producten", "bestverkocht", "maand"));
    }
    if o.verkoop {
        out.push(fact("Verkoop vandaag", "verkoop", "vandaag"));
        out.push(fact("Verkoop deze week", "verkoop", "week"));
        out.push(fact("Verkoop deze maand", "verkoop", "maand"));
    }
    if o.facturen {
        out.push(fact("Facturen", "facturen", ""));
    }
    if o.goedkeuringen {
        out.push(fact("Goedkeuringen", "goedkeuringen", ""));
    }
    if o.taken {
        out.push(fact("Taken", "taken", ""));
    }
    // B392: geblokkeerde opdrachten die bij de gebruiker liggen meegeven als de gebruiker ernaar vraagt of wil dat ARIA ze overneemt.
    if o.bij_gebruiker {
        if let Ok(items) = crate::werk::needs_user(conn, 10) {
            if !items.is_empty() {
                let regels = items
                    .iter()
                    .map(|w| format!("  • #{} {}: {} ({})", w.id, w.agent_name, w.title, w.next_action))
                    .collect::<Vec<_>>()
                    .join("
");
                out.push(format!("- Opdrachten die nu bij de gebruiker liggen ({}):
{regels}", items.len()));
            }
        }
    }
    if o.logboek {
        out.push(fact("Actielogboek vandaag", "logboek", "vandaag"));
    }
    if o.automatiseringen {
        out.push(fact("Automatiseringen & routines", "automatiseringen", ""));
    }
    // B391 (eerder B341): voorkeuren per koppeling automatisch meenemen en echte workflow-suggesties tonen bij optimalisatievragen.
    if let Ok(prefs) = crate::geheugen::connector_preferences_context(conn, context) {
        if !prefs.is_empty() {
            out.push(format!("- {prefs}"));
        }
    }
    if o.workflow_voorstellen {
        if let Ok(sug) = crate::planner::suggestions_summary(conn, paths, &crate::planner::local_timezone(), crate::planner::utc_now()) {
            if !sug.is_empty() {
                out.push(format!("- {sug}"));
            }
        }
    }
    if o.broncode {
        // B380: eerlijk over waar de broncode staat; de geïnstalleerde app bevat haar niet.
        out.push(crate::arnet_broncode::architecture_context(settings).unwrap_or_else(|| crate::arnet_broncode::niet_lokaal_feit(settings)));
    }
    if o.hardware {
        let hw = crate::studio_engine::detect_report(&paths.data_dir);
        out.push(format!("- Hardware van deze computer:\n{}", hw.summary));
    }
    if o.bediening {
        out.push(bediening_feit(conn, settings, &crate::desktop_apps::installed()));
    }
    // B511: duidelijke ondernemersrekensom met eigen cijfers deterministisch voorrekenen (0% rekenfout, € 0).
    if let Some(som) = crate::rekenen::bereken_uit_vraag(text) {
        out.push(format!(
            "- Exacte berekening door ARNET (neem deze uitkomsten letterlijk over, reken ze niet zelf opnieuw):\n  {}",
            som.replace('\n', "\n  "),
        ));
    }
    if out.is_empty() {
        "(geen cijfers nodig voor dit bericht; noem dan ook geen cijfers)".into()
    } else {
        out.join("\n")
    }
}


pub fn shop_status(conn: &Connection, settings: &Settings) -> String {
    let shopify = match crate::shopify::summary(conn) {
        Ok(s) => channel_fact(!settings.shopify_shop.trim().is_empty(), s.last_sync.as_deref(), s.last_error.as_deref(), usize::try_from(s.product_count).unwrap_or(0), "product(en)"),
        Err(e) => format!("niet beschikbaar ({e})"),
    };
    let woo = match crate::woo::status(conn) {
        Ok(s) => channel_fact(s.configured, s.last_sync.as_deref(), s.last_error.as_deref(), s.items, "product(en)"),
        Err(e) => format!("niet beschikbaar ({e})"),
    };
    let bol = match crate::bol::status(conn) {
        Ok(s) => channel_fact(s.configured, s.last_sync.as_deref(), s.last_error.as_deref(), s.offers, "aanbieding(en)"),
        Err(e) => format!("niet beschikbaar ({e})"),
    };
    format!("De stand van je winkels (uit ARNET zelf):\n- Shopify: {shopify}\n- WooCommerce: {woo}\n- bol.com: {bol}")
}


/// B340: het feit "Wat ARNET kan", met de echte stand van de koppelingen (leest alleen óf een sleutel bestaat).
pub(crate) fn arnet_kan_feit(conn: &Connection, paths: &Paths, settings: &Settings) -> String {
    // De stand verandert zelden; de sleutelopslag niet bij elk bericht opnieuw lezen (elke lezing is een D-Bus-aanroep).
    #[cfg(not(test))]
    {
        static CACHE: std::sync::Mutex<Option<(std::time::Instant, String)>> = std::sync::Mutex::new(None);
        if let Ok(c) = CACHE.lock() {
            if let Some((t, f)) = c.as_ref() {
                if t.elapsed() < std::time::Duration::from_secs(300) {
                    return f.clone();
                }
            }
        }
        let f = arnet_kan_feit_vers(conn, paths, settings);
        if let Ok(mut c) = CACHE.lock() {
            *c = Some((std::time::Instant::now(), f.clone()));
        }
        f
    }
    #[cfg(test)]
    arnet_kan_feit_vers(conn, paths, settings)
}

pub(crate) fn arnet_kan_feit_vers(conn: &Connection, paths: &Paths, settings: &Settings) -> String {
    let onleesbaar = std::cell::Cell::new(false);
    let has = |n: &str| match crate::secrets::get(n) {
        Ok(v) => v.is_some(),
        Err(_) => {
            onleesbaar.set(true);
            false
        }
    };
    let accounts = crate::apps::accounts(conn).map(|l| l.into_iter().map(|a| a.app).collect()).unwrap_or_default();
    let caps = crate::capabilities::registry(&crate::capabilities::Inputs { settings, emergency: emergency_active(paths), has_secret: &has, accounts });
    let kanalen = [
        ("YouTube (plaatsen)", crate::growth_content::youtube_account(conn).ok().flatten().is_some()),
        ("TikTok (plaatsen)", crate::growth_channels::tiktok_account(conn).ok().flatten().is_some()),
        ("Pinterest (pins)", crate::growth_channels::pinterest_account(conn).ok().flatten().is_some()),
        ("WooCommerce", crate::woo::status(conn).map(|s| s.configured).unwrap_or(false)),
        ("bol.com", crate::bol::status(conn).map(|s| s.configured).unwrap_or(false)),
        ("Amazon", crate::amazon::status(conn).map(|s| s.configured).unwrap_or(false)),
    ];
    let mut f = crate::capabilities::aria_feit(&caps, &kanalen);
    // B349: de stand van de optie "verkopen elders van de leidende voorraad afhalen", zodat ARIA weet welke richting geldt.
    f.push_str(&match (crate::voorraadsync::aftrek_config(conn), crate::voorraadsync::config(conn)) {
        (Ok(a), Ok(c)) if a.enabled => format!(
            "\n  • Voorraad in twee richtingen staat aan: nieuwe verkopen op bol.com en WooCommerce (niet in de leidende winkel zelf) gaan \
(na goedkeuring of als routine) ook van de voorraad in de leidende winkel ({}) af, elke verkoopregel één keer. Shopify- en \
Amazon-verkopen tellen niet mee; een later geannuleerde bestelling komt niet vanzelf terug op de voorraad; een wijziging die \
'onzeker' afliep, blijft meegeteld (de gebruiker moet zelf kijken).",
            crate::voorraadsync::platform_name(&c.master)
        ),
        (Ok(_), Ok(_)) => "\n  • Voorraad in twee richtingen staat uit: verkopen in andere winkels gaan niet vanzelf van de leidende voorraad af.".to_string(),
        _ => "\n  • Voorraad in twee richtingen: stand onbekend (niet te lezen).".to_string(),
    });
    if onleesbaar.get() {
        f.push_str("\n  • Let op: de beveiligde sleutelopslag was niet te lezen. Een koppeling die hier 'niet gekoppeld' heet, kan toch \
gekoppeld zijn: zeg dat de stand onzeker is en laat de gebruiker kijken bij Instellingen → Apps & Accounts.");
    }
    f
}


/// Programma's bedienen met muis en toetsenbord, met de stand van nu. ARIA zei dat dit "geen functie van ARNET" is,
/// terwijl het sinds B268/B275 bestaat: ze kende het niet en wist niet welke specialist het mag.
pub(crate) fn bediening_feit(conn: &Connection, settings: &Settings, apps: &[crate::desktop_apps::InstalledApp]) -> String {
    let edition = crate::edition::current();
    let wie: Vec<String> = agents::list(conn)
        .unwrap_or_default()
        .into_iter()
        .filter(|a| {
            a.id != "ceo"
                && edition.shows(a)
                && agentconfig::permits(conn, &a.id, "ai", "uitvoeren").unwrap_or(false)
                && agentconfig::get(conn, &a.id).is_ok_and(|c| crate::werk::mag_bedienen(&c.config))
        })
        .map(|a| format!("{} ({})", a.id, a.name))
        .collect();
    let namen: Vec<&str> = apps.iter().filter(|a| crate::volledige_toegang::app_mag(&settings.aria_apps_allowed, &a.id) && crate::desktop_apps::nooit_bedienen(&a.name).is_none()).map(|a| a.name.as_str()).collect();
    let mut mist: Vec<&str> = Vec::new();
    if !crate::volledige_toegang::bedienen_mag(settings) {
        mist.push("de schakelaar 'Bediening met muis en toetsenbord' aanzetten bij Instellingen → Computertoegang");
    }
    if namen.is_empty() {
        mist.push("de programma's toestaan bij Instellingen → ARIA-acties");
    }
    if wie.is_empty() {
        mist.push("een agent het recht 'Bestanden op deze computer' (lezen en uitvoeren) geven bij Agents → Instellingen");
    }
    format!(
        "- Programma's op deze computer bedienen (muis, toetsenbord, een beeld van een venster bekijken): {}. Toegestane programma's: {}. Een ander programma staat de gebruiker zelf toe bij Instellingen → ARIA-acties (kies het programma en klik op Toestaan), of door in de chat 'open <programma>' te zeggen en op Toestaan te klikken, of door te typen 'ik keur <programma> goed'. \
Wil de gebruiker niet elk programma apart toestaan, dan zegt hij in de chat 'geef ARIA volledige toegang': tot ARNET afsluit mag ARIA dan elk programma starten en bedienen en elk bestand openen (installers, scripts en snelkoppelingen vragen nog een klik, systeemmappen en wachtwoordbestanden blijven dicht). Alleen de gebruiker kan dat aanzetten, nooit ARIA zelf. \
Goedkeuren: de gebruiker klikt één keer op 'Hele opdracht goedkeuren', daarna doet de specialist alle stappen zelf (openen, bekijken, klikken, typen, plakken, versturen in dat programma); 'Alleen deze stap' kan ook. Apart blijven: betalen, versturen en publiceren via ARNET, en een nieuwe map vrijgeven. \
Ontbrekende programma's: op Windows zoekt, downloadt, installeert en koppelt zo'n specialist ze zelf via winget (de programmabron van Microsoft), na één goedkeuring van de lijst; die geldt meteen voor het werk erna. Niet via losse websites, en geen programma's om een computer op afstand over te nemen. Windows kan zelf nog om beheerdersrechten vragen. \
Specialisten die dit mogen: {}.{}",
        if mist.is_empty() { "klaar voor gebruik" } else { "bestaat, maar kan nu nog niet" },
        if crate::volledige_toegang::aan() {
            "alle geïnstalleerde programma's (de gebruiker gaf in de chat volledige toegang, tot ARNET afsluit; terminals en ARNET zelf uitgezonderd)".to_string()
        } else if namen.is_empty() {
            "nog geen".to_string()
        } else {
            namen.join(", ")
        },
        if wie.is_empty() { "nog geen".to_string() } else { wie.join(", ") },
        if mist.is_empty() { String::new() } else { format!(" De gebruiker moet eerst zelf: {}.", mist.join("; ")) },
    )
}

/// B345: hoe ARNET Brain zelf werkt, met de stand van nu. In het gesprek over verbeteren zei ARIA dat ze alleen dit
/// gesprek onthoudt, niet op gebeurtenissen kan reageren, maar één model kent en dat urenregistratie ontbreekt: allemaal
/// onjuist of half waar, omdat ze haar eigen onderdelen niet kende. Alleen echte gegevens; wat er niet is, staat er ook.
/// B406 (ARIA's wens "concepten als routine", `docs/ARIA-FEEDBACK.md`): wat ARNET al vanzelf klaarzet, met de stand van
/// nu. Dat bestond al (facturatie, klantenservice, CEO-briefing, automatiseringen); ARIA wist het niet en zei dat routines
/// alleen prijs en voorraad kunnen. Geen tweede systeem (B208): dit beschrijft alleen wat er is, in deze editie.
pub(crate) fn klaarzetten_feit(settings: &Settings, edition: &crate::edition::Edition) -> String {
    let mut delen: Vec<String> = Vec::new();
    if edition.pages.contains(&"invoices") {
        delen.push(format!(
            "betalingsherinneringen voor te late facturen (de dag na de vervaldatum, daarna elke {} dagen, hooguit {} keer) staan vanzelf klaar bij Goedkeuringen",
            crate::facturatie::REMINDER_INTERVAL_DAYS,
            crate::facturatie::MAX_REMINDERS
        ));
    }
    if edition.pages.contains(&"support") {
        delen.push(match (settings.support_enabled, settings.support_ai) {
            (true, true) => "nieuwe klantmails krijgen vanzelf een conceptantwoord (staat aan)".to_string(),
            (true, false) => "nieuwe klantmails worden gelezen, maar een conceptantwoord door de AI staat uit (Instellingen → Klantenservice)".to_string(),
            (false, _) => "conceptantwoorden op klantmails kunnen vanzelf, maar Klantenservice staat uit (Instellingen → Klantenservice)".to_string(),
        });
    }
    delen.push(format!("de CEO maakt elke dag een briefing{}", if settings.notify_briefing { " en meldt die" } else { "" }));
    delen.push(
        "voor ander terugkerend voorbereidend werk maakt de gebruiker een automatisering, bijvoorbeeld 'maak elke maandag om 9 uur \
een concept-nieuwsbrief' of 'zet elke ochtend een overzicht van open offertes klaar'; bij die automatisering kan hij kiezen 'Als mail klaarzetten bij \
Goedkeuringen' (vaste ontvanger, Gmail of Outlook), dan staat het resultaat als mailconcept onder 'Concepten van routines'"
            .to_string(),
    );
    format!(
        "  • Concepten klaarzetten als routine (nooit versturen of betalen zonder goedkeuring): {}. Zeg dus niet dat routines alleen \
prijs en voorraad kunnen; die winkelroutines zijn iets anders (wijzigen zonder kaart, binnen grenzen). Elk mailconcept dat op \
goedkeuring wacht, kijkt ARNET eerst zelf na met vaste regels (aanhef, afsluiting, genoemde bijlage, factuurbedrag, -ontvanger en \
of de factuur al betaald is, dubbele mail); wat opvalt staat op de kaart onder 'Vaste controle door ARNET'. Dat blokkeert niets.",
        delen.join("; ")
    )
}

pub(crate) fn brein_feit(
    conn: &Connection, settings: &Settings, edition: &crate::edition::Edition, agent_id: &str, sessie: Option<&agentconfig::ModelChoice>,
) -> String {
    let telling = crate::geheugen::overzicht(conn).unwrap_or_default();
    // B551: verlopen herinneringen (einddatum voorbij) zijn goedgekeurd, maar worden niet meer gebruikt: niet als actief tellen.
    let verlopen = crate::geheugen::aantal_verlopen(conn).unwrap_or(0);
    let goed: i64 = telling.iter().map(|t| t.goedgekeurd).sum::<i64>() - verlopen;
    let verlopen_zin = if verlopen > 0 { format!(" in gebruik (plus {verlopen} verlopen: einddatum voorbij, die krijg je niet meer mee)") } else { String::new() };
    let wacht: i64 = telling.iter().map(|t| t.voorstellen).sum();
    // Fase C (ronde 3): ARIA weet het ook als voorstellen bijna vervallen (zelfde regel als in de briefing).
    let bijna = match crate::geheugen::bijna_vervallen(conn).unwrap_or(0) {
        0 => String::new(),
        n => format!(" (waarvan {n} binnen {} dagen vervallen: noem dat en zeg 'loop de geheugenvoorstellen door')", crate::geheugen::SEINTJE_DAGEN),
    };
    let wacht = if wacht > 0 { format!(", en {wacht} voorstel(len) wachten op goedkeuring{bijna}") } else { String::new() };
    let winkel = edition.pages.contains(&"webshop");
    // B348: factuur betaald, offerte geaccepteerd, nieuwe klant: per stuk aan of uit, met wie het werk krijgt.
    let zakelijk = match crate::gebeurtenissen::kind_configs(conn) {
        Ok(l) => {
            let delen: Vec<String> = l
                .iter()
                .map(|c| match (c.enabled, c.agent.is_empty()) {
                    (_, true) => format!("{}: niet in deze editie", c.name),
                    (true, false) => format!(
                        "{}: aan (zet een opdracht klaar voor {}, hooguit {} per dag)",
                        c.name,
                        agents::get(conn, &c.agent).map(|a| a.name).unwrap_or_else(|_| c.agent.clone()),
                        c.max_per_day
                    ),
                    (false, false) => format!("{}: uit", c.name),
                })
                .collect();
            format!(" Verder: {}. Aan te zetten bij Automatiseringen → Vanzelf na een gebeurtenis; de specialist schrijft dan een \
mailtekst (bijv. een bedankmail) die de gebruiker bij Taken leest. Met de knop \"Als mail klaarzetten\" komt die als mail \
via Gmail of Outlook bij Goedkeuringen; pas na goedkeuring gaat hij weg, ARNET verstuurt niets vanzelf. Alleen wat na het \
aanzetten gebeurt telt.", delen.join("; "))
        }
        Err(_) => " Andere gebeurtenissen: stand onbekend (niet te lezen).".to_string(),
    };
    let gebeurtenis = if winkel {
        let voorraad = match crate::gebeurtenissen::config(conn) {
            Ok(c) if c.enabled => format!("staat aan (hooguit {} per dag)", c.max_per_day),
            Ok(_) => "staat uit".to_string(),
            Err(_) => "onbekend (niet te lezen)".to_string(),
        };
        format!(
            "  • Vanzelf na een gebeurtenis: bij lage voorraad het team inzetten {voorraad}; aan te zetten bij Webshop → Vanzelf bij lage \
voorraad. {zakelijk}"
        )
    } else {
        format!("  • Vanzelf na een gebeurtenis:{zakelijk}")
    };
    // Het model zoals de kern het echt kiest (B345-review): het sessiemodel, anders dat van de agent, anders de instellingen.
    let cfg = agentconfig::get(conn, agent_id).ok().map(|c| c.config.model);
    let gekozen = sessie.cloned().or_else(|| cfg.as_ref().map(|m| m.primary.clone()));
    let (aanbieder, model) = match &gekozen {
        Some(c) => {
            let (p, m) = agentconfig::resolve(settings, c);
            (p.to_string(), m.trim().to_string())
        }
        None => (settings.ai_provider.clone(), settings.ai_model.trim().to_string()),
    };
    let wisselen = if (aanbieder.as_str(), model.as_str()) == ("ollama", "auto") {
        "ARNET kiest per vraag zelf een klein, middel of groot lokaal model."
    } else {
        "Er wordt niet per vraag van model gewisseld; dat doet ARNET alleen met lokale modellen (Ollama, model 'auto')."
    };
    let reserve = if sessie.is_none() && cfg.as_ref().is_some_and(|m| m.fallback.is_some() || m.local_first.is_some()) {
        " Er is ook een reservemodel of 'lokaal eerst' ingesteld, dus een antwoord kan van een ander model komen."
    } else {
        ""
    };
    let model_regel = format!(
        "  • Model: je draait nu op {} ({}). {wisselen}{reserve} Elke agent kan een eigen model krijgen (Agents → Instellingen → Intelligentie).",
        if aanbieder.is_empty() { "de standaard-aanbieder" } else { aanbieder.as_str() },
        if model.is_empty() { "het standaardmodel" } else { model.as_str() },
    );
    let zelf = if winkel {
        "  • Zelf doen binnen grenzen: met een routineregel mag een agent prijs of voorraad aanpassen zonder te vragen, binnen de \
grenzen die de gebruiker instelt (Webshop → Routinewerk: prijs ±1–50%, voorraad ±1–1000 stuks, hooguit 1–200 per dag, met \
pauzeknop). Geld, sleutels en verwijderen nooit als routine: die gaan altijd via Goedkeuringen."
    } else {
        "  • Zelf doen binnen grenzen: geld, sleutels, verwijderen en iets naar buiten versturen gaan altijd via Goedkeuringen."
    };
    let uren = if edition.pages.contains(&"hours") {
        "uren per klant en project bijhouden (timer of met de hand) en niet-gefactureerde uren omzetten in een conceptfactuur, op de pagina Uren.".to_string()
    } else {
        let wel: Vec<&str> = crate::edition::CHOICES.iter().filter(|(id, _)| crate::edition::by_id(id).pages.contains(&"hours")).map(|(_, n)| *n).collect();
        format!("niet in deze editie (wel in: {}).", wel.join(", "))
    };
    [
        "- Hoe ARNET Brain werkt, de kern waarop jij draait (stand nu). Beschrijf jezelf hiermee, niet met aannames:".to_string(),
        format!(
            "  • Geheugen over gesprekken heen: {goed} goedgekeurde herinnering(en){verlopen_zin}{wacht}. Passende herinneringen krijg je vanzelf mee \
onder 'Bekende kennis'. Zegt de gebruiker 'onthoud dat …', dan bewaart ARNET het meteen voor alle gesprekken; inzien, wijzigen \
en wissen bij Agents → Instellingen → Geheugen. Voorstellen die op goedkeuring wachten loopt de gebruiker ook in dit gesprek door met 'loop de geheugenvoorstellen door'; wat langer dan 30 dagen wacht vervalt. Een herinnering kan een einddatum hebben ('onthoud tot 31 december dat …', of het veld Geldig tot bij Geheugen); na die dag krijg je haar niet meer mee en staat ze bij Geheugen als verlopen, waar de gebruiker haar kan verlengen of wissen. Zegt de gebruiker na een antwoord 'dat was fout: …' of 'dat was goed', dan wordt dat een testgeval in Evaluaties. Met 'hoe scoren mijn agents?' toont ARNET het team-evaluatieoverzicht en eventuele achteruitgangen; bij Agents → Instellingen → Evaluaties kun je ook twee modellen eerlijk vergelijken op dezelfde testgevallen. Met 'controleer mijn koppelingen' test ARNET elke koppeling alleen lezend. Ook kun je zelf terugkijken en zoeken in eerdere gesprekken en uitkomsten met 'zoek in eerdere gesprekken naar …' of via de handeling eerdere_gesprekken_zoeken (alleen lezen, zonder sleutels). Zeg dus niet dat je alleen dit gesprek onthoudt."
        ),
        // ARIA leert van afwijzen (ronde 3, optie A).
        "  • Leren van wat de gebruiker doet: wijst de gebruiker een goedkeuring af, dan kan hij met één tik een reden kiezen (toon te streng, te lang, te kort, klopt niet, niet nu, of anders met een korte toelichting; overslaan mag). Alleen de vaste redenen toon te streng, te lang, te kort en klopt niet tellen: wijst hij binnen 30 dagen 3 keer met dezelfde van die redenen af bij hetzelfde soort werk van één agent, dan maakt ARNET één geheugenvoorstel voor die agent, met de dagen en nummers van de afgewezen goedkeuringen als bron. Dat voorstel wordt bewaard, maar pas gebruikt nadat de gebruiker het goedkeurt bij Geheugen; een gewist voorstel komt niet terug. 'Niet nu', 'anders' en voorbeelden uit de demo-modus tellen niet mee. Je leert dus van afwijsredenen, niet van alles wat de gebruiker doet."
            .to_string(),
        // ARIA kijkt concepten na (ronde 3, optie B).
        "  • Eigen werk nakijken: zet de gebruiker 'ARIA kijkt concepten na' aan (Goedkeuringen, standaard uit), dan kijkt ARNET drie soorten nieuwe tekstconcepten bij Goedkeuringen één keer na: mail, Facebook- of Instagram-bericht en antwoord aan een klant. Andere concepten (bijv. Notion-pagina's, webhooks, YouTube-teksten, offertes, facturen en factuurherinneringen) worden niet nagekeken, net als uitgaven. Dat gebeurt zodra het concept klaarstaat, met de goedgekeurde herinneringen en winkelregels van die agent; de gebruiker kan intussen al beslissen. Het kost één AI-vraag per concept, met een daglimiet (standaard 20). Op de kaart staat 'ARIA kijkt dit na…' en daarna hooguit 3 punten met de voorkeur of regel erbij, soms met een verbeterde versie. 'Verbeterde versie gebruiken' vervangt alleen het concept (terugzetten kan); goedkeuren en versturen blijft de gebruiker. Bij de noodstop blijft het concept wachten en wordt het daarna nagekeken. Bij de daglimiet, 'alleen gratis AI' zonder lokaal model of een fout staat er 'niet nagekeken' met de reden, nooit 'in orde'. Een verbeterde versie laat ARNET weg bij nieuwe of verplaatste getallen (ook uitgeschreven), bedragen, procenten, links, e-mailadressen, dagen of maanden, beloftes of een weggevallen 'niet/geen/nooit'. Andere nieuwe feiten in gewone woorden vangt die controle niet af: de gebruiker leest altijd zelf mee."
            .to_string(),
        "  • Na een goedgekeurde wijziging in een winkel (prijs, voorraad, publiceren, nieuw product bij Shopify, WooCommerce, bol.com of Amazon) leest ARNET de nieuwe waarde meteen terug. Klopt die niet of lukt teruglezen niet, dan heet de actie 'onzeker', nooit 'gedaan'. Mislukte en onzekere acties komen als melding en worden nooit vanzelf opnieuw geprobeerd (een tweede poging kan dubbel versturen). 'Hoe staan mijn acties?' toont de echte stand van goedkeuringen en uitgevoerde acties. \
Een lijst handelingen die alleen lezen mag 8 stappen hebben; zit er iets bij dat iets opent, dan hooguit 4."
            .to_string(),
        // B404
        "  • Jij kunt zelf documenten uit de bekende mappen en openbare webpagina's lezen en daarna verder denken met de tekst. Je kunt ook een opdracht in de terminal van de computer voorstellen (PowerShell op Windows): de gebruiker ziet de exacte opdracht en klikt zelf op Uitvoeren, daarna krijg je de uitvoer terug. Bij de noodstop of zonder het recht 'beheren' draait er niets."
            .to_string(),
        klaarzetten_feit(settings, edition),
        gebeurtenis,
        model_regel,
        zelf.to_string(),
        format!("  • Urenregistratie: {uren}"),
    ]
    .join("\n")
}

