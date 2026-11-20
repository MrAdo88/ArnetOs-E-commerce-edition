# ARIA-masterafbeelding (scherpere variant goedgekeurd door de founder op 20-11)

- `referentie-goedgekeurd.jpeg`: de bindende, door de founder goedgekeurde referentie (482×749).
- `ARIA_master_2048.png`: de goedgekeurde master (scherpere variant), 1323×2048. Gemaakt uit de referentie zelf met de
  gratis AI-vergroter Real-ESRGAN (lokaal gedraaid, niets naar een externe dienst). Het gezicht is niet
  opnieuw bedacht: het blijft dezelfde afbeelding, alleen scherper.
- `ARIA_master_2048_variant-zachter.png`: de niet gekozen, zachtere variant.
- `vergelijking.png` en `vergelijking-gezicht.png`: links de referentie, rechts de zachtere variant (van vóór de keuze).
- `maak_master.py`: hoe de master gemaakt is (referentie eerst verkleinen om compressieblokjes weg te
  werken, daarna in stappen vergroten).

Eerlijk: fijne details (losse haartjes, huidstructuur, glans in de ogen) zijn door de vergroter ingevuld
en zaten niet in de referentie. Dit is geen originele render in hoge resolutie.

## Lagen (voorstel, wacht op goedkeuring) — map `lagen/`

- `achtergrond.png`: de vaste achtergrond; het stuk achter ARIA is bijgemaakt (ingevuld vanuit de omgeving).
- `personage_met_ooggaten.png`: ARIA los van de achtergrond, met gaten op de plek van de oogbollen.
- `oogbollen.png`, `iris_links.png`, `iris_rechts.png`, `glans.png`: oogwit en nieuwe bruine irissen
  (bijgemaakt, op de plek en grootte van het origineel); liggen onder het gezicht, zodat de blik kan bewegen.
- `mond_binnenkant.png`: tanden, tong en mondholte (bijgemaakt); wordt pas zichtbaar als de mond opengaat.
- `ogen.json`, `mond.json`: de plekken van oogopening, iris en liplijn voor de rig.
- `lagen-overzicht.png`, `lagen-details.png`, `ogen_vergelijk.png`: ter beoordeling.
- `maak_lagen_*.py`: hoe de lagen gemaakt zijn.

Bekende beperkingen: tussen de losse krullen en de hals zit nog een stukje achtergrond aan ARIA vast;
de rand bij het blauw aangelichte haar is met de hand getrokken; de mondbinnenkant is een eerste versie.

