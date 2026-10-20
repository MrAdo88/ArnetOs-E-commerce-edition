# Voortgang ARNET OS

Legenda: ✅ klaar · 🔄 bezig · ⏳ nog niet gestart · ⛔ geblokkeerd

| Fase | Onderdeel | Status |
|---|---|---|
| 0 | Audit repo, database en bouwomgeving | ✅ |
| 1 | Basis-ISO: Debian + ARNET-thema + apps, boot in VM | ✅ gebouwd en opstarttest geslaagd — wacht op jouw test + akkoord |
| 2 | Command Center als desktop-app | ⏳ |
| 3 | Agent-runtime + CEO-agent + goedkeuringen (demo-modus) | ⏳ |
| 4 | Shopify-agent (alleen lezen, dev-store) | ⏳ |
| 5 | Executive Assistant + WhatsApp-meldingen | ⏳ |
| 6 | Overige agents, één voor één | ⏳ |
| 7 | Testen, installer, documentatie, ISO-release | ⏳ |

## Taken buiten Claude (founder)

- [ ] Nieuw Supabase-project `arnet-os` aanmaken, niet in Frankfurt (zie `FASE-0-AUDIT.md` §3) — nodig vóór Fase 2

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
