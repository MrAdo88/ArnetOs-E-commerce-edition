# Voortgang ARNET OS

Legenda: ✅ klaar · 🔄 bezig · ⏳ nog niet gestart · ⛔ geblokkeerd

| Fase | Onderdeel | Status |
|---|---|---|
| 0 | Audit repo, database en bouwomgeving | ✅ |
| 1 | Basis-ISO: Debian + ARNET-thema + apps, boot in VM | ✅ samengevoegd (PR #1) — wacht op jouw VirtualBox-test |
| 2 | Command Center als desktop-app (Tauri) | ✅ samengevoegd (PR #2) |
| 3 | Agent-runtime + CEO-agent + goedkeuringen (demo-modus) | ✅ samengevoegd (PR #5) |
| 4 | Shopify-agent (alleen lezen, dev-store) | 🔄 gebouwd en getest met nagebootste winkel — wacht op jouw dev-store |
| 5 | Executive Assistant + WhatsApp-meldingen | ⏳ |
| 6 | Overige agents, één voor één | ⏳ |
| 7 | Testen, installer, documentatie, ISO-release | ⏳ |

## Taken buiten Claude (founder)

- [x] Nieuw Supabase-project `arnet-os` aangemaakt in Paris (B14)
- [ ] ISO testen in VirtualBox (Fase 1–3), vooral een **volledige installatie**
- [ ] Shopify: Dev Dashboard-app + dev-store maken en koppelen (zie [`FASE-4-TESTEN.md`](FASE-4-TESTEN.md))
- [ ] Anon-sleutel invullen in Command Center → Instellingen → Database en **Verbinding testen**

## Fase 1 — wat is getest (door Claude, in QEMU zonder hardwareversnelling)

| Test | Resultaat |
|---|---|
| ISO bouwt foutloos met `iso/build.sh` | ✅ 2,58 GB |
| Bootmenu BIOS (isolinux) met ARNET-logo en Nederlandse tekst | ✅ |
| Bootmenu UEFI (GRUB) met ARNET-logo, aftellen 10 s | ✅ |
| Opstartanimatie met ARNET-logo | ✅ |
| Automatisch inloggen op KDE Plasma-bureaublad | ✅ |
| ARNET-achtergrond, donker thema, startmenu-icoon, taakbalk met apps | ✅ |
| Systeemnaam "ARNET OS" (welkomstvenster) | ✅ |
| Installer start in ARNET-stijl, Nederlands, controleert eisen | ✅ |
| Volledige installatie op harde schijf + herstart | ❌ **niet getest** — te traag zonder hardwareversnelling; test jij in VirtualBox |
| Programma's één voor één openen (Kdenlive, OBS, GIMP, …) | ❌ **niet getest** — pakketten zijn wel geïnstalleerd |
| Firefox-bladwijzerbalk | ❌ **niet getest** |
| Echte hardware (USB-stick) | ❌ **niet getest** |
| Bouw via GitHub Actions | ❌ **nog niet getest** |

Bekende beperking: zonder hardwareversnelling crasht het bureaublad in QEMU met
`-cpu max` (fout in de software-3D-emulatie). Met een gewone CPU-instelling niet; in
VirtualBox/op echte hardware speelt dit naar verwachting niet.

## Fase 2 — wat is getest (door Claude)

| Test | Waar | Resultaat |
|---|---|---|
| 8 interfacetests (navigatie, noodstop, sleutel opslaan, aanbieder kiezen, keyring-fout, https-controle) | Vitest | ✅ |
| 12 Rust-tests (instellingen, noodstop, logboek, sleutelnamen, Ollama/Supabase-verbindingstests) | cargo test | ✅ |
| Keyring: opslaan → lezen → verwijderen, ook bij een **gloednieuwe** keyring (wachtwoordvraag) | GNOME Keyring | ✅ |
| Echte app: noodstop schrijft `noodstop.json` + logregel; sleutel komt in keyring, niet in bestanden of logboek | Xvfb + xdotool | ✅ |
| In ARNET OS: app opent vanzelf, staat vooraan in taakbalk, geen KDE-welkomstvenster | QEMU | ✅ |
| In ARNET OS: API-sleutel opslaan via Instellingen (incl. keyring aanmaken) | QEMU | ✅ |
| Supabase-verbinding met een echt project | — | ❌ **niet getest** — wacht op jouw nieuwe project |
| Na installatie: keyring automatisch ontgrendeld met inlogwachtwoord (PAM) | — | ❌ **niet getest** — standaard Debian-gedrag; test jij |
| Bouw via GitHub Actions | — | ❌ **nog niet getest** (na merge van PR #1) |

## Fase 3 — wat is getest (door Claude)

| Test | Waar | Resultaat |
|---|---|---|
| 45 kerntests: database, limieten (automatisch/hard, agent/platform), goedkeuren/afwijzen/dubbel beslissen, noodstop vóór elke actie, demo-scenario, CEO-signalen, briefing (AI + vaste tekst), AI-aanbieders tegen testserver | cargo test | ✅ |
| 13 interfacetests (goedkeuren, taken, limieten, CEO-waarschuwing, demogegevens wissen, euro-invoer) + 5 app-tests | Vitest / cargo | ✅ |
| Runtime + echte app samen: goedkeuren → uitgevoerd (demo); €30 na €80 bij harde limiet €100 → **geblokkeerd**; noodstop → 15 s lang geen enkele actie | Xvfb | ✅ |
| In ARNET OS: `arnet-agentd` start vanzelf bij inloggen (systemd), dashboard "Actief", briefing, goedkeuren → uitgevoerd (demo) | QEMU | ✅ |
| Briefing met echte AI (Ollama/OpenAI/Claude) | — | ❌ **niet getest** — alleen tegen een nagebootste server; geen echte sleutel/Ollama |
| Na installatie op schijf | — | ❌ **niet getest** |

## Fase 4 — wat is getest (door Claude)

| Test | Waar | Resultaat |
|---|---|---|
| 58 kerntests, waarvan 13 nieuw voor Shopify: winkelnaam controleren, Client-ID/secret omwisselen voor een toegangssleutel, producten en bestellingen lezen (ook meerdere pagina's), bijna-uitverkocht, omzet vandaag, foutmeldingen, **wijzigingen geweigerd vóór verzending**, runtime haalt elk kwartier op, CEO-briefing met winkelcijfers | cargo test tegen een nagebootste Shopify-server | ✅ |
| 14 interfacetests, nieuw: winkel koppelen → verbinding testen → agent "Actief · alleen lezen" → Nu ophalen → producten, "Bijna op", bestellingen → dashboard "Echte winkelcijfers" → logboek | Vitest | ✅ |
| Database van Fase 3 wordt automatisch bijgewerkt (nieuwe tabellen) zonder gegevensverlies | cargo test | ✅ |
| Echte app: winkelnaam + Client-ID opslaan; secret komt **alleen** in de keyring (niet in bestanden, database of logboek); Verbinding testen en Nu ophalen geven een duidelijke foutmelding, die ook als "Laatste poging mislukt" blijft staan | Xvfb | ✅ |
| In ARNET OS (nieuwe ISO): Command Center toont menu **Webshop** en "Fase 4", runtime Actief, Webshop-pagina zonder winkel verwijst naar Instellingen | QEMU | ✅ |
| Echte verbinding met shopify.com | — | ❌ **niet getest** — deze bouwomgeving laat beveiligde verbindingen van de app alleen via een proxy door |
| Met een **echte** Shopify-winkel | — | ❌ **niet getest** — wacht op jouw dev-store + Dev Dashboard-app |


Gezien tijdens de VM-test (nog niet opgelost, gepland voor Fase 7):
- In het startmenu staat links bovenin nog een klein **Debian-logo** naast "ARNET".
- De live-sessie **vergrendelt het scherm** na een paar minuten. Ontgrendelen kan met het wachtwoord `live`.
