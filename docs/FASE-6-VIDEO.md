# Fase 6 — de Video-agent testen (stap 1)

De Video-agent maakt video's **op je eigen pc** met FFmpeg (gratis, open source, zit in ARNET OS).

> **Veiligheid**
> - Er wordt **niets geüpload of geplaatst**. De video's komen in `Video's/ARNET` op je pc.
> - Een bestaand bestand wordt nooit overschreven: een nieuwe versie krijgt `-2`, `-3` enzovoort.
> - Plaatsen op YouTube, TikTok of Instagram komt pas in stap 2. Dan vraagt elke plaatsing eerst
>   jouw goedkeuring.

![Video-pagina](img/fase6-video.png)

## Wat de agent kan

| Knop | Wat er gebeurt |
|---|---|
| **Productvideo maken** | Een staande video (9:16, 1080×1920) uit de foto's van een product in je winkel (maximaal 8). Elke foto staat 2,5 seconden in beeld, met de productnaam en de prijs. Het slotbeeld toont "Nu in onze webshop" met je bedrijfsnaam. Je krijgt er ook een tekst met hashtags bij om te kopiëren. |
| **Stiltes wegknippen** | Kies een eigen opname. Pauzes van meer dan 0,6 seconde gaan eruit, zodat de video vlotter loopt. |
| **Shorts maken** | Kies een lange video. Hij wordt staand gemaakt (het midden wordt uitgesneden) en in stukken van hooguit 60 seconden geknipt, voor Shorts, Reels en TikTok. |

Zo ziet een productvideo eruit (eerste foto, tweede foto, slotbeeld):

![Voorbeeld productvideo](img/fase6-productvideo.png)

Bijwerken kan in **Kdenlive** of **Shotcut**. Die zitten allebei in ARNET OS.

## Zelf testen

1. **Productvideo**
   - Voeg in je testwinkel (arnet-test) een product toe met 2 of 3 foto's.
   - Klik bij **Webshop** op **Nu ophalen**.
   - Open **Video**, kies het product en klik op **Productvideo maken**. Na ongeveer 10–30 seconden
     staat de video in de lijst. Klik op de naam om hem af te spelen.
2. **Stiltes wegknippen**
   - Neem met je telefoon een filmpje op waarin je een paar keer even stil bent, en zet het op je pc.
   - Klik bij **Stiltes wegknippen** op **Video kiezen…** en kies het bestand.
   - Verwacht: een nieuwe video die korter is, en de melding hoeveel seconden er weggeknipt is.
3. **Shorts maken**
   - Kies een video van een paar minuten.
   - Verwacht: een map `…-shorts` met staande stukken van hooguit 60 seconden.
4. **Map openen** opent `Video's/ARNET` in je bestandsbeheer.
5. In **Actielogboek** en **Taken** zie je wat de agent gemaakt heeft.

Het verwerken duurt ongeveer even lang als de video zelf. Op een oudere pc kan het langer duren.

## Ondertitels

![Ondertitels](img/fase6-ondertitels.png)

whisper.cpp luistert op je eigen pc naar de video en schrijft Nederlandse ondertitels. De video gaat
nergens heen.

1. Open **Video** → **Ondertitels**. Klik bij **Basis (148 MB)** op **Downloaden**. Dat hoeft maar
   één keer. ARNET controleert het bestand met een controlesom.
   - Wil je betere herkenning van Nederlands? Kies **Nauwkeurig (488 MB)**. Die is wel ongeveer drie
     keer zo traag.
2. Laat **Ook een video maken met de ondertitels in beeld** aan als je de ondertitels in het beeld
   wilt. Dat is handig voor TikTok en Reels, waar veel mensen zonder geluid kijken.
3. Klik op **Video kiezen…** en kies je opname. Het duurt ongeveer even lang als de video zelf.
4. Je krijgt:
   - een ondertitelbestand (`.srt`) voor YouTube;
   - een video `…-ondertiteld.mp4`;
   - de uitgeschreven tekst, handig voor een beschrijving of blog.

Controleer de ondertitels altijd even. Namen en merknamen gaan weleens mis. Een `.srt` kun je openen
en verbeteren met elke teksteditor, of met **Kdenlive**.

## Wat nog niet kan

- Automatisch de beste stukken kiezen voor shorts.
- Plaatsen op sociale media (stap 2, alleen met goedkeuring).
