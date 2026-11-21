# Agents: wat is vastgesteld

Stand 21-11-2026. **Eerlijk vooraf:** geen enkele agent heeft in deze ronde een echte taak met een AI-model
uitgevoerd, omdat er geen AI-model beschikbaar was (zie `ARIA_INTELLIGENCE_REPORT.md`). Opdrachtbegrip,
toolgebruik, samenwerking, snelheid en zelf herstellen zijn daarom **niet beoordeeld**. Wat hieronder staat, is wat
zonder AI wél te zien en te testen was.

## Welke agents zijn er in de E-commerce Edition

Aangemaakt door de welkomstwizard (voorstel op basis van mijn antwoorden), plus de CEO-agent die er altijd is:

| Agent | Taak volgens de app | In de lijst uit de opdracht |
|---|---|---|
| CEO | Verdeelt taken, stelt prioriteiten, bewaakt prestaties | (coördinatie) |
| Shopify | Producten, voorraad, bestellingen en prijzen | Productmanagement, Voorraad, Ordermanagement (samen in één agent) |
| Marketing | Advertenties, social media, e-mailcampagnes en SEO | Marketing, SEO |
| Klantenservice | E-mail en chat beantwoorden | Klantenservice |
| Finance | Cashflow, winst per product, prognoses | Analytics (deels) |
| Facturatie | Facturen maken, versturen, herinneringen | - |
| Executive Assistant | Briefings en meldingen | - |

**Ontbreekt als aparte agent:** Voorraad, SEO, Analytics, Ordermanagement, Automatisering en Technische support.
Deels zijn dat taken van Shopify, Marketing en Finance; een agent die technische problemen onderzoekt
("mijn synchronisatie werkt niet") is er niet.

## Per onderdeel

| Vraag | Oordeel | Wat is gezien |
|---|---|---|
| Hoe wordt een agent aangemaakt? | PASS | Via de wizard (voorstel, startteam of zelf kiezen) en later bij Agents → "Agent toevoegen of archiveren" |
| Welk model krijgt hij? | PASS | "Aanbevolen (automatisch)"; daarnaast "Eén model voor alle agents" of per agent |
| Is dat model beschikbaar en getest? | PASS (controle werkt) | De app meldt zelf "7 met een AI die niet gekoppeld is" en laat geen agent werken met een AI zonder sleutel |
| Rechten eenvoudig instellen? | PARTIAL | "Aanbevolen rechten voor alle agents" met één knop; de details per agent zijn niet doorlopen |
| Status correct? | PASS | Rust, Wacht, Gepauzeerd (noodstop) kwamen overeen met de werkelijkheid |
| Veilig stoppen? | PASS | Noodstop: alle 7 direct gepauzeerd, vastgelegd in het logboek, hervatten werkt |
| Geen taak "klaar" zonder bewijs? | PASS (één geval) | De echte taak "Winkelgegevens ophalen" stond als "Mislukt" met de reden |
| Opdrachtbegrip | BLOCKED | "De AI kon de opdracht niet lezen" |
| Toolgebruik, externe platforms | BLOCKED | Geen AI en geen gekoppelde winkel |
| Samenwerking en delegeren | BLOCKED | Idem |
| Snelheid | BLOCKED | Idem |
| Zelf fouten herstellen | BLOCKED | Idem |

## Opvallend

- **Voorbeeldwerk tussen echt werk (UX-007).** In Taken, Goedkeuringen en het logboek verschenen doorlopend
  voorbeelden: "Meta Ads-dagbudget verhogen € 30", "12 facturen versturen € 2.418,90", "17 e-mails beantwoorden:
  15 beantwoord", "Nieuwe leverancier zoeken voor telefoonhoesjes — Mislukt". Ze zijn gelabeld als demo, maar voor
  een nieuwe klant lijkt het alsof agents al van alles doen. Dat maakt het lastig om echt en voorbeeld uit elkaar
  te houden.
- **De agentdienst kon stilvallen (CORE-001, hersteld).** Toen de sleutelkluis van de computer niet antwoordde,
  stond alles stil tot een herstart. Dat is opgelost en opnieuw getest.
- **Tellingen verschilden per plek** direct na de wizard: 13 in de zijbalk, "1 / 7" en "Actieve Agents (1)" op het
  dashboard (UX-004).

## Wat nodig is om de agents echt te beoordelen

Een AI-model (gratis lokaal of een tijdelijke sleutel) en minstens één testwinkel. Dan kan de opdracht
"Analyseer mijn webshop, verbeter mijn productpresentatie, onderzoek mijn voorraadproblemen, maak een marketingplan
en verdeel het werk" echt gedraaid worden, met controle op dubbel werk, wachten en bewijs per taak.
