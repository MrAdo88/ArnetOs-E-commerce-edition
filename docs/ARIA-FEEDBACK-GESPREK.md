# Gesprek met ARIA: hoe kan zij beter? (B345, 27-11-2026)

Op verzoek van de founder is ARIA zelf gevraagd hoe zij, ARNET Brain en haar autonomie beter kunnen, met
doorvragen na elk antwoord. Daarna is haar feedback getoetst aan de code en is gebouwd wat nodig was.

**Hoe getest:** via de kern van ARNET (`assistent::ask`, dezelfde code die het chatvenster gebruikt) met OpenAI
GPT-4.1, op een lege testwerkplek (geen webwinkel gekoppeld). Niet in het venster van de app zelf.

## 1. De vragen en haar antwoorden (vóór de verbetering, kort)

| Vraag | Wat ARIA zei | Klopt het? |
|---|---|---|
| Hoe zou ik je kunnen verbeteren? | Eerst: "stel duidelijke vragen". Na doorvragen: koppelingen ontbreken, geen TikTok/Pinterest, geen bonnen, **geen urenregistratie**, alles vraagt goedkeuring, voorraad maar één richting | Deels. Urenregistratie bestaat wél (pagina Uren). Pinterest-pins en TikTok-plaatsen bestaan wél; TikTok-cijfers lezen niet. Voorraad één richting klopt. |
| Hoe kan ARNET Brain beter? | "**Ik onthoud alleen dit gesprek**", "ik kan niet reageren op gebeurtenissen zoals lage voorraad", "**ik gebruik één taalmodel**" | Onjuist of half waar. ARNET heeft een geheugen over gesprekken heen, een trigger bij lage voorraad, en per agent een eigen model (per vraag wisselen alleen bij lokale modellen). |
| Hoe zou je je autonomie verbeteren? | Kleine acties zelf doen binnen grenzen, reageren op gebeurtenissen, per proces instelbare bevoegdheden | Bestaat grotendeels al (Routinewerk in Webshop, met grenzen). Wat terecht ontbreekt: andere gebeurtenissen als startpunt (betaling binnen, nieuwe lead). |

Twee fouten in ARNET zelf vielen op:
- Op een gewone vraag met het woord "**welke**" plakte ARNET de melding "Ik heb hiervoor nog geen automatisering
  gemaakt": "welke" werd gelezen als "elke" (een herhaling).
- ARIA vroeg "Heb je een idee dat ik moet onthouden?", maar kon dat in de chat niet bewaren.

**Conclusie:** het grootste probleem was niet een ontbrekende functie, maar dat ARIA haar eigen brein niet kende.
Daardoor vertelde ze de gebruiker dat ARNET dingen niet kan die het wel kan.

## 2. Wat er gebouwd is

1. **ARIA kent haar eigen brein** met de stand van nu: hoeveel herinneringen er zijn, of de trigger bij lage
   voorraad aan staat, op welk model ze draait (en dat er niet per vraag gewisseld wordt bij een online model),
   wat routinewerk binnen grenzen mag, en dat urenregistratie er is (per editie).
2. **"Onthoud dat …"** aan het begin van een bericht bewaart het meteen in het gedeelde geheugen, in de eigen woorden
   van de gebruiker. Het gaat mee naar volgende gesprekken. Sleutels en wachtwoorden worden geweigerd.
3. **"welke" is geen "elke" meer**: geen nepmelding over automatiseringen.

## 3. Na de verbetering (zelfde model)

- "Hoe kan ARNET Brain beter?": ARIA noemt nu terecht dat alleen lage voorraad iets vanzelf start en dat betaling
  binnen, nieuwe leads en geaccepteerde offertes nog niet kunnen; ze zegt dat het geheugen over gesprekken heen werkt.
- "Hoe zou je je autonomie verbeteren?" (met het voorbeeld top-3 producten + social post): geen nepmelding meer;
  ze beschrijft de echte stappen en stopt vóór publiceren.

## 4. Wat ARIA terecht mist (voorstel, nog niet gebouwd)

| # | Wens | Grootte |
|---|---|---|
| 1 | Meer gebeurtenissen als startpunt: betaling binnen, nieuwe lead, offerte geaccepteerd | middel: **gebouwd (B348)**, "nieuwe lead" als nieuwe klant in Relaties |
| 2 | Voorraad in twee richtingen gelijk houden (verkoop op bol.com telt ook in de leidende winkel) | groot, schrijft naar buiten |
| 3 | Cijfers van TikTok en Instagram lezen | groot, nieuwe koppelingen |
| 4 | Zelf herinneringen voorstellen uit een gesprek (wacht op jouw goedkeuring) | klein: **gebouwd (B347)** |
