# Plan: ARNET OS tegenover Sintra AI (benchmark)

Status: **fase 0–3 gebouwd (30-10, B69)**, met de regels uit §7; nog niet uitgebracht (eerst schermafbeeldingen naar de founder). Fase 4–6 vragen apart akkoord.
Opgesteld 30-10-2026.

## 1. Waarom Sintra AI als meetlat

Sintra AI verkoopt "AI-helpers" voor kleine ondernemers: een team met namen (social media, teksten,
klantenservice, e-mail, SEO, e-commerce, data, assistent), een gedeelde kennisbank ("Brain AI"),
kant-en-klare taken ("power-ups"), koppelingen en een telefoon-app, als cloud-abonnement.

ARNET OS heeft hetzelfde idee (een team van agents). ARNET is breder (administratie, webshop,
video, streamen, beelden) en veiliger (goedkeuring voor geld en publiceren, limieten, noodstop,
logboek, lokaal). Sintra is wél **makkelijker en sneller in het begin**, sterker in **marketing**,
en werkt op de **telefoon**. Daar ligt de achterstand.

> Let op: de gegevens over Sintra komen uit de kennis van Claude (tot medio 2026). Prijzen en
> functies kunnen veranderd zijn. Fase 0 controleert ze, zonder iets te betalen of te kopen.


## Fase 0: resultaat (gemeten 30-10-2026, openbare site sintra.ai)

Bron: sintra.ai en sintra.ai/pricing (eigen beweringen van Sintra, niet onafhankelijk gecontroleerd), plus reviews.

| Onderdeel | Sintra AI |
|---|---|
| Helpers | 12: Buddy (bedrijfsontwikkeling), Cassie (klantenservice), Commet (e-commerce), Dexter (data), Emmie (e-mailmarketing), Gigi (persoonlijke groei), Milli (verkoop), Penn (teksten), Scouty (werving), Seomi (SEO), Soshie (social media), Vizzy (assistent) |
| Kennis | "Brain AI": één geheugen voor het hele team (documenten, tone of voice, huisstijl) |
| Kant-en-klare taken | ±90 "power-ups" en per helper "use cases" (één klik), o.a. landingspagina, verlaten-winkelwagen-mail, SEO-audit, videoscript, social planning |
| Koppelingen | "1000+" beloofd; in de pakketten "15+" (o.a. Facebook, Instagram, Gmail, Google Agenda, Outlook, Google Drive, Notion) |
| Telefoon | iOS- en Android-app, web |
| Start | 4 stappen: bedrijf beschrijven → tools koppelen → regels en goedkeuringsniveaus → "laat het werk doen"; "van start tot waarde in minuten" |
| Veiligheid | "approval levels" bij de regels; verder niets over geldlimieten, noodstop of logboek op de site |
| Prijs | $97/mnd (nu "50% korting": $48,50), 3 mnd $23,60/mnd, 12 mnd $15,60/mnd; 1 helper $39/mnd; 250 credits per maand (extra te koop); 14 dagen geld terug, geen gratis proef |
| Taal | "100+ talen" |

Bijgewerkte meetpunten: M4 Sintra ±90 power-ups; M7 Sintra $15,60–48,50 per maand (+ credits).

### Benchmark-testset: 20 "Sintra-taken"

Elke taak wordt een kant-en-klare taak in ARNET (fase 2) met een testvraag in Evaluaties (B62).

| # | Taak (zoals Sintra die belooft) | ARNET-agent |
|---|---|---|
| 1 | Week aan social-mediaposts voor een product | Marketing |
| 2 | Bijschriften en hashtags voor één post | Marketing |
| 3 | Advertentietekst (3 varianten) | Marketing |
| 4 | E-mailcampagne (onderwerp + tekst) | Marketing |
| 5 | Verlaten-winkelwagen-mail | Marketing |
| 6 | SEO-titel en metabeschrijving voor een productpagina | Marketing |
| 7 | Productbeschrijving | Shopify |
| 8 | Antwoord op een klantmail | Klantenservice |
| 9 | Antwoord op een negatieve review | Klantenservice |
| 10 | Veelgestelde vragen (FAQ) voor de winkel | Klantenservice |
| 11 | Productidee onderzoeken | Dropshipping |
| 12 | Concurrent vergelijken | Dropshipping |
| 13 | Winst per product deze maand | Finance |
| 14 | Prijsvoorstel met marge | Finance |
| 15 | Weekplan met prioriteiten | CEO |
| 16 | Bedrijfsdoelen voor het kwartaal | CEO |
| 17 | Dagbriefing | Assistent |
| 18 | Videoscript voor een short | Video |
| 19 | Livestream-aankondiging | Stream |
| 20 | Blogartikel (opzet) | Marketing |

## 2. Positionering (keuze founder)

> **ARNET OS: het veilige AI-bedrijfssysteem voor de Nederlandse (webshop-)ondernemer. Je hele
> bedrijf op één plek, op je eigen pc, zonder verplicht abonnement, en er gebeurt niets met geld
> of publiceren zonder jouw akkoord.**

ARNET doet niet "hetzelfde als Sintra". Het moet even makkelijk beginnen en daarna laten zien wat
Sintra niet kan.

## 3. Benchmark: meetpunten

Elke fase moet een of meer meetpunten verbeteren. "Sintra" is de verwachte waarde (te controleren
in fase 0). "ARNET nu" is gemeten of eerlijk geschat.

| # | Meetpunt | Sintra (verwacht) | ARNET nu | Doel |
|---|---|---|---|---|
| M1 | Tijd van installeren tot eerste bruikbaar resultaat | ±5 min (inloggen, vragen, eerste posts) | ±20–30 min (installeren, AI instellen, koppelen) | **≤ 10 min** |
| M2 | Aantal stappen tot eerste resultaat | ±5 | ±15 | **≤ 7** |
| M3 | Werkt op de telefoon (bekijken + goedkeuren) | ✅ app | ❌ | ✅ goedkeuren, dashboard, noodstop |
| M4 | Kant-en-klare taken (één klik) | tientallen "power-ups" | enkele (opdrachtbalk, groeiplan) | **≥ 30**, verdeeld over de agents |
| M5 | Marketing: week aan social posts in één keer | ✅ | ⚠️ los per post | ✅ weekplan + teksten + beelden |
| M6 | Koppelingen die echt werken | veel (social, Gmail, agenda) | Shopify (lezen), YouTube (code klaar), rest wacht | **≥ 6 werkend** (Gmail, Agenda, Instagram/Facebook, TikTok, YouTube, Shopify) |
| M7 | Kosten per maand voor de gebruiker | ±$40–100 abonnement | €0 (lokaal) of eigen AI-sleutel | **€0 basis**; betaalde versie onder Sintra |
| M8 | Veiligheid bij geld en publiceren | standaard | ✅ goedkeuring, limieten, noodstop, logboek | **behouden** (nooit inleveren voor gemak) |
| M9 | Nederlandse administratie (btw, facturen, bank) | ❌ | ✅ | behouden, laten zien in de eerste 10 min |
| M10 | Kwaliteit van antwoorden (testset per agent) | onbekend | gemeten per agent (Evaluaties) | vaste testset "Sintra-taken", score ≥ 80% met aanbevolen model |

## 4. Fasen

### Fase 0: Sintra nameten (±½ dag)
- Op de openbare site van Sintra hun helpers, power-ups, koppelingen en prijzen vastleggen. **Geen
  account kopen.** Een gratis proef alleen als de founder dat zelf doet.
- 20 typische taken opschrijven die Sintra belooft, bijvoorbeeld "maak 7 Instagram-posts voor mijn
  product", "beantwoord deze klantmail" of "SEO-titels voor mijn productpagina". Dit wordt de
  **benchmark-testset**: per taak een evaluatie in ARNET (bestaande Evaluaties, B62).
- Resultaat: de tabel hierboven met echte waarden in `docs/BENCHMARK-SINTRA.md`.

### Fase 1: De eerste 10 minuten (M1, M2, M9)
- **Welkomstwizard** bij de eerste start, in 5 stappen:
  1. Wat voor bedrijf heb je? Kies een editie en vul de bedrijfsnaam in.
  2. Kies de AI: ARNET vindt Ollama zelf, of je plakt een Claude-sleutel (in de keyring), of je
     kiest "later".
  3. Koppel Shopify (optioneel).
  4. Eerste resultaat: een **dagbriefing** met echte of demo-gegevens, plus **3 kant-en-klare
     taken** om meteen te proberen.
  5. Leg uit wat ARNET nooit zonder jou doet (geld, publiceren).
- Een stopwatch-test in Vitest: de wizard is in ≤ 7 stappen te doorlopen. Daarnaast een
  handmatige proef op de echte app (Xvfb-schermafbeeldingen).

### Fase 2: Kant-en-klare taken, de "power-ups" van ARNET (M4, M10)
- Per agent 3–5 **taakknoppen** met een korte invuller. Voorbeelden:
  - Marketing: "Week aan posts", "Advertentietekst", "E-mailcampagne".
  - Klantenservice: "Antwoord op klantmail".
  - Finance: "Winst per product deze maand".
  - Dropshipping: "Productidee onderzoeken".
  - CEO: "Weekplan".
- Elke taak loopt via de bestaande takenmotor (werk.rs). Publiceren of geld uitgeven vraagt altijd
  goedkeuring.
- Elke taak krijgt een evaluatie uit de benchmark-testset. De score is zichtbaar per agent.

### Fase 3: Marketing-motor (M5)
- **Contentkalender**: één opdracht levert 7 posts (tekst, hashtags, beeldvoorstel) per kanaal.
- Beelden via de Creative Studio als die geïnstalleerd is, anders een beeldbeschrijving.
- Merkstem uit de Learning Studio: goedgekeurde lessen over toon en doelgroep.
- Inplannen pas in fase 5 (koppelingen). Tot dan "klaar om te kopiëren".

### Stand na fase 0–3 (30-10)

| Meetpunt | Was | Nu (eerlijk) |
|---|---|---|
| M1 tijd tot eerste resultaat | ±20–30 min | wizard ±2 min + AI installeren; met een al geïnstalleerde AI waarschijnlijk ≤ 10 min — **nog niet met een stopwatch op een echte pc gemeten** |
| M2 stappen tot eerste resultaat | ±15 | 4 klikken in de wizard (3× Volgende, "Maak mijn dagbriefing"); AI installeren en sleutel invullen komen daar nog bij |
| M4 kant-en-klare taken | enkele | **30** (13 agents met taken) |
| M6 koppelingen | Shopify (lezen), YouTube | Gmail, Outlook, Google Agenda, Outlook-agenda, Facebook, Instagram, Drive, OneDrive, Notion en Zapier/Make/n8n gebouwd (B71); **werkend pas na de apps van de founder** |
| M5 week aan posts | los per post | ✅ week per kanaal (1–3 kanalen) met tekst, hashtags en beeldidee; beelden via de Creative Studio (zelf starten) |
| M10 kwaliteit | per agent | testset "Sintra-taken" toe te voegen per agent; **score met een echt model nog niet gemeten** |

Gebouwd:
- Fase 1: `pages/Welcome.tsx`, instellingen `welcome_done` en `simple_view` (`store.rs`).
- Fase 2: `data/snelle-taken.json`, `snel.rs`, `pages/QuickTasks.tsx`.
- Fase 3: `contentkalender.rs` (schema 32), `pages/ContentCalendar.tsx`.

### Fase 4: Telefoon (M3)
- Een kleine **web-app voor de telefoon** (PWA) met alleen:
  - het dashboard;
  - goedkeuringen (goedkeuren of afwijzen);
  - de noodstop;
  - het actielogboek.
- Veilig: inloggen met het ARNET-account (Supabase Business OS, B53). De pc stuurt een samenvatting
  en ontvangt alleen "goedgekeurd/afgewezen". **Geen** sleutels of administratie in de cloud.
- **Vraagt apart akkoord:** schrijfacties in Supabase (nieuwe tabellen en regels) en het
  publiceren van de web-app.

### Fase 5: Koppelingen (M6)
- In deze volgorde, omdat ze het meest gevraagd worden:
  1. Gmail en Google Agenda (lezen, concepten);
  2. Instagram/Facebook (Meta: posts inplannen, met goedkeuring);
  3. TikTok en YouTube (code grotendeels klaar; wacht op de apps en sleutels van de founder);
  4. Shopify schrijven (prijzen of producten; altijd met goedkeuring).
- **Vraagt apart akkoord:** elke koppeling met echte schrijfacties, en het aanmaken van apps of
  sleutels (door de founder zelf).

### Fase 6: Prijs en verpakking (M7), beslissing founder
- Voorstel: **ARNET Gratis** (lokale AI, alle functies) en **ARNET Pro** (cloud-AI inbegrepen,
  telefoon-app, support), goedkoper dan Sintra.
- Ondertekening van de installers (geen waarschuwing meer bij installeren) kost geld per jaar en
  is een beslissing van de founder.
- Claude bouwt geen betaalsysteem zonder apart akkoord.

### Fase 7: Herhaal de benchmark
- Na elke fase de meetpunten opnieuw meten en de tabel bijwerken.
- Na fase 5: 3–5 echte testgebruikers (dropshipper, streamer, zzp'er) laten vergelijken met Sintra.
  Die werft de founder.

## 5. Wat ARNET bewust níet van Sintra overneemt

- Agents die zonder goedkeuring publiceren of geld uitgeven.
- Bedrijfsgegevens verplicht in de cloud.
- Verzonnen cijfers of "geplaatst" melden als iets onzeker is.

## 6. Volgorde en kosten

| Fase | Inschatting | Kosten (geld) | Apart akkoord nodig |
|---|---|---|---|
| 0 Nameten | ½ dag | geen | nee |
| 1 Eerste 10 minuten | 1–2 dagen | geen | nee |
| 2 Kant-en-klare taken | 2 dagen | geen | nee |
| 3 Marketing-motor | 2 dagen | geen | nee |
| 4 Telefoon | 3 dagen | mogelijk hosting (gratis niveau eerst) | ja: Supabase-schrijfacties, publiceren |
| 5 Koppelingen | per koppeling 1 dag | geen (apps zijn gratis) | ja: per koppeling |
| 6 Prijs/verpakking | n.v.t. | ondertekening ±€100–400 per jaar | ja: geld |
| 7 Benchmark herhalen | doorlopend | GitHub Actions-minuten | nee (wel zuinig) |

Releases blijven altijd apart: "Akkoord release".

## 7. Regels bij het bouwen (akkoord founder, B69)

1. Geen bestaande functie verdwijnt of verhuist zonder akkoord van de founder; alleen toevoegen.
2. Nieuwe dingen op hun logische plek (taken bij de agent, kalender bij Marketing); geen nieuwe menu-items tenzij het echt niet anders kan.
3. "Eenvoudige weergave" als keuze; standaard blijft alles zoals nu.
4. Alle bestaande tests blijven slagen; nieuwe dingen krijgen eigen tests.
5. Fase 1 en 2: eerst schermafbeeldingen naar de founder vóór een release.
