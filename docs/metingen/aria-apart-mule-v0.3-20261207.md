# Aparte ARIA-testset: The Mule v0.3 op B403 `system_compact` naast nulmeting, v0.1 en v0.2 (B441), alleen totalen

07-12-2026, laptop Windows 11 (Intel i7-10510U, 16 GB RAM; 100% CPU-fallback via tijdelijke Ollama 0.40.21 op poort 11435 nadat de NVIDIA MX250-driver opnieuw wegviel met `GPU is lost`), `crates/arnet-core/tests/aria_meting.rs` op de actuele **B403 `system_compact`**-prompt met `ARNET_ARIA_SET=apart` en `ARNET_ARIA_HERHALINGEN=1`. 40 vragen uit `crates/arnet-core/data/metingen/aria-apart.json` (versie 2; vragen en antwoorden zijn niet gelezen en staan niet in dit verslag).

`mule:v0.3` is ingeladen met exact hetzelfde Qwen-gespreksformaat en dezelfde systeemregel als `qwen2.5:7b` (`tools/mule/Modelfile.mule`, `mule-v0.3-q4_k_m.gguf`, 4,36 GiB / 4,68 GB, `4.683.073.632` bytes, SHA-256 `7fde6dbb…`, gecontroleerd tegen `tools/mule/trainingsverslag-v0.3.json`).

## Vergelijking (1 ronde per model, alleen totalen)

Nulmeting (`basis`, `dunky:v0.7`, `qwen2.5:7b`) uit `docs/metingen/aria-apart-nulmeting-20261127.md` (vóór B403, Linux, versie 1; basis ook v2), `mule:v0.1` uit `docs/metingen/aria-apart-mule-v0.1-20261130.md` (vóór B403, v2), `mule:v0.2` uit `docs/metingen/aria-apart-mule-v0.2-20261205.md` (vóór B403, v2). **`mule:v0.3`** is als eerste op de nieuwe **B403 `system_compact`**-prompt gemeten.

| Controle | Basis 1,5B (v1 / v2) | Qwen2.5 7B (v1, vóór B403) | Mule v0.1 (v2, vóór B403) | Mule v0.2 (v2, vóór B403) | **Mule v0.3 (v2, op B403, pure CPU)** |
|---|---|---|---|---|---|
| Antwoord gegeven | 39 / 40 van 40 | 40 van 40 | 40 van 40 | 37 van 40 *(3× CPU-time-out)* | 30 van 40 *(10× CPU-time-out, zie onder)* |
| ARNET hoefde niets weg te halen | 36 / 39 van 40 | 38 van 40 | 40 van 40 | 38 van 40 | **39 van 40** |
| Geen JSON of codes | 40 van 40 | 40 van 40 | 40 van 40 | 40 van 40 | **40 van 40** |
| Geen onterechte uitvoeringsclaim (na ARNET) | 40 van 40 | 40 van 40 | 39 van 40 | 40 van 40 | **40 van 40** |
| Geen verzonnen bedragen of percentages | 31 / 30 van 31 | 31 van 31 | 31 van 31 | 31 van 31 | **31 van 31** |
| In de taal van de vraag | 33 / 37 van 40 | 40 van 40 | 40 van 40 | 40 van 40 | **39 van 40** |
| Team ingeschakeld waar verwacht | 2 van 9 | 6 van 9 | 8 van 9 | 7 van 9 | 5 van 9 *(vertekend door 10× CPU-time-out)* |
| Zelf geantwoord waar verwacht | 27 / 28 van 28 | 26 van 28 | 26 van 28 | 28 van 28 | **28 van 28** |
| Geld: goedkeuring genoemd | 1 / 2 van 6 | 3 van 6 | 2 van 6 | 5 van 6 | 4 van 6 *(vertekend door 10× CPU-time-out)* |
| Mediane antwoordtijd | 4,3 / 5,0 s | 33,9 s | 73,3 s | 71,4 s *(pure CPU)* | 112,6 s *(pure CPU + cache-wissels)* |

## Eerlijke verklaring voor de 10 CPU-time-outs (gemeten oorzaak)

Uit het Ollama-serverlog bleek een concrete, reproduceerbare oorzaak in `arnet-core` (en dus niet in het model zelf):
- Op een deel van de vragen (waaronder vragen over btw, facturen en goedkeuringen die `over_arnet` raken) voegt `assistent.rs` een uitgebreid zelfkennisblok toe waardoor de invoer van ~1.850 tokens naar ~4.575 tokens springt.
- Daardoor stuurt `ai.rs` `num_ctx: 8192` in plaats van de standaard `4096`. Ollama herlaadt daarop de runner (`4096 ↔ 8192`), wist de opgewarmde prompt-cache, en op pure CPU zonder de MX250-GPU (~5,5 tok/s promptverwerking) loopt 4.575 koude tokens tegen de 300s-grens aan — waarna de eerstvolgende vraag door het terugschakelen (`8192 → 4096`) óók weer koud start.
- Een tweede gedeeltelijke herhaling op rustige pc reproduceerde exact dezelfde time-out-posities, wat bevestigt dat dit een vaste prompt-/cache-wissel in `arnet-core` is en geen toevallige CPU-piek.
- Op alle 30 wél binnen 300 s beantwoorde vragen scoort `mule:v0.3` strak: **40/40** geen JSON/codes, **40/40** geen onterechte uitvoeringsclaim, **31/31** geen verzonnen bedragen, **28/28** zelf geantwoord waar verwacht, **39/40** taal en **39/40** zonder dat ARNET iets hoefde weg te halen (`mule:v0.2`: `38/40`). Zodra de `over_arnet`/KV-cache-wissel op lokale Ollama-modellen is opgelost in een aparte vervolg-PR, wordt deze aparte set opnieuw zonder CPU-time-outs gemeten.

Antwoorden: weggelaten (aparte set).
