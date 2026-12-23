# Vermeldingen van derden (third-party notices)

ARNET OS is een commercieel product. Sommige onderdelen zijn (deels) overgenomen uit open-source
projecten. Hieronder staat per onderdeel de herkomst, de licentie en wat ARNET heeft aangepast.
De volledige licentieteksten staan in de map `licenses/`.

## OpenJarvis

- Bron: https://github.com/open-jarvis/OpenJarvis
- Upstream-versie: commit `3b1aa1792af41c5dfb14b31ed15a3d4573b58067` (16-11-2026)
- Licentie: Apache License 2.0 (`licenses/OpenJarvis-LICENSE.txt`), Copyright 2025 The OpenJarvis Authors
- Het project heeft geen NOTICE-bestand (gecontroleerd op deze commit).

| ARNET-bestand | Overgenomen uit OpenJarvis | Wijzigingen door ARNET |
|---|---|---|
| `crates/arnet-core/src/werkwijzen.rs` | De methode om terugkerende reeksen gereedschap te vinden uit `rust/crates/openjarvis-learning/src/skill_discovery.rs` (deelreeksen van lengte 2–4, minimale frequentie en slagingskans, rangschikking) en de bijbehorende testgevallen | Bron is de ARNET-takenmotor (per agent, laatste 200 taken); herhaalde stappen tellen als één; kortere reeksen binnen betere langere vallen weg; Nederlandse omschrijving; faalanalyse toegevoegd; gebruikt als ervaring in de opdracht van een agent |
| `crates/arnet-core/src/modelkeuze.rs` | De moeilijkheidsinschatting uit `src/openjarvis/learning/routing/complexity.py` en de regels van `router.py` | Omgezet naar Rust; Nederlandse signaalwoorden; alleen lokale Ollama-modellen; voorkeur voor een al geladen model |
| `crates/arnet-core/src/gevoelig.rs` | De methode van taint-tracking (gevoelige gegevens herkennen en per uitgaand gereedschap tegenhouden, `SINK_POLICY`) en de Engelse patronen en testgevallen uit `src/openjarvis/security/taint.py` en `tests/security/test_taint.py` | Alleen de invoer van uitgaand gereedschap telt (niet alles wat eerder gelezen is); Nederlandse/Europese gegevens (IBAN, telefoon met landcode of 06); kaartnummers alleen met geldige Luhn; geen Amerikaans 10-cijferpatroon; ook de echte sleutels uit de keyring; ARNET-gereedschap (`web.lezen`, `apps.webhook`) |
| `crates/arnet-core/src/werk.rs` (alleen test `ssrf_testgevallen_van_openjarvis`) | De adressen uit `tests/security/test_ssrf.py` en `test_ssrf_disguised.py` als testgevallen | Toegepast op ARNET's eigen netwerkcontrole; geen code overgenomen |
| `crates/arnet-core/src/injectie.rs` | De Engelse herkenningspatronen uit `rust/crates/openjarvis-security/src/injection.rs` en de bijbehorende testgevallen | Nederlandse patronen toegevoegd; eigen namen voor ernst en soort; eenvoudiger resultaat zonder posities; `guard` voor uitkomsten van gereedschap; koppeling aan `werk::run_tool` en `browser::ask_about_page` |

Er wordt geen OpenJarvis-code als los programma of Python-pakket meegeleverd. Er zijn geen
modellen of gegevensbestanden uit OpenJarvis overgenomen.

## Lettertypes Inter en JetBrains Mono (B256)

- Inter: https://github.com/rsms/inter — via `@fontsource-variable/inter` 5.3.0
- JetBrains Mono: https://github.com/JetBrains/JetBrainsMono — via `@fontsource-variable/jetbrains-mono` 5.3.0
- Licentie: SIL Open Font License 1.1 (`licenses/Inter-OFL.txt`, `licenses/JetBrainsMono-OFL.txt`). Ongewijzigd meegeleverd in de app, zodat de letters zonder
  internet werken; niet los verkocht.

## Externe open-source tools voor ARNET Exposure (optioneel lokaal geïnstalleerd)

Deze tools worden niet in de ARNET-binary ingebakken, maar kunnen op verzoek van de gebruiker in een eigen geïsoleerde map (`<data_dir>/exposure-venv`) of lokale container (`127.0.0.1`) worden geïnstalleerd en aangestuurd via `crates/arnet-core/src/exposure_tools.rs`:

| Tool | Bron (GitHub) | Licentie | Doel in ARNET Exposure |
|---|---|---|---|
| `yt-dlp` | https://github.com/yt-dlp/yt-dlp | Unlicense (Publiek domein) | Openbare kanaal- en clip-metadata ophalen (o.a. weergaven voor CPM-verificatie) |
| `auto-editor` | https://github.com/WyattBlue/auto-editor | Unlicense (Publiek domein) | Automatisch stiltes en dode momenten uit promo-video's knippen |
| `faster-whisper` | https://github.com/SYSTRAN/faster-whisper | MIT | Lokale spraak-naar-tekst met woord-tijdstempels voor ondertitels in promo-clips |
| `SearXNG` | https://github.com/searxng/searxng | AGPL-3.0 | Privé lokale zoekinstantie (`tools/searxng/`, `127.0.0.1:8888`) voor discovery |
| `Postiz` | https://github.com/gitroomhq/postiz-app | AGPL-3.0 | Optionele zelfgehoste multi-platform social scheduler (`127.0.0.1:4007`) |
| `FFmpeg` | https://github.com/FFmpeg/FFmpeg | LGPL-2.1 / GPL-2+ | Lokale videomontage, 9:16 vertical crop en ondertitels inbranden |
