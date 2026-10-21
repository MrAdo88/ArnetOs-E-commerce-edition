# ARNET OS — E-commerce Edition

Een installeerbaar besturingssysteem voor online ondernemers: webshop-eigenaren,
Shopify-verkopers, dropshippers, video-editors, streamers en contentmakers.
Gebaseerd op Debian, met ingebouwde AI-agents die bedrijfstaken uitvoeren.

> Status: **Fase 5** — opstartbare ISO met het ARNET Command Center, de agent-runtime, de
> CEO-agent met taken, goedkeuringen en uitgavenlimieten (demo-modus), de **Shopify-agent**
> die je winkel **alleen leest** en de **Executive Assistant** die je meldingen stuurt via
> WhatsApp en het bureaublad. Fase 6 (overige agents) is begonnen met de **Finance-agent**:
> omzet, winst per product, uitgaven en een prognose, en de **Boekhouding-agent**: kasboek en
> btw-overzicht per kwartaal, en de **Facturatie-agent**: facturen als PDF, versturen via je eigen
> e-mail na goedkeuring, en betalingsherinneringen, en de **Klantenservice-agent**: klantmails lezen
> en conceptantwoorden die pas na goedkeuring verstuurd worden, en de **Marketing-agent** (stap 1):
> Meta-advertenties lezen en advies geven, SEO-controle en concepten voor social media en e-mail,
> en de **Dropshipping-agent** (stap 1): openstaande bestellingen, inkooplijst per leverancier en
> marge- en levertijdcontrole, en de **Video-agent** (stap 1): productvideo's uit je productfoto's,
> stiltes wegknippen, shorts en Nederlandse ondertitels maken, allemaal op je eigen pc, en de **Stream-assistent** (stap 1):
> livestreams plannen, meekijken met OBS, momenten markeren en clips maken, en de Twitch-chat meelezen.
> Zie [`docs/VOORTGANG.md`](docs/VOORTGANG.md) voor de actuele stand.

![ARNET Command Center](docs/img/command-center-dashboard.png)

## ISO bouwen

```sh
./apps/command-center/build-deb.sh   # Command Center bouwen + testen (zonder sudo)
sudo ./iso/build.sh            # op Debian 13; uitvoer in iso/out/
./iso/test-boot.sh iso/out/arnet-os-1.0-e-commerce-amd64.hybrid.iso   # automatische opstarttest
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
| `crates/arnet-core/` | gedeelde kern: opslag, keyring, database, agents, goedkeuringen, CEO-agent ✅ | 3 |
| `runtime/` | agent-runtime `arnet-agentd` (systemd-gebruikersdienst) ✅ | 3 |
| `agents/` | specialistische agents als losse modules | 4–6 |
| `supabase/` | databaseschema als migraties (geen sleutels) | 2–3 |
| `docs/` | beslissingen, voortgang, handleidingen | doorlopend |

## Documentatie

- [`docs/VOORTGANG.md`](docs/VOORTGANG.md) — voortgangschecklist per fase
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
