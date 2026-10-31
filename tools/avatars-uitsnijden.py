#!/usr/bin/env python3
"""Snijdt de agentportretten (B74) uit de aangeleverde afbeelding met de 13 personages.

Gebruik:  python3 tools/avatars-uitsnijden.py
Leest:    branding/agents/origineel.png   (het origineel; blijft ongewijzigd bewaard)
          branding/agents/uitsnede.json   ({"marketing": [links, boven, breedte], ...} in pixels van het origineel)
Schrijft: apps/command-center/public/agents/<agent-id>.webp  (512 x 512, vierkant, niet vervormd)

Elk vak is vierkant (breedte = hoogte), zodat het gezicht nooit wordt uitgerekt. Kies het vak met
ruimte rond hoofd en schouders en zonder de naamlabels eronder. De achtergrond blijft zoals in het
origineel (geen transparantie); het ronde masker maakt de app zelf.
"""
import json
import sys
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parent.parent
SRC = ROOT / "branding/agents/origineel.png"
BOXES = ROOT / "branding/agents/uitsnede.json"
OUT = ROOT / "apps/command-center/public/agents"
IDS = ["marketing", "dropshipping", "ceo", "creative", "growth", "assistent", "klantenservice", "facturatie", "boekhouding", "finance", "shopify", "video", "stream"]
SIZE = 512


def main() -> int:
    if not SRC.exists():
        print(f"Origineel ontbreekt: {SRC}")
        return 1
    boxes = json.loads(BOXES.read_text())
    missing = [i for i in IDS if i not in boxes]
    if missing:
        print("Geen uitsnede voor:", ", ".join(missing))
        return 1
    img = Image.open(SRC).convert("RGB")
    OUT.mkdir(parents=True, exist_ok=True)
    for agent in IDS:
        left, top, side = boxes[agent]
        if left < 0 or top < 0 or left + side > img.width or top + side > img.height:
            print(f"{agent}: vak valt buiten de afbeelding ({img.width}x{img.height})")
            return 1
        crop = img.crop((left, top, left + side, top + side)).resize((SIZE, SIZE), Image.LANCZOS)
        crop.save(OUT / f"{agent}.webp", "WEBP", quality=88, method=6)
        print(f"{agent}: {side}px → {SIZE}px")
    return 0


if __name__ == "__main__":
    sys.exit(main())
