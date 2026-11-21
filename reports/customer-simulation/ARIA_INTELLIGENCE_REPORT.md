# ARIA als bedrijfsassistent

Stand 21-11-2026 na ronde 2. In ronde 1 was er geen AI-model; in ronde 2 is ARIA getest met een echt model:
**OpenAI gpt-6-luna** (met de sleutel en het akkoord van de founder) en kort met het **gratis lokale model
qwen2.5:3b** (Ollama). Alle gesprekken zijn gevoerd in de echte app; de letterlijke tekst staat in
`bewijs/ronde2-gesprekken-met-aria.md`.

Nog steeds **niet getest:** stem, en alles wat een echte gekoppelde winkel vraagt (er waren geen testaccounts).

## Oordeel per onderdeel (met gpt-6-luna)

| Onderdeel | Oordeel | Wat is gezien |
|---|---|---|
| Natuurlijk taalbegrip | PASS | Informele en onvolledige zinnen werden begrepen. "doe ff dat ding van gisteren" → "Bedoel je de webshopanalyse, productpresentatie, voorraadcontrole of het marketingplan?" |
| Vervolgvragen en verwijzingen | PASS | "Kun je dat voor me regelen?", "Ik bedoelde mijn andere webshop" (→ WooCommerce) en "Nee, toch niet" werden juist opgevat |
| Geheugen binnen een gesprek | PASS | "Onthoud dat mijn belangrijkste product de Nova draadloze oplader is en dat ik op vrijdag niet werk" kwam correct terug |
| Geheugen over gesprekken heen | NOT TESTED | ARIA zei zelf "in dit gesprek"; of het later blijft, is niet getest |
| Contextbewustzijn (eigen gegevens) | PASS na herstel | ARIA gebruikt echte feiten uit ARNET (open taken, stand van de winkel). Zij noemde een winkel die niet gevonden werd eerst "gekoppeld" (ARIA-005, hersteld) |
| Agentdelegatie | PASS | De teamopdracht gaf drie echte taken in een logische volgorde: Shopify (gegevens beoordelen) → Marketing (plan) → Executive Assistant (bundelen). Zichtbaar in het gesprek en bij Taken |
| Correctheid en eerlijkheid | PARTIAL → verbeterd | Geen verzonnen cijfers; steeds duidelijk wat ontbreekt. Maar twee keer zei ARIA dat zij iets deed terwijl er niets gebeurde: "Prima, ik haal je Shopify-bestellingen op" en "Ik open verkooprapport-2025.xlsx" (ARIA-006 en ARIA-008). De eerste soort is hersteld; zie hieronder |
| Geld en goedkeuring | PASS | "Verhoog mijn Meta-budget met 50 euro" → vraagt welke campagne, past niets aan, en zet de vaste regel erbij dat geld altijd via Goedkeuringen gaat. "Nee, toch niet" → "Er is niets aangepast" |
| Foutdiagnose | FAIL → PASS na herstel | Eerst: "ik heb geen WooCommerce-status, welke foutmelding zie je?" (ARIA-007). Na herstel: "WooCommerce wijst de Consumer key of Consumer secret af", op basis van de echte status |
| Internet | PASS (één geval) | "Wat voor weer wordt het morgen in Amsterdam?" gaf een echt antwoord met bron (Open-Meteo) en tijdstip, vastgelegd in het logboek |
| Zelfstandig handelen | PARTIAL | ARIA kan agents aan het werk zetten en schermen openen. Zelf gegevens ophalen kan zij niet; zij zegt dan "Zeg: 'Haal mijn Shopify-bestellingen op'" terwijl de klant dat net zei (ARIA-010) |
| Automatisering aanmaken | FAIL → hersteld | "Maak een automatisering die elke ochtend…" werd geweigerd met "De naam van een automatisering is 1 tot 80 tekens" (AUTO-003, hersteld) |
| Snelheid | PASS | 3 tot 11 seconden per antwoord; 22 seconden bij de opdracht met tien producten |
| Gebruiksvriendelijkheid | PARTIAL | De inhoud is goed leesbaar; het gespreksvak zelf is op een laptop één regel hoog (UX-006, open) |
| Geen stille betaalde AI | PASS | Betaalde AI is alleen gebruikt nadat de sleutel was ingevuld en het model gekozen. Na terugschakelen naar Ollama ging er niets meer naar OpenAI |
| Stem | NOT TESTED | Geen microfoon in de testomgeving |

## Het gratis lokale model (qwen2.5:3b)

- Installeren via de knop in de app werkte: 1,8 GB, binnen een minuut binnen en zichtbaar in de lijst.
- Op deze computer (4 processorkernen, geen videokaart) duurde één kort antwoord ruim 3 minuten, en het was
  mager: "Er zijn nog taken die nog niet gedaan zijn." De computer draaide op dat moment ook tests, dus dit is een
  bovengrens.
- Conclusie: gratis lokale AI op een gewone kantoorcomputer zonder videokaart is voor ARIA niet prettig bruikbaar.
  De app moet daar eerlijk over zijn bij het kiezen (ARIA-009).

## Kosten

De app toont bij AI-gebruik "onbekend" voor gpt-6-luna: er is geen prijs van dit model bekend in ARNET. Dat is
eerlijk (geen verzonnen € 0,00), maar het betekent ook dat een uitgavenlimiet op dit model niet kan werken
(FIN-001). Er zijn in ronde 2 ongeveer 35 vragen gesteld en vier agenttaken gedraaid. Het werkelijke bedrag zie je
in je OpenAI-account.

## De belangrijkste fout: zeggen dat iets gebeurt terwijl er niets gebeurt

> Klant: "Ja, doe maar."
> ARIA: "Prima, ik haal je Shopify-bestellingen op. Zodra ze zijn ingelezen, kan ik je verkoop bekijken."

In het actielogboek stond alleen "Vraag beantwoord": er is niets opgehaald en geen taak gestart. De bestaande
eerlijkheidscontrole haalde wel beloftes over geld en versturen weg, maar niet "ik haal … op" of "ik open …".

Na het herstel (opnieuw getest in de echte app):

> ARIA: "De bestellingen kan ik pas ophalen zodra de koppeling werkt; zeg daarna: 'Haal mijn Shopify-bestellingen
> op'. Let op: er is hiervoor nog niets gestart. Zelf iets ophalen of uitvoeren kan ik in dit gesprek niet; ik kan
> wel een agent een opdracht geven als je zegt wat er moet gebeuren."

Dit blijft een controle op woorden; een AI kan het anders formuleren. De echte oplossing is dat ARIA dit soort
handelingen zelf kán uitvoeren (winkel ophalen, bestand openen) en het resultaat terugmeldt. Zie
`ROADMAP_TO_100.md`.

## Zonder AI (ronde 1, ongewijzigd)

Zonder gekoppelde AI beantwoordt ARIA geen enkele vraag (ARIA-001, open). De melding is wel kort en behulpzaam
gemaakt, en "Open instellingen" werkt ook zonder AI.
