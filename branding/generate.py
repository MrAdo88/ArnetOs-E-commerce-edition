#!/usr/bin/env python3
"""Genereert alle ARNET OS-huisstijlbestanden voor de ISO.

Bronnen staan in dit script (kleuren, logo, achtergrond); de uitvoer gaat naar
iso/config/... en wordt niet in git bewaard. Vereist: rsvg-convert (librsvg2-bin)
en het lettertype Inter (fonts-inter).

Gebruik: python3 branding/generate.py
"""
import json
import os
import random
import shutil
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
CONFIG = ROOT / "iso" / "config"
CHROOT = CONFIG / "includes.chroot"
# Hybrid Edition: het thema van één editie in een aparte map (wordt bij de installatie over het systeem
# gekopieerd door kies-editie). Dan alleen wat op de geïnstalleerde computer nodig is.
THEMA_UITVOER = os.environ.get("ARNET_THEMA_UITVOER")
if THEMA_UITVOER:
    CHROOT = Path(THEMA_UITVOER)
THEME = CHROOT / "usr/share/desktop-base/arnet-theme"
CALAMARES = CHROOT / "etc/calamares/branding/arnet"

# Huisstijlkleuren: per editie anders (iso/edities/<editie>/editie.conf, THEMA_*); iso/build.sh zet
# ze klaar. Standaard de ARNET-huisstijl (navy, turquoise, paars).
LICHT = os.environ.get("THEMA_LICHT", "0") == "1"
NAVY_DARK = os.environ.get("THEMA_ACHTERGROND", "#070B16")
NAVY = os.environ.get("THEMA_ACHTERGROND2", "#0E1530")
VIOLET = os.environ.get("THEMA_ACCENT2", "#7C5CFF")
TEAL = os.environ.get("EDITIE_ACCENT", "#14E0B5")
MOTIEF = os.environ.get("THEMA_MOTIEF", "stippen")
# Wit in het beeldmerk (altijd op het gekleurde vlak) en de tekstkleur op de achtergrond
WHITE = "#F5F7FF"
TEXT = "#202223" if LICHT else WHITE

FONT = "Inter, 'DejaVu Sans', sans-serif"

# Naam van de editie onder het logo in het bootmenu (iso/build.sh zet dit klaar)
EDITIE_NAAM = os.environ.get("EDITIE_NAAM", "E-commerce Edition")


def mark(x, y, size, opacity=1.0, outline=False):
    """Beeldmerk: een 'A' gevormd door verbonden knooppunten (agents)."""
    s = size / 512
    fill = "none" if outline else "url(#markGrad)"
    stroke = f'stroke="{TEXT}" stroke-opacity="0.35" stroke-width="6"' if outline else ""
    return f"""
  <g transform="translate({x},{y}) scale({s})" opacity="{opacity}">
    <rect width="512" height="512" rx="116" fill="{fill}" {stroke}/>
    <path d="M136 392 L256 120 L376 392" fill="none" stroke="{WHITE}"
          stroke-width="44" stroke-linecap="round" stroke-linejoin="round"/>
    <line x1="190" y1="300" x2="322" y2="300" stroke="{WHITE}" stroke-width="28" stroke-linecap="round"/>
    <circle cx="256" cy="120" r="34" fill="{WHITE}"/>
    <circle cx="190" cy="300" r="30" fill="{TEAL}" stroke="{WHITE}" stroke-width="12"/>
    <circle cx="322" cy="300" r="30" fill="{TEAL}" stroke="{WHITE}" stroke-width="12"/>
  </g>"""


def wordmark(x, y, height, anchor="start", os_color=None):
    """Woordmerk 'ARNET OS'. y is de basislijn, height de letterhoogte in px."""
    return f"""
  <text x="{x}" y="{y}" font-family="{FONT}" font-size="{height}" text-anchor="{anchor}"
        letter-spacing="{height * 0.06:.1f}">
    <tspan font-weight="800" fill="{TEXT}">ARNET</tspan><tspan font-weight="300" fill="{os_color or TEAL}" dx="{height * 0.25:.1f}">OS</tspan>
  </text>"""


def defs():
    return f"""
  <defs>
    <linearGradient id="markGrad" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0" stop-color="{VIOLET}"/>
      <stop offset="1" stop-color="{TEAL}"/>
    </linearGradient>
    <linearGradient id="bg" x1="0" y1="0" x2="1" y2="1">
      <stop offset="0" stop-color="{NAVY_DARK}"/>
      <stop offset="1" stop-color="{NAVY}"/>
    </linearGradient>
    <radialGradient id="glowViolet" cx="0.15" cy="0.1" r="0.7">
      <stop offset="0" stop-color="{VIOLET}" stop-opacity="{0.16 if LICHT else 0.35}"/>
      <stop offset="1" stop-color="{VIOLET}" stop-opacity="0"/>
    </radialGradient>
    <radialGradient id="glowTeal" cx="0.9" cy="0.95" r="0.65">
      <stop offset="0" stop-color="{TEAL}" stop-opacity="{0.14 if LICHT else 0.22}"/>
      <stop offset="1" stop-color="{TEAL}" stop-opacity="0"/>
    </radialGradient>
    <pattern id="dots" width="32" height="32" patternUnits="userSpaceOnUse">
      <circle cx="2" cy="2" r="1.4" fill="{TEXT}" fill-opacity="0.07"/>
    </pattern>
    <filter id="gloed" x="-20%" y="-20%" width="140%" height="140%">
      <feGaussianBlur stdDeviation="6"/>
    </filter>
  </defs>"""


def motief(w, h):
    """Motief van de editie over de achtergrond (zie THEMA_MOTIEF in editie.conf)."""
    rnd = random.Random(MOTIEF)  # vast patroon per motief: elke bouw hetzelfde beeld
    u = min(w, h) / 1080  # schaal: 1 bij 1080 pixels hoog
    out = []
    if MOTIEF == "strepen":  # snelheidsstrepen met neongloed
        for i in range(9):
            x = w * (0.35 + i * 0.09) + rnd.uniform(-40, 40) * u
            breed = rnd.uniform(6, 22) * u
            kleur = TEAL if i % 3 else VIOLET
            pad = f"M{x:.0f} {h:.0f} L{x + h * 0.55:.0f} 0 L{x + h * 0.55 + breed:.0f} 0 L{x + breed:.0f} {h:.0f} Z"
            out.append(f'<path d="{pad}" fill="{kleur}" opacity="0.10" filter="url(#gloed)"/>')
            out.append(f'<path d="{pad}" fill="{kleur}" opacity="0.16"/>')
    elif MOTIEF == "raster":  # perspectiefraster (synthwave) met een gloeiende horizon
        hor = h * 0.62
        lijnen = []
        for i in range(1, 14):
            y = hor + (h - hor) * (i / 13) ** 1.8
            lijnen.append(f'<line x1="0" y1="{y:.0f}" x2="{w}" y2="{y:.0f}"/>')
        for i in range(-12, 13):
            x2 = w / 2 + i * w * 0.12
            lijnen.append(f'<line x1="{w / 2 + i * w * 0.01:.0f}" y1="{hor:.0f}" x2="{x2:.0f}" y2="{h}"/>')
        # Eerst een brede gloed, dan de scherpe lijnen erop (neon)
        out.append(f'<g stroke="{TEAL}" stroke-width="{6 * u:.1f}" opacity="0.35" filter="url(#gloed)">{"".join(lijnen)}</g>')
        out.append(f'<g stroke="{TEAL}" stroke-width="{1.6 * u:.1f}" opacity="0.75">{"".join(lijnen)}</g>')
        out.append(f'<rect x="0" y="{hor - 4 * u:.0f}" width="{w}" height="{8 * u:.0f}" fill="{VIOLET}" opacity="0.8" filter="url(#gloed)"/>')
        out.append(f'<rect x="0" y="{hor - 1 * u:.0f}" width="{w}" height="{2 * u:.0f}" fill="{VIOLET}" opacity="0.9"/>')
    elif MOTIEF == "code":  # regels 'code' als afgeronde balkjes, links ingesprongen
        y = h * 0.14
        inspring = 0
        while y < h * 0.86:
            inspring = max(0, min(4, inspring + rnd.choice([-1, 0, 0, 1])))
            x = w * 0.06 + inspring * 34 * u
            for _ in range(rnd.randint(1, 4)):
                lengte = rnd.uniform(40, 220) * u
                kleur = rnd.choice([TEAL, VIOLET, TEXT, TEXT])
                out.append(f'<rect x="{x:.0f}" y="{y:.0f}" width="{lengte:.0f}" height="{12 * u:.0f}" rx="{6 * u:.0f}" fill="{kleur}" opacity="0.13"/>')
                x += lengte + 16 * u
            y += 30 * u
    elif MOTIEF == "vlakken":  # grote doorschijnende cirkels die elkaar overlappen
        for cx, cy, r, kleur in ((0.72, 0.30, 0.42, TEAL), (0.92, 0.75, 0.36, VIOLET), (0.55, 0.85, 0.25, TEAL)):
            out.append(f'<circle cx="{w * cx:.0f}" cy="{h * cy:.0f}" r="{h * r:.0f}" fill="{kleur}" opacity="0.12"/>')
    elif MOTIEF == "golven":  # zachte golven onderaan
        for i, (kleur, op) in enumerate(((VIOLET, 0.18), (TEAL, 0.14), (TEAL, 0.22))):
            basis = h * (0.70 + i * 0.08)
            amp = h * 0.05
            pad = f"M0 {basis:.0f} C{w * 0.25:.0f} {basis - amp:.0f} {w * 0.45:.0f} {basis + amp:.0f} {w * 0.7:.0f} {basis:.0f} " \
                  f"S{w * 0.95:.0f} {basis - amp:.0f} {w} {basis - amp * 0.4:.0f} L{w} {h} L0 {h} Z"
            out.append(f'<path d="{pad}" fill="{kleur}" opacity="{op}"/>')
    elif MOTIEF == "vormen":  # geometrische vormen: cirkel, driehoek, vierkant, ring
        out.append(f'<circle cx="{w * 0.78:.0f}" cy="{h * 0.28:.0f}" r="{h * 0.16:.0f}" fill="{TEAL}" opacity="0.16"/>')
        out.append(f'<path d="M{w * 0.62:.0f} {h * 0.86:.0f} L{w * 0.72:.0f} {h * 0.58:.0f} L{w * 0.82:.0f} {h * 0.86:.0f} Z" fill="{VIOLET}" opacity="0.18"/>')
        out.append(f'<rect x="{w * 0.86:.0f}" y="{h * 0.55:.0f}" width="{h * 0.2:.0f}" height="{h * 0.2:.0f}" rx="{h * 0.03:.0f}" '
                   f'fill="none" stroke="{TEAL}" stroke-width="{8 * u:.0f}" opacity="0.30" transform="rotate(14 {w * 0.96:.0f} {h * 0.65:.0f})"/>')
        out.append(f'<circle cx="{w * 0.12:.0f}" cy="{h * 0.22:.0f}" r="{h * 0.08:.0f}" fill="none" stroke="{VIOLET}" stroke-width="{8 * u:.0f}" opacity="0.30"/>')
    elif MOTIEF == "krijt":  # ruitjespapier van krijt met een paar krijtlijnen
        stap = 54 * u
        for i in range(int(w / stap) + 1):
            out.append(f'<line x1="{i * stap:.0f}" y1="0" x2="{i * stap:.0f}" y2="{h}" stroke="{TEXT}" stroke-width="{1 * u:.1f}" opacity="0.05"/>')
        for i in range(int(h / stap) + 1):
            out.append(f'<line x1="0" y1="{i * stap:.0f}" x2="{w}" y2="{i * stap:.0f}" stroke="{TEXT}" stroke-width="{1 * u:.1f}" opacity="0.05"/>')
        out.append(f'<path d="M{w * 0.58:.0f} {h * 0.80:.0f} Q{w * 0.70:.0f} {h * 0.30:.0f} {w * 0.92:.0f} {h * 0.22:.0f}" fill="none" '
                   f'stroke="{TEAL}" stroke-width="{7 * u:.0f}" stroke-linecap="round" opacity="0.35"/>')
        out.append(f'<line x1="{w * 0.56:.0f}" y1="{h * 0.84:.0f}" x2="{w * 0.95:.0f}" y2="{h * 0.84:.0f}" stroke="{VIOLET}" stroke-width="{5 * u:.0f}" stroke-linecap="round" opacity="0.35"/>')
    elif MOTIEF == "geluid":  # geluidsgolf als staafjes, met een rood 'on air'-lampje
        n = 64
        breed = w * 0.62 / n
        for i in range(n):
            hoogte = (0.15 + 0.85 * abs(rnd.gauss(0, 0.45))) * h * 0.22
            x = w * 0.34 + i * breed
            out.append(f'<rect x="{x:.0f}" y="{h * 0.66 - hoogte / 2:.0f}" width="{breed * 0.55:.1f}" height="{hoogte:.0f}" rx="{breed * 0.27:.1f}" fill="{VIOLET}" opacity="0.30"/>')
        out.append(f'<circle cx="{w * 0.93:.0f}" cy="{h * 0.12:.0f}" r="{14 * u:.0f}" fill="{TEAL}" opacity="0.55" filter="url(#gloed)"/>')
        out.append(f'<circle cx="{w * 0.93:.0f}" cy="{h * 0.12:.0f}" r="{9 * u:.0f}" fill="{TEAL}" opacity="0.9"/>')
    else:  # stippen: het standaard-ARNET-patroon
        out.append(f'<rect width="{w}" height="{h}" fill="url(#dots)"/>')
    return "\n  " + "\n  ".join(out)


def background(w, h):
    return f"""
  <rect width="{w}" height="{h}" fill="url(#bg)"/>
  <rect width="{w}" height="{h}" fill="url(#glowViolet)"/>
  <rect width="{w}" height="{h}" fill="url(#glowTeal)"/>""" + motief(w, h)


def svg(w, h, body):
    return (f'<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" '
            f'viewBox="0 0 {w} {h}">{defs()}{body}\n</svg>\n')


def wallpaper(w, h):
    m = min(w, h) * 0.34
    return svg(w, h, background(w, h) + mark(w - m * 1.15, h - m * 1.2, m, opacity=0.10, outline=True))


def donker(maak):
    """Inlogscherm, vergrendelscherm en GRUB zijn altijd donker: SDDM, KDE en GRUB tonen daar witte
    tekst. Bij een licht thema dus een donkere variant met dezelfde accentkleuren."""
    def gemaakt(*args, **kwargs):
        global NAVY_DARK, NAVY, TEXT, LICHT
        if not LICHT:
            return maak(*args, **kwargs)
        oud = (NAVY_DARK, NAVY, TEXT, LICHT)
        NAVY_DARK, NAVY, TEXT, LICHT = "#1A1C1D", "#202223", WHITE, False
        try:
            return maak(*args, **kwargs)
        finally:
            NAVY_DARK, NAVY, TEXT, LICHT = oud
    return gemaakt


@donker
def login(w, h, with_logo=True):
    body = background(w, h)
    if with_logo:
        m = h * 0.12
        body += mark(w / 2 - m / 2, h * 0.12, m) + wordmark(w / 2, h * 0.12 + m + h * 0.07, h * 0.045, "middle")
    return svg(w, h, body)


@donker
def lockscreen(w, h):
    return wallpaper(w, h)


def logo(size=512):
    return svg(size, size, mark(0, 0, size))


def banner(w, h, os_color=None):
    """Logo + woordmerk op transparante achtergrond (installer, bootscherm)."""
    m = h * 0.8
    return svg(w, h, mark(0, h * 0.1, m) + wordmark(m * 1.25, h * 0.72, h * 0.5, os_color=os_color))


@donker
def login_logo(w, h):
    """Logo onderaan het inlogscherm (SDDM), in plaats van Debians logo-text.svg. Het inlogscherm is
    altijd donker, dus ook bij een licht thema lichte letters; ook "OS" licht, omdat de accentkleur
    op sommige achtergronden (bijv. de golven van Business) wegvalt."""
    return banner(w, h, os_color=WHITE)


@donker
def boot_splash():
    """Bootmenu-achtergrond (640x480), gebruikt door live-build voor GRUB en isolinux."""
    w, h = 640, 480
    m = 84
    return svg(w, h, background(w, h) + mark(w / 2 - m / 2, 40, m)
               + wordmark(w / 2, 40 + m + 44, 34, "middle")
               + f'<text x="{w/2}" y="{40 + m + 72}" font-family="{FONT}" font-size="13" '
                 f'text-anchor="middle" fill="{TEXT}" fill-opacity="0.6">{EDITIE_NAAM}</text>')


def write(path: Path, content: str):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(content)


def render(src: Path, dst: Path, w: int, h: int):
    dst.parent.mkdir(parents=True, exist_ok=True)
    subprocess.run(["rsvg-convert", "-w", str(w), "-h", str(h), "-o", str(dst), str(src)], check=True)


def main():
    if THEME.exists():
        shutil.rmtree(THEME)
    if CALAMARES.exists():
        for f in ("logo.png", "welcome.png"):
            (CALAMARES / f).unlink(missing_ok=True)

    sizes = [(1920, 1080), (1920, 1200), (1280, 1024), (1280, 800), (2520, 1080), (1080, 2160)]
    for kind in ("wallpaper", "lockscreen"):
        name = "ARNET OS" if kind == "wallpaper" else "ARNET OS (vergrendelscherm)"
        write(THEME / kind / "metadata.json", json.dumps(
            {"KPlugin": {"Id": f"arnet-{kind}", "Name": name, "License": "CC-BY-SA-4.0",
                         "Authors": [{"Name": "ARNET OS"}]}}, indent=4) + "\n")
        for w, h in sizes:
            write(THEME / kind / "contents/images" / f"{w}x{h}.svg", wallpaper(w, h) if kind == "wallpaper" else lockscreen(w, h))

    write(THEME / "login/background.svg", login(1920, 1080))
    write(THEME / "login/background-nologo.svg", login(1920, 1080, with_logo=False))

    # GRUB-achtergrond voor het geïnstalleerde systeem
    tmp = ROOT / "branding" / ".tmp"
    tmp.mkdir(exist_ok=True)
    write(tmp / "grub169.svg", login(1920, 1080, with_logo=False) .replace("</svg>", mark(1920 / 2 - 90, 160, 180) + "</svg>"))
    write(tmp / "grub43.svg", login(1024, 768, with_logo=False).replace("</svg>", mark(1024 / 2 - 60, 110, 120) + "</svg>"))
    render(tmp / "grub169.svg", THEME / "grub/grub-16x9.png", 1920, 1080)
    render(tmp / "grub43.svg", THEME / "grub/grub-4x3.png", 1024, 768)
    write(THEME / "grub/grub_background.sh",
          "WALLPAPER=/usr/share/images/desktop-base/desktop-grub.png\n"
          "COLOR_NORMAL=light-gray/black\nCOLOR_HIGHLIGHT=white/black\n")

    # Pictogram (startmenu, installer)
    icon = CHROOT / "usr/share/icons/hicolor/scalable/apps/arnet-os.svg"
    write(icon, logo())
    render(icon, CHROOT / "usr/share/icons/hicolor/256x256/apps/arnet-os.png", 256, 256)
    render(icon, CHROOT / "usr/share/icons/hicolor/128x128/apps/arnet-os.png", 128, 128)
    render(icon, CHROOT / "usr/share/icons/hicolor/48x48/apps/arnet-os.png", 48, 48)

    # Opstartanimatie (Plymouth 'spinner'-thema toont watermark.png)
    write(tmp / "banner.svg", banner(740, 200))
    render(tmp / "banner.svg", CHROOT / "usr/share/arnet-os/plymouth-watermark.png", 370, 100)
    # Inlogscherm (SDDM toont het ±60 px hoog; dubbele resolutie voor scherpe schermen)
    write(tmp / "login-logo.svg", login_logo(740, 200))
    render(tmp / "login-logo.svg", CHROOT / "usr/share/arnet-os/login-logo.png", 444, 120)
    if THEMA_UITVOER:
        shutil.rmtree(tmp)
        print(f"Thema klaargezet in {CHROOT}")
        return

    # Installer (Calamares)
    render(icon, CALAMARES / "logo.png", 256, 256)
    render(tmp / "banner.svg", CALAMARES / "welcome.png", 740, 200)

    # Bootmenu van de live-ISO (live-build zet dit om naar splash.png)
    write(CONFIG / "bootloaders/splash.svg", boot_splash())

    # Voorbeeldafbeeldingen om de huisstijl te bekijken zonder ISO
    preview = ROOT / "branding" / "preview"
    write(tmp / "wallpaper.svg", wallpaper(1920, 1080))
    render(tmp / "wallpaper.svg", preview / "wallpaper.png", 1920, 1080)
    render(THEME / "login/background.svg", preview / "login.png", 1920, 1080)
    write(tmp / "splash.svg", boot_splash())
    render(tmp / "splash.svg", preview / "bootmenu.png", 640, 480)

    shutil.rmtree(tmp)
    print("Huisstijl gegenereerd.")


if __name__ == "__main__":
    main()
