# Beslissingen

Elke beslissing krijgt een nummer. Wijzigen kan altijd, maar dan met een nieuwe regel
zodat de geschiedenis zichtbaar blijft.

## Genomen

| # | Datum | Beslissing | Reden |
|---|---|---|---|
| B1 | 2026-10-20 | Alle ARNET OS-code komt in `MrAdo88/ArnetOs-E-commerce-edition`. De repo `business-os` wordt **niet** gebruikt of gelezen. | `business-os` wordt door een ander AI-project gebruikt; gescheiden houden voorkomt conflicten. |
| B2 | 2026-10-20 | Command Center wordt **nieuw gebouwd** in deze repo (geen hergebruik van Business OS-code). | Volgt uit B1. |
| B3 | 2026-10-20 | Eigen, **nieuw** Supabase-project in het account van de founder. Niet het bestaande project in Frankfurt en niet in regio Frankfurt. | Frankfurt-project is in gebruik door een ander AI-project. |
| B4 | 2026-10-20 | ISO bouwen met **live-build**. | Volledig scriptbaar, reproduceerbaar, zelfde aanpak als Kali Linux. |

## Open (wacht op akkoord founder)

| # | Vraag | Advies |
|---|---|---|
| O1 | Basis: Debian 13 of Ubuntu LTS? | **Debian 13 "trixie"** — live-build is een Debian-tool, Kali draait op Debian, geen Snap. |
| O2 | Desktop: KDE Plasma of GNOME? | **KDE Plasma** — makkelijker eigen thema, launcher en dashboard; vertrouwd voor Windows-gebruikers. |
| O3 | Supabase-regio voor het nieuwe project | **West EU (Paris)** of **West EU (Ireland)** — dichtbij NL, niet Frankfurt. |
| O4 | Waar draait de data van de agents? | Lokaal op de pc (werkt offline met Ollama) + Supabase voor account/synchronisatie. Beslissen vóór Fase 3. |
| O5 | Desktop-app: Tauri of Electron? | **Tauri** — veel kleiner en lichter. Beslissen vóór Fase 2. |
