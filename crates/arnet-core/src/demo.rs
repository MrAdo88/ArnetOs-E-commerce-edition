//! Demo-scenario: voorbeeldtaken waarmee de agents laten zien hoe ARNET OS werkt.
//! Er wordt NIETS echt uitgevoerd; alle gegevens zijn verzonnen voorbeelden.

use crate::db::Cents;

pub enum Outcome {
    Done(&'static str),
    Fail(&'static str),
    Spend { title: &'static str, detail: &'static str, cents: Cents, platform: &'static str },
    Action { title: &'static str, detail: &'static str, cents: Option<Cents> },
}

pub struct Step {
    pub agent: &'static str,
    pub task: &'static str,
    pub outcome: Outcome,
}

pub const SCENARIO: &[Step] = &[
    Step { agent: "shopify", task: "Voorraad controleren", outcome: Outcome::Done("3 producten bijna uitverkocht: Bamboe telefoonhoes (4), Yogamat Pro (5), Glazen fles (2)") },
    Step { agent: "marketing", task: "Campagne 'Zomeractie' analyseren", outcome: Outcome::Spend { title: "Meta Ads-dagbudget verhogen", detail: "Rendement 34% boven doel. Voorstel: €30 extra budget vandaag.", cents: 3_000, platform: "meta_ads" } },
    Step { agent: "facturatie", task: "Facturen van gisteren klaarzetten", outcome: Outcome::Action { title: "12 facturen versturen", detail: "Facturen voor de bestellingen van gisteren staan klaar. Totaal €2418,90.", cents: Some(241_890) } },
    Step { agent: "dropshipping", task: "Nieuwe leverancier zoeken voor telefoonhoesjes", outcome: Outcome::Fail("Geen leverancier gevonden die binnen 48 uur reageert") },
    Step { agent: "klantenservice", task: "17 e-mails beantwoorden", outcome: Outcome::Done("15 beantwoord, 2 doorgestuurd naar jou (retour boven €100)") },
    Step { agent: "shopify", task: "Prijzen van concurrenten vergelijken", outcome: Outcome::Action { title: "Prijs aanpassen: 'Bamboe telefoonhoes'", detail: "Concurrenten zijn gemiddeld €4 goedkoper. Voorstel: €24,95 → €21,95.", cents: None } },
    Step { agent: "dropshipping", task: "Proefbestelling bij nieuwe leverancier", outcome: Outcome::Spend { title: "Proefbestelling (5 stuks)", detail: "Proefbestelling om kwaliteit en levertijd te testen.", cents: 1_850, platform: "leveranciers" } },
    Step { agent: "boekhouding", task: "Transacties van deze week categoriseren", outcome: Outcome::Done("84 transacties gecategoriseerd; btw-overzicht van dit kwartaal bijgewerkt") },
    Step { agent: "dropshipping", task: "Verzendtijden controleren", outcome: Outcome::Fail("Volgsysteem van de leverancier gaf geen antwoord") },
    Step { agent: "marketing", task: "Nieuwsbrief voorbereiden", outcome: Outcome::Done("Concept klaar voor 2.340 abonnees") },
    Step { agent: "video", task: "Shorts maken uit de livestream", outcome: Outcome::Done("3 shorts van 30 seconden gemaakt") },
    Step { agent: "dropshipping", task: "Productonderzoek: populaire artikelen", outcome: Outcome::Fail("Te weinig gegevens om trends te bepalen") },
    Step { agent: "marketing", task: "Google Ads: zoekwoorden uitbreiden", outcome: Outcome::Spend { title: "Google Ads-budget voor nieuwe zoekwoorden", detail: "12 nieuwe zoekwoorden met hoge koopintentie. Voorstel: €80 vandaag.", cents: 8_000, platform: "google_ads" } },
    Step { agent: "finance", task: "Winst per product berekenen", outcome: Outcome::Done("Yogamat Pro heeft de hoogste marge (42%); Glazen fles de laagste (11%)") },
];

/// Creators Edition: streams, video's, sponsors en promotie (alleen agents van deze editie).
pub const CREATORS_SCENARIO: &[Step] = &[
    Step { agent: "stream", task: "Livestream van vanavond voorbereiden", outcome: Outcome::Done("Checklist klaar: scènes en geluid gecontroleerd; titel en beschrijving staan als concept klaar") },
    Step { agent: "video", task: "Clips maken uit de stream van gisteren", outcome: Outcome::Done("4 clips van 45 seconden gemaakt, staand (9:16) voor Shorts, Reels en TikTok") },
    Step { agent: "marketing", task: "Promotie voor de nieuwe video", outcome: Outcome::Spend { title: "TikTok-promotie voor de nieuwe video", detail: "De clip van gisteren doet het 2x beter dan gemiddeld. Voorstel: €25 promotie vandaag.", cents: 2_500, platform: "tiktok_ads" } },
    Step { agent: "facturatie", task: "Factuur voor de sponsordeal klaarzetten", outcome: Outcome::Action { title: "Factuur versturen aan sponsor 'GameGear'", detail: "Sponsorvermelding in 3 streams: €450 + 21% btw = €544,50.", cents: Some(54_450) } },
    Step { agent: "video", task: "Ondertitels maken voor de nieuwe video", outcome: Outcome::Done("Nederlandse ondertitels gemaakt (.srt) en een versie met ondertitels in beeld") },
    Step { agent: "stream", task: "Chat van gisteren samenvatten", outcome: Outcome::Done("312 berichten: 18 vragen, 4 keer spam. Meest gevraagd: \"welke microfoon gebruik je?\"") },
    Step { agent: "boekhouding", task: "Inkomsten van deze maand boeken", outcome: Outcome::Done("Twitch-uitbetaling, YouTube-advertentie-inkomsten en 1 sponsordeal geboekt") },
    Step { agent: "marketing", task: "Shorts inplannen voor deze week", outcome: Outcome::Fail("Inplannen op TikTok kan nog niet: daar is nog geen koppeling voor") },
    Step { agent: "finance", task: "Inkomsten per platform berekenen", outcome: Outcome::Done("YouTube 46%, Twitch 31%, sponsors 23% van de inkomsten deze maand") },
    Step { agent: "marketing", task: "Livestream van zaterdag aankondigen", outcome: Outcome::Spend { title: "Meta-advertentie voor de livestream", detail: "Bereik volgers die de vorige stream misten. Voorstel: €15 vandaag.", cents: 1_500, platform: "meta_ads" } },
    Step { agent: "video", task: "Thumbnail maken voor de nieuwe video", outcome: Outcome::Fail("Geen AI-afbeeldingsmaker ingesteld; maak de thumbnail in GIMP of Krita") },
];

/// Developer Edition: klantprojecten, uren, facturen en zichtbaarheid (alleen agents van deze editie).
pub const DEVELOPER_SCENARIO: &[Step] = &[
    Step { agent: "assistent", task: "Planning van vandaag maken", outcome: Outcome::Done("3 blokken ingepland: bugfix klantportaal (2 uur), code review (1 uur), offerte nieuwe app (1 uur)") },
    Step { agent: "facturatie", task: "Uren van september factureren", outcome: Outcome::Action { title: "Factuur versturen aan 'Bakkerij De Molen'", detail: "32 uur ontwikkeling webapp à €85 = €2720 + 21% btw = €3291,20.", cents: Some(329_120) } },
    Step { agent: "boekhouding", task: "Abonnementen van deze maand boeken", outcome: Outcome::Done("Hosting, domeinnamen en 2 software-abonnementen geboekt als bedrijfskosten (€64,30)") },
    Step { agent: "marketing", task: "Portfolio-update aankondigen", outcome: Outcome::Spend { title: "Instagram-bericht over je nieuwe klantcase promoten", detail: "Laat ondernemers in je regio je nieuwste project zien. Voorstel: €20 promotie vandaag.", cents: 2_000, platform: "meta_ads" } },
    Step { agent: "finance", task: "Uurtarief en bezetting berekenen", outcome: Outcome::Done("Bezetting deze maand 71% (113 van 160 uur); gemiddeld €83 per gefactureerd uur") },
    Step { agent: "ceo", task: "Openstaande facturen controleren", outcome: Outcome::Fail("1 factuur 14 dagen te laat (€1210). Stuur zelf een herinnering; dat doet de agent nog niet automatisch") },
    Step { agent: "marketing", task: "Zoekwoorden voor 'freelance developer' onderzoeken", outcome: Outcome::Spend { title: "Google Ads-test voor 'app laten maken'", detail: "Kleine test van 1 week om aanvragen te meten. Voorstel: €35 vandaag.", cents: 3_500, platform: "google_ads" } },
    Step { agent: "assistent", task: "Weekoverzicht voor de klant schrijven", outcome: Outcome::Done("Concept-update klaar: 5 opgeloste punten, 2 open vragen voor de klant") },
    Step { agent: "boekhouding", task: "Btw-aangifte voorbereiden", outcome: Outcome::Done("Kwartaaloverzicht klaar: €4120 btw ontvangen, €310 voorbelasting") },
];

/// Marketing Edition: campagnes voor klanten, content, rapportages en facturen (alleen agents van deze editie).
pub const MARKETING_SCENARIO: &[Step] = &[
    Step { agent: "marketing", task: "Campagnes van gisteren vergelijken", outcome: Outcome::Done("Klant 'Fietsenmaker Jansen': rendement 3,1 (doel 2,5); klant 'Yogastudio Licht': 1,4, onder het doel") },
    Step { agent: "marketing", task: "Budget verschuiven naar de best lopende campagne", outcome: Outcome::Spend { title: "Meta Ads-dagbudget 'Fietsenmaker Jansen' verhogen", detail: "Rendement 24% boven doel. Voorstel: €40 extra vandaag.", cents: 4_000, platform: "meta_ads" } },
    Step { agent: "video", task: "Advertentievideo's in drie formaten maken", outcome: Outcome::Done("Video van 20 seconden gemaakt als 9:16 (Reels/TikTok), 1:1 (feed) en 16:9 (YouTube)") },
    Step { agent: "assistent", task: "Maandrapport voor 'Yogastudio Licht' voorbereiden", outcome: Outcome::Done("Concept klaar: bereik +18%, 42 aanvragen via het formulier, kosten per aanvraag €6,10") },
    Step { agent: "facturatie", task: "Beheerfee van oktober factureren", outcome: Outcome::Action { title: "Factuur versturen aan 'Fietsenmaker Jansen'", detail: "Campagnebeheer oktober: €650 + 21% btw = €786,50.", cents: Some(78_650) } },
    Step { agent: "marketing", task: "Zoekcampagne voor 'yoga beginners' testen", outcome: Outcome::Spend { title: "Google Ads-test 'yoga voor beginners'", detail: "Test van 5 dagen voor de nieuwe beginnerscursus. Voorstel: €25 vandaag.", cents: 2_500, platform: "google_ads" } },
    Step { agent: "marketing", task: "Posts van volgende week inplannen", outcome: Outcome::Fail("Inplannen op Instagram en TikTok kan nog niet: daar is nog geen koppeling voor. De teksten staan klaar als concept") },
    Step { agent: "boekhouding", task: "Advertentiekosten doorbelasten", outcome: Outcome::Done("Meta- en Google-kosten van oktober per klant geboekt (€1.284,20), klaar om door te belasten") },
    Step { agent: "finance", task: "Winst per klant berekenen", outcome: Outcome::Done("Fietsenmaker Jansen: 62% marge; Yogastudio Licht: 38% (veel extra uren in oktober)") },
    Step { agent: "ceo", task: "Weekoverzicht maken", outcome: Outcome::Done("2 klanten boven doel, 1 eronder; 2 goedkeuringen open; geen uitgaven boven de limiet") },
];

/// Business Edition: administratie, uren, facturen en klantcontact (alleen agents van deze editie).
pub const BUSINESS_SCENARIO: &[Step] = &[
    Step { agent: "assistent", task: "Agenda en taken voor vandaag ordenen", outcome: Outcome::Done("Belangrijkst vandaag: offerte voor Van Dijk Advies (deadline 17:00), daarna 2 klantvragen beantwoorden") },
    Step { agent: "klantenservice", task: "Nieuwe e-mails van klanten lezen", outcome: Outcome::Done("6 e-mails: 4 concept-antwoorden klaargezet, 2 doorgestuurd naar jou (vraag over een offerte en een klacht)") },
    Step { agent: "facturatie", task: "Uren van oktober factureren", outcome: Outcome::Action { title: "Factuur versturen aan 'Van Dijk Advies'", detail: "24:30 uur advies à €95 = €2.327,50 + 21% btw = €2.816,28.", cents: Some(281_628) } },
    Step { agent: "boekhouding", task: "Bonnetjes en bankafschriften verwerken", outcome: Outcome::Done("23 transacties geboekt; 3 bonnetjes ontbreken nog (tankstation, kantoorartikelen, lunch met klant)") },
    Step { agent: "finance", task: "Liquiditeit voor de komende maand berekenen", outcome: Outcome::Done("Verwacht saldo eind november €8.420; grootste uitgave: btw-aangifte (€2.950) op 31 oktober") },
    Step { agent: "facturatie", task: "Openstaande facturen controleren", outcome: Outcome::Action { title: "Betalingsherinnering sturen aan 'Bouwbedrijf Kok'", detail: "Factuur 2026-0041 (€1.452,00) is 12 dagen te laat.", cents: Some(145_200) } },
    Step { agent: "boekhouding", task: "Btw-aangifte van het derde kwartaal voorbereiden", outcome: Outcome::Done("Overzicht klaar: €4.380 btw ontvangen, €1.430 voorbelasting, te betalen €2.950") },
    Step { agent: "klantenservice", task: "Klacht over levertijd beantwoorden", outcome: Outcome::Fail("Antwoord niet verstuurd: bij klachten beslis jij zelf. Het concept staat klaar") },
    Step { agent: "ceo", task: "Weekoverzicht maken", outcome: Outcome::Done("Omzet deze week €3.940; 31 uur gewerkt waarvan 26 declarabel; 2 facturen wachten op betaling") },
];

/// Design Edition: een kleine ontwerpstudio (alleen agents die deze editie toont).
pub const DESIGN_SCENARIO: &[Step] = &[
    Step { agent: "assistent", task: "Deadlines van deze week op een rij zetten", outcome: Outcome::Done("Donderdag: huisstijl Bakkerij De Molen (2e proef); vrijdag: flyer Sportschool Fit opleveren") },
    Step { agent: "facturatie", task: "Logo-ontwerp Bakkerij De Molen factureren", outcome: Outcome::Action { title: "Factuur versturen aan 'Bakkerij De Molen'", detail: "Logo en huisstijl (2 proefrondes) €1.450 + 21% btw = €1.754,50.", cents: Some(175_450) } },
    Step { agent: "marketing", task: "Portfolio-post voor Instagram en LinkedIn voorbereiden", outcome: Outcome::Done("Concepttekst en 3 beeldformaten klaar (1080×1080, 1080×1350, 1200×627); plaatsen doe jij") },
    Step { agent: "boekhouding", task: "Abonnementen en lettertypen boeken", outcome: Outcome::Done("Fontlicentie (€89, buitenland, btw verlegd) en stockfoto's (€29) geboekt") },
    Step { agent: "video", task: "Korte presentatievideo van het nieuwe logo maken", outcome: Outcome::Done("15 seconden 9:16 met logo-animatie uit de PNG's; staat in Video's/ARNET") },
    Step { agent: "finance", task: "Uurtarief en winst per opdracht berekenen", outcome: Outcome::Done("Gemiddeld €71 per uur (doel €75); flyer Sportschool Fit kostte 3 uur meer dan begroot") },
    Step { agent: "facturatie", task: "Openstaande facturen controleren", outcome: Outcome::Action { title: "Betalingsherinnering sturen aan 'Sportschool Fit'", detail: "Factuur 2026-0017 (€605,00) is 9 dagen te laat.", cents: Some(60_500) } },
    Step { agent: "marketing", task: "Advertentie voor nieuwe klanten voorstellen", outcome: Outcome::Fail("Geen advertentie gestart: het budget voor advertenties staat op €0. Pas het aan bij Agents als je wilt") },
    Step { agent: "ceo", task: "Weekoverzicht maken", outcome: Outcome::Done("Omzet deze week €2.180; 28 uur gewerkt waarvan 22 declarabel; 3 offertes uitstaan (€6.400)") },
];

/// Education Edition: een zelfstandige trainer en coach (alleen agents die deze editie toont).
pub const EDUCATION_SCENARIO: &[Step] = &[
    Step { agent: "assistent", task: "Lesweek op een rij zetten", outcome: Outcome::Done("Dinsdag: incompany-training Timemanagement bij Gemeente Oosterhout (dag 2); donderdag: 3 coachgesprekken; vrijdag: webinar opnemen") },
    Step { agent: "klantenservice", task: "Vragen van deelnemers beantwoorden", outcome: Outcome::Done("5 e-mails: 4 concept-antwoorden klaargezet (route, hand-out, certificaat), 1 doorgestuurd naar jou (vraag over een maatwerktraining)") },
    Step { agent: "facturatie", task: "Training Timemanagement factureren", outcome: Outcome::Action { title: "Factuur versturen aan 'Gemeente Oosterhout'", detail: "2 trainingsdagen à €1.250 = €2.500, vrijgesteld van btw (CRKBO).", cents: Some(250_000) } },
    Step { agent: "video", task: "Uitlegvideo voor de online module knippen", outcome: Outcome::Done("Webinar-opname van 52 minuten in 6 korte video's van 4–9 minuten gezet, met ondertitels; staan in Video's/ARNET") },
    Step { agent: "marketing", task: "Nieuwe open training aankondigen", outcome: Outcome::Done("LinkedIn-post en nieuwsbrieftekst voor 'Grip op je agenda' (14 november) klaar; plaatsen doe jij") },
    Step { agent: "boekhouding", task: "Zaalhuur en lesmateriaal boeken", outcome: Outcome::Done("Zaalhuur De Linde (€180 + 21% btw) en drukwerk werkboeken (€96 + 9% btw) geboekt") },
    Step { agent: "finance", task: "Bezetting en omzet per training berekenen", outcome: Outcome::Done("Open trainingen gemiddeld 9 van 12 plekken bezet; incompany levert per dag €410 meer op") },
    Step { agent: "marketing", task: "Advertentie voor de open training voorstellen", outcome: Outcome::Fail("Geen advertentie gestart: het budget voor advertenties staat op €0. Pas het aan bij Agents als je wilt") },
    Step { agent: "ceo", task: "Weekoverzicht maken", outcome: Outcome::Done("Omzet deze week €3.150; 3 lesdagen en 6 coachuren; 2 offertes voor incompany-trainingen uitstaan (€7.500)") },
];

/// Media Edition: een kleine podcast- en videoproductie (alleen agents die deze editie toont).
pub const MEDIA_SCENARIO: &[Step] = &[
    Step { agent: "assistent", task: "Opnameweek plannen", outcome: Outcome::Done("Dinsdag: opname aflevering 13 met gast (studio De Kelder); donderdag: montage; vrijdag 07:00: aflevering 12 live") },
    Step { agent: "video", task: "Korte clips van aflevering 12 maken", outcome: Outcome::Done("5 clips van 30–55 seconden in 9:16 met ondertitels uit de opname; staan in Video's/ARNET") },
    Step { agent: "marketing", task: "Aflevering 12 aankondigen", outcome: Outcome::Done("Shownotes, LinkedIn-post en nieuwsbrieftekst met de hoofdstukken klaar; plaatsen doe jij") },
    Step { agent: "facturatie", task: "Bedrijfspodcast voor Bouwgroep Jansen factureren", outcome: Outcome::Action { title: "Factuur versturen aan 'Bouwgroep Jansen'", detail: "4 afleveringen opnemen en monteren à €450 = €1.800 + 21% btw = €2.178,00.", cents: Some(217_800) } },
    Step { agent: "stream", task: "Live-opname van vrijdag voorbereiden", outcome: Outcome::Done("Titel, beschrijving en checklist klaar; OBS-scène 'Studio 2 camera's' gecontroleerd") },
    Step { agent: "boekhouding", task: "Apparatuur en abonnementen boeken", outcome: Outcome::Done("Microfoon (€189 + 21% btw), muziekbibliotheek (€15, buitenland, btw verlegd) en hosting (€12) geboekt") },
    Step { agent: "finance", task: "Opbrengst per aflevering berekenen", outcome: Outcome::Done("Sponsoring €350 per aflevering; montage kost gemiddeld 5,5 uur; klantproducties leveren €82 per uur op") },
    Step { agent: "marketing", task: "Advertentie voor de podcast voorstellen", outcome: Outcome::Fail("Geen advertentie gestart: het budget voor advertenties staat op €0. Pas het aan bij Agents als je wilt") },
    Step { agent: "ceo", task: "Weekoverzicht maken", outcome: Outcome::Done("Omzet deze week €2.640; 2 afleveringen gepubliceerd; luisteraars +8% ten opzichte van vorige week") },
];

/// Het demo-scenario van een editie (onbekende edities: het E-commerce-scenario).
pub fn scenario(edition_id: &str) -> &'static [Step] {
    match edition_id {
        "creators" => CREATORS_SCENARIO,
        "developer" => DEVELOPER_SCENARIO,
        "marketing" => MARKETING_SCENARIO,
        "business" => BUSINESS_SCENARIO,
        "design" => DESIGN_SCENARIO,
        "education" => EDUCATION_SCENARIO,
        "media" => MEDIA_SCENARIO,
        _ => SCENARIO,
    }
}

/// De volgende stap: het scenario wordt steeds opnieuw doorlopen.
pub fn step(edition_id: &str, n: i64) -> &'static Step {
    let s = scenario(edition_id);
    &s[(n.max(0) as usize) % s.len()]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_scenario_only_uses_agents_of_its_edition() {
        for id in ["e-commerce", "creators", "developer", "marketing", "business", "design", "education", "media"] {
            let f = tempfile::NamedTempFile::new().unwrap();
            std::fs::write(f.path(), format!("ID={id}\n")).unwrap();
            let edition = crate::edition::load(f.path());
            for s in scenario(id) {
                assert!(edition.shows_agent(s.agent), "{id}: agent {} hoort niet bij deze editie", s.agent);
                if let Outcome::Spend { platform, .. } = s.outcome {
                    assert!(["meta_ads", "google_ads", "tiktok_ads", "leveranciers"].contains(&platform));
                }
            }
        }
        assert_eq!(step("creators", 0).agent, "stream");
        assert_eq!(step("developer", 0).agent, "assistent");
        assert_eq!(step("marketing", 0).agent, "marketing");
        assert_eq!(step("business", 0).agent, "assistent");
        assert_eq!(step("onbekend", 0).agent, SCENARIO[0].agent);
    }
}
