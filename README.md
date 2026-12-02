# ARNET OS

Software voor online ondernemers met AI-agents die bedrijfstaken uitvoeren — met goedkeuringen,
uitgavenlimieten, een actielogboek en een noodstop.

**Nieuwe richting (28-10-2026):** het hoofdproduct wordt **ARNET Desktop**, één app voor Windows,
macOS en Linux ("houd je eigen besturingssysteem"). De Debian-distributie hieronder blijft bestaan
als optioneel bijproduct. Plan en stand: [`docs/DESKTOP.md`](docs/DESKTOP.md).

> Status: **Fase 10** — opstartbare ISO's voor 9 edities (E-commerce, Creators, Developer, Marketing,
> Business, Design, Education, Media en Hybrid) met het **ARNET Command Center**, de agent-runtime en
> agents met goedkeuringen en uitgavenlimieten: CEO, Shopify (alleen lezen), Executive Assistant,
> Finance, Boekhouding, Facturatie, Klantenservice, Marketing, Dropshipping, Video, Stream, de
> administratie (offertes, uren, bank, grootboek, btw-aangifte) en de **Growth Commander** (analyse,
> plannen, video's, YouTube/TikTok/Pinterest na goedkeuring, meten, experimenten, groeigeheugen).
> Zie [`docs/VOORTGANG.md`](docs/VOORTGANG.md) voor de actuele stand en
> [`docs/ARCHITECTUUR.md`](docs/ARCHITECTUUR.md) voor hoe alles samenhangt.

![ARNET Command Center](docs/img/command-center-dashboard.png)

## ISO bouwen

```sh
./apps/command-center/build-deb.sh   # Command Center bouwen + testen (zonder sudo)
sudo ./iso/build.sh            # op Debian 13; uitvoer in iso/out/
./iso/test-boot.sh iso/out/arnet-os-1.0-e-commerce-amd64.hybrid.iso   # automatische opstarttest
```

Of zonder eigen Linux-pc: GitHub → **Actions** → **ISO bouwen** → **Run workflow**.
Testen in VirtualBox: [`docs/FASE-1-TESTEN.md`](docs/FASE-1-TESTEN.md).

## Mappenstructuur

| Map | Inhoud |
|---|---|
| `iso/` | live-build: pakketlijsten, hooks, installer; per editie `iso/edities/<editie>/` |
| `branding/` | generator voor logo's, achtergronden, inlog- en opstartscherm per editie |
| `apps/command-center/` | ARNET Command Center (Tauri 2 + React) |
| `crates/arnet-core/` | gedeelde Rust-kern: database, agents, goedkeuringen, koppelingen |
| `runtime/` | agent-runtime `arnet-agentd` (systemd-gebruikersdienst) |
| `tools/` | installatietest in een virtuele computer, updatekanaal |
| `docs/` | voortgang, beslissingen, architectuur, handleidingen |
| `CLAUDE.md` | vaste werkregels voor Claude (Claude Code) |

Uitleg per onderdeel: [`docs/ARCHITECTUUR.md`](docs/ARCHITECTUUR.md).

## Documentatie

- [`docs/VOORTGANG.md`](docs/VOORTGANG.md) — voortgangschecklist per fase
- [`docs/ARCHITECTUUR.md`](docs/ARCHITECTUUR.md) — hoe de onderdelen samenhangen
- [`docs/BRAIN-CORE.md`](docs/BRAIN-CORE.md) — Brain Core: de bank achter ARIA (ontwerp, wacht op akkoord)
- [`docs/BEVEILIGING.md`](docs/BEVEILIGING.md) — beveiliging
- [`docs/ADMINISTRATIE.md`](docs/ADMINISTRATIE.md) — ARNET Administratie (offertes tot btw-aangifte)
- [`docs/GROWTH-COMMANDER.md`](docs/GROWTH-COMMANDER.md) — de Growth Commander (fase 10)
- [`docs/SOFTWARE-INVENTARIS.md`](docs/SOFTWARE-INVENTARIS.md) — software per editie
- [`docs/UPDATES-INSTELLEN.md`](docs/UPDATES-INSTELLEN.md) — het updatekanaal
- [`docs/RELEASE-NOTES.md`](docs/RELEASE-NOTES.md) — wat er per versie veranderd is
- [`docs/BESLISSINGEN.md`](docs/BESLISSINGEN.md) — genomen en openstaande beslissingen
- [`docs/FASE-0-AUDIT.md`](docs/FASE-0-AUDIT.md) — auditrapport Fase 0
- [`docs/EDITIES.md`](docs/EDITIES.md) — de edities: basis + editie, en een ISO per editie bouwen
- [`docs/HANDLEIDING.md`](docs/HANDLEIDING.md) — **de handleiding**: installeren, eerste keer instellen, de agents, veiligheid, back-up en problemen oplossen
- [`docs/FASE-1-TESTEN.md`](docs/FASE-1-TESTEN.md) — ISO downloaden en testen in VirtualBox
- [`docs/FASE-2-TESTEN.md`](docs/FASE-2-TESTEN.md) — het Command Center testen
- [`docs/FASE-3-TESTEN.md`](docs/FASE-3-TESTEN.md) — agents, goedkeuringen en limieten testen
- [`docs/FASE-4-TESTEN.md`](docs/FASE-4-TESTEN.md) — Shopify-winkel koppelen (alleen lezen)
- [`docs/FASE-5-TESTEN.md`](docs/FASE-5-TESTEN.md) — meldingen via WhatsApp en bureaublad
- [`docs/FASE-6-FINANCE.md`](docs/FASE-6-FINANCE.md) — de Finance-agent: winst per product en prognose
- [`docs/FASE-6-BOEKHOUDING.md`](docs/FASE-6-BOEKHOUDING.md) — de Boekhouding-agent: kasboek en btw-overzicht
- [`docs/FASE-6-FACTURATIE.md`](docs/FASE-6-FACTURATIE.md) — de Facturatie-agent: facturen maken en versturen
- [`docs/FASE-6-KLANTENSERVICE.md`](docs/FASE-6-KLANTENSERVICE.md) — de Klantenservice-agent: klantmails beantwoorden
- [`docs/FASE-6-MARKETING.md`](docs/FASE-6-MARKETING.md) — de Marketing-agent: advertenties lezen, advies, SEO en concepten
- [`docs/FASE-6-DROPSHIPPING.md`](docs/FASE-6-DROPSHIPPING.md) — de Dropshipping-agent: bestellingen, leveranciers en marges
- [`docs/FASE-6-VIDEO.md`](docs/FASE-6-VIDEO.md) — de Video-agent: productvideo's, stiltes wegknippen en shorts
- [`docs/FASE-6-LIVESTREAM.md`](docs/FASE-6-LIVESTREAM.md) — de Stream-assistent: planning, OBS, clips en chat
- [`apps/command-center/README.md`](apps/command-center/README.md) — technische uitleg Command Center

## Veiligheid

API-sleutels, wachtwoorden en tokens komen **nooit** in deze repository.
Ze worden lokaal versleuteld opgeslagen in de systeem-keyring.

## Licentie

ARNET OS: alle rechten voorbehouden (zie [`LICENSE`](LICENSE)). Onderdelen van derden houden hun eigen licentie; zie [`THIRD_PARTY_NOTICES.md`](THIRD_PARTY_NOTICES.md) en de map `licenses/`.
