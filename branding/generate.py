#!/usr/bin/env python3
"""Genereert alle ARNET OS-huisstijlbestanden voor de ISO.

Bronnen staan in dit script (kleuren, logo, achtergrond); de uitvoer gaat naar
iso/config/... en wordt niet in git bewaard. Vereist: rsvg-convert (librsvg2-bin)
en het lettertype Inter (fonts-inter).

Gebruik: python3 branding/generate.py
"""
import json
import os
import shutil
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
CONFIG = ROOT / "iso" / "config"
CHROOT = CONFIG / "includes.chroot"
THEME = CHROOT / "usr/share/desktop-base/arnet-theme"
CALAMARES = CHROOT / "etc/calamares/branding/arnet"

# Huisstijlkleuren
NAVY_DARK = "#070B16"
NAVY = "#0E1530"
VIOLET = "#7C5CFF"
# Accentkleur: per editie anders (iso/edities/<editie>/editie.conf); standaard ARNET-turquoise
TEAL = os.environ.get("EDITIE_ACCENT", "#14E0B5")
WHITE = "#F5F7FF"

FONT = "Inter, 'DejaVu Sans', sans-serif"

# Naam van de editie onder het logo in het bootmenu (iso/build.sh zet dit klaar)
EDITIE_NAAM = os.environ.get("EDITIE_NAAM", "E-commerce Edition")


def mark(x, y, size, opacity=1.0, outline=False):
    """Beeldmerk: een 'A' gevormd door verbonden knooppunten (agents)."""
    s = size / 512
    fill = "none" if outline else "url(#markGrad)"
    stroke = f'stroke="{WHITE}" stroke-opacity="0.35" stroke-width="6"' if outline else ""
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


def wordmark(x, y, height, anchor="start"):
    """Woordmerk 'ARNET OS'. y is de basislijn, height de letterhoogte in px."""
    return f"""
  <text x="{x}" y="{y}" font-family="{FONT}" font-size="{height}" text-anchor="{anchor}"
        letter-spacing="{height * 0.06:.1f}">
    <tspan font-weight="800" fill="{WHITE}">ARNET</tspan><tspan font-weight="300" fill="{TEAL}" dx="{height * 0.25:.1f}">OS</tspan>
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
      <stop offset="0" stop-color="{VIOLET}" stop-opacity="0.35"/>
      <stop offset="1" stop-color="{VIOLET}" stop-opacity="0"/>
    </radialGradient>
    <radialGradient id="glowTeal" cx="0.9" cy="0.95" r="0.65">
      <stop offset="0" stop-color="{TEAL}" stop-opacity="0.22"/>
      <stop offset="1" stop-color="{TEAL}" stop-opacity="0"/>
    </radialGradient>
    <pattern id="dots" width="32" height="32" patternUnits="userSpaceOnUse">
      <circle cx="2" cy="2" r="1.4" fill="{WHITE}" fill-opacity="0.07"/>
    </pattern>
  </defs>"""


def background(w, h):
    return f"""
  <rect width="{w}" height="{h}" fill="url(#bg)"/>
  <rect width="{w}" height="{h}" fill="url(#glowViolet)"/>
  <rect width="{w}" height="{h}" fill="url(#glowTeal)"/>
  <rect width="{w}" height="{h}" fill="url(#dots)"/>"""


def svg(w, h, body):
    return (f'<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" '
            f'viewBox="0 0 {w} {h}">{defs()}{body}\n</svg>\n')


def wallpaper(w, h):
    m = min(w, h) * 0.34
    return svg(w, h, background(w, h) + mark(w - m * 1.15, h - m * 1.2, m, opacity=0.10, outline=True))


def login(w, h, with_logo=True):
    body = background(w, h)
    if with_logo:
        m = h * 0.12
        body += mark(w / 2 - m / 2, h * 0.12, m) + wordmark(w / 2, h * 0.12 + m + h * 0.07, h * 0.045, "middle")
    return svg(w, h, body)


def logo(size=512):
    return svg(size, size, mark(0, 0, size))


def banner(w, h):
    """Logo + woordmerk op transparante achtergrond (installer, bootscherm)."""
    m = h * 0.8
    return svg(w, h, mark(0, h * 0.1, m) + wordmark(m * 1.25, h * 0.72, h * 0.5))


def boot_splash():
    """Bootmenu-achtergrond (640x480), gebruikt door live-build voor GRUB en isolinux."""
    w, h = 640, 480
    m = 84
    return svg(w, h, background(w, h) + mark(w / 2 - m / 2, 40, m)
               + wordmark(w / 2, 40 + m + 44, 34, "middle")
               + f'<text x="{w/2}" y="{40 + m + 72}" font-family="{FONT}" font-size="13" '
                 f'text-anchor="middle" fill="{WHITE}" fill-opacity="0.6">{EDITIE_NAAM}</text>')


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
            write(THEME / kind / "contents/images" / f"{w}x{h}.svg", wallpaper(w, h))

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

    # Installer (Calamares)
    render(icon, CALAMARES / "logo.png", 256, 256)
    write(tmp / "banner.svg", banner(740, 200))
    render(tmp / "banner.svg", CALAMARES / "welcome.png", 740, 200)

    # Opstartanimatie (Plymouth 'spinner'-thema toont watermark.png)
    render(tmp / "banner.svg", CHROOT / "usr/share/arnet-os/plymouth-watermark.png", 370, 100)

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
