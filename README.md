# ARNET OS — E-commerce Edition

Een installeerbaar besturingssysteem voor online ondernemers: webshop-eigenaren,
Shopify-verkopers, dropshippers, video-editors, streamers en contentmakers.
Gebaseerd op Debian, met ingebouwde AI-agents die bedrijfstaken uitvoeren.

> Status: **Fase 0 afgerond** — er is nog geen ISO, app of agent gebouwd.
> Zie [`docs/VOORTGANG.md`](docs/VOORTGANG.md) voor de actuele stand.

## Geplande mappenstructuur

Mappen worden pas aangemaakt in de fase waarin ze echt gevuld worden.

| Map | Inhoud | Fase |
|---|---|---|
| `iso/` | live-build configuratie: pakketlijsten, thema, installer | 1 |
| `branding/` | logo, wallpapers, KDE-thema, bootscherm | 1 |
| `apps/command-center/` | ARNET Command Center (desktop-app) | 2 |
| `runtime/` | agent-runtime (systemd-dienst), CEO-agent, goedkeuringen, logboek | 3 |
| `agents/` | specialistische agents als losse modules | 4–6 |
| `supabase/` | databaseschema als migraties (geen sleutels) | 2–3 |
| `docs/` | beslissingen, voortgang, handleidingen | doorlopend |

## Documentatie

- [`docs/VOORTGANG.md`](docs/VOORTGANG.md) — voortgangschecklist per fase
- [`docs/BESLISSINGEN.md`](docs/BESLISSINGEN.md) — genomen en openstaande beslissingen
- [`docs/FASE-0-AUDIT.md`](docs/FASE-0-AUDIT.md) — auditrapport Fase 0

## Veiligheid

API-sleutels, wachtwoorden en tokens komen **nooit** in deze repository.
Ze worden lokaal versleuteld opgeslagen in de systeem-keyring.
