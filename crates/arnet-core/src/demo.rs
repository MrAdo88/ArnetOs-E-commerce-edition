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
    Step { agent: "shopify", task: "Voorraad controleren", outcome: Outcome::Done("3 producten bijna uitverkocht: Bamboe telefoonhoes (4), Yogamat Pro (6), Glazen fles (2)") },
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

/// De volgende stap: het scenario wordt steeds opnieuw doorlopen.
pub fn step(n: i64) -> &'static Step {
    &SCENARIO[(n.max(0) as usize) % SCENARIO.len()]
}
