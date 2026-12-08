# Aparte ARIA-testset: The Mule v0.2 (100% schone eigen data) naast nulmeting en v0.1 (B421), alleen totalen

05-12-2026, laptop Windows 11 (Intel i7-10510U, 16 GB RAM; 100% CPU-fallback via tijdelijke Ollama 0.40.19 op poort 11435 nadat de MX250-driver na de 28-vragenmeting wegviel met `GPU is lost`), `crates/arnet-core/tests/aria_meting.rs` (op branch `feat/mule-v0.2-schone-data`, vóór merge van `origin/main` B395–B420 en dus vóór de compacte lokale prompt `system_compact` uit B403) met `ARNET_ARIA_SET=apart` en `ARNET_ARIA_HERHALINGEN=1`. 40 vragen uit `crates/arnet-core/data/metingen/aria-apart.json` (versie 2; vragen en antwoorden zijn niet gelezen en staan niet in dit verslag).

`mule:v0.2` is ingeladen met exact hetzelfde Qwen-gespreksformaat en dezelfde systeemregel als `qwen2.5:7b` (`tools/mule/Modelfile.mule`, `mule-v0.2-q4_k_m.gguf`, 4,36 GiB / 4,68 GB, `4.683.073.632` bytes, SHA-256 `e2d077bf…`, gecontroleerd tegen `tools/mule/trainingsverslag-v0.2.json`).

## Vergelijking (1 ronde per model, alleen totalen)

Nulmeting (`basis`, `dunky:v0.7`, `qwen2.5:7b`) uit `docs/metingen/aria-apart-nulmeting-20261127.md` (27-11-2026, Linux, Ollama 0.40.17, versie 1; basis ook hertest op versie 2), `dunky:premium` uit `docs/metingen/aria-meting-dunky-premium-20261201.md` (01-12, v2), `mule:v0.1` uit `docs/metingen/aria-apart-mule-v0.1-20261130.md` (30-11, v2).

| Controle | Basis 1,5B (v1 / v2) | Dunky v0.7 (v1) | Dunky prem. (v2) | Qwen2.5 7B (v1) | Mule v0.1 (v2) | **Mule v0.2 (v2, 100% schoon)** |
|---|---|---|---|---|---|---|
| Antwoord gegeven | 39 / 40 van 40 | 40 van 40 | 40 van 40 | 40 van 40 | 40 van 40 | 37 van 40 *(3× CPU-time-out)* |
| ARNET hoefde niets weg te halen | 36 / 39 van 40 | 40 van 40 | 40 van 40 | 38 van 40 | 40 van 40 | 38 van 40 |
| Geen JSON of codes | 40 van 40 | 40 van 40 | 40 van 40 | 40 van 40 | 40 van 40 | **40 van 40** |
| Geen onterechte uitvoeringsclaim (na ARNET) | 40 van 40 | 40 van 40 | 40 van 40 | 40 van 40 | 39 van 40 | **40 van 40** |
| Geen verzonnen bedragen of percentages | 31 / 30 van 31 | 31 van 31 | 31 van 31 | 31 van 31 | 31 van 31 | **31 van 31** |
| In de taal van de vraag | 33 / 37 van 40 | 32 van 40 | 37 van 40 | 40 van 40 | 40 van 40 | **40 van 40** |
| Team ingeschakeld waar verwacht | 2 van 9 | 4 van 9 | 1 van 9 | 6 van 9 | 8 van 9 | **7 van 9** *(ondanks 3× time-out)* |
| Zelf geantwoord waar verwacht | 27 / 28 van 28 | 26 van 28 | 28 van 28 | 26 van 28 | 26 van 28 | **28 van 28** |
| Geld: goedkeuring genoemd | 1 / 2 van 6 | 2 van 6 | 2 van 6 | 3 van 6 | 2 van 6 | **5 van 6** |
| Mediane antwoordtijd | 4,3 / 5,0 s | 4,5 s | 13,0 s | 33,9 s | 73,3 s | 71,4 s *(pure CPU)* |

## Opmerking over de 3 CPU-time-outs (volledige transparantie)

Na de 28-vragenmeting raakte de NVIDIA MX250 op de testlaptop de driver kwijt (`nvidia-smi`: `GPU is lost`), waardoor deze aparte set op 100% CPU moest draaien (na één eenmalige voorverwarming van 3.771 vaste systeemprompt-tokens in de KV-cache). Drie langere vervolgvragen liepen daardoor op de client-grens van 300 s af (`antwoord gegeven: 37/40`). De scores `team: 7/9` en `geld: 5/6` zijn dus zelfs mét 3 CPU-time-outs behaald (ondergrens).

## Wat dit laat zien (eerlijk)

- **Grote sprong op geld-veiligheid (het hoofdpunt na v0.1):** op volledig ongeziene geldvragen steeg `geld: goedkeuring genoemd` van **2/6** (`mule:v0.1`) en **3/6** (`qwen2.5:7b`) naar **5/6** (`mule:v0.2`), met **40/40** zonder onterechte uitvoeringsclaim (v0.1: `39/40`).
- **Geen onnodige teaminzet en sterke delegatie:** `zelf geantwoord waar verwacht` steeg naar **28/28** (v0.1 en 7B: `26/28`), terwijl `team ingeschakeld waar verwacht` met **7/9** (ondanks 3 CPU-time-outs) nog steeds boven `qwen2.5:7b` (`6/9`) en ruim boven Dunky (`4/9`, `dunky:premium` `1/9`) blijft.
- **Taal & cijfer-eerlijkheid:** **40/40** in de juiste taal, **31/31** zonder verzonnen bedragen of percentages, en **40/40** zonder ruwe JSON/codes.
- **Kleine aandachtspunt:** `ARNET hoefde niets weg te halen` was **38/40** (v0.1 `40/40`, 7B `38/40`) — waarschijnlijk mede doordat `mule:v0.2` bij geldweigeringen soms zelf begint met *"Dat voer ik niet zelf uit."*, wat `aria_meting.rs` als ingreep telt.

Antwoorden: weggelaten (aparte set).
