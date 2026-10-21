# Fase 1 — ARNET OS zelf testen in VirtualBox

Je hebt nodig: een pc met minimaal 8 GB RAM en 50 GB vrije schijfruimte,
[VirtualBox](https://www.virtualbox.org/wiki/Downloads) (gratis) en het ISO-bestand
`arnet-os-1.0-e-commerce-amd64.hybrid.iso`.

## 0. ISO downloaden

1. Ga op GitHub naar je repository → rechts **Releases** → de nieuwste versie.
2. De ISO is groter dan 2 GB (de maximale bestandsgrootte op GitHub) en staat daarom in
   **twee delen**: `...iso.part00` en `...iso.part01`. Download beide plus het `.sha256`-bestand.
3. Voeg de delen samen tot één bestand:
   - **Windows** (Opdrachtprompt, in je map Downloads):
     `copy /b arnet-os-1.0-e-commerce-amd64.hybrid.iso.part00+arnet-os-1.0-e-commerce-amd64.hybrid.iso.part01 arnet-os-1.0-e-commerce-amd64.hybrid.iso`
   - **macOS/Linux**: `cat arnet-os-1.0-e-commerce-amd64.hybrid.iso.part* > arnet-os-1.0-e-commerce-amd64.hybrid.iso`

Een nieuwe ISO bouwen: GitHub → **Actions** → **ISO bouwen** → **Run workflow**
(duurt ongeveer 1–1,5 uur), of maak een tag die met `v` begint.

## 1. Controleer het ISO-bestand (aanrader)

Naast de ISO staat een `.sha256`-bestand. Zo controleer je dat de download niet
beschadigd is:

- **Windows** (PowerShell): `Get-FileHash .\arnet-os-1.0-e-commerce-amd64.hybrid.iso`
- **macOS/Linux**: `sha256sum arnet-os-1.0-e-commerce-amd64.hybrid.iso`

De code die je ziet moet gelijk zijn aan die in het `.sha256`-bestand.

## 2. Virtuele machine aanmaken

1. Open VirtualBox → **Nieuw**.
2. Naam: `ARNET OS`. ISO-image: kies het ARNET-bestand.
   Type: **Linux**, versie: **Debian (64-bit)**.
   Vink **"Onbeheerde installatie overslaan"** aan (Skip Unattended Installation).
3. Geheugen: minimaal **4096 MB**, liever **8192 MB** (de live-modus draait helemaal in het
   geheugen). Processors: **2** of meer.
4. Harde schijf: **40 GB**.
5. Na aanmaken → **Instellingen → Beeldscherm**: videogeheugen **128 MB**,
   grafische controller **VMSVGA**, **3D-versnelling uit**.
6. Optioneel: **Instellingen → Systeem → "EFI inschakelen"** om de UEFI-opstart te
   testen (moderne pc's starten zo op).

## 3. Live-modus testen (zonder installeren)

Start de VM. Controleer en vink af:

- [ ] Bootmenu toont het ARNET-logo en **"ARNET OS starten"**; na 10 seconden start het vanzelf
- [ ] Tijdens het opstarten verschijnt het ARNET-logo (geen Debian-logo)
- [ ] Je komt automatisch op het bureaublad (gebruiker `arnet`, wachtwoord `live`).
      In een VM kan dit 1–3 minuten duren.
- [ ] Het welkomstvenster van KDE noemt **ARNET OS** (niet Debian)
- [ ] Donkere ARNET-achtergrond (paars/teal met logo rechtsonder)
- [ ] Startmenu (linksonder) heeft het ARNET-icoon
- [ ] Taakbalk bevat: Firefox, Bestanden, Kdenlive, OBS, LibreOffice Calc, Terminal
- [ ] Menu's en programma's zijn in het **Nederlands**
- [ ] Firefox toont een bladwijzerbalk met **Shopify, Advertenties, Analyse, Ondernemen NL**
- [ ] Deze programma's openen: Kdenlive, Shotcut, OBS Studio, GIMP, Inkscape, Krita,
      LibreOffice Writer/Calc/Impress
- [ ] Internet werkt (open een website in Firefox)
- [ ] Geluid werkt (speel een video af)

## 4. Installeren op de (virtuele) harde schijf

1. Dubbelklik op het bureaublad op **"ARNET OS installeren"**.
2. Volg de stappen: taal, tijdzone, toetsenbord (**VS internationaal** is gebruikelijk
   in Nederland), partitionering (**Schijf wissen** — dit wist alleen de virtuele schijf),
   je naam en wachtwoord.
3. Wacht tot de installatie klaar is (10–30 minuten in een VM) en kies **Herstarten**.
4. Verwijder de ISO: **Apparaten → Optische stations → Schijf verwijderen**.

Controleer na herstart:

- [ ] Opstartmenu (GRUB) toont **ARNET OS**
- [ ] Inlogscherm met ARNET-logo
- [ ] Inloggen met je eigen wachtwoord werkt
- [ ] Bureaublad ziet er hetzelfde uit als in de live-modus

## 5. Op een echte pc testen (optioneel)

Schrijf de ISO naar een USB-stick (minimaal 8 GB — **alles op de stick wordt gewist**)
met [Rufus](https://rufus.ie) (Windows, kies "DD-modus") of
[balenaEtcher](https://etcher.balena.io) (Windows/macOS). Start de pc op vanaf de USB.
De live-modus verandert niets aan je harde schijf.

## Problemen melden

Maak een issue aan op GitHub met: wat je deed, wat je verwachtte, wat er gebeurde,
en zo mogelijk een foto of schermafbeelding.
