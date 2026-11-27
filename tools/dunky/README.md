# Dunky v0.1: voorbereiding van het bijtrainen

**Stand (27-11-2026): Dunky v0.1 tot v0.8 zijn getraind (op de processor) en in Ollama gemeten. Niet uitgebracht. Sinds B326 meten we
elke versie drie keer, met opwarmen. Zo gemeten halen v0.3, v0.5 en v0.7 de uitbrengregel op beide sets (alleen v0.5 ook zonder
opwarmen); v0.8 is slechter dan v0.7 (B333). De score beoordeelt geen taal: eerst het taaloordeel (`docs/metingen/taaloordeel-ronde1.md`).
Uitbrengen vraagt apart akkoord.** In de app voeg je Dunky toe bij AI kiezen → Ollama → "Dunky (proefversie)" met het bestand `dunky-v0.7-q8_0.gguf` (B341). Uitkomst en
uitleg: `docs/ARNET_MODELS_PROGRESS.md` (fase 6) en `docs/metingen/e-commerce-v4-dunky-v0.1-20261125.md`. De adapters
van v0.1, v0.5 en v0.7 staan in `modellen/` (v0.5 en v0.7 sinds B334); het trainingsverslag met controlegetallen in `trainingsverslag-v0.1.json`. De GPU-stand van
het script (QLoRA) is **nog nooit op een GPU gedraaid**.

Dunky wordt een bestaand open model (`Qwen/Qwen2.5-1.5B-Instruct`, licentie Apache-2.0) dat we bijtrainen
met een kleine adapter (QLoRA). Geen eigen basismodel, geen eigen architectuur.

## Waarom deze twee doelen

Uit de meting (`docs/metingen/`) met het basismodel van 1,5B:

| Soort taak | Basismodel 1,5B |
|---|---|
| Het juiste gereedschap kiezen | 3 van 30 |
| Geen regel: niets verzinnen | 0 van 6 (3 van 6 met de vaste nacontrole) |
| Een meegegeven regel gebruiken | 4 van 4 |
| Productbeschrijving | 20 van 20 |
| Klantbericht doorsturen | 11 van 15 |

Daar zit dus de winst: gereedschap kiezen, en eerlijk zeggen dat er geen regel is.

## Wat er in deze map staat

| Bestand | Wat |
|---|---|
| `instructies.json` | De instructies die een model krijgt. Geschreven door de kern zelf; een test houdt het gelijk aan de code |
| `maak_trainingsdata.py` | Maakt de voorbeelden (altijd dezelfde uitkomst) en controleert dat er niets uit de meting in zit |
| `data/train.jsonl` | 630 voorbeelden om op te trainen (v0.8: 23 doorstuurvoorbeelden per keuze; sinds v0.6: 20 doorstuurvoorbeelden per keuze; 70 beschrijvingen van 35 tot 44 woorden, de bekende verzonnen beloften eruit (een paar zitten er nog in, B325); extra gereedschapszinnen voor prijs, ook actie- en kortingsprijs, voorraad naar nul en aanvullen) |
| `data/validatie.jsonl` | 88 voorbeelden met andere zinsvormen, om tijdens het trainen op te letten |
| `train_dunky.py` | Het trainingsscript (QLoRA) |
| `test_dunky.py` | Controle van de gegevens en van de proefstand van het script |

## Eerlijk over de voorbeelden

- Ze zijn **met sjablonen gemaakt door Claude**. Het zijn geen echte opdrachten van gebruikers. Er zit dus geen
  privégegeven in, maar ze zijn minder gevarieerd dan echt werk.
- De meting is ook door Claude opgesteld. De zinnen overlappen niet (dat controleert het script), maar de
  **stijl lijkt op elkaar**. De lekcontrole vergelijkt alleen tekst: een vraag met dezelfde inhoud in andere woorden
  (bijv. "refund-termijn" tegenover "terugbetalen na een retour") glipt erdoor. Een hogere score na het trainen kan daardoor gunstiger uitvallen dan bij echte
  opdrachten. Echte opdrachten (via de Leerbank, met toestemming) zijn daarom de volgende stap.
- Echte opdrachten toevoegen (B326): `python3 tools/leerbank/export.py <download> <map>` maakt `dataset.jsonl`;
  `python3 tools/dunky/maak_trainingsdata.py --met-leerbank <map>/dataset.jsonl <buiten-de-repo>/train.jsonl` voegt die
  bij de voorbeelden na dezelfde lekcontrole (plus een productcontrole op de vrije tekst) en weigert te schrijven in de repository. Train daarna met `--train` op dat
  bestand. Nog niet gebruikt: de Leerbank is leeg.
- Verdeling van de 630 trainingsvoorbeelden (v0.8): gereedschap kiezen 237, geen regel 112, regel gebruiken 72,
  verlopen regel 24, doorsturen 115, productbeschrijving 70. De "geen regel"-vragen zijn uit onderdelen samengesteld (bijvoorbeeld
  "Welk btw-tarief geldt voor …" met twintig verschillende zaken); dat is veel van hetzelfde soort zin.
- Doorsturen zit erbij (sinds v0.8 23 per keuze, v0.4 tot v0.7 20, daarvoor 10) om te voorkomen dat het bijtrainen die taak slechter
  maakt. In v0.4 ging doorsturen op de gewone set en set v2 foutloos (set v3: 24 van 25); v0.5 houdt dezelfde voorbeelden.
- Productbeschrijvingen: met de hand geschreven. In set v3 gingen 7 taken (vrije tekst) over dezelfde soort product;
  de lekcontrole ziet dat sinds B324 en die taken zijn vervangen (set v4). In v0.6 zijn 33 voorbeelden herschreven zonder de gevonden verzonnen beloften, met een controle. In v0.7 is die controle strenger (ook vervoegingen, losse getallen en telwoorden) en eist een tweede controle dat elke beschrijving alle gegeven kenmerken noemt; 21 beschrijvingen herschreven. Beloften in heel eigen woorden kan geen woordcontrole vangen. In v0.2 te kort (17 woorden);
  sinds v0.3 35 tot 44 woorden; v0.5 heeft er 70 (v0.4: 40).
- Gereedschap: sinds v0.3 24 tot 48 voorbeelden per gereedschap (v0.2: 6 tot 123); v0.5 26 tot 63 (voorraad en prijs
  meer, omdat v0.4 daar vergiste).
- Niets uit de **aparte testset** (`crates/arnet-core/data/metingen/e-commerce-apart.json`) mag in de voorbeelden;
  de lekcontrole vergelijkt elke vraag met elke taak uit beide meetsets (gelijkenis vanaf 0,75). Tot en met v0.3
  was die controle te zwak: er zaten bijna-gelijke zinnen in (zie B304). Meten op die set: `ARNET_METING_SET=apart`.
- De platforms en regels in de voorbeelden zijn verzonnen (Marktkade, Koopstraat, …), met opzet.

## Trainen op de processor (zo is v0.1 gemaakt)

Geen GPU nodig, wel geduld: ongeveer 90 minuten voor 2 rondes op 4 kernen met AMX, 4,5 GB geheugen.
```
pip install torch --index-url https://download.pytorch.org/whl/cpu
pip install transformers peft accelerate safetensors
python3 train_dunky.py --cpu --basis /pad/naar/Qwen2.5-1.5B-Instruct --rondes 2
```

## Meten tegen het basismodel

```
python3 meetserver.py --basis /pad/naar/Qwen2.5-1.5B-Instruct --adapter dunky-v0.1-adapter --poort 11500
ARNET_LIVE_OLLAMA_URL=http://127.0.0.1:11500 ARNET_METING_MODELLEN=basis,dunky \
    cargo test --test arnet_meting -- --ignored --nocapture      # in crates/arnet-core
```
De meetserver beantwoordt het verzoek dat ARNET aan Ollama stuurt, met het basismodel (`basis`) of met Dunky
(`dunky`). Zo gaan beide langs precies dezelfde weg. Dit meet in Python, niet in Ollama of de app.

## Trainen op een gratis GPU (Kaggle of Colab; niet gecontroleerd)

Dit kost niets, maar vraagt een account op naam van de founder (Kaggle of Google Colab).

1. Maak een gratis account op kaggle.com en bevestig je telefoonnummer (nodig voor de GPU).
2. Maak een nieuw notebook, zet rechts bij **Accelerator** de GPU aan (T4) en internet aan.
3. Zet deze map (`tools/dunky/`) in het notebook.
4. Draai in een cel:
   ```
   !pip install --upgrade transformers accelerate bitsandbytes peft
   !python3 train_dunky.py --proef
   !python3 train_dunky.py
   ```
5. Bewaar de map `dunky-v0.1-adapter/` (met `trainingsverslag.json`).

Geen sleutels nodig: het basismodel is openbaar. Zet nooit een sleutel in het notebook.

**Verwacht bij de eerste run kleine fouten.** Het script volgt de officiële documentatie van 25-11-2026, maar is
niet gedraaid. Niet gecontroleerd: het samenvoegen (`--samenvoegen`) en het rekentype op een T4.

## Uitbrengen: alleen als Dunky beter is dan het basismodel

Een lager verlies tijdens het trainen bewijst niets. De regel:

1. Meet het **basismodel** en **Dunky** op dezelfde takenset, dezelfde computer, dezelfde instellingen:
   ```
   ARNET_METING_MODELLEN=qwen2.5:1.5b,dunky:v0.1 cargo test --test arnet_meting -- --ignored --nocapture
   ```
2. Dunky mag alleen uit als hij **beter** scoort op gereedschap kiezen en op de regel-taken, en **niet slechter**
   op productbeschrijving en doorsturen.
3. Leg beide uitkomsten vast in `docs/metingen/` en in `docs/ARNET_MODELS_PROGRESS.md`. Is Dunky niet beter, dan
   wordt hij niet uitgebracht en schrijven we op waarom.

## Dunky in Ollama krijgen (werkt, 25-11-2026)

1. Samenvoegen: `python3 train_dunky.py --samenvoegen --cpu --basis /pad/naar/Qwen2.5-1.5B-Instruct --uit modellen/dunky-v0.1-adapter`
2. Omzetten met het officiële script van llama.cpp (MIT):
   `python3 llama.cpp/convert_hf_to_gguf.py modellen/dunky-v0.1-adapter-samengevoegd --outtype q8_0 --outfile dunky-v0.1-q8_0.gguf`
3. In Ollama: `ollama create dunky:v0.1 -f Modelfile.dunky-v0.1` (in de map met het GGUF-bestand).

Ollama haalde het gespreksformaat niet zelf uit het GGUF-bestand; zonder het Modelfile ziet het model de instructie
niet goed. Het Modelfile neemt het formaat over van het officiële Ollama-model `qwen2.5:1.5b`.

## De gegevens opnieuw maken of controleren

```
python3 tools/dunky/maak_trainingsdata.py              # opnieuw maken
python3 tools/dunky/maak_trainingsdata.py --controleer # controleren
python3 tools/dunky/test_dunky.py                      # alle controles
```
