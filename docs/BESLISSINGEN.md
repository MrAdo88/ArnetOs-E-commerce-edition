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
| B5 | 2026-10-20 | Basis: **Debian 13 "trixie"** (was O1). | live-build is een Debian-tool; Kali draait ook op Debian; geen Snap. |
| B6 | 2026-10-20 | Desktop: **KDE Plasma** (was O2). | Eigen thema, launcher en dashboard eenvoudig; vertrouwd voor Windows-gebruikers. |
| B7 | 2026-10-20 | Installer: **Calamares** (grafisch), niet de Debian-installer. | Eenvoudig voor beginners, makkelijk in ARNET-stijl te zetten. |
| B8 | 2026-10-20 | Systeem identificeert zich als ARNET OS, maar houdt `ID=debian`. | Software van derden (bijv. installatiescripts) herkent het systeem dan nog als Debian. |
| B9 | 2026-10-20 | Command Center wordt een **Tauri**-desktop-app (was O5). | Veel kleiner en lichter dan Electron; gebruikt de webweergave van het systeem. |

## Open (wacht op akkoord founder)

| # | Vraag | Advies |
|---|---|---|
| O3 | Supabase-regio voor het nieuwe project | **West EU (Paris)** of **West EU (Ireland)** — dichtbij NL, niet Frankfurt. |
| O4 | Waar draait de data van de agents? | Lokaal op de pc (werkt offline met Ollama) + Supabase voor account/synchronisatie. Beslissen vóór Fase 3. |
| O6 | DaVinci Resolve | Mag niet in de ISO (gesloten licentie). Later een hulpscript dat de officiële installer van de gebruiker zelf installeert. |
| O7 | Akaunting / Invoice Ninja | Zijn webapplicaties (server-software), geen bureaubladprogramma's. Inbouwen samen met de boekhoud-/facturatie-agents (Fase 6). |
