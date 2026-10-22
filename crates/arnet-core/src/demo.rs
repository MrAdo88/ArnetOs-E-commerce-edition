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

/// Het demo-scenario van een editie (onbekende edities: het E-commerce-scenario).
pub fn scenario(edition_id: &str) -> &'static [Step] {
    match edition_id {
        "creators" => CREATORS_SCENARIO,
        "developer" => DEVELOPER_SCENARIO,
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
        for id in ["e-commerce", "creators", "developer"] {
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
        assert_eq!(step("onbekend", 0).agent, SCENARIO[0].agent);
    }
}
