
use crate::agentconfig;
use crate::ai::Endpoints;
use crate::approvals::{self, Request as ApprovalRequest, ACTIE};
use crate::db::err;
use crate::opdracht::{self, Plan};
use crate::store::{append_log, emergency_active, now, Paths, Settings};
use crate::{agents, engineering, growth, klantenservice, relaties, tasks, teambord};
use rusqlite::{params, Connection, OptionalExtension, Row};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

pub const QUEUED: &str = "QUEUED";
pub const RUNNING: &str = "RUNNING";
pub const BLOCKED: &str = "BLOCKED";
pub const VERIFYING: &str = "VERIFYING";
pub const FAILED: &str = "FAILED";
pub const COMPLETED: &str = "COMPLETED";
pub const APPROVAL_REQUIRED: &str = "APPROVAL_REQUIRED";
pub const CANCELLED: &str = "CANCELLED";

/// AI-stappen per ronde, per werkstroom in totaal, en hoeveel werkstromen per ronde.
pub const STEPS_PER_RUN: i64 = 6;
pub const MAX_STEPS: i64 = 30;
/// B515: met de goedkeuring voor de hele opdracht mag werk op de computer (een website doorlopen zoals een mens) meer
/// stappen zetten: elke blik en elke korte reeks klikken telt als een stap.
pub const MAX_STEPS_OPDRACHT: i64 = 120;
pub const ITEMS_PER_ROUND: usize = 2;
/// Hoe diep delegeren mag gaan, en hoeveel deeltaken één werkstroom mag maken.
pub const MAX_DEPTH: i64 = 3;
pub const MAX_CHILDREN: i64 = 5;
const WAITING: &str = "wacht op ";
/// Slechts één extra poging, na een korte afkoelperiode, voor lokale Ollama-fouten.
const LOCAL_RECOVERY_DELAY_MINUTES: i64 = 5;
const LOCAL_RECOVERY_STEP: &str = "auto_herstel";

/// Geregistreerd gereedschap: alleen dit kan een agent gebruiken.
pub struct Tool {
    pub id: &'static str,
    /// Gereedschap in de agentinstellingen (rechten).
    pub category: &'static str,
    /// Handeling (rechten en autonomie).
    pub op: &'static str,
    pub description: &'static str,
    /// Invoer als voorbeeld-JSON voor de AI.
    pub input: &'static str,
}

// --- B230 (Harness 2.0): vaste statusovergangen en een profiel per gereedschap ---

/// Welke statusovergangen een werkstroom mag maken. Klaar of geannuleerd is definitief, en COMPLETED kan
/// alleen na VERIFYING: "klaar" zonder controle bestaat niet. Dezelfde status opnieuw zetten (andere
/// toelichting) mag zolang het werk nog loopt.
pub fn transition_allowed(from: &str, to: &str) -> bool {
    if from == to {
        return !matches!(from, COMPLETED | CANCELLED);
    }
    match from {
        QUEUED => matches!(to, RUNNING | BLOCKED | APPROVAL_REQUIRED | FAILED | CANCELLED),
        RUNNING => matches!(to, QUEUED | BLOCKED | APPROVAL_REQUIRED | VERIFYING | FAILED | CANCELLED),
        VERIFYING => matches!(to, COMPLETED | QUEUED | BLOCKED | FAILED | CANCELLED),
        BLOCKED => matches!(to, QUEUED | RUNNING | FAILED | CANCELLED),
        APPROVAL_REQUIRED => matches!(to, QUEUED | BLOCKED | FAILED | CANCELLED),
        FAILED => matches!(to, QUEUED | CANCELLED),
        _ => false,
    }
}

/// Wat ARNET van een gereedschap weet: risico, kosten, of het iets buiten ARNET verandert en hoe het
/// resultaat wordt nagekeken. Afgeleid van de handeling, met vaste uitzonderingen per gereedschap.
#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct ToolProfile {
    pub id: &'static str,
    pub category: &'static str,
    pub op: &'static str,
    /// laag (alleen lezen), midden (binnen ARNET of de eigen computer), hoog (verandert iets buiten ARNET)
    pub risk: &'static str,
    /// gratis, of "mogelijk betaald" (een AI- of dienstaanroep die geld kan kosten)
    pub cost: &'static str,
    /// Verandert iets bij een externe dienst (winkel, webhook, GitHub): nooit twee keer uitvoeren.
    pub external_write: bool,
    /// Hoe de uitkomst wordt nagekeken.
    pub verification: &'static str,
}

const EXTERNAL_WRITES: [&str; 8] =
    ["winkel.prijs", "winkel.voorraad", "winkel.publiceren", "shopify.product_concept", "apps.webhook", "connector.gebruiken", "git.pushen", "github.pr_maken"];

pub fn profile(t: &Tool) -> ToolProfile {
    let external_write = EXTERNAL_WRITES.contains(&t.id);
    let risk = if external_write {
        "hoog"
    } else if t.op == "lezen" {
        "laag"
    } else {
        "midden"
    };
    let cost = if matches!(t.id, "web.zoeken" | "connector.gebruiken" | "connector.lezen") { "mogelijk betaald" } else { "gratis" };
    let verification = match t.id {
        "winkel.prijs" | "winkel.voorraad" | "winkel.publiceren" => "Na de wijziging opnieuw ophalen uit Shopify, bol.com of WooCommerce en vergelijken",
        "kopie.schrijven" | "kopie.vervangen" => "Verschil van de werkkopie (kopie.verschil) en de tests (kopie.testen)",
        "arnet.wijzigen" => "Automatische back-up vóór schrijven, exacte diff en schijfcontrole",
        "arnet.terugzetten" => "Hersteld bestand vergeleken met de opgeslagen back-up",
        "bestand.aanmaken" => "Bestand en grootte na schrijven gecontroleerd op schijf",
        "project.testen" | "kopie.testen" | "arnet.testen" | "vaardigheid.testen" => "De testuitslag zelf (geslaagd of mislukt, met uitvoer)",
        "computer.opdracht" => "De uitslag van het programma zelf (geslaagd of mislukt met code, en de uitvoer)",
        "computer.installeren" => "Versie en controlegetal vlak voor het installeren vergeleken met de goedkeuring; daarna teruggezocht in winget",
        "computer.sleutel_opslaan" => "Vorm van de waarde gecontroleerd (geen spaties of regels); bij Shopify de koppeling getest. Of het de juiste sleutel is, blijkt pas bij gebruik",
        "computer.kijken" => "Vóór en na het beeld: staat het juiste venster voor. Wat het model in het beeld zegt te zien is niet gecontroleerd",
        "computer.bedienen" => "Vóór elke stap: staat het juiste venster voor; na afloop: is het scherm veranderd (geen bewijs dat het resultaat klopt)",
        "computer.openen" => "Draait het programma en staat het vooraan (alleen \"vooraan\" als het systeem dat bevestigt)",
        "computer.website" => "Het adres is gecontroleerd en doorgegeven aan de browser; of de pagina laadt, controleert computer.kijken",
        "kopie.toepassen" => "Nieuwe branch en commit in het project",
        "computer.maken" | "computer.schrijven" | "computer.map" | "computer.verplaatsen" | "computer.kopieren" | "computer.verwijderen" => "Meteen na de wijziging van schijf teruggelezen en vergeleken (inhoud, grootte of aanwezigheid)",
        "git.pushen" => "Branch op origin na het pushen",
        "team.bord_schrijven" => "Versienummer van de notitie (geen bewijs dat het werk af is)",
        "rekenen.zakelijk" => "Exacte formuleberekening in vaste Rust-code (0% rekenfout; controleer alleen of de ingevoerde cijfers uit de opdracht kloppen)",
        _ if t.op == "lezen" => "De gelezen uitkomst is het resultaat; de eindcontrole toetst die aan de criteria",
        _ => "Eindcontrole van de werkstroom tegen de criteria en de echte uitkomsten",
    };
    ToolProfile { id: t.id, category: t.category, op: t.op, risk, cost, external_write, verification }
}

pub fn tool_profiles() -> Vec<ToolProfile> {
    TOOLS.iter().map(profile).collect()
}

pub const TOOLS: [Tool; 108] = [
    Tool {
        id: "financien.cashflow",
        category: "administratie",
        op: "lezen",
        description: "Cashflow-radar lezen: vrij besteedbaar saldo, BTW-spaarpot, open facturen & inkoop, vaste lasten, runway en 30/60/90-dagen prognose",
        input: r#"{"dagen": 60}"#,
    },
    Tool {
        id: "regels.overzicht",
        category: "administratie",
        op: "lezen",
        description: "Actieve Als-Dan bedrijfsregels (event-triggers) bekijken die meldingen, taken of goedkeuringen aanmaken",
        input: "{}",
    },
    Tool {
        id: "klanten.rfm",
        category: "administratie",
        op: "lezen",
        description: "Klant-RFM & Win-Back radar lezen: VIP-klanten, herhaalaankopen, concentratierisico en klanten die dreigen weg te vallen",
        input: "{}",
    },
    Tool {
        id: "markt.concurrenten",
        category: "administratie",
        op: "lezen",
        description: "Concurrentie- & Prijsbewaker lezen: gevolgde concurrent-pagina's, laatste prijzen, voorraadstatus en prijsverschil met onze eigen prijs",
        input: "{}",
    },
    Tool {
        id: "facturen.herinneringen",
        category: "administratie",
        op: "lezen",
        description: "Betalingsherinneringen-keten lezen: vervallen onbetaalde facturen (7/14/21+ dagen) en welke herinneringstrede aan de beurt is",
        input: "{}",
    },
    Tool {
        id: "ceo.scorecard",
        category: "administratie",
        op: "lezen",
        description: "Wekelijkse CEO-Scorecard en Bedrijfsgezondheidsscore (0-100) lezen op 5 pijlers met Top 3 acties voor deze week",
        input: "{}",
    },
    Tool {
        id: "facturen.retainers",
        category: "administratie",
        op: "lezen",
        description: "Terugkerende facturen (abonnementen/retainers) bekijken: maandelijks verwachte vaste omzet (MRR) en eerstvolgende conceptfacturen",
        input: "{}",
    },
    Tool {
        id: "computer.software_zoeken",
        category: "bestanden",
        op: "lezen",
        description: "Een programma of hulpmiddel zoeken in winget, de programmabron van Microsoft; geeft namen en id's (alleen Windows; er wordt niets gedownload)",
        input: r#"{"zoek": "ffmpeg"}"#,
    },
    Tool {
        id: "computer.installeren",
        category: "bestanden",
        op: "uitvoeren",
        description: "Ontbrekende programma's downloaden, installeren en koppelen via winget (alleen Windows; altijd met goedkeuring van de hele lijst; hooguit 5 tegelijk; vraag alles in één keer aan, als eerste stap)",
        input: r#"{"programmas": [{"id": "Gyan.FFmpeg", "waarom": "waarvoor deze opdracht het nodig heeft", "kosten": "gratis, of wat het kost"}]}"#,
    },
    Tool {
        id: "computer.sleutel_opslaan",
        category: "bestanden",
        op: "uitvoeren",
        description: "Een sleutel of id die je net op een website met de kopieerknop hebt gekopieerd, door ARNET zelf van het klembord laten opslaan (altijd met goedkeuring; jij krijgt de waarde nooit te zien; velden: shopify_shop, shopify_client_id, shopify_client_secret, shopify_access_token, bol_client_id, bol_client_secret, woo_url, woo_consumer_key, woo_consumer_secret, amazon_client_id, amazon_client_secret, amazon_refresh_token, amazon_seller_id)",
        input: r#"{"veld": "bol_client_secret"}"#,
    },
    Tool {
        id: "computer.kijken",
        category: "bestanden",
        op: "lezen",
        description: "Eén beeld van het venster van een toegestaan programma voorleggen aan je AI-model met een vraag (altijd met goedkeuring; het beeld kan naar een online AI-dienst gaan; nooit ARNET zelf of een wachtwoordvenster)",
        input: r#"{"programma": "id uit de lijst van toegestane programma's", "vraag": "wat je over het venster wilt weten, bijvoorbeeld waar een knop staat"}"#,
    },
    Tool {
        id: "computer.bedienen",
        category: "bestanden",
        op: "uitvoeren",
        description: "Een toegestaan programma bedienen met muis en toetsenbord (met goedkeuring, één keer per opdracht; standaard uit; nooit ARNET zelf of een wachtwoordvenster). Een reeks die betaalt, bestelt of voorwaarden of een abonnement accepteert, krijgt \"akkoord\" erbij: die vraagt de gebruiker apart. Inloggen (B545): geef \"inlog\" (naam van een opgeslagen login) en typ precies \"{gebruikersnaam}\", \"{wachtwoord}\" of \"{code}\"; ARNET typt de echte waarde zelf",
        input: r#"{"programma": "id uit de lijst van toegestane programma's", "stappen": [{"soort": "klik", "x": 120, "y": 80}, {"soort": "typ", "tekst": "hallo"}, {"soort": "toets", "combinatie": "ctrl+s"}], "inlog": "alleen bij inloggen: de naam van een opgeslagen login", "akkoord": "alleen bij betalen, bestellen of akkoord gaan: {"soort": "bestellen|betalen|voorwaarden|abonnement", "wat": "wat precies", "bedrag": "€ 12,95 of gratis"}"}"#,
    },
    Tool {
        id: "computer.openen",
        category: "bestanden",
        op: "uitvoeren",
        description: "Een toegestaan programma starten, of naar voren halen als het al draait, zodat je het daarna kunt bekijken of bedienen (altijd met goedkeuring; standaard uit)",
        input: r#"{"programma": "id uit de lijst van toegestane programma's"}"#,
    },
    Tool {
        id: "computer.website",
        category: "bestanden",
        op: "uitvoeren",
        description: "Een openbaar webadres openen in een toegestane browser, om de pagina daarna te bekijken of te bedienen (altijd met goedkeuring; alleen http(s), geen lokale adressen; inlog- en betaalvensters worden nooit bediend)",
        input: r#"{"programma": "id van een toegestane browser", "adres": "https://voorbeeld.nl/pagina"}"#,
    },
    Tool {
        id: "computer.toegang",
        category: "bestanden",
        op: "lezen",
        description: "De gebruiker om toegang vragen tot een map op deze computer (altijd met goedkeuring in het gesprek; gebruik dit als een map nog niet is vrijgegeven of alleen-lezen is)",
        input: r#"{"map": "/volledig/pad/naar/map", "wijzigen": false}"#,
    },
    Tool {
        id: "computer.opdracht",
        category: "bestanden",
        op: "uitvoeren",
        description: "Een toegestaan programma draaien in een vrijgegeven map (altijd met goedkeuring; alleen git, npm, node, python of cargo in vaste vorm, zonder netwerk; geen vrije opdrachten)",
        input: r#"{"map": "/volledig/pad/naar/project", "programma": "git", "argumenten": ["status"]}"#,
    },
    Tool {
        id: "computer.mappen",
        category: "bestanden",
        op: "lezen",
        description: "Welke mappen op deze computer de gebruiker heeft vrijgegeven, en of je er mag schrijven",
        input: "{}",
    },
    Tool {
        id: "computer.lijst",
        category: "bestanden",
        op: "lezen",
        description: "Wat er in een map staat (alleen binnen een vrijgegeven map; volledig pad)",
        input: r#"{"pad": "/volledig/pad/naar/map"}"#,
    },
    Tool {
        id: "computer.lezen",
        category: "bestanden",
        op: "lezen",
        description: "Een bestand lezen in een vrijgegeven map, in stukken: tekst, en de tekst uit PDF, Word (.docx) en Excel (.xlsx); geen sleutelbestanden",
        input: r#"{"pad": "/volledig/pad/bestand.txt", "vanaf": 1, "regels": 200}"#,
    },
    Tool {
        id: "computer.zoeken",
        category: "bestanden",
        op: "lezen",
        description: "Zoeken op bestandsnaam en in tekst, onder een vrijgegeven map",
        input: r#"{"pad": "/volledig/pad/naar/map", "tekst": "zoekwoord"}"#,
    },
    Tool {
        id: "computer.info",
        category: "bestanden",
        op: "lezen",
        description: "Eigenschappen van een bestand of map (soort, grootte, laatst gewijzigd)",
        input: r#"{"pad": "/volledig/pad"}"#,
    },
    Tool {
        id: "computer.maken",
        category: "bestanden",
        op: "schrijven",
        description: "Een nieuw tekstbestand maken op de computer (altijd met goedkeuring; weigert als het al bestaat; terug te draaien door het te verwijderen)",
        input: r#"{"pad": "/volledig/pad/nieuw.txt", "inhoud": "tekst"}"#,
    },
    Tool {
        id: "computer.schrijven",
        category: "bestanden",
        op: "schrijven",
        description: "De inhoud van een bestaand bestand vervangen (altijd met goedkeuring; eerst een reservekopie van de oude versie)",
        input: r#"{"pad": "/volledig/pad/bestand.txt", "inhoud": "de volledige nieuwe tekst"}"#,
    },
    Tool {
        id: "computer.map",
        category: "bestanden",
        op: "schrijven",
        description: "Een nieuwe map maken op de computer (altijd met goedkeuring; terug te draaien door de lege map te verwijderen)",
        input: r#"{"pad": "/volledig/pad/nieuwe-map"}"#,
    },
    Tool {
        id: "computer.verplaatsen",
        category: "bestanden",
        op: "schrijven",
        description: "Een bestand of map verplaatsen of hernoemen (altijd met goedkeuring; het doel mag nog niet bestaan; terug te draaien door terug te verplaatsen)",
        input: r#"{"van": "/volledig/pad/oud.txt", "naar": "/volledig/pad/nieuw.txt"}"#,
    },
    Tool {
        id: "computer.kopieren",
        category: "bestanden",
        op: "schrijven",
        description: "Eén bestand kopiëren (altijd met goedkeuring; het doel mag nog niet bestaan)",
        input: r#"{"van": "/volledig/pad/bron.txt", "naar": "/volledig/pad/kopie.txt"}"#,
    },
    Tool {
        id: "computer.verwijderen",
        category: "bestanden",
        op: "schrijven",
        description: "Een bestand of lege map verwijderen (altijd met goedkeuring; een bestand wordt niet gewist maar bewaard bij de reservekopieën van ARNET)",
        input: r#"{"pad": "/volledig/pad/bestand.txt"}"#,
    },
    Tool {
        id: "gegevens.vraag",
        category: "administratie",
        op: "lezen",
        description: "Eigen gegevens opvragen: verkoop (vandaag/week/maand), facturen, goedkeuringen, taken of het logboek van vandaag",
        input: r#"{"onderwerp": "verkoop|facturen|goedkeuringen|taken|logboek", "periode": "vandaag|week|maand"}"#,
    },
    Tool {
        id: "rekenen.zakelijk",
        category: "rekenen",
        op: "lezen",
        description: "Exact zakelijk rekenen in vaste code (0% rekenfout, gratis, lokaal): marge, roas, btw, bundel, herbestelpunt, buffer en korting. Gebruik dit altijd in plaats van hoofdrekenen",
        input: r#"{"soort": "marge|roas|btw|bundel|herbestelpunt|buffer|korting", "marge/roas": "{verkoopprijs, btw_pct?, prijs_incl_btw?, inkoop?, verzendkosten?, directe_kosten?, betaalkosten_pct?}", "btw": "{bedrag, btw_pct, richting: incl_naar_excl|excl_naar_incl}", "bundel": "{prijzen: [...], inkoopprijzen: [...], korting_pct?}", "herbestelpunt": "{verkoop_per_dag, levertijd_dagen, veiligheidsvoorraad?, huidige_voorraad?}", "buffer": "{saldo, vaste_lasten_per_maand, eenmalige_uitgave?, verwachte_inkomsten?}", "korting": "{bedrag, korting_pct, btw_pct?, inkoop?}"}"#,
    },
    Tool {
        id: "agents.lijst",
        category: "agents",
        op: "lezen",
        description: "Welke agents er zijn en wat ze doen",
        input: "{}",
    },
    Tool {
        id: "web.lezen",
        category: "web",
        op: "lezen",
        description: "Een openbare webpagina lezen (alleen http/https, geen adressen in het eigen netwerk)",
        input: r#"{"url": "https://..."}"#,
    },
    Tool {
        id: "administratie.factuur_concept",
        category: "administratie",
        op: "schrijven",
        description: "Een conceptfactuur maken voor een klant uit Relaties (prijzen moeten in de opdracht staan; wordt niet verstuurd)",
        input: r#"{"klant": "naam", "regels": [{"omschrijving": "...", "aantal": 1, "prijs": "75", "btw": "hoog"}]}"#,
    },
    Tool {
        id: "groei.plan",
        category: "winkel",
        op: "schrijven",
        description: "Een groeiplan zonder budget maken voor een product uit Groei (er wordt niets geplaatst)",
        input: r#"{"product": "naam"}"#,
    },
    Tool {
        id: "berichten.klantmail_concept",
        category: "berichten",
        op: "schrijven",
        description: "Een antwoord-concept schrijven op een open klantmail (wordt niet verstuurd)",
        input: r#"{"bericht": 12, "instructie": "wat erin moet staan"}"#,
    },
    // App-koppelingen (B71): lezen mag, naar buiten gaat alleen via een voorstel met goedkeuring.
    Tool {
        id: "apps.agenda",
        category: "apps",
        op: "lezen",
        description: "Afspraken uit de gekoppelde Google- of Outlook-agenda lezen",
        input: r#"{"dagen": 7}"#,
    },
    Tool {
        id: "apps.mail",
        category: "apps",
        op: "lezen",
        description: "Ongelezen mail uit de gekoppelde Gmail of Outlook lezen (afzender, onderwerp, begin)",
        input: "{}",
    },
    Tool {
        id: "apps.webhook",
        category: "apps",
        op: "schrijven",
        description: "Een voorstel maken om gegevens naar een gekoppelde Zapier-, Make- of n8n-webhook te sturen (verstuurd pas na goedkeuring)",
        input: r#"{"webhook": 1, "bericht": "korte uitleg", "gegevens": {}}"#,
    },
    // B202: product als concept in Shopify (alleen na goedkeuring; niet zichtbaar voor klanten).
    Tool {
        id: "shopify.product_concept",
        category: "apps",
        op: "schrijven",
        description: "Een voorstel maken om een product als CONCEPT in de Shopify-winkel te zetten (pas na goedkeuring; klanten zien het niet tot de gebruiker het zelf publiceert)",
        input: r#"{"titel": "Zomershirt", "beschrijving": "korte productbeschrijving", "prijs": "19,95", "fotos": ["https://... of /volledig/pad/foto.jpg in een vrijgegeven map of de Studio-map"], "labels": ["zomer"]}"#,
    },
    // B204: bestaande producten aanpassen via de Business Action Orchestrator. Gecontroleerd vooraf en
    // achteraf; zonder routineregel van de gebruiker wacht het op goedkeuring.
    Tool {
        id: "winkel.prijs",
        category: "winkel",
        op: "schrijven",
        description: "De prijs van een product aanpassen in Shopify (standaard) of op bol.com (\"winkel\": \"bol\") of in WooCommerce (\"winkel\": \"woo\") of op Amazon (\"winkel\": \"amazon\"). Gaat zelf door als de gebruiker dit als routine heeft toegestaan, anders wacht het op goedkeuring. Product = naam, SKU of variant-ID (Shopify) of EAN/referentie/aanbiedings-ID (bol.com) of naam/SKU (WooCommerce)",
        input: r#"{"product": "HOES-1", "prijs": "26,95", "winkel": "shopify|bol|woo|amazon"}"#,
    },
    Tool {
        id: "winkel.voorraad",
        category: "winkel",
        op: "schrijven",
        description: "De voorraad van een product op een nieuw aantal zetten in Shopify (standaard) of op bol.com (\"winkel\": \"bol\") of in WooCommerce (\"winkel\": \"woo\") of op Amazon (\"winkel\": \"amazon\", eigen verzending). Routine binnen de grenzen van de gebruiker, anders goedkeuring",
        input: r#"{"product": "HOES-1", "aantal": 8, "winkel": "shopify|bol|woo|amazon"}"#,
    },
    Tool {
        id: "winkel.publiceren",
        category: "winkel",
        op: "schrijven",
        description: "Een product publiceren (zichtbaar voor klanten) of terugzetten naar concept, in Shopify (standaard) of WooCommerce (\"winkel\": \"woo\")",
        input: r#"{"product": "Bamboe telefoonhoes", "publiceren": true, "winkel": "shopify|woo"}"#,
    },
    // B322: bedrijfscontext per winkel (alleen lezen): verkoop, voorraad, acties, rechten en doelen.
    Tool {
        id: "winkel.overzicht",
        category: "winkel",
        op: "lezen",
        description: "Eén actueel overzicht per gekoppelde winkel (Shopify, bol.com, WooCommerce, Amazon): verkoop en best verkocht van 30 dagen, bijna op, winkelacties die wachten, rechten, en de doelen en afspraken van de gebruiker. Gebruik dit eerst als basis voor advies of een voorstel",
        input: r#"{}"#,
    },
    // B321: welke rechten ARNET per gekoppelde winkel heeft (alleen lezen).
    Tool {
        id: "winkel.rechten",
        category: "winkel",
        op: "lezen",
        description: "Welke rechten ARNET per gekoppelde winkel heeft (lezen, prijs, voorraad, publiceren): ja, nee of onbekend, en wat er ontbreekt. Gebruik dit vóór je een wijziging voorstelt. Ontbreekt een recht, stop dan NIET: zet het voorstel toch klaar. ARNET voert het pas uit als de gebruiker het goedkeurt én het recht er is (tot dan staat het op \"wacht op recht\"); noem in je uitkomst welk recht ontbreekt",
        input: r#"{}"#,
    },
    // B222: aanvulvoorstel bij lage voorraad (rekent alleen; ARNET bestelt nooit).
    Tool {
        id: "winkel.aanvullen",
        category: "winkel",
        op: "lezen",
        description: "Aanvulvoorstel: welke Shopify-producten binnenkort op raken en hoeveel je ongeveer moet bijbestellen (op basis van de verkoop van 30 dagen en de levertijd). Alleen advies; ARNET bestelt en betaalt niets",
        input: r#"{}"#,
    },
    Tool {
        id: "winkel.bestverkocht",
        category: "winkel",
        op: "lezen",
        description: "De best verkopende producten van de Shopify-winkel met aantal stuks en omzet (echte bestelregels; periode vandaag, week of maand). Gebruik dit vóór je een groei- of marketingplan maakt",
        input: r#"{"periode": "maand"}"#,
    },
    // Universal Software Connector (B165): MCP-tools die de gebruiker per tool heeft opengezet.
    Tool {
        id: "connector.lijst",
        category: "apps",
        op: "lezen",
        description: "Welke tools van gekoppelde software (MCP-connectors) je mag gebruiken, met hun invoer",
        input: "{}",
    },
    Tool {
        id: "connector.lezen",
        category: "apps",
        op: "lezen",
        description: "Een connector-tool gebruiken die de gebruiker als 'lezen' heeft opengezet",
        input: r#"{"server": "naam", "tool": "naam", "invoer": {}}"#,
    },
    Tool {
        id: "connector.gebruiken",
        category: "apps",
        op: "extern",
        description: "Een connector-tool gebruiken die iets kan veranderen (vraagt altijd goedkeuring)",
        input: r#"{"server": "naam", "tool": "naam", "invoer": {}}"#,
    },
    // Engineering-team (B64): projecten in ~/Projecten (zie engineering.rs).
    Tool {
        id: "project.lijst",
        category: "bestanden",
        op: "lezen",
        description: "Welke softwareprojecten er in de map Projecten staan",
        input: "{}",
    },
    Tool {
        id: "project.bestanden",
        category: "bestanden",
        op: "lezen",
        description: "De bestanden van een project (zonder sleutelbestanden, node_modules en dergelijke)",
        input: r#"{"project": "naam", "map": "optioneel, bijv. src"}"#,
    },
    Tool {
        id: "project.lezen",
        category: "bestanden",
        op: "lezen",
        description: "Eén tekstbestand uit een project lezen (max. 64 KB; geen sleutelbestanden)",
        input: r#"{"project": "naam", "pad": "src/main.rs"}"#,
    },
    Tool {
        id: "project.zoeken",
        category: "bestanden",
        op: "lezen",
        description: "Tekst zoeken in de bestanden van een project",
        input: r#"{"project": "naam", "tekst": "zoekwoord"}"#,
    },
    Tool {
        id: "project.voorstel",
        category: "bestanden",
        op: "schrijven",
        description: "Een voorstel (uitleg en codewijziging als diff) opslaan in .arnet/voorstellen van het project; de broncode zelf wordt niet gewijzigd",
        input: r#"{"project": "naam", "titel": "korte titel", "inhoud": "uitleg en diff"}"#,
    },
    Tool {
        id: "project.testen",
        category: "bestanden",
        op: "uitvoeren",
        description: "De eigen tests van een project draaien (vaste opdracht: cargo test, npm test, go test of pytest)",
        input: r#"{"project": "naam"}"#,
    },
    // GitHub-onderzoek (autonome ontwikkelaar, fase 1): openbare repositories, alleen lezen (github.rs).
    Tool {
        id: "github.zoeken",
        category: "web",
        op: "lezen",
        description: "Openbare GitHub-repositories zoeken (met sterren, licentie, laatste wijziging en of hij gearchiveerd is)",
        input: r#"{"tekst": "zoekwoorden", "taal": "optioneel, bijv. Rust"}"#,
    },
    Tool {
        id: "github.repo",
        category: "web",
        op: "lezen",
        description: "Gegevens van één openbare GitHub-repository: licentie, onderhoud, forks, open issues",
        input: r#"{"repo": "eigenaar/naam"}"#,
    },
    Tool {
        id: "github.bestanden",
        category: "web",
        op: "lezen",
        description: "De bestanden van een openbare GitHub-repository (zonder sleutelbestanden en node_modules)",
        input: r#"{"repo": "eigenaar/naam", "map": "optioneel, bijv. src"}"#,
    },
    Tool {
        id: "github.lezen",
        category: "web",
        op: "lezen",
        description: "Eén tekstbestand uit een openbare GitHub-repository lezen (max. 64 KB)",
        input: r#"{"repo": "eigenaar/naam", "pad": "src/lib.rs"}"#,
    },
    Tool {
        id: "github.commits",
        category: "web",
        op: "lezen",
        description: "De laatste commits van een openbare GitHub-repository (max. 20)",
        input: r#"{"repo": "eigenaar/naam", "aantal": 10}"#,
    },
    Tool {
        id: "github.issues",
        category: "web",
        op: "lezen",
        description: "Open issues en pull requests van een openbare GitHub-repository",
        input: r#"{"repo": "eigenaar/naam"}"#,
    },
    Tool {
        id: "github.vergelijken",
        category: "web",
        op: "lezen",
        description: "2 tot 5 openbare GitHub-repositories vergelijken op licentie, onderhoud en populariteit, met bron-URL's, een vaste voorkeursregel en wat NIET is nagegaan",
        input: r#"{"repos": ["eigenaar/naam", "eigenaar/naam"]}"#,
    },
    Tool {
        id: "github.downloaden",
        category: "bestanden",
        op: "schrijven",
        description: "Een openbare GitHub-repository downloaden naar een eigen map gh-... in Projecten (max. 50 MB, veilig uitgepakt, niets uitgevoerd); daarna lezen met project.*",
        input: r#"{"repo": "eigenaar/naam"}"#,
    },
    // Samenwerking (autonome ontwikkelaar, fase 7): vast ontwikkelplan voor wie mag delegeren.
    Tool {
        id: "agents.ontwikkelplan",
        category: "agents",
        op: "lezen",
        description: "Het vaste ontwikkelplan (onderzoek → bouwen in werkkopie → testen → beveiliging) met per stap de specialist, het criterium en een kant-en-klare delegatie",
        input: r#"{"opdracht": "wat er moet gebeuren", "project": "optioneel, map in Projecten"}"#,
    },
    // Gecontroleerde zelfuitbreiding (autonome ontwikkelaar, fase 6): vaardigheden (vaardigheden.rs).
    Tool {
        id: "vaardigheid.zoeken",
        category: "bestanden",
        op: "lezen",
        description: "Bestaat er al gereedschap of een vaardigheid voor wat je nodig hebt? Altijd eerst doen voordat je iets nieuws voorstelt",
        input: r#"{"wens": "wat je nodig hebt, in een paar woorden"}"#,
    },
    Tool {
        id: "vaardigheid.lijst",
        category: "bestanden",
        op: "lezen",
        description: "Alle vaardigheden met versie, status en testuitslag",
        input: r#"{}"#,
    },
    Tool {
        id: "vaardigheid.voorstellen",
        category: "bestanden",
        op: "schrijven",
        description: "Een nieuwe vaardigheid (of nieuwe versie) voorstellen: een reeks bestaand LEES-gereedschap met {{parameters}} en een testgeval",
        input: r#"{"naam": "repo_vergelijken", "omschrijving": "...", "parameters": ["onderwerp"], "stappen": [{"naam": "github.zoeken", "invoer": {"tekst": "{{onderwerp}}"}}], "test": {"parameters": {"onderwerp": "toml"}, "verwacht": "licentie"}}"#,
    },
    Tool {
        id: "vaardigheid.testen",
        category: "bestanden",
        op: "lezen",
        description: "Het testgeval van de nieuwste versie echt uitvoeren (met jouw rechten); uitslag wordt bewaard",
        input: r#"{"naam": "repo_vergelijken"}"#,
    },
    Tool {
        id: "vaardigheid.activeren",
        category: "bestanden",
        op: "uitvoeren",
        description: "Een geslaagd geteste versie activeren (zet andere versies uit; eerdere versie activeren = terugdraaien)",
        input: r#"{"naam": "repo_vergelijken", "versie": 1}"#,
    },
    Tool {
        id: "vaardigheid.uitzetten",
        category: "bestanden",
        op: "schrijven",
        description: "Een actieve vaardigheid uitzetten",
        input: r#"{"naam": "repo_vergelijken"}"#,
    },
    Tool {
        id: "vaardigheid.gebruiken",
        category: "bestanden",
        op: "lezen",
        description: "Een actieve vaardigheid gebruiken; elke stap wordt opnieuw gecontroleerd op jouw rechten",
        input: r#"{"naam": "repo_vergelijken", "parameters": {"onderwerp": "json"}}"#,
    },
    // Afhankelijkheden en licenties (B182): lokaal lezen, licenties opzoeken bij crates.io/npm/PyPI.
    Tool {
        id: "code.afhankelijkheden",
        category: "bestanden",
        op: "lezen",
        description: "Afhankelijkheden van een project (Cargo, npm, Python, Go) met versie en soort, lockbestanden en de licentie van het project zelf",
        input: r#"{"project": "naam", "kopie": false}"#,
    },
    Tool {
        id: "code.licenties",
        category: "web",
        op: "lezen",
        description: "Licenties van de afhankelijkheden opzoeken (crates.io, npm, PyPI; max. 25) met waarschuwing bij streng copyleft of onbekende licentie",
        input: r#"{"project": "naam", "kopie": false}"#,
    },
    // Computer- en appbediening voor ontwikkelaars (fase 8): alleen lezen (ontwikkeling.rs).
    Tool {
        id: "project.werkruimtes",
        category: "bestanden",
        op: "lezen",
        description: "Projectwerkruimtes: projecten met git-tak en wijzigingen, gedownloade projecten met licentie, werkkopieën en (met tools: true) de ontwikkeltools met versie",
        input: r#"{"tools": false}"#,
    },
    Tool {
        id: "app.fouten",
        category: "bestanden",
        op: "lezen",
        description: "Recente fouten in ARNET: mislukte stappen van agents en foutregels uit het actielogboek (ingekort, zonder sleutels)",
        input: "{}",
    },
    // Codekaart (autonome ontwikkelaar, fase 4): gericht zoeken in grote projecten (codekaart.rs).
    Tool {
        id: "code.zoeken",
        category: "bestanden",
        op: "lezen",
        description: "Waar staat de definitie van een functie, type of klasse (codekaart; Rust, TS/JS, Python, Go)",
        input: r#"{"project": "naam", "naam": "bereken", "kopie": false}"#,
    },
    Tool {
        id: "code.gebruik",
        category: "bestanden",
        op: "lezen",
        description: "Waar wordt een functie of type gebruikt, en binnen welke functie (woordzoektocht)",
        input: r#"{"project": "naam", "naam": "bereken", "kopie": false}"#,
    },
    Tool {
        id: "code.bestand",
        category: "bestanden",
        op: "lezen",
        description: "De definities van één bestand, waar het van afhangt en welke bestanden het gebruiken",
        input: r#"{"project": "naam", "pad": "src/lib.rs", "kopie": false}"#,
    },
    Tool {
        id: "code.overzicht",
        category: "bestanden",
        op: "lezen",
        description: "Overzicht van een project: talen, grootste bestanden en zelfde functienamen in meerdere bestanden (mogelijk dubbel werk)",
        input: r#"{"project": "naam", "kopie": false}"#,
    },
    // Codeerlus (autonome ontwikkelaar, fase 5): wijzigen alleen in een werkkopie (werkkopie.rs).
    Tool {
        id: "kopie.maken",
        category: "bestanden",
        op: "schrijven",
        description: "Een werkkopie van een project maken om in te wijzigen (het origineel blijft altijd ongewijzigd; één kopie per opdracht)",
        input: r#"{"project": "naam"}"#,
    },
    Tool {
        id: "kopie.lezen",
        category: "bestanden",
        op: "lezen",
        description: "Eén bestand uit de werkkopie lezen",
        input: r#"{"project": "naam", "pad": "src/lib.rs"}"#,
    },
    Tool {
        id: "kopie.zoeken",
        category: "bestanden",
        op: "lezen",
        description: "Tekst zoeken in de werkkopie",
        input: r#"{"project": "naam", "tekst": "zoekwoord"}"#,
    },
    Tool {
        id: "kopie.vervangen",
        category: "bestanden",
        op: "schrijven",
        description: "In de werkkopie precies één stuk tekst vervangen (neem genoeg regels mee zodat het uniek is)",
        input: r#"{"project": "naam", "pad": "src/lib.rs", "oud": "bestaande tekst", "nieuw": "nieuwe tekst"}"#,
    },
    Tool {
        id: "kopie.schrijven",
        category: "bestanden",
        op: "schrijven",
        description: "Een bestand in de werkkopie (over)schrijven of nieuw maken (max. 256 KB)",
        input: r#"{"project": "naam", "pad": "tests/nieuw.rs", "inhoud": "volledige inhoud"}"#,
    },
    Tool {
        id: "kopie.verschil",
        category: "bestanden",
        op: "lezen",
        description: "Wat er in de werkkopie anders is dan in het origineel (als diff)",
        input: r#"{"project": "naam"}"#,
    },
    Tool {
        id: "kopie.voorstel",
        category: "bestanden",
        op: "schrijven",
        description: "Het verschil van de werkkopie als voorstel opslaan in .arnet/voorstellen van het originele project (de code zelf blijft gelijk)",
        input: r#"{"project": "naam", "titel": "korte titel", "uitleg": "wat en waarom"}"#,
    },
    Tool {
        id: "kopie.toepassen",
        category: "bestanden",
        op: "uitvoeren",
        description: "Het verschil van de werkkopie (na goedkeuring) als nieuwe git-branch arnet/... met één commit in het echte project; werkmap en huidige branch blijven gelijk, nooit pushen",
        input: r#"{"project": "naam", "titel": "korte commit-titel"}"#,
    },
    // Git en GitHub schrijven (B181): alleen arnet/-branches, nooit samenvoegen of forceren (gitwerk.rs).
    Tool {
        id: "git.conflicten",
        category: "bestanden",
        op: "lezen",
        description: "Controleren of een arnet/-branch zonder conflicten in een andere branch kan (alleen lezen, niets samengevoegd)",
        input: r#"{"project": "naam", "branch": "arnet/12-titel", "doel": "optioneel, bijv. main"}"#,
    },
    Tool {
        id: "git.pushen",
        category: "bestanden",
        op: "uitvoeren",
        description: "Een arnet/-branch naar origin pushen (goedkeuring; nooit main, nooit geforceerd, met de git-inlog van de gebruiker)",
        input: r#"{"project": "naam", "branch": "arnet/12-titel"}"#,
    },
    Tool {
        id: "github.pr_maken",
        category: "bestanden",
        op: "uitvoeren",
        description: "Een pull request als CONCEPT maken voor een gepushte arnet/-branch (goedkeuring; met GitHub-sleutel, anders een link); nooit samenvoegen",
        input: r#"{"project": "naam", "branch": "arnet/12-titel", "titel": "korte titel", "tekst": "wat en waarom", "basis": "optioneel, bijv. main"}"#,
    },
    Tool {
        id: "kopie.testen",
        category: "bestanden",
        op: "uitvoeren",
        description: "De tests van de werkkopie draaien (vaste opdracht; zonder sleutels in de omgeving)",
        input: r#"{"project": "naam"}"#,
    },
    // Internetonderzoek (fase 2): de zoekfunctie van ARIA (zoeken.rs, B158) ook voor agents.
    Tool {
        id: "web.zoeken",
        category: "web",
        op: "lezen",
        description: "Zoeken op internet (Brave Search met eigen sleutel, anders Wikipedia); geeft titels, links en datum",
        input: r#"{"tekst": "zoekwoorden"}"#,
    },
    // Creative Studio (B65): lokaal maken; altijd eerst goedkeuring (uitvoeren).
    Tool {
        id: "studio.storyboard",
        category: "bestanden",
        op: "schrijven",
        description: "Een storyboard (scènes) maken in een Studio-project; er wordt nog niets gemaakt",
        input: r#"{"project": "naam", "script": "idee of script"}"#,
    },
    Tool {
        id: "studio.afbeelding",
        category: "bestanden",
        op: "uitvoeren",
        description: "Een afbeelding laten maken in de Creative Studio (lokaal; alleen met een geïnstalleerd model)",
        input: r#"{"model": "z_image_turbo", "prompt": "Engelse beschrijving", "stijl": "product", "project": "optioneel"}"#,
    },
    // ARNET-modellen fase 2: een bestaande foto bewerken (schakel "foto bewerkt" van de productketen).
    Tool {
        id: "studio.foto_bewerken",
        category: "bestanden",
        op: "uitvoeren",
        description: "Een bestaande foto bewerken in de Creative Studio (lokaal; alleen met een geïnstalleerd model): \"opschalen\" (groter en scherper, zelfde beeld) of \"productfoto\" (nette studio-achtergrond; kan details van het product veranderen, dus altijd laten nakijken). De foto staat in een vrijgegeven map of in de Studio-map; het origineel blijft ongewijzigd",
        input: r#"{"foto": "/volledig/pad/naar/foto.jpg", "bewerking": "opschalen", "project": "optioneel"}"#,
    },
    Tool {
        id: "studio.opdracht",
        category: "bestanden",
        op: "lezen",
        description: "De stand van een Studio-opdracht (wachtrij, bezig, klaar, mislukt) en, als hij klaar is, het volledige pad van het resultaat",
        input: r#"{"opdracht": 12}"#,
    },
    Tool {
        id: "studio.video",
        category: "bestanden",
        op: "uitvoeren",
        description: "Een korte video laten maken in de Creative Studio (lokaal; alleen met een geïnstalleerd videomodel)",
        input: r#"{"model": "wan22_5b", "prompt": "Engelse beschrijving", "camera": "pan", "project": "optioneel"}"#,
    },
    // Teambord (B111): alleen het bord van de eigen hoofdopdracht; blijft binnen ARNET.
    Tool {
        id: "team.bord_lezen",
        category: "team",
        op: "lezen",
        description: "Het teambord van deze opdracht lezen: notities van collega-agents en afgeronde deelresultaten (met versienummer)",
        input: "{}",
    },
    Tool {
        id: "team.bord_schrijven",
        category: "team",
        op: "notitie",
        description: "Een notitie op het teambord zetten of bijwerken (alleen binnen ARNET; wijzigen alleen met de versie die je las)",
        input: r#"{"naam": "doelgroep", "tekst": "korte notitie", "versie": 1}"#,
    },
    // Hardware-detectie, bestanden aanmaken en ArnetOS eigen broncode (B245).
    Tool {
        id: "systeem.hardware",
        category: "bestanden",
        op: "lezen",
        description: "Hardware van deze computer opvragen: OS, processor, rekenkernen, RAM, videokaart(en) met VRAM, vrije schijfruimte en AI-klasse",
        input: "{}",
    },
    Tool {
        id: "bestand.aanmaken",
        category: "bestanden",
        op: "schrijven",
        description: "Een nieuw tekst-, markdown-, data- of codebestand aanmaken in een bekende map (documenten, bureaublad, downloads, arnet). Overschrijft nooit bestaande bestanden en schrijft geen sleutels",
        input: r##"{"map": "documenten", "naam": "notities.md", "inhoud": "# Notities\n..."}"##,
    },
    Tool {
        id: "arnet.overzicht",
        category: "bestanden",
        op: "lezen",
        description: "Overzicht van de ArnetOS-broncode zelf (lokale map, of anders via GitHub alleen lezen): versie, git-branch, pad, aantal Rust-modules en UI-pagina's",
        input: "{}",
    },
    Tool {
        id: "arnet.bestanden",
        category: "bestanden",
        op: "lezen",
        description: "Bestandenlijst van de lokale ArnetOS-broncode (zonder sleutels, target of node_modules)",
        input: r#"{"map": "crates/arnet-core/src"}"#,
    },
    Tool {
        id: "arnet.lezen",
        category: "bestanden",
        op: "lezen",
        description: "Eén broncodebestand van ArnetOS zelf lezen (max. 64 KB; nooit sleutelbestanden)",
        input: r#"{"pad": "crates/arnet-core/src/assistent.rs"}"#,
    },
    Tool {
        id: "arnet.zoeken",
        category: "bestanden",
        op: "lezen",
        description: "Tekst of functie zoeken in de ArnetOS-broncode zelf (lokale map, of anders via GitHub alleen lezen)",
        input: r#"{"tekst": "parseAriaCommand"}"#,
    },
    Tool {
        id: "arnet.diff",
        category: "bestanden",
        op: "lezen",
        description: "Huidige git-status en git-diff van de lokale ArnetOS-broncode bekijken",
        input: "{}",
    },
    Tool {
        id: "arnet.wijzigen",
        category: "bestanden",
        op: "uitvoeren",
        description: "Een bestand in de lokale ArnetOS-broncode direct wijzigen (altijd eerst goedkeuring van de gebruiker; maakt vóór schrijven automatisch een back-up en geeft de diff terug). Geef `oud` voor een unieke vervanging, of laat `oud` leeg voor een nieuw/volledig bestand",
        input: r#"{"pad": "crates/arnet-core/src/assistent.rs", "oud": "oude regels", "nieuw": "nieuwe regels", "reden": "korte uitleg"}"#,
    },
    Tool {
        id: "arnet.terugzetten",
        category: "bestanden",
        op: "uitvoeren",
        description: "Een automatische back-up van een ArnetOS-codewijziging terugzetten op schijf (altijd met goedkeuring)",
        input: r#"{"backup_id": "arnet-bak-..."}"#,
    },
    Tool {
        id: "arnet.testen",
        category: "bestanden",
        op: "uitvoeren",
        description: "De vaste tests van ArnetOS zelf draaien (core, ui of tauri; altijd met goedkeuring)",
        input: r#"{"onderdeel": "core|ui|tauri"}"#,
    },
];

/// Kleine lokale modellen schrijven soms de gereedschapsnaam als actie
/// (`{"actie": "gegevens.vraag", ...}` in plaats van `{"actie": "gereedschap", "naam": "gegevens.vraag"}`).
/// Gemeten met qwen2.5:3b (B115). Alleen een bestaand gereedschap wordt zo herkend; de rechten,
/// autonomie en goedkeuring worden daarna precies hetzelfde gecontroleerd.
fn normalize_tool_action(v: &mut Value) {
    let Some(name) = v["actie"].as_str().filter(|a| tool(a).is_some()).map(str::to_string) else { return };
    if !v.is_object() {
        return;
    }
    if v.get("invoer").is_none() {
        // Soms staat de invoer los in het antwoord; neem alleen platte velden over.
        let fields: serde_json::Map<String, Value> = v.as_object().unwrap().iter()
            .filter(|(k, val)| !matches!(k.as_str(), "actie" | "waarom" | "naam") && (val.is_string() || val.is_number()))
            .map(|(k, val)| (k.clone(), val.clone()))
            .collect();
        v["invoer"] = Value::Object(fields);
    }
    v["naam"] = json!(name);
    v["actie"] = json!("gereedschap");
}

/// Teambord-gereedschap: voor elke agent, maar uitsluitend op het bord van de eigen hoofdopdracht.
fn board_tool(t: &Tool) -> bool {
    t.category == "team"
}

/// Puur rekengereedschap zonder gegevens-, schijf- of netwerktoegang (B511): veilig voor elke agent.
pub fn always_permitted(t: &Tool) -> bool {
    board_tool(t) || t.id == "rekenen.zakelijk"
}

pub fn tool(id: &str) -> Option<&'static Tool> {
    TOOLS.iter().find(|t| t.id == id)
}

/// B258: een wijziging aan echte bestanden op de computer wacht altijd op goedkeuring van precies die
/// actie, ook bij een agent met hoge autonomie. Een algemene toestemming is geen vrijbrief.
pub fn always_approval(t: &Tool) -> bool {
    t.id == "computer.toegang" || t.id == "computer.kijken" || t.id.starts_with("computer.") && t.op != "lezen"
}

/// Valt dit gereedschap onder de goedkeuring voor een hele opdracht? Al het werk op de computer: openen, kijken,
/// bedienen, bestanden en programma's in vaste vorm. Een map vrijgeven niet: die toegang blijft na de opdracht bestaan.
/// Programma's installeren ook niet (B501): de gebruiker moet eerst zien welke. Geld, versturen en publiceren lopen langs
/// andere aanvragen en vallen er dus ook niet onder.
fn valt_onder_opdracht(t: &Tool) -> bool {
    // B516 (founder: "aria hoort met 1 vraag taken uit te voeren"): één goedkeuring geldt voor elke stap die iets doet,
    // ook versturen, publiceren, verwijderen en winkelwijzigingen. Apart blijven: een map vrijgeven (die toegang blijft
    // na de opdracht bestaan), ARNETs eigen broncode, en betalen, bestellen of akkoord gaan (`vraagt_akkoord`).
    (always_approval(t) || !matches!(t.op, "lezen" | "notitie")) && !matches!(t.id, "computer.toegang" | "arnet.wijzigen" | "arnet.terugzetten" | "arnet.testen")
}

/// B516: een reeks die betaalt, bestelt of voorwaarden of een abonnement accepteert, vraagt altijd een eigen goedkeuring.
fn vraagt_akkoord(t: &Tool, input: &Value) -> bool {
    t.id == "computer.bedienen" && !input["akkoord"].is_null()
}

/// B516: winkelwijzigingen en webhooks maken een eigen voorstel. In een opdracht van de gebruiker vraagt ARNET eerst
/// de ene goedkeuring voor de hele opdracht, en voert de voorstellen daarna zelf uit.
fn voorstel_tool(t: &Tool) -> bool {
    matches!(t.id, "winkel.prijs" | "winkel.voorraad" | "winkel.publiceren" | "shopify.product_concept" | "apps.webhook")
}

/// B516: is de hele opdracht goedgekeurd, dan keurt ARNET het voorstel meteen goed (geen tweede vraag); de agent-runtime
/// voert het daarna uit. Uitgaven niet: die lopen altijd langs de gebruiker.
fn voorstel_meteen(conn: &Connection, paths: &Paths, item: &WorkItem, approval_id: i64) -> Result<bool, String> {
    if !opdracht_goedgekeurd(conn, paths, item.root_id) {
        return Ok(false);
    }
    let a = approvals::get(conn, approval_id)?;
    if a.kind != ACTIE || a.amount_cents.is_some() || a.status != approvals::WACHT {
        return Ok(false);
    }
    approvals::decide(conn, paths, approval_id, true, "Hele opdracht (één goedkeuring van de gebruiker)")?;
    Ok(true)
}

/// Voor de goedkeuring zelf: gaat de wachtende stap (`work_items.pending`) over werk op de computer? Een lijst programma's
/// goedkeuren geldt ook voor het werk erna (B501), zodat installeren en gebruiken samen één goedkeuring vragen.
pub(crate) fn wachtende_stap_hele_opdracht(pending: &str) -> bool {
    serde_json::from_str::<Value>(pending).ok().and_then(|v| tool(text(&v, "naam")).map(|t| (t, v))).is_some_and(|(t, v)| valt_onder_opdracht(t) && !vraagt_akkoord(t, &v["invoer"]))
}

/// Zo heet de regel bij de hoofdopdracht die de goedkeuring (of het intrekken ervan) vastlegt.
const HELE_OPDRACHT: &str = "hele_opdracht";

/// Heeft de gebruiker deze hele opdracht goedgekeurd? De laatste regel telt. Een noodstop na de goedkeuring trekt hem in.
fn opdracht_goedgekeurd(conn: &Connection, paths: &Paths, root_id: i64) -> bool {
    let laatste: Option<(bool, String)> = conn
        .query_row("SELECT ok, at FROM work_steps WHERE item_id = ?1 AND kind = 'goedkeuring' AND tool = ?2 ORDER BY id DESC LIMIT 1", params![root_id, HELE_OPDRACHT], |r| Ok((r.get(0)?, r.get(1)?)))
        .ok();
    let Some((true, sinds)) = laatste else { return false };
    crate::store::load_emergency_stop(paths).is_ok_and(|n| !n.active && n.laatst.is_none_or(|l| sinds > l))
}

/// B515: de stappengrens van deze opdracht.
fn stappen_grens(conn: &Connection, paths: &Paths, item: &WorkItem) -> i64 {
    if opdracht_goedgekeurd(conn, paths, item.root_id) { MAX_STEPS_OPDRACHT } else { MAX_STEPS }
}

/// De gebruiker beslist over een goedkeuring. Gaat die over werk op de computer, dan geldt "ja" voor de hele opdracht
/// (met deeltaken), zodat een opdracht met twintig stappen één keer goedkeuring vraagt. `alleen_stap`: alleen deze stap.
/// Alleen aanroepen voor een klik of bericht van de gebruiker zelf, nooit voor een agent.
pub fn beslis(conn: &Connection, paths: &Paths, id: i64, approve: bool, reden: Option<&str>, toelichting: Option<&str>, alleen_stap: bool) -> Result<approvals::Approval, String> {
    let root: Option<i64> = conn.query_row("SELECT root_id FROM work_items WHERE approval_id = ?1", [id], |r| r.get(0)).ok();
    let geldt = approve && !alleen_stap && approvals::get(conn, id)?.hele_opdracht;
    let Some(root) = root.filter(|_| geldt) else {
        return approvals::decide_met_reden(conn, paths, id, approve, agentconfig::USER, reden, toelichting);
    };
    // Samen vastleggen: de werkmotor draait ernaast en mag niet tussen het besluit en de toestemming in vallen.
    let tx = conn.unchecked_transaction().map_err(err)?;
    let a = approvals::decide_met_reden(&tx, paths, id, true, agentconfig::USER, None, None)?;
    if a.status == approvals::GOEDGEKEURD {
        add_step(&tx, root, "goedkeuring", Some(HELE_OPDRACHT), None, &format!("Hele opdracht goedgekeurd door de gebruiker (#{id}): verdere stappen op de computer vragen niet opnieuw"), true)?;
        // Andere deeltaken van dezelfde opdracht die al op zo'n goedkeuring wachten, gaan mee.
        let wachtend: Vec<i64> = {
            let mut q = tx.prepare("SELECT approval_id FROM work_items WHERE root_id = ?1 AND state = ?2 AND approval_id IS NOT NULL AND approval_id <> ?3").map_err(err)?;
            let ids = q.query_map(params![root, APPROVAL_REQUIRED, id], |r| r.get(0)).map_err(err)?.collect::<Result<_, _>>().map_err(err)?;
            ids
        };
        for w in wachtend {
            let b = approvals::get(&tx, w)?;
            if b.hele_opdracht && b.status == approvals::WACHT {
                approvals::decide_met_reden(&tx, paths, w, true, agentconfig::USER, None, None)?;
            }
        }
        append_log(paths, agentconfig::USER, "Hele opdracht goedgekeurd", &format!("Werkstroom #{root} (goedkeuring #{id}): ARNET voert de stappen op de computer zelf uit tot de opdracht klaar is"))?;
    }
    tx.commit().map_err(err)?;
    Ok(a)
}

/// Mag dit zonder goedkeuring op dit autonomieniveau?
pub fn without_approval(autonomy: u8, op: &str) -> bool {
    match op {
        "lezen" => true,
        // Een notitie op het eigen teambord verlaat ARNET niet.
        "notitie" => true,
        "schrijven" => autonomy >= 2,
        _ => false,
    }
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct WorkItem {
    pub id: i64,
    pub parent_id: Option<i64>,
    pub root_id: i64,
    pub agent_id: String,
    pub agent_name: String,
    pub task_id: Option<i64>,
    pub title: String,
    pub description: String,
    pub required_outputs: String,
    pub acceptance_criteria: String,
    pub priority: i64,
    pub state: String,
    pub depends_on: Vec<i64>,
    pub permissions: Value,
    pub attempts: i64,
    pub max_attempts: i64,
    pub steps_used: i64,
    pub result: Option<String>,
    pub evidence: Vec<String>,
    pub next_action: String,
    pub approval_id: Option<i64>,
    pub created_by: String,
    pub created_at: String,
    pub updated_at: String,
    /// B247 (Harness 2.0): gemeten totale uitvoertijd van AI-stappen en gereedschap (ms).
    pub duration_ms: i64,
    /// B247: opgetelde AI-invoertokens voor deze werkstroom.
    pub input_tokens: i64,
    /// B247: opgetelde AI-uitvoertokens voor deze werkstroom.
    pub output_tokens: i64,
    /// B247: opgetelde kosten in duizendsten van een cent; `None` als (nog) geen AI-aanroep of als
    /// minstens één betaalde aanroep geen bekende prijs had (nooit €0 bij onbekende kosten).
    pub cost_millicents: Option<i64>,
}

#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct WorkStep {
    pub id: i64,
    pub at: String,
    /// plan, gereedschap, controle, fout, notitie, goedkeuring, delegatie
    pub kind: String,
    pub tool: Option<String>,
    pub input: Option<String>,
    pub output: String,
    pub ok: bool,
    /// Leerlogboek (B287): de aanbieder en het model waarvan het antwoord tot deze stap leidde; leeg = geen
    /// AI-antwoord (bijv. een goedkeuring) of onbekend (stappen van vóór het leerlogboek).
    pub provider: String,
    pub model: String,
}

/// Het oordeel van de gebruiker over een afgeronde hoofdopdracht (B287).
#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct Rating {
    /// 1 = goed, -1 = niet goed.
    pub rating: i64,
    pub feedback: String,
    pub at: String,
}

/// Merk voor uitvoer van een betaalde, gesloten AI-dienst: die mag niet gebruikt worden om een model te trainen.
pub const NO_TRAINING: &str = "niet voor modeltraining";

/// Welk merk hoort bij uitvoer van deze aanbieder? Alleen AI op deze computer (Ollama, ARNET LLM) is vrij;
/// elke online dienst krijgt het merk, ook een eigen adres (daarvan kent ARNET de voorwaarden niet).
pub fn training_mark(provider: &str) -> Option<&'static str> {
    match provider {
        "" | "ollama" | "arnet_llm" => None,
        _ => Some(NO_TRAINING),
    }
}

thread_local! {
    /// De aanbieder en het model van het AI-antwoord waar de huidige stappen uit voortkomen (B287).
    static STEP_MODEL: std::cell::RefCell<Option<(String, String)>> = const { std::cell::RefCell::new(None) };
}

/// Het antwoord dat nu verwerkt wordt komt van dit model (of van geen: `None`).
fn stamp_model(m: Option<(String, String)>) {
    STEP_MODEL.with(|s| *s.borrow_mut() = m);
}

/// Het oordeel van de gebruiker vastleggen bij een afgeronde hoofdopdracht: goed (1) of niet goed (-1), met een
/// korte toelichting. Een nieuw oordeel vervangt het vorige. Geen sleutels of wachtwoorden in de toelichting.
pub fn rate(conn: &Connection, paths: &Paths, id: i64, rating: i64, feedback: &str) -> Result<Rating, String> {
    let item = get(conn, id)?;
    if item.parent_id.is_some() {
        return Err("Een oordeel geef je over de hele opdracht, niet over een deelopdracht".into());
    }
    if !finished(&item.state) {
        return Err("Deze opdracht loopt nog; een oordeel kan pas als hij klaar, mislukt of gestopt is".into());
    }
    if rating != 1 && rating != -1 {
        return Err("Kies goed of niet goed".into());
    }
    let feedback = feedback.trim();
    if feedback.chars().count() > 1000 {
        return Err("De toelichting is te lang (hooguit 1000 tekens)".into());
    }
    if crate::geheugen::looks_secret(feedback) {
        return Err("In de toelichting lijkt een sleutel of wachtwoord te staan. Haal die weg; het leerlogboek bewaart geen sleutels".into());
    }
    let at = now();
    conn.execute("UPDATE work_items SET user_rating = ?2, user_feedback = ?3, rated_at = ?4 WHERE id = ?1", params![id, rating, feedback, at]).map_err(err)?;
    append_log(paths, "Gebruiker", "Oordeel over opdracht", &format!("#{id} {}: {}{}", item.title, if rating == 1 { "goed" } else { "niet goed" }, if feedback.is_empty() { "" } else { " (met toelichting)" }))?;
    Ok(Rating { rating, feedback: feedback.to_string(), at })
}

/// Het oordeel van de gebruiker over deze opdracht, als dat er is.
pub fn rating(conn: &Connection, id: i64) -> Result<Option<Rating>, String> {
    conn.query_row("SELECT user_rating, user_feedback, rated_at FROM work_items WHERE id = ?1", [id], |r| {
        Ok((r.get::<_, Option<i64>>(0)?, r.get::<_, String>(1)?, r.get::<_, Option<String>>(2)?))
    })
    .optional()
    .map_err(err)
    .map(|row| row.and_then(|(rating, feedback, at)| Some(Rating { rating: rating?, feedback, at: at.unwrap_or_default() })))
}

#[derive(Clone, Debug, Deserialize)]
pub struct NewWork {
    pub agent_id: String,
    pub title: String,
    pub description: String,
    #[serde(default)]
    pub required_outputs: String,
    #[serde(default)]
    pub acceptance_criteria: String,
    #[serde(default = "default_priority")]
    pub priority: i64,
}

fn default_priority() -> i64 {
    2
}

const COLS: &str = "w.id, w.parent_id, w.root_id, w.agent_id, a.name, w.task_id, w.title, w.description, w.required_outputs, w.acceptance_criteria, \
                    w.priority, w.state, w.depends_on, w.permissions, w.attempts, w.max_attempts, w.steps_used, w.result, w.evidence, w.next_action, \
                    w.approval_id, w.created_by, w.created_at, w.updated_at, \
                    w.duration_ms, w.input_tokens, w.output_tokens, w.cost_millicents, w.unknown_cost_calls";

fn row(r: &Row) -> rusqlite::Result<WorkItem> {
    fn json_vec<T: serde::de::DeserializeOwned>(s: String) -> Vec<T> {
        serde_json::from_str(&s).unwrap_or_default()
    }
    let raw_cost: Option<i64> = r.get(27)?;
    let unknown_cost_calls: i64 = r.get(28)?;
    Ok(WorkItem {
        id: r.get(0)?,
        parent_id: r.get(1)?,
        root_id: r.get::<_, Option<i64>>(2)?.unwrap_or(0),
        agent_id: r.get(3)?,
        agent_name: r.get(4)?,
        task_id: r.get(5)?,
        title: r.get(6)?,
        description: r.get(7)?,
        required_outputs: r.get(8)?,
        acceptance_criteria: r.get(9)?,
        priority: r.get(10)?,
        state: r.get(11)?,
        depends_on: json_vec(r.get(12)?),
        permissions: serde_json::from_str(&r.get::<_, String>(13)?).unwrap_or(Value::Null),
        attempts: r.get(14)?,
        max_attempts: r.get(15)?,
        steps_used: r.get(16)?,
        result: r.get(17)?,
        evidence: json_vec(r.get(18)?),
        next_action: r.get(19)?,
        approval_id: r.get(20)?,
        created_by: r.get(21)?,
        created_at: r.get(22)?,
        updated_at: r.get(23)?,
        duration_ms: r.get(24)?,
        input_tokens: r.get(25)?,
        output_tokens: r.get(26)?,
        cost_millicents: if unknown_cost_calls > 0 { None } else { raw_cost },
    })
}

/// B247 (Harness 2.0): tel echte gemeten AI-duur, tokens en kosten op bij deze werkstroom.
fn add_ai_metrics(conn: &Connection, id: i64, m: &agentconfig::CallMetrics) -> Result<(), String> {
    let unknown = if m.cost_millicents.is_none() { 1i64 } else { 0i64 };
    conn.execute(
        "UPDATE work_items SET
            duration_ms = duration_ms + ?1,
            input_tokens = input_tokens + ?2,
            output_tokens = output_tokens + ?3,
            cost_millicents = CASE WHEN ?4 IS NOT NULL THEN COALESCE(cost_millicents, 0) + ?4 ELSE cost_millicents END,
            unknown_cost_calls = unknown_cost_calls + ?5
         WHERE id = ?6",
        params![m.duration_ms.max(0), m.input_tokens.max(0), m.output_tokens.max(0), m.cost_millicents, unknown, id],
    )
    .map_err(err)?;
    Ok(())
}

/// B247: tel gemeten gereedschapsduur (ms) op bij de werkstroom.
fn add_duration(conn: &Connection, id: i64, ms: i64) {
    let _ = conn.execute("UPDATE work_items SET duration_ms = duration_ms + ?1 WHERE id = ?2", params![ms.max(0), id]);
}

pub fn get(conn: &Connection, id: i64) -> Result<WorkItem, String> {
    conn.query_row(&format!("SELECT {COLS} FROM work_items w JOIN agents a ON a.id = w.agent_id WHERE w.id = ?1"), [id], row)
        .optional()
        .map_err(err)?
        .ok_or_else(|| format!("Werkstroom {id} bestaat niet"))
}

pub fn list(conn: &Connection, limit: usize) -> Result<Vec<WorkItem>, String> {
    let mut stmt = conn
        .prepare(&format!("SELECT {COLS} FROM work_items w JOIN agents a ON a.id = w.agent_id WHERE w.created_by <> '{PROEFRIT}' ORDER BY w.id DESC LIMIT ?1"))
        .map_err(err)?;
    let rows = stmt.query_map([limit as i64], row).map_err(err)?;
    rows.collect::<Result<_, _>>().map_err(err)
}

/// Werk dat stilstaat tot de gebruiker zelf iets doet (B296): geblokkeerd met een reden die geen "wacht op
/// ander werk" is, bijvoorbeeld een ontbrekende AI of koppeling, of een schrijfactie die nagekeken moet worden.
/// Werk dat op een deelopdracht wacht, loopt vanzelf verder en hoort hier niet bij; werk dat op een
/// goedkeuring wacht staat bij de goedkeuringen.
pub fn needs_user(conn: &Connection, limit: usize) -> Result<Vec<WorkItem>, String> {
    let mut stmt = conn
        .prepare(&format!("SELECT {COLS} FROM work_items w JOIN agents a ON a.id = w.agent_id WHERE w.state = ?1 AND w.next_action NOT LIKE ?2 AND w.created_by <> '{PROEFRIT}' ORDER BY w.updated_at DESC, w.id DESC LIMIT ?3"))
        .map_err(err)?;
    let rows = stmt.query_map(params![BLOCKED, format!("{WAITING}%"), limit as i64], row).map_err(err)?;
    rows.collect::<Result<_, _>>().map_err(err)
}

/// Eén regel voor het dagoverzicht (B126).
#[derive(Clone, Debug, Serialize, PartialEq)]
pub struct DayItem {
    pub id: i64,
    pub agent: String,
    pub title: String,
    pub state: String,
    /// Kort resultaat of volgende stap (max 200 tekens).
    pub note: String,
    pub evidence: usize,
}

/// Wat het team vandaag deed (B126): hoofdopdrachten die vandaag (lokale tijd) zijn bijgewerkt,
/// per stand. Alleen echte gegevens; leeg = er is vandaag niets gebeurd.
#[derive(Clone, Debug, Serialize, PartialEq, Default)]
pub struct Today {
    pub done: Vec<DayItem>,
    pub failed: Vec<DayItem>,
    pub waiting: Vec<DayItem>,
    pub busy: Vec<DayItem>,
}

pub fn today(conn: &Connection) -> Result<Today, String> {
    let start = crate::db::local_day_start();
    let mut stmt = conn
        .prepare(&format!("SELECT {COLS} FROM work_items w JOIN agents a ON a.id = w.agent_id WHERE w.parent_id IS NULL AND w.updated_at >= ?1 AND w.created_by <> '{PROEFRIT}' ORDER BY w.updated_at DESC LIMIT 100"))
        .map_err(err)?;
    let items: Vec<WorkItem> = stmt.query_map([start], row).map_err(err)?.collect::<Result<_, _>>().map_err(err)?;
    let mut t = Today::default();
    for w in items {
        let note: String = w.result.clone().filter(|r| !r.is_empty()).unwrap_or_else(|| w.next_action.clone()).chars().take(200).collect();
        let d = DayItem { id: w.id, agent: w.agent_name.clone(), title: w.title.clone(), state: w.state.clone(), note, evidence: w.evidence.len() };
        match w.state.as_str() {
            COMPLETED => t.done.push(d),
            FAILED | CANCELLED => t.failed.push(d),
            APPROVAL_REQUIRED | BLOCKED => t.waiting.push(d),
            _ => t.busy.push(d),
        }
    }
    Ok(t)
}

pub fn steps(conn: &Connection, id: i64) -> Result<Vec<WorkStep>, String> {
    let mut stmt = conn.prepare("SELECT id, at, kind, tool, input, output, ok, provider, model FROM work_steps WHERE item_id = ?1 ORDER BY id").map_err(err)?;
    let rows = stmt
        .query_map([id], |r| Ok(WorkStep { id: r.get(0)?, at: r.get(1)?, kind: r.get(2)?, tool: r.get(3)?, input: r.get(4)?, output: r.get(5)?, ok: r.get(6)?, provider: r.get(7)?, model: r.get(8)? }))
        .map_err(err)?;
    rows.collect::<Result<_, _>>().map_err(err)
}

/// B507: de toegestane programma's, plus wat deze opdracht zelf installeerde (alleen voor deze opdracht; vast koppelen
/// vraagt ARIA daarna aan de gebruiker).
pub fn met_installaties(conn: &Connection, mut s: Settings, item: &WorkItem) -> Settings {
    for (_, id) in geinstalleerd_door(conn, &[item.root_id]) {
        if !s.aria_apps_allowed.contains(&id) {
            s.aria_apps_allowed.push(id);
        }
    }
    s
}

/// B507: de programma's (naam, id) die deze opdrachten (en hun deeltaken) installeerden.
pub fn geinstalleerd_door(conn: &Connection, roots: &[i64]) -> Vec<(String, String)> {
    let mut uit: Vec<(String, String)> = Vec::new();
    for r in roots {
        let Ok(mut stmt) = conn.prepare(
            "SELECT s.output FROM work_steps s JOIN work_items w ON w.id = s.item_id WHERE (w.root_id = ?1 OR w.id = ?1) AND s.tool = 'computer.installeren' AND s.ok = 1 ORDER BY s.id",
        ) else {
            continue;
        };
        let rows: Vec<String> = stmt.query_map([r], |x| x.get(0)).map(|m| m.flatten().collect()).unwrap_or_default();
        for o in rows {
            for p in crate::installeren::nieuwe_programmas(&o) {
                if !uit.iter().any(|x| x.1 == p.1) {
                    uit.push(p);
                }
            }
        }
    }
    uit
}

/// B508: begin van `next_action` als een opdracht wacht tot de gebruiker heeft ingelogd.
pub const INLOG_WACHT: &str = "Inloggen nodig bij";

/// B508: stuitte een stap op een inlogvenster? Dan wacht de opdracht (geblokkeerd) tot de gebruiker zelf heeft ingelogd
/// en op "Ik ben ingelogd" klikt (`retry`). De goedkeuring voor de hele opdracht blijft gelden.
fn inlog_blokkade(conn: &Connection, paths: &Paths, item: &WorkItem, input: &Value, e: &str) -> Result<bool, String> {
    if !e.contains(crate::bediening::INLOGGEN) {
        return Ok(false);
    }
    let app = text(input, "programma");
    let naam = crate::desktop_apps::find(app).map(|a| a.name).unwrap_or_else(|| "het programma".into());
    let wat = format!("{INLOG_WACHT} {naam}: log zelf in in het venster van {naam}, en klik daarna op \"Ik ben ingelogd\". Wil je dat ARIA dit voortaan zelf doet? Sla de login dan op bij Instellingen → Inloggegevens (B545).");
    set_state(conn, &get(conn, item.id)?, BLOCKED, &wat)?;
    append_log(paths, &item.agent_name, "Werkstroom wacht op inloggen", &format!("#{} {}: {naam}", item.id, item.title))?;
    Ok(true)
}

/// B508: het inlogvenster van de opdracht naar voren halen (knop "Toon het inlogvenster").
pub fn inlogvenster_tonen(conn: &Connection, id: i64) -> Result<String, String> {
    let st = steps(conn, id)?;
    let app = st
        .iter()
        .rev()
        .filter(|s| matches!(s.tool.as_deref(), Some("computer.bedienen" | "computer.kijken" | "computer.openen")))
        .find_map(|s| s.input.as_deref().and_then(|i| serde_json::from_str::<Value>(i).ok()).map(|v| text(&v, "programma").to_string()))
        .and_then(|a| crate::desktop_apps::find(&a))
        .ok_or("Bij deze opdracht hoort geen programma")?;
    Ok(if crate::bediening::inlogvenster_tonen(&app.name)? { format!("{} staat vooraan", app.name) } else { format!("{} kon niet naar voren gehaald worden; klik er zelf op in de taakbalk", app.name) })
}

fn add_step(conn: &Connection, id: i64, kind: &str, tool: Option<&str>, input: Option<&str>, output: &str, ok: bool) -> Result<(), String> {
    let (provider, model) = STEP_MODEL.with(|s| s.borrow().clone()).unwrap_or_default();
    conn.execute(
        "INSERT INTO work_steps (item_id, at, kind, tool, input, output, ok, provider, model) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
        params![id, now(), kind, tool, input, shorten(output, 8_000), ok, provider, model],
    )
    .map_err(err)?;
    Ok(())
}

/// De laatste mislukte stap van een opdracht (fout van de AI, gereedschap of rechten), voor een eerlijke melding.
fn last_problem(conn: &Connection, id: i64) -> Result<Option<String>, String> {
    conn.query_row("SELECT output FROM work_steps WHERE item_id = ?1 AND ok = 0 ORDER BY id DESC LIMIT 1", [id], |r| r.get::<_, String>(0))
        .optional()
        .map_err(err)
}

fn shorten(s: &str, max: usize) -> String {
    if s.chars().count() <= max { s.to_string() } else { format!("{}…", s.chars().take(max).collect::<String>()) }
}

/// Status van de werkstroom én van de bijbehorende taak (pagina Taken, cijfers per agent).
fn set_state(conn: &Connection, item: &WorkItem, state: &str, next_action: &str) -> Result<(), String> {
    // B230: de echte huidige status (niet die van een mogelijk verouderde kopie) bepaalt of het mag.
    let current: String = conn.query_row("SELECT state FROM work_items WHERE id = ?1", [item.id], |r| r.get(0)).map_err(err)?;
    if !transition_allowed(&current, state) {
        return Err(format!("Ongeldige statusovergang voor werkstroom #{}: {current} → {state}", item.id));
    }
    conn.execute("UPDATE work_items SET state = ?1, next_action = ?2, updated_at = ?3 WHERE id = ?4", params![state, next_action, now(), item.id])
        .map_err(err)?;
    if state == QUEUED {
        // B230: terug in de wachtrij = meteen beschikbaar, tenzij een nieuwe poging hierna een wachttijd zet.
        conn.execute("UPDATE work_items SET lease_until = NULL WHERE id = ?1", [item.id]).map_err(err)?;
    }
    if let Some(t) = item.task_id {
        let (status, result) = match state {
            QUEUED | RUNNING | VERIFYING => (tasks::BEZIG, None),
            BLOCKED => (tasks::GEBLOKKEERD, Some(next_action)),
            FAILED => (tasks::MISLUKT, Some(next_action)),
            CANCELLED => (tasks::AFGEWEZEN, Some("Geannuleerd")),
            COMPLETED => (tasks::KLAAR, item.result.as_deref()),
            _ => return Ok(()),
        };
        tasks::set_status(conn, t, status, result)?;
    }
    Ok(())
}

fn validate_new(n: &NewWork) -> Result<(), String> {
    if n.title.trim().is_empty() || n.title.chars().count() > 200 {
        return Err("Geef de werkstroom een korte titel (max. 200 tekens)".into());
    }
    if n.description.trim().is_empty() || n.description.chars().count() > 5_000 {
        return Err("Beschrijf wat er moet gebeuren (max. 5.000 tekens)".into());
    }
    if n.required_outputs.chars().count() > 2_000 || n.acceptance_criteria.chars().count() > 2_000 {
        return Err("Resultaten en criteria zijn hooguit 2.000 tekens".into());
    }
    if !(1..=3).contains(&n.priority) {
        return Err("Prioriteit is 1 (laag), 2 (normaal) of 3 (hoog)".into());
    }
    Ok(())
}

fn insert(conn: &Connection, n: &NewWork, parent: Option<&WorkItem>, by: &str) -> Result<WorkItem, String> {
    insert_with(conn, n, parent, by, true)
}

/// `with_task = false` alleen voor een proefrit (agentbenchmark): die hoort niet op de pagina Taken.
fn insert_with(conn: &Connection, n: &NewWork, parent: Option<&WorkItem>, by: &str, with_task: bool) -> Result<WorkItem, String> {
    validate_new(n)?;
    let agent = agents::get(conn, &n.agent_id)?;
    let perms = serde_json::to_string(&agentconfig::get(conn, &agent.id)?.config.tools).map_err(|e| e.to_string())?;
    let task_id = if with_task { Some(tasks::create(conn, &agent.id, n.title.trim(), "Werkstroom (takenmotor)", false)?.id) } else { None };
    let t = now();
    conn.execute(
        "INSERT INTO work_items (parent_id, root_id, agent_id, task_id, title, description, required_outputs, acceptance_criteria, priority, state, permissions, created_by, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?13)",
        params![
            parent.map(|p| p.id),
            parent.map(|p| p.root_id),
            agent.id,
            task_id,
            n.title.trim(),
            n.description.trim(),
            n.required_outputs.trim(),
            n.acceptance_criteria.trim(),
            n.priority,
            QUEUED,
            perms,
            by,
            t
        ],
    )
    .map_err(err)?;
    let id = conn.last_insert_rowid();
    if parent.is_none() {
        conn.execute("UPDATE work_items SET root_id = ?1 WHERE id = ?1", [id]).map_err(err)?;
    }
    get(conn, id)
}

