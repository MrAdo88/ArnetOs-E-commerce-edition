# ARNET OS — E-commerce Edition

Een installeerbaar besturingssysteem voor online ondernemers: webshop-eigenaren,
Shopify-verkopers, dropshippers, video-editors, streamers en contentmakers.
Gebaseerd op Debian, met ingebouwde AI-agents die bedrijfstaken uitvoeren.

> Status: **Fase 2** — opstartbare ISO (Debian 13 + KDE Plasma + ARNET-thema + apps) met het
> ARNET Command Center als desktop-app. Nog geen agents (Fase 3).
> Zie [`docs/VOORTGANG.md`](docs/VOORTGANG.md) voor de actuele stand.

![ARNET Command Center](docs/img/command-center-dashboard.png)

## ISO bouwen

```sh
./apps/command-center/build-deb.sh   # Command Center bouwen + testen (zonder sudo)
sudo ./iso/build.sh            # op Debian 13; uitvoer in iso/out/
./iso/test-boot.sh iso/out/arnet-os-0.1-amd64.hybrid.iso   # automatische opstarttest
```

Of zonder eigen Linux-pc: GitHub → **Actions** → **ISO bouwen** → **Run workflow**.
Testen in VirtualBox: [`docs/FASE-1-TESTEN.md`](docs/FASE-1-TESTEN.md).

## Geplande mappenstructuur

Mappen worden pas aangemaakt in de fase waarin ze echt gevuld worden.

| Map | Inhoud | Fase |
|---|---|---|
| `iso/` | live-build configuratie: pakketlijsten, thema, installer ✅ | 1 |
| `branding/` | generator voor logo, achtergronden, bootscherm ✅ | 1 |
| `apps/command-center/` | ARNET Command Center (Tauri-desktop-app) ✅ | 2 |
| `runtime/` | agent-runtime (systemd-dienst), CEO-agent, goedkeuringen, logboek | 3 |
| `agents/` | specialistische agents als losse modules | 4–6 |
| `supabase/` | databaseschema als migraties (geen sleutels) | 2–3 |
| `docs/` | beslissingen, voortgang, handleidingen | doorlopend |

## Documentatie

- [`docs/VOORTGANG.md`](docs/VOORTGANG.md) — voortgangschecklist per fase
- [`docs/BESLISSINGEN.md`](docs/BESLISSINGEN.md) — genomen en openstaande beslissingen
- [`docs/FASE-0-AUDIT.md`](docs/FASE-0-AUDIT.md) — auditrapport Fase 0
- [`docs/FASE-1-TESTEN.md`](docs/FASE-1-TESTEN.md) — ISO downloaden en testen in VirtualBox
- [`docs/FASE-2-TESTEN.md`](docs/FASE-2-TESTEN.md) — het Command Center testen
- [`apps/command-center/README.md`](apps/command-center/README.md) — technische uitleg Command Center

## Veiligheid

API-sleutels, wachtwoorden en tokens komen **nooit** in deze repository.
Ze worden lokaal versleuteld opgeslagen in de systeem-keyring.
