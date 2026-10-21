# ARNET OS-edities

ARNET OS bestaat uit één **basis** met daarbovenop een **editie** per doelgroep. Alles staat in deze
ene repository; per editie bouwt GitHub een eigen ISO.

## Wat hoort waar

| Basis (elke editie) | Per editie |
|---|---|
| Debian 13, KDE Plasma, installer (Calamares), ARNET-huisstijl | Naam (bijv. "E-commerce Edition") |
| Command Center: goedkeuringen, uitgavenlimieten, noodstop, actielogboek, sleutelbos, back-up, updates | Extra programma's |
| CEO-agent en Executive Assistant (meldingen) | Welke pagina's en agents het Command Center toont |
| Firefox, LibreOffice, bestandsbeheer, terminal | Later: eigen kleuren en achtergrond, onboarding |

## Waar het staat

```
iso/VERSIE                          versienummer van ARNET OS (voor alle edities)
iso/config/                         de basis (live-build)
iso/edities/<editie>/editie.conf    naam en ISO-label van de editie
iso/edities/<editie>/pakketten.list.chroot   extra programma's van de editie
```

`iso/build.sh` zet de gekozen editie klaar voordat de ISO gebouwd wordt:
- `/etc/arnet-os/editie` op de computer (naam, versie; het Command Center leest dit straks);
- de systeemnaam (`PRETTY_NAME="ARNET OS 1.0 E-commerce Edition"`);
- de teksten van de installer en het bootmenu;
- de ISO-naam, bijvoorbeeld `arnet-os-1.0-e-commerce-amd64.hybrid.iso`.

## Het Command Center per editie

Het Command Center leest `/etc/arnet-os/editie` en toont alleen de pagina's en agents van die editie.
Onderaan in de zijbalk staat welke editie het is. Goedkeuringen, Actielogboek, Instellingen en de
noodstop zitten in **elke** editie.

| Editie | Niet in het menu |
|---|---|
| E-commerce | — (alles) |
| Creators | Webshop, Klantenservice, Dropshipping (en de agents Shopify, Klantenservice, Dropshipping) |

De profielen staan in `crates/arnet-core/src/edition.rs`. Ontbreekt het bestand, dan is het de
E-commerce Edition; een onbekende editie toont alles.

## Een ISO bouwen

- **Op GitHub:** tabblad **Actions** → **ISO bouwen** → **Run workflow** → kies de editie.
  Een release-tag (bijv. `v1.0.1`) bouwt de E-commerce Edition.
- **Op een eigen Debian-pc:** `sudo ARNET_EDITIE=e-commerce ./iso/build.sh`

## Edities

| Editie | Map | Status |
|---|---|---|
| E-commerce Edition | `iso/edities/e-commerce` | ✅ versie 1.0 |
| Streamers / Creators Edition | — | gepland (advies: als tweede) |
| Developer, Marketing, Business, Design, Education, Media | — | later, één voor één |

Zie [`BESLISSINGEN.md`](BESLISSINGEN.md) B30 voor de keuzes achter deze opzet.
