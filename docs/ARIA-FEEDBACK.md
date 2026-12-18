# ARIA over zichzelf: interview en bouwplan (1 december 2026)

Op verzoek van de founder heeft Claude in ARNET Desktop (v0.24.53, Creators Edition) met ARIA gepraat. Drie vragen,
telkens met doorvragen: **hoe kan ARIA beter, hoe kan ARNET Brain beter, en hoe kan haar autonomie beter?**
Hieronder staat wat ARIA zei (samengevat, in haar eigen woorden waar het kan) en wat daarvan gebouwd wordt.

## Eerst: twee dingen die het gesprek in de weg zaten

1. **De CEO-agent had een wachttijd van 5 seconden** (Shopify ook). Elk antwoord van Claude werd daardoor afgebroken
   met "Claude antwoordde niet op tijd". Intussen staat de CEO op 420 s en Shopify op 120 s.
2. **Op het lokale model `dunky:premium` weigerde ARIA over zichzelf te praten** ("Hierover wil ik niets beweren: ik
   draai nu op ollama (dunky:premium)"). Die zin staat niet in de code van ARNET; het model zelf zegt dit. Voor het
   interview is de standaard-AI tijdelijk op Claude Opus 5.5 gezet (met akkoord van de founder) en daarna teruggezet
   op `dunky:premium`. Dit is ook feedback: het eigen model weigert eerlijke vragen over zichzelf.

## 1. Hoe kan ARIA beter?

Eerste antwoord: vooral dingen die de gebruiker zelf kan instellen (geheugen goedkeuren, rol en stijl via de
Verbeterlus, model per agent, koppelingen, automatiseringen). Na doorvragen, over haar eigen gedrag en code:

| Punt | Voorbeeld van ARIA | Wat beter moet |
|---|---|---|
| Kan niet terugkijken naar eerdere gesprekken | "Je vraagt nu waar het misging, en ik kan dat niet nagaan." | Een doorzoekbaar log van gesprekken en uitkomsten; antwoorden markeren als goed of fout. |
| Vult een open vraag te snel zelf in | "Hoe verbeter ik je" las ze als "wat kan ik instellen". | Bij een open vraag eerst nagaan of het over gebruik of over het systeem gaat (vast testgeval). |
| Geheugenvoorstellen stapelen zich op (21) | Te snel voorstellen, dubbels, alleen af te handelen via het Geheugen-scherm, verlopen nooit. | Strengere drempel, dubbels samenvoegen, doorlopen in de chat, voorstellen laten vervallen. |
| Cijfers zijn een momentopname | "20 voorstellen" in het ene bericht, "21" in het volgende. | Bij elk getal de stand van dat moment noemen. |
| Ziet niet wat er na het uitzetten van werk gebeurt | Weet pas iets als de uitkomst in het gesprek komt. | Een handeling om de status van taken en goedkeuringen op te vragen. |
| Geen marktkennis met bron | Bij branchecijfers alleen "grofweg". | Standaard een zoekopdracht voorstellen of uitvoeren. |

**ARIA's eigen top 2:** (1) geheugenvoorstellen doorlopen en opschonen in de chat, (2) antwoorden markeren als goed
of fout, met terugvinden en evaluaties daarop.

## 2. Hoe kan ARNET Brain beter?

| Punt | Nu | Beter |
|---|---|---|
| Modelkeuze per vraag, ook in de cloud | Alleen bij Ollama "auto" per vraag; in de cloud krijgt "hoi" evenveel rekenkracht als een ROAS-berekening. | Korte vragen naar een licht model, rekenwerk en code naar het zware; in de chat zien welk model antwoordde. |
| Meer gebeurtenissen | Vier gebeurtenissen (lage voorraad, factuur betaald, offerte geaccepteerd, nieuwe klant), alle vier uit. | Ook "bestelling geannuleerd", "factuur te laat", "product uitverkocht"; altijd als voorstel bij Goedkeuringen; aanzetten vanuit de chat. |
| **Koppelingen zelf controleren** (ARIA's keuze) | Google-sleutel aanwezig maar niet gecontroleerd. | Vier standen: niet gekoppeld · sleutel aanwezig, niet getest · werkt (echte leesaanroep gelukt) · werkt, maar rechten ontbreken. Test leest alleen, verstuurt nooit iets. Draait na koppelen, bij opstarten en vlak voor gebruik als de laatste test oud is. Eén bureaubladmelding bij werkt → kapot. Chatzin: "controleer mijn koppelingen". |
| Bronregel onder antwoorden | Je ziet niet welke feiten zijn meegegeven. | Bronsoorten: koppeling (met tijd), administratie, winkelvoorwaarden/kennisbank, goedgekeurd geheugen, eigen opgave, internet (met link), eigen inschatting (altijd gemarkeerd). Kort altijd bij cijfers en feiten, weg bij groeten en uitleg, details op "waar komt dat vandaan?". |

## 3. Hoe kan de autonomie beter?

Uitgangspunt van ARIA: meer zelfstandigheid bij lezen, voorbereiden en controleren; **geen** bij geld. Betalingen,
budgetten, sleutels en verwijderen blijven altijd via Goedkeuringen.

| Punt | Nu | Beter |
|---|---|---|
| Langer doorwerken bij alleen-lezen | Hooguit 4 handelingen achter elkaar. | ±10 leesstappen per vraag (inschatting, niet getest); eerder stoppen als er niets nieuws bijkomt; bij de grens eerlijk zeggen wat wel en niet is nagegaan. Geldt alleen voor lezen. |
| **Na een actie zelf nacontroleren** (ARIA's keuze) | Een geweigerde Shopify-wijziging merk je pas later. | Na elke goedgekeurde of routine-actie de stand teruglezen (meteen; bij acties die doorwerken na een paar minuten nog eens; routines ook aan het eind van de dag). Bij mislukken: hooguit één keer opnieuw bij acties waar herhalen geen kwaad kan (prijs/voorraad op een vaste waarde); **nooit** opnieuw bij mail, facturen, posts of budget — dan alleen melden. Bij twijfel = mislukt. Zichtbaar bij de actie (Gedaan / Mislukt / Onzeker), in de chat waar is goedgekeurd, en bij een routine ook als bureaublad- of WhatsApp-melding. |
| Routines voor voorbereidend werk | Routines mogen alleen prijs en voorraad aanpassen. | Ook concepten (herinneringen, antwoordmails, rapporten), gebundeld bij Goedkeuringen. |
| Zelf voorstellen om iets aan te zetten | ARIA wacht tot de gebruiker de gebeurtenissen ontdekt. | Na herhaald handmatig vragen één keer voorstellen, eerlijk over wat het doet. |
| Inzicht en een rem | Wat een routine deed, zie je niet overzichtelijk. | Dagelijkse samenvatting "dit deed ik zelf" met waarom; pauzeknop en vertrouwensniveau per agent. |

## Bouwplan

De founder gaf op 1 december akkoord voor het hele plan ("je mag helemaal doorwerken en zelf keuzes maken"). Alles staat op de
werktak `claude/aria-geheugen-in-chat`; samenvoegen in `main` en een release wachten op een apart akkoord.

| Fase | Wat | Status |
|---|---|---|
| 1 | Geheugenvoorstellen doorlopen in de chat, geen dubbele voorstellen, vervallen na 30 dagen (ARIA's punt 1) | ✅ gebouwd (B394) |
| 2 | Antwoorden markeren als goed of fout → testgeval in Evaluaties, "welke antwoorden heb ik gemarkeerd?" (ARIA's punt 2) | ✅ gebouwd (B395) |
| 3 | "Controleer mijn koppelingen" met vier standen (plus "werkt niet") en alleen-lezen testaanroepen (Brain-keuze) | ✅ gebouwd (B396 + B414): AI-aanbieders, winkels én echte alleen-lezen proeven voor Meta Ads, Notion, Google en Microsoft; eenmalige melding bij `werkt` → `werkt niet`, automatische opstartcontrole (elke 6 uur) en knop **Koppelingen nu controleren** in Apps |
| 4 | Nacontrole na elke goedgekeurde of routine-actie (autonomie-keuze) | ✅ (B397 + B417): direct teruglezen + uitgestelde tweede controle (≥ 5 min, waardeert `onzeker` op of meldt afwijking) + eind-van-de-dagcontrole vanaf 18:00 voor winkelroutines + knop **Nacontrole nu uitvoeren** en *"hoe staan mijn acties?"*. Automatisch opnieuw schrijven bewust niet (B204) |
| 5 | Bronregel onder antwoorden met cijfers en feiten | ✅ gebouwd (B399): 7 bronsoorten, uitklapbare bronregel onder berichten met cijfers/feiten (weg bij groeten/uitleg) en direct antwoord op "waar komt dat vandaan?" zonder AI |
| 6 | Meer leesstappen per vraag | ✅ gebouwd (B400): 8 als alles alleen leest, anders 4; automatische vervolgbeurten (betaalde AI-aanroepen) bewust nog 3 |
| 7 | Extra gebeurtenissen (*factuur te laat*, *product uitverkocht*, *bestelling geannuleerd*) & "dit deed ik zelf"-samenvatting met pauzerem | ✅ gebouwd (B401): 3 extra gebeurtenissen standaard uit (altijd concept/Goedkeuringen), dagoverzicht `self_done_today` met reden in UI, briefing en chat (*"wat deed je zelf vandaag?"*) |
| 8 | Modelkeuze per vraag in de cloud (`model = "auto"`) + modelbadge in de chat | ✅ gebouwd (B402): korte vragen naar licht model, ROAS/rekenwerk/code naar sterk model binnen dezelfde aanbieder; model zichtbaar onder elk AI-antwoord (weg zonder AI) |
| 9 | Concepten als routine | ✅ (B406): bestond al (herinneringen bij te late facturen, conceptantwoorden op klantmails, dagelijkse briefing, automatiseringen); ARIA weet het nu en wijst je de weg. Daarbovenop (B409): een automatisering kan haar resultaat als mail klaarzetten bij Goedkeuringen (keuze per automatisering, vaste ontvanger + Gmail/Outlook, gebundeld onder "Concepten van routines", versturen alleen na goedkeuring per mail; niet bij noodstop of pauze) |
| 10 | Gebeurtenissen in de ARIA-chat, proactieve voorstellen om gebeurtenissen aan te zetten & mailconcepten gebundeld naar Goedkeuringen | ✅ gebouwd (B408): *"toon mijn gebeurtenissen"* / *"zet gebeurtenis … aan/uit"* (met bevestiging), proactieve `event_suggestions` op echte data/herhaalde vragen (1-klik Aanzetten of Negeren) en gebundeld klaarzetten bij Goedkeuringen via `event_mail_propose_bundle` (verstuurt nooit zelf) |
| 11 | Terugkijken en zoeken in eerdere gesprekken en uitkomsten (ARIA's §1 punt 1) | ✅ gebouwd (B419): *"zoek in eerdere gesprekken naar …"* / *"waar hadden we het eerder over bij …?"* direct zonder AI, plus veilige alleen-lezen handeling `eerdere_gesprekken_zoeken` in Brain Core met geheimen-filter, prompt-injectiegrens, bronvermelding (*"Eerder gesprek (#id)"*) en 1-klik **Open gesprek**-knoppen |

## Wat bij het bouwen bleek

- **Het teruglezen na een winkelwijziging bestond al** (Shopify, WooCommerce, bol.com, Amazon; status "onzeker" als het niet klopt).
  ARIA beschreef het als ontbrekend omdat haar beschrijving van zichzelf het niet noemde. Dat is nu aangevuld. Les: ARIA's
  zelfbeeld komt uit `brein_feit` in `assistent.rs`; wat daar niet staat, weet ze niet.
- **Automatisch opnieuw proberen** (ARIA: "hooguit één keer bij een vaste waarde") is niet gebouwd. Na een time-out weet ARNET
  niet of de eerste poging toch gelukt is; het bestaande principe "nooit vanzelf opnieuw" (B204) blijft.
- **"Dat klopt niet"** telt bewust niet als markering: dat is een gewone correctie waar ARIA gewoon op moet antwoorden.

## Ronde 3 (5 december 2026): opnieuw gevraagd, op de nieuwste versie

**Hoe getest:** via de kern van ARNET (`assistent::ask`, dezelfde code als het chatvenster) met Claude Opus 5.5, op een
testwerkplek zonder koppelingen. Zelfde drie vragen, met doorvragen. Niet in het venster van de app zelf.

**Wat ARIA zei (kort):**
- *Zichzelf:* ze schuift te vaak door (opzoekvragen, stappenplannen in plaats van een concept, "open het bestand" in plaats
  van zelf lezen) en ziet niet wat je met haar antwoord deed (opnieuw vragen, afwijzen, inkorten). Ze verbeterde zichzelf in de
  tweede beurt: markeren als goed/fout (B395) en "onthoud dat" bestaan al.
- *Brain:* leert alleen van wat je expliciet zegt, niet van wat je doet. Wens: bij een duidelijk patroon (bijv. herhaald
  afwijzen van herinneringsmails omdat de toon te streng is) een geheugenvoorstel met de reden en de momenten erbij; onthouden /
  aanpassen / negeren; nooit vanzelf opslaan. Ook: seintje vóór geheugenvoorstellen vervallen, einddatum bij een herinnering,
  zien welke specialisten een herinnering gebruikten.
- *Autonomie:* "zelfstandiger voorbereiden, niet zelfstandiger beslissen". Wensen: automatisering voorstellen bij een patroon,
  eigen werk nakijken vóór het bij Goedkeuringen komt, een stille week opmerken. Grens: geld, naar buiten, verwijderen,
  sleutels, beloftes namens de winkel, stil opnieuw proberen en eigen grenzen verruimen blijven bij de gebruiker.
- **ARIA's eigen top 2:** (1) leren van wat je doet (Brain), (2) eigen werk nakijken voordat het bij jou komt.

**Getoetst aan de code:** een afgewezen goedkeuring krijgt geen reden mee (`approvals::decide`), dus ARNET kan niet leren
waarom je iets afwees. Kwaliteitscontrole bestaat al voor deeltaken binnen het team (`werk.rs`), niet voor concepten naar
de gebruiker.

**Fout gevonden en hersteld (B443):** op een vraag met "dagelijks gebruik" plakte ARNET "Ik heb hiervoor nog geen
automatisering gemaakt": een bijvoeglijk "dagelijks/wekelijks/maandelijks" werd als herhaling gelezen (zelfde soort fout als
"welke"/"elke" in B345).

**Status optie A (B444, 8 december 2026): gebouwd.** "Leren van wat je doet" is er voor afwijzen: bij Afwijzen kies je met
één tik een reden (overslaan mag), ook in de popup en in de chat ("wijs af, te streng"). Wijs je binnen 30 dagen 3 keer met
dezelfde vaste reden af bij hetzelfde soort werk van één agent, dan stelt ARIA één herinnering voor die agent voor, met de dagen en
nummers van die afwijzingen als bron (geen titels of klantgegevens). Je krijgt er meteen een melding van; onthouden, aanpassen of
wissen doe je zelf bij Geheugen, en het wordt pas gebruikt als jij het goedkeurt. Demo-voorbeelden tellen niet mee. Nog niet:
leren van opnieuw vragen of inkorten.

**Status "eigen werk nakijken" (B520, 16 december 2026): gebouwd.** ARIA's nummer 2: elk mailconcept dat op goedkeuring
wacht, kijkt ARNET eerst zelf na met vaste regels (aanhef, afsluiting, genoemde bijlage, genoemde facturen: al betaald, andere
ontvanger, bedrag; dubbele mail). Op de kaart staat "Vaste controle door ARNET" met wat opvalt. Geen AI en het blokkeert niets.

**Status optie B, AI-nakijkronde (B541, 13–16 december 2026): gebouwd en samengevoegd** (akkoord founder voor B en samenvoegen), met de punten uit de review verwerkt. "Eigen werk
nakijken voordat het bij jou komt" (ARIA's nummer 2): met de instelling *ARIA kijkt concepten na* (standaard uit, één AI-vraag
per concept, daglimiet standaard 20) kijkt ARNET een nieuw concept na zodra het klaarstaat; je kunt intussen al beslissen. Alleen
mail, Facebook-/Instagram-bericht en antwoord aan een klant; andere concepten niet. ARIA gebruikt de goedgekeurde herinneringen en
winkelregels van die agent. Op de kaart: hooguit 3 punten met de voorkeur of regel, soms een verbeterde versie die je met één klik
in het concept zet (en weer terug); goedkeuren blijft bij jou. Bij de noodstop wacht het concept en volgt het nakijken daarna. Lukt
het niet of is ARIA niet zeker, dan staat er "niet nagekeken" met de reden. Een verbeterde versie met nieuwe of verplaatste
getallen, bedragen, links, data, beloftes of een weggevallen "niet" laat ARNET weg; andere nieuwe feiten in gewone woorden
herkent die controle niet, dus lees altijd zelf mee. Nog niet: concepten van vóór het aanzetten alsnog nakijken, en
factuurherinneringen (die tekst maakt ARNET pas bij versturen). Dit komt naast de vaste controle van B520 (geen AI, altijd aan voor mails); de AI-ronde is optioneel.

**Status fase C (B553, 16 december 2026): gebouwd op de werktak `claude/aria-wensen-c`, nog niet samengevoegd.** (1) De
redenkeuze bij afwijzen staat nu overal: ook in de rechterkolom ("Wacht op jou"), in de sessiekolom en bij de afwijsknoppen in de
chat, met dezelfde melding als ARIA iets voorstelt te onthouden. (2) Seintje vóór geheugenvoorstellen vervallen: één regel in de
dagelijkse briefing als er voorstellen binnen 5 dagen vervallen ("zeg 'loop de geheugenvoorstellen door'"); ARIA weet het ook.
(3) Einddatum bij een herinnering: in Geheugen (*Geldig tot*) of in de chat ("onthoud tot 31 december dat …"); daarna gebruiken
ARIA en de agents haar niet meer en staat ze in Geheugen als verlopen, met verlengen of wissen. Bij twijfel over de datum geen
einddatum, en ARIA zegt dat. Nog niet: zien welke specialisten een herinnering gebruikten, leren van opnieuw vragen of inkorten,
automatisering voorstellen bij een patroon en een stille week opmerken.

**Status fase D (B558, 16 december 2026): gebouwd op de werktak `claude/aria-wensen-d`, nog niet samengevoegd.** (1) In Geheugen
staat per herinnering welke agents haar gebruikten (hoe vaak, wanneer laatst), of "nog door geen enkele agent gebruikt"; het telt
alleen als de herinnering echt naar het taalmodel ging. (2) Zeg je "ik bedoelde …" of vraag je kort daarna vrijwel hetzelfde
opnieuw met een paar woorden erbij, dan stelt ARIA één voorkeur voor (wacht op jouw ja, nooit dubbel). (3) De briefing merkt
een stille week op (geen bestellingen terwijl er normaal wel zijn), maar meldt eerst "koppeling controleren" als de
winkelkoppeling stuk of verouderd is; één keer per week; sinds B565 ook WooCommerce en bol.com (Amazon niet: ARNET leest geen Amazon-bestellingen). Nog niet: leren van inkorten en automatisering
voorstellen bij een patroon.
Na de review (16-12) aangescherpt: nakijken telt niet als gebruik, oude herinneringen tonen "nog niet gebruikt sinds <datum>",
een vervangen woord of een vraag na "ik bedoel" is geen bijsturing, correcties gelden 30 minuten, namen komen niet in een
voorstel, en bij de stille week tellen alle niet-geannuleerde bestellingen (in minstens 3 van de 4 weken).
