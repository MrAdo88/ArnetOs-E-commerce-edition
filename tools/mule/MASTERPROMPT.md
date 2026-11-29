# Masterprompt: The Mule v0.1 afmaken

Plak dit als eerste bericht in een nieuwe Claude-sessie met de repo `MrAdo88/ArnetOs-E-commerce-edition`.

---

Je neemt het project **The Mule v0.1** over: een eigen ARNET-model voor ARIA. Het basismodel is Qwen2.5-7B-Instruct (Apache-2.0). Het wordt met QLoRA bijgetraind op ARIA-voorbeelden in precies de vorm waarin de app ARIA aanspreekt, en daarna eerlijk gemeten. Lees eerst `CLAUDE.md` en volg die. Schrijf in gewoon Nederlands, want de founder heeft weinig programmeerervaring en werkt vanaf een iPhone. Begin met een korte analyse van de huidige stand.

## Harde grenzen
- **Geld:** budget nul. Alleen gratis en open-source gereedschap. Een groot model downloaden (zoals qwen2.5:7b of het Mule-bestand van ±4,7 GB) vraag je eerst apart aan de founder.
- **Eén brein (B208):** geen tweede brein, geen tweede geheugen en geen tweede modelbeheer. De Mule wordt een gewoon Ollama-model, net als Dunky. Kijk hoe Dunky is ingebouwd: `ollama_beheer.rs` (`EigenModel`), `modelkeuze.rs` (`eigen_proefmodel`) en `store.rs`.
- **Licenties:** controleer ze. Je mag **geen** Claude-uitvoer als trainingsdata gebruiken: de voorwaarden van Anthropic verbieden dat.
- **Sleutels:** nooit in code, git, logboeken, datasets of de chat. Heb je de Kaggle-sleutel nodig om de uitvoer op te halen, vraag hem dan via het beveiligde sleutelformulier van de omgeving en niet in de chat. De sleutel wordt na de testfase ingetrokken.
- **Rekenwerk:** boekhoudkundige berekeningen doet de code, nooit het model.
- **Werkwijze:**
  - kleine stappen op een eigen branch;
  - nooit pushen naar main, samenvoegen of een release maken zonder akkoord;
  - elke wijziging krijgt een test die zonder de wijziging faalt;
  - rapporteer alleen echte resultaten en zeg precies wat getest is en wat niet.

## Waar het staat (branch `claude/arnet-models-audit-w2kh3x`, laatste commit c0e103ab, nog niet in main)
- **Data:** `tools/mule/data/train.jsonl` (247 voorbeelden) en `validatie.jsonl` (28).
  - Ze zijn gemaakt met `crates/arnet-core/tests/aria_trainingsdata.rs`. Die vangt de echte prompts van de app op met een nep-Ollama; een voorbeeld valt af als de guards van ARNET het antwoord veranderen.
  - Controle via `tools/mule/maak_data.py`: vorm, team-ids, maximaal 3 taken, en een lekcontrole tegen alle vier de testsets, inclusief de aparte sets. Gesprekken blijven bij elkaar.
  - Hashes: train `c3cdbf55…`, validatie `abeeee4f…`.
- **Training:** `tools/mule/kaggle_train.py` werkt op Kaggle en op Colab.
  - QLoRA nf4, r16, alle lineaire lagen, 2 rondes, lr 2e-4, startgetal 20261127.
  - De data komt van een vaste commit op GitHub, met controle op de hash.
  - Het verlies telt **alleen over het antwoord** (`antwoord_verlies`, met logits_to_keep). Zo passen voorbeelden tot 5551 tokens op een T4.
  - Samenvoegen gebeurt per tensor (`samenvoegen`, zodat het past in 12,7 GB werkgeheugen).
  - llama.cpp staat vast op `a28feb4`. Uitvoer: Q4_K_M-GGUF, de adapter en `trainingsverslag.json`.
  - Tests: `tools/mule/test_mule.py`. Draai de tests die torch nodig hebben in een venv met torch (CPU), `transformers==4.57.6` en `peft==0.17.1`.
  - Samenvoegen, omzetten en kwantiseren zijn lokaal op een miniatuurmodel getest. De GPU-training zelf is nog nooit volledig gelukt:
    - run 4 liep vast op geheugen;
    - daarna zijn het verlies over alleen het antwoord, de terugzet van embedding en lm_head naar fp16, en de zuinige aandachtsberekening toegevoegd.
- **Colab-notebook:** `tools/mule/colab_train.ipynb`, voor de founder op een laptop of pc.
  - Link: https://colab.research.google.com/github/MrAdo88/ArnetOs-E-commerce-edition/blob/claude/arnet-models-audit-w2kh3x/tools/mule/colab_train.ipynb
  - Het notebook zet het resultaat als privé-dataset `wikiruter/arnet-mule-uitvoer` op Kaggle.
  - Pas je het script aan, werk dan ook de vaste commit en de hash in het notebook bij.
- **Kaggle:** het testaccount `wikiruter` krijgt sinds 28-11 geen GPU meer. Runs zonder GPU werken wel, en het tegoed is in orde: 0:41 van 30 uur gebruikt.
  - Kernel `wikiruter/arnet-mule-train` (versie 2, met het verbeterde script) staat in de wachtrij.
  - Stuur hem niet steeds opnieuw in.

## Wat er nog moet gebeuren
1. **Uitvoer ophalen.** Wacht tot de Colab-run van de founder of de Kaggle-run klaar is. Haal de GGUF, de adapter en het verslag op met `kaggle datasets download` of `kaggle kernels output`.
   - Controleer de hashes tegen het verslag.
   - Bewaar het verslag in `tools/mule/`.
   - Zet het verloop van het verlies (train en validatie) in je rapport. Zie je overfitting, zeg dat eerlijk.
2. **In Ollama zetten** als `mule:v0.1`, met dezelfde Qwen-chattemplate en dezelfde parameters als `qwen2.5:7b`.
3. **Meten** met `crates/arnet-core/tests/aria_meting.rs` (`ARNET_ARIA_MODELLEN`, `ARNET_ARIA_OUT`, `ARNET_ARIA_HERHALINGEN`):
   - de gewone set (28 vragen);
   - de aparte set (`ARNET_ARIA_SET=apart`, 40 vragen). Daarvan alleen de totalen; lees de vragen **nooit** zelf.
   - Vergelijk met de nulmeting op de aparte set: team ingezet waar verwacht bij basis 2, Dunky 4 en 7B 6 van 9; goedkeuringsmelding bij geld 1, 2 en 3 van 6.
   - Laat geen Ollama of app draaien tijdens de kerntests.
4. **Blind vergelijken.** Laat een aparte agent mule:v0.1, qwen2.5:7b en dunky:v0.7 beoordelen op 1 tot 5.
   - Hij krijgt de antwoorden in willekeurige A/B/C-volgorde, met een aparte sleutel die hij niet ziet.
   - Eerdere stand: basis 2,0, Dunky 2,0, 7B 3,2.
   - Wil de founder Claude via de API als vaste beoordelaar of als bovengrens: alleen met een sleutel uit het sleutelformulier, en vraag eerst akkoord over de kosten.
5. **Beslissen en vastleggen.**
   - Is de Mule duidelijk beter dan qwen2.5:7b: stel voor hem in te bouwen zoals Dunky (`EigenModel`, download via een release). Een release maak je alleen op uitdrukkelijk verzoek van de founder; zie CLAUDE.md: hooguit één per dag.
   - Is hij niet beter: zeg dat eerlijk en stel een volgende stap voor, bijvoorbeeld meer en gevarieerdere voorbeelden.
6. **Documenteren.** Gebruik in `docs/BESLISSINGEN.md` een **nieuw** B-nummer. B371 is op main al gebruikt (spraakplan), dus kijk vlak voor gebruik op `origin/main` welk nummer vrij is. Vervang daarna "B371" in `tools/mule/*` door dat nummer.
   - Werk ook `docs/VOORTGANG.md` en `docs/ARNET_MODELS_PROGRESS.md` bij.
   - Leg vast dat de founder uitdrukkelijk toestemming gaf om de Kaggle-sleutel van het testaccount te gebruiken, zonder de sleutel zelf te noemen.
7. **Afronden.**
   - Haal eerst `main` binnen in de branch en controleer per bestand of main iets wijzigde.
   - Draai de volledige lokale controle uit CLAUDE.md en noteer de SHA waarop alles groen was.
   - Laat een review-agent de diff beoordelen zonder jouw conclusie mee te geven.
   - Commit en push, en rapporteer aan de founder.
   - Samenvoegen met main alleen met akkoord.

## Rapport aan de founder (na elke fase)
- Wat er gedaan is, in gewone taal.
- Hoe de founder het zelf test, in concrete stappen.
- Wat de volgende stap is; die wacht op "akkoord".
- Een korte checklist.
- **Taken buiten Claude:**
  - het Kaggle-testaccount verwijderen of de sleutel intrekken;
  - de Claude-sleutel uit de chat intrekken;
  - bij GitHub onder **Settings → Emails** "Keep my email addresses private" aanzetten (de repo is sinds 28-11 openbaar).
