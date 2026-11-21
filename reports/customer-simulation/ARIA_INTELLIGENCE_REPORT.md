# ARIA als bedrijfsassistent

Stand 21-11-2026. **Eerlijk vooraf:** ARIA is in deze ronde alleen getest **zonder AI-model**. Een gratis lokaal
model is een grote download en die is in de testomgeving tegengehouden; een betaalde sleutel gebruik ik niet
zonder jouw akkoord. Daardoor is de intelligentie van ARIA zelf (taalbegrip, geheugen, delegeren) **niet
beoordeeld**. Wat hieronder staat, is wat wél vast te stellen was.

| Onderdeel | Oordeel | Toelichting |
|---|---|---|
| Natuurlijk taalbegrip | BLOCKED | Vraagt een AI-model |
| Geheugen | BLOCKED | Idem. Wel gezien: gesprekken worden bewaard en zijn na een herstart terug te kiezen |
| Toolselectie | BLOCKED | Idem |
| Agentdelegatie | BLOCKED | Idem |
| Contextbewustzijn | BLOCKED | Idem |
| Correctheid en eerlijkheid | PASS (zonder AI) | ARIA verzon in geen enkel geval een antwoord of een voltooide taak. Zes verschillende vragen gaven steeds de eerlijke melding dat er geen AI is |
| Zelfstandig handelen | PARTIAL | Directe opdrachten werken zonder AI: "Open instellingen" opende het scherm en werd vastgelegd in het actielogboek |
| Foutdiagnose | FAIL | "Mijn AI werkt niet" kan ARIA niet zelf uitzoeken of oplossen; zij meldt alleen dat het niet lukt |
| Gebruiksvriendelijkheid | FAIL → deels hersteld | De melding was een lange dubbele foutregel (ARIA-002, hersteld). Het gespreksvak is op een laptopscherm één regel hoog (UX-006, open) |
| Geen stille betaalde AI | PASS | Zonder gekoppelde sleutel is er niets aangeroepen; AI-gebruik bleef € 0,00. De instelling "Alleen gratis AI op deze computer" bestaat |
| Stem | BLOCKED | Geen microfoon en geen model; "Spraak nog niet beschikbaar" stond eerlijk in beeld |
| Internet opzoeken | BLOCKED | Vraagt een AI-model |

## De gevoerde gesprekken (letterlijk)

Vóór het herstel, op elke vraag hetzelfde antwoord:

> "Het lukte me nu niet om te antwoorden: Geen OpenAI API-sleutel ingesteld: OpenAI is niet gekoppeld en wordt
> daarom niet gebruikt (Instellingen → AI). Er is nog geen AI gekoppeld: koppel er een bij Instellingen → AI
> (Ollama op je eigen computer is gratis)."

Gevraagd: "Hoi ARIA, hoe gaat mijn bedrijf vandaag?", "Hoe koppel ik mijn Shopify-winkel?", "Welke taken lopen
nog?", "Laat zien wat de andere agents aan het doen zijn". Alleen "Open instellingen" werkte ("Gelukt —
Instellingen is geopend").

Na het herstel (opnieuw getest in de echte app):

> "Ik kan nog niet antwoorden, want er is nog geen AI gekoppeld. Kies er een bij Instellingen → AI: gratis op je
> eigen computer (Ollama) of een AI-dienst met je eigen sleutel. Typ "Open instellingen" en ik breng je erheen;
> dat werkt ook zonder AI."

## Het grootste gat: ARIA helpt niet als je vastloopt

Juist de klant die nog niets heeft ingesteld, heeft hulp nodig, en juist dan kan ARIA niets. Vragen als "Welke
taken lopen nog?", "Wat wacht op mijn akkoord?" en "Is mijn winkel gekoppeld?" hebben een antwoord dat gewoon in
ARNET zelf staat; daar is geen AI-model voor nodig (ARIA-001). Voorstel: ARIA een vaste set antwoorden geven voor
status- en hulpvragen, binnen het ene brein. Dat is een ontwerpbesluit voor jou.

## Wat nodig is om ARIA echt te beoordelen

Eén van deze twee, met jouw akkoord:

1. Een gratis lokaal model in de testomgeving (Ollama met een klein model, ongeveer 2 tot 5 GB downloaden, geen kosten).
2. Een tijdelijke betaalde sleutel met een laag uitgavenplafond, door jou zelf in de app ingevuld.

Daarna kunnen de scenario's A tot en met F en de lijst met natuurlijke zinnen ("Ja, doe maar", "Nee, toch niet",
"Ik bedoelde mijn andere webshop") echt worden gedraaid.
