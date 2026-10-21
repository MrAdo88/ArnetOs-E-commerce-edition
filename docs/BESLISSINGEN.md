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
| B10 | 2026-10-20 | Systeem-keyring voor API-sleutels: **GNOME Keyring** (Secret Service), niet KWallet. | Wordt bij inloggen met wachtwoord automatisch aangemaakt en ontgrendeld (PAM) — geen extra wachtwoord. KWallet vroeg om een technische wizard (standaard GPG) en een tweede wachtwoord. |
| B11 | 2026-10-20 | Het Command Center is het welkomstscherm: opent bij inloggen, staat vooraan in de taakbalk. KDE-welkomstvenster verwijderd. | Eén duidelijk startpunt voor de gebruiker. |
| B15 | 2026-10-21 | Agent-runtime `arnet-agentd` is een **systemd-gebruikersdienst** (per gebruiker, start bij inloggen) en deelt de code `crates/arnet-core` met het Command Center. Database: SQLite in `~/.local/share/arnet-os/arnet.db`. | Gegevens, keyring en noodstop zijn per gebruiker; één gedeelde kern voorkomt dat app en runtime verschillende regels toepassen. |
| B16 | 2026-10-21 | Limieten in centen **per dag**: automatische limiet (standaard €0 = altijd vragen) en harde limiet per agent (standaard €0 = geen uitgaven; demo: Marketing €100, Dropshipping €25) en per platform (standaard geen). Harde limieten worden bij goedkeuren opnieuw gecontroleerd. Bij een onleesbaar noodstop-bestand geldt de noodstop als AAN. | Veiligheidsregels uit de opdracht; bij twijfel doen agents niets. |
| B17 | 2026-10-21 | AI voor de CEO-briefing: gekozen aanbieder; standaardmodel Claude = `claude-opus-5-5` (lage inspanning, met automatische terugval bij weigering); OpenAI-model moet de gebruiker zelf kiezen; Ollama = eerste gedownloade model. Lukt de AI niet, dan een vaste tekst (gelogd). | Agents blijven altijd werken, ook zonder AI of internet. |
| B18 | 2026-10-21 | Shopify-koppeling via een app in het **Shopify Dev Dashboard** (Client-ID + Client-secret, "client credentials"; toegangssleutel 24 uur geldig, wordt automatisch vernieuwd). Rechten alleen `read_products` en `read_orders`. De code weigert elk Shopify-verzoek dat iets wijzigt (mutaties) nog vóór het verstuurd wordt. Bestaande oude "custom apps" kunnen een vaste Admin API-sleutel gebruiken. Gegevens (producten, voorraad, bestellingen laatste 30 dagen) worden elk kwartier lokaal opgeslagen. | Sinds 1 januari 2026 kunnen in de Shopify-admin geen nieuwe custom apps meer worden gemaakt. Fase 4 is alleen lezen: niets in de winkel kan per ongeluk veranderen. |
| B19 | 2026-10-21 | Executive Assistant stuurt meldingen via **CallMeBot** (gratis WhatsApp-dienst voor persoonlijk gebruik, alleen naar het eigen nummer; sleutel in de keyring) en via **bureaubladmeldingen** (gratis, offline). Meldingen worden gebundeld: hooguit 1 bericht per 10 minuten, max. 20 per dag, niet tijdens stille uren (standaard 22:00–08:00). Onderwerpen: goedkeuringen, budget ≥80% / geblokkeerde uitgave, omzetdaling (gisteren <70% van het 5-daags gemiddelde), bijna uitverkocht, dagelijkse briefing. De assistent stuurt alleen berichten, kan niets beslissen en stopt bij de noodstop. | Budget €0. De officiële WhatsApp Business API van Meta kost geld per melding en vraagt een Meta-bedrijfsaccount (zie O8). |
| B20 | 2026-10-21 | Fase 6 begint met de **Finance-agent** (volgorde: Finance → Boekhouding → Facturatie → Klantenservice → Marketing → Dropshipping → Video → Stream). Finance rekent alleen: omzet en orderregels uit de Shopify-momentopname (30 dagen, bestaand recht `read_orders`), **inkoopprijzen vult de gebruiker zelf in** (lokaal, geen extra Shopify-recht), uitgaven = goedgekeurde échte uitgaven (demo telt niet mee). Prognose = gemiddelde van de laatste 14 volledige dagen × 30, trend = laatste week t.o.v. de week ervoor. Eén dagoverzicht per dag als echte taak; komt ook in de CEO-briefing. Bedragen van de winkel in de valuta van de winkel. | Bruikbaar zonder boekhoudpakket of extra kosten; winst per product is de belangrijkste vraag van een webshop-eigenaar. |
| B14 | 2026-10-21 | Supabase-project **`arnet-os`** in **West EU (Paris, eu-west-3)**, project-ID `lnxvqulylxlaphpqdeur`, adres `https://lnxvqulylxlaphpqdeur.supabase.co`; gekoppeld aan deze GitHub-repo (was O3). Sleutels staan nooit in de repo. | Los van het Frankfurt-project van het andere AI-project. |
| B13 | 2026-10-21 | Gegevens van agents (taken, goedkeuringen, resultaten) staan **lokaal op de pc**; Supabase alleen voor back-up en synchronisatie (was O4). | Werkt offline met Ollama, gevoelige bedrijfsgegevens blijven standaard op de eigen computer, geen afhankelijkheid van internet. |
| B12 | 2026-10-20 | Vaste bestanden per gebruiker: `~/.config/arnet-os/instellingen.json`, `~/.config/arnet-os/noodstop.json`, `~/.local/share/arnet-os/actielogboek.jsonl`. De agent-runtime (Fase 3) **moet** `noodstop.json` lezen vóór elke actie en logt in hetzelfde logboek. | Eén bron van waarheid voor noodstop en logboek. |

## Open (wacht op akkoord founder)

| # | Vraag | Advies |
|---|---|---|
| O6 | DaVinci Resolve | Mag niet in de ISO (gesloten licentie). Later een hulpscript dat de officiële installer van de gebruiker zelf installeert. |
| O7 | Akaunting / Invoice Ninja | Zijn webapplicaties (server-software), geen bureaubladprogramma's. Inbouwen samen met de boekhoud-/facturatie-agents (Fase 6). |
| O8 | Officiële WhatsApp Business API (Meta) | Betrouwbaarder dan CallMeBot en maakt antwoorden via WhatsApp mogelijk (bijv. "ja" = goedkeuren), maar kost per melding geld en vraagt een Meta-bedrijfsaccount, eigen nummer en goedgekeurde berichtsjablonen. Pas overwegen als CallMeBot niet bevalt of goedkeuren via WhatsApp gewenst is — dan met een eigen uitgavenlimiet. |
