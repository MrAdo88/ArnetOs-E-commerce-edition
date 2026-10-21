# Fase 6 — de Marketing-agent testen (stap 1)

De Marketing-agent **leest** je Meta-advertenties (Facebook en Instagram), geeft **advies**,
controleert je productpagina's op **SEO** en schrijft **concepten** voor social media en e-mail.

> **Veiligheid**
> - Stap 1 kan **geen geld uitgeven**. De agent stuurt alleen leesverzoeken naar Meta en verandert
>   niets aan je advertenties, budgetten of winkel.
> - Gebruik een sleutel met **alleen het recht `ads_read`**. Dan kan zelfs de sleutel niets veranderen.
> - Advies is alleen advies: pauzeren of het budget aanpassen doe je zelf in Meta Advertentiebeheer.
> - Concepten plaatst of verstuurt de agent niet. Ze verzinnen geen kortingen of acties.
> - De harde limiet van Marketing blijft **€0** voor echt gebruik, tot jij een bedrag instelt.
>   Budgetten aanpassen via goedkeuring komt pas in stap 2.

![Marketing-pagina met advies](img/fase6-marketing.png)

## Meta-sleutel maken (eenmalig, ongeveer 15 minuten)

Je hebt een Meta-bedrijfsportfolio nodig (business.facebook.com) waarin je advertentieaccount staat.
De menunamen bij Meta veranderen soms een beetje.

1. Ga naar **developers.facebook.com** → **Mijn apps** → **App maken**. Kies het type **Bedrijf**
   en koppel de app aan je bedrijfsportfolio. De app hoeft niet gepubliceerd te worden.
2. Ga naar **business.facebook.com** → **Instellingen** → **Gebruikers** → **Systeemgebruikers** →
   **Toevoegen**. Geef hem een naam (bijv. `arnet-lezen`) en de rol **Medewerker** (geen beheerder).
3. Klik bij die systeemgebruiker op **Items toewijzen** → **Advertentieaccounts** → kies je account
   → geef alleen **Prestaties bekijken** (geen beheer).
4. Klik op **Nieuwe token genereren** → kies je app → vink **alleen `ads_read`** aan → genereren.
   Kopieer de sleutel (begint met `EAA…`).
5. Je advertentieaccount-ID vind je in Advertentiebeheer, links bovenin of in het adres
   (`act=1234567890`).

**Tip — stel een uitgavenlimiet in op je advertentieaccount** (Meta: Facturering en betalingen →
Limiet voor accountuitgaven). Dan kan Meta nooit meer uitgeven dan jij wilt. ARNET waarschuwt als
die limiet ontbreekt.

## Instellen (Instellingen → Marketing)

1. **Advertentieaccount-ID**: bijv. `act_1234567890` (of alleen de cijfers) → **Instellingen opslaan**.
2. **Meta-toegangssleutel**: plak de sleutel → **Opslaan**. Hij gaat naar de systeem-keyring, niet
   naar een bestand.
3. Optioneel: **Concepten met AI schrijven**. Gratis met Ollama; met OpenAI of Claude kost elk
   concept een klein bedrag. Uit = een vaste tekst.
4. Optioneel bij **Meldingen**: **Advertentie-advies** aan of uit.

## Wat de agent doet

| Onderdeel | Wanneer | Wat |
|---|---|---|
| Cijfers lezen | elk uur (of **Nu ophalen**) | uitgaven, kliks, aankopen en opbrengst per campagne, laatste 7 dagen |
| Advies | één keer per dag, pas vanaf €20 uitgaven per campagne | ROAS onder 1 → "overweeg te pauzeren"; ROAS 3 of meer en actief → "overweeg hooguit 20% meer dagbudget" |
| Winkelomzet per € advertentie | altijd | alle Shopify-omzet van 7 dagen gedeeld door de advertentie-uitgaven (alleen als de valuta gelijk is) |
| SEO-controle | na elke Shopify-ronde | naam 20–70 tekens, beschrijving minstens 150 tekens, SEO-titel en -omschrijving, afbeelding, alt-tekst |
| Concepten | op jouw klik | social-mediapost of nieuwsbrief per product, met prijs en "bijna op" als dat klopt |

**ROAS** = opbrengst per uitgegeven euro. ROAS 2 betekent: voor €1 advertentie kwam €2 omzet terug
(volgens Meta). Let op: dat is omzet, geen winst.

## Zelf testen

1. Zet de sleutel en het account-ID in **Instellingen**.
2. Open **Marketing** → **Nu ophalen**. Verwacht: je campagnes met uitgaven en ROAS. Klopt het
   bedrag "Uitgegeven" met Advertentiebeheer (laatste 7 dagen)? Kleine verschillen door tijdzones
   zijn normaal.
3. Zonder uitgavenlimiet op je account zie je een gele waarschuwing.
4. Met een verkeerde sleutel zie je: *"De Meta-toegangssleutel is ongeldig of verlopen"*.
5. **SEO-controle**: haal eerst je winkel op (Webshop → Nu ophalen). Pas één punt aan in Shopify,
   haal opnieuw op: het punt verdwijnt.
6. **Concepten**: kies een product → **Social-mediapost** of **Nieuwsbrief** → **Kopiëren**.
7. **Actielogboek**: je ziet "Advertentie-advies" en "Marketingconcept gemaakt".
8. **Noodstop** aan: de agent leest niets meer tot je hem weer uitzet.

## Wat nog niet kan

- Budgetten of campagnes aanpassen (stap 2, alleen met jouw goedkeuring en harde limieten).
- Google Ads en TikTok (later; eerst Meta).
- Concepten automatisch plaatsen: dat doe je zelf.
