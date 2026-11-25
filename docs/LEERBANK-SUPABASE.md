# Leerbank: ontwerp van de centrale laag in Supabase

Status (24-11-2026): **de tabel en de toegangsregels zijn aangemaakt** in het project `arnet-os`, na het
akkoord van de founder ("Akkoord op alles", na de vraag om akkoord op het ontwerp en op het aanmaken van de
tabel). Migratie `20261124211336 leerbank_bijdragen`. Versturen (punt 5) is gebouwd in de variant **met de
hand** (B291, zie `docs/LEERBANK.md` 2c): de app verstuurt alleen een bijdrage waarbij de gebruiker op
"Versturen" drukt. Gebruiken (punt 6) is niet gebouwd en vraagt apart akkoord.

Nagekeken na het aanmaken:
- de beveiligingscontrole van Supabase geeft geen meldingen;
- in een proef die niets achterlaat (teruggedraaide transactie): een bijdrage op naam van een ander wordt
  geweigerd, niet ingelogd lezen wordt geweigerd, wijzigen wordt geweigerd, een ongeldige soort wordt geweigerd;
- **niet getest:** een echte bijdrage van een echt account en de daggrens in de praktijk. In het project
  bestaat nog geen enkel account.

Eén aanscherping ten opzichte van het ontwerp hieronder: de database zet het tijdstip van een bijdrage zelf
(in dezelfde controle als de daggrens), zodat de daggrens niet te omzeilen is met een oude datum. De
daggrens is "50 in de laatste 24 uur".

Hoort bij [`docs/LEERBANK.md`](LEERBANK.md). Wat hieronder "bijdrage" heet, is de opgeschoonde tekst uit de
lijst "klaar om te delen" op de computer van de gebruiker (deel B, stap 1).

## 1. Wat ik heb nagekeken (alleen gelezen)

- Het bestaande project heet `arnet-os`, staat in de regio `eu-west-3` (Parijs) en is actief. De gegevens
  blijven dus in de EU.
- In het openbare deel van de database staan **nu geen tabellen**. De app leest bij het inloggen wel een
  tabel `memberships` (teams); die bestaat in dit project niet. Dat is een losse bevinding en hoort niet
  bij de leerbank, maar het betekent dat teams nu niets kunnen tonen.
- Welk abonnement je hebt heb ik **niet** kunnen nakijken. De grenzen hieronder zijn die van het gratis
  abonnement, zoals Supabase ze nu beschrijft.

## 2. De grenzen van het gratis abonnement

| Grens | Wat het betekent voor de leerbank |
|---|---|
| Database hooguit 500 MB; daarboven wordt hij alleen-lezen | Een bijdrage is naar schatting 2 tot 8 KB. Met een harde grens van 32 KB per bijdrage en ruimte voor de rest van de database is er plaats voor grofweg 50.000 tot 100.000 bijdragen. Dat is een schatting, geen meting |
| Het project wordt gepauzeerd bij weinig gebruik in 7 dagen; herstellen kan tot 90 dagen daarna | Zolang gebruikers inloggen is er verkeer. Is het project toch gepauzeerd, dan mislukt het versturen; de app bewaart de bijdrage en probeert het later opnieuw. Er gaat niets verloren |
| Geen back-up om te downloaden | De leerbank is geen enige kopie: elke bijdrage staat ook nog bij de gebruiker zolang die hem niet wist. Voor de founder komt er een export (punt 6) |

Kosten: nul zolang de database onder de 500 MB blijft. Zodra dat in zicht komt stopt de app met versturen
en meld ik het; er wordt nooit vanzelf een betaald abonnement genomen.

## 3. De tabel

Eén tabel, bewust klein. Geen namen, geen e-mailadressen, geen winkelgegevens.

```sql
create table public.leerbank_bijdragen (
  id          uuid primary key default gen_random_uuid(),
  eigenaar    uuid not null default auth.uid() references auth.users (id) on delete cascade,
  -- Door de app gemaakt, per bijdrage uniek: dezelfde bijdrage komt nooit twee keer aan.
  sleutel     text not null check (char_length(sleutel) between 16 and 64),
  app_versie  text not null check (char_length(app_versie) <= 20),
  soort       text not null check (soort in ('voorbeeld', 'vraag')),
  inhoud      jsonb not null check (pg_column_size(inhoud) <= 32768),
  oordeel     smallint check (oordeel in (-1, 1)),
  aangemaakt  timestamptz not null default now(),
  unique (eigenaar, sleutel)
);
alter table public.leerbank_bijdragen enable row level security;
```

- `eigenaar` wordt door de database zelf ingevuld met de ingelogde gebruiker. De app kan geen bijdrage op
  naam van iemand anders zetten.
- Verwijdert een gebruiker zijn account, dan verdwijnen zijn bijdragen vanzelf mee.
- Er is geen kolom voor het model of de aanbieder buiten `inhoud`: die staan per stap al in de bijdrage.

## 4. Toegangsregels

```sql
-- Toevoegen: alleen ingelogd, alleen op eigen naam.
create policy leerbank_toevoegen on public.leerbank_bijdragen
  for insert to authenticated with check (eigenaar = (select auth.uid()));
-- Zien: alleen de eigen bijdragen.
create policy leerbank_zien on public.leerbank_bijdragen
  for select to authenticated using (eigenaar = (select auth.uid()));
-- Wissen: alleen de eigen bijdragen.
create policy leerbank_wissen on public.leerbank_bijdragen
  for delete to authenticated using (eigenaar = (select auth.uid()));
-- Wijzigen: niemand (er is bewust geen regel voor).
```

- **Een gebruiker ziet en wist alleen zijn eigen bijdragen.** Niet ingelogd betekent: geen toegang.
- **Alleen de founder leest het geheel**, en wel via het dashboard van Supabase (of een export daaruit),
  niet via de app. Er komt dus geen beheerdersrol en geen beheersleutel in de app; die sleutel staat nergens
  op de computer van een gebruiker.
- **Een rem op misbruik:** hooguit 50 bijdragen per gebruiker per dag, afgedwongen in de database met een
  kleine controle vóór het toevoegen. Zo kan één account de 500 MB niet vullen.

Na het aanmaken draai ik de beveiligingscontrole van Supabase en los ik op wat die vindt, vóór er één
bijdrage heen gaat.

## 5. Versturen (gebouwd met de hand, B291)

Afwijkingen van het ontwerp hieronder: versturen gaat per bijdrage op verzoek van de gebruiker, dus er is geen
"volgende ronde" en geen oplopende pauze; na een fout probeert de gebruiker het zelf opnieuw. Erbij gekomen:
een bijdrage die verstuurd is met een ander account kan niet vanuit dit account worden gewist, en de app zegt
dat in plaats van "gewist".

- Alleen als de gebruiker is ingelogd én "Bijdragen aan de leerbank" aan staat, en alleen bijdragen met de
  status "klaar". Weggehouden of afgekeurde bijdragen gaan nooit.
- Eén bijdrage per verzoek, met de `sleutel` erbij. Komt hetzelfde verzoek twee keer aan (bijvoorbeeld na
  een verbroken verbinding), dan negeert de database de tweede. **Hooguit één keer.**
- Na een fout: de bijdrage blijft "klaar" en gaat bij de volgende ronde opnieuw, met een oplopende pauze.
- Op de computer komt de status "verstuurd" erbij, met het tijdstip. De gebruiker ziet dus wat er weg is.
- **Intrekken en laten wissen:** de knop "Alles wissen" verwijdert dan ook de eigen rijen in Supabase. Lukt
  dat niet (geen verbinding), dan zegt de app dat eerlijk en probeert hij het later opnieuw; hij zegt nooit
  "gewist" als dat niet zo is.
- Getest wordt tegen de testserver in de kern, niet tegen het echte Supabase.

## 6. Gebruiken (gebouwd als hulpscript, B302; zie `docs/LEERBANK.md` 2d)

- Een export uit Supabase naar twee bestanden: nieuwe vragen voor de vragenronde, en een dataset-bestand.
- Bijdragen van de soort "vraag" bevatten geen antwoord van een model en kunnen alleen als vraag dienen.
- Een model bijtrainen start niet zonder apart akkoord.

## 7. Wat ik van je nodig heb, en in welke volgorde

1. **Akkoord op dit ontwerp**, of je wijzigingen erop.
2. **Akkoord om de tabel en de regels aan te maken** in het project `arnet-os`. Dat is de eerste keer dat ik
   iets naar Supabase schrijf; het is één wijziging die ik volledig kan terugdraaien zolang de tabel leeg is.
3. Daarna pas het versturen in de app, met tests tegen de testserver.

Twee dingen die niet technisch zijn, en waar ik geen deskundige in ben:
- Vóór echte gebruikers bijdragen hoort er een **privacyverklaring** te zijn die zegt wat er gedeeld wordt,
  waarvoor, en hoe iemand het laat wissen. Laat die nakijken door iemand die daar verstand van heeft.
- Het filter is een vangnet, geen garantie (zie `docs/LEERBANK.md`). Daarom ziet de gebruiker elke bijdrage
  vooraf. Wil je extra zekerheid, dan kan versturen in het begin **per bijdrage met de hand** gaan in plaats
  van vanzelf.
