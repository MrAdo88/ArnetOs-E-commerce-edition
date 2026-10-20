# Fase 0 — Auditrapport (2026-10-20)

## 1. Repository `ArnetOs-E-commerce-edition`

- Eén commit ("Initial commit") met alleen een `README.md` met de titel.
- **Herbruikbaar:** niets — we beginnen met een schone lei. Dat is prima: er is
  geen oude code die ons beperkt.

## 2. Bestaande Business OS-code en database

- **Niet geaudit**, op verzoek van de founder (beslissing B1/B2). Het Command
  Center wordt in Fase 2 opnieuw opgebouwd in deze repo.

## 3. Database (Supabase)

- Er is nog **geen** nieuw Supabase-project. Claude heeft geen toegang tot het
  Supabase-account en kan het daarom niet zelf aanmaken (zie stappen hieronder).
- De database is pas nodig vanaf Fase 2/3. Fase 1 (de ISO) heeft hem niet nodig.

### Zelf aanmaken (± 3 minuten)

1. Ga naar <https://supabase.com/dashboard> → **New project**.
2. Naam: `arnet-os`. Regio: **West EU (Paris)** of **West EU (Ireland)** — *niet* Frankfurt.
3. Kies een sterk databasewachtwoord en bewaar het in je wachtwoordmanager.
4. Let op: het gratis abonnement staat **maximaal 2 actieve projecten** toe. Heb je er al 2,
   dan moet er één gepauzeerd worden.
5. Stuur **geen** sleutels of wachtwoorden in de chat. Alleen de project-URL
   (`https://xxxx.supabase.co`) mag gedeeld worden; die is niet geheim.

## 4. Bouwomgeving (cloud-container van Claude)

| Onderdeel | Resultaat |
|---|---|
| Systeem | Ubuntu 24.04, root-rechten, 4 CPU's, 15 GB RAM, ~31 GB vrij |
| Debian-pakketservers bereikbaar | ✅ ja (deb.debian.org) |
| Mounten binnen chroot (nodig voor live-build) | ✅ werkt |
| live-build / debootstrap | ⚠️ nog niet geïnstalleerd — kan in Fase 1 |
| Node.js 22 en Rust/Cargo (voor de desktop-app) | ✅ aanwezig |
| Hardwareversnelling (KVM) voor VM-test | ❌ niet aanwezig — boottest in QEMU kan, maar traag |

**Conclusie:** de ISO kan hier gebouwd worden. De echte test (installeren,
klikken, gebruiken) doe je zelf in VirtualBox op je eigen pc.

## 5. Volgende stap

Fase 1 — Basis-ISO, na akkoord op O1 (Debian 13) en O2 (KDE Plasma).
