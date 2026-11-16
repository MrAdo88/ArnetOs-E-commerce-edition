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
| `crates/arnet-core/src/injectie.rs` | De Engelse herkenningspatronen uit `rust/crates/openjarvis-security/src/injection.rs` en de bijbehorende testgevallen | Nederlandse patronen toegevoegd; eigen namen voor ernst en soort; eenvoudiger resultaat zonder posities; `guard` voor uitkomsten van gereedschap; koppeling aan `werk::run_tool` en `browser::ask_about_page` |

Er wordt geen OpenJarvis-code als los programma of Python-pakket meegeleverd. Er zijn geen
modellen of gegevensbestanden uit OpenJarvis overgenomen.
