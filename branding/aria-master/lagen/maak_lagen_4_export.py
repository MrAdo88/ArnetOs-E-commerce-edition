# Zet de goedgekeurde lagen om naar de bestanden die de app laadt (public/aria2d5).
import sys, json
import numpy as np
from PIL import Image, ImageDraw, ImageFilter
L, P = sys.argv[1], sys.argv[2]
W, H, HC = 1323, 2048, 2020          # HC: zonder de donkere strook onderaan
bg = Image.open(L + "/achtergrond.png").convert("RGB").crop((0, 0, W, HC)); bg.save(P + "/achtergrond.webp", quality=88, method=6)
fg = Image.open(L + "/personage_met_ooggaten.png").convert("RGBA").crop((0, 0, W, HC)); fg.save(P + "/personage.webp", quality=92, method=6, exact=True)
Image.open(L + "/samengesteld.png").convert("RGB").crop((0, 0, W, HC)).save(P + "/stil.webp", quality=88, method=6)
eyes = json.load(open(L + "/ogen.json")); mouth = json.load(open(L + "/mond.json"))
for n in eyes: Image.open(f"{L}/oogwit_{n}.png").save(f"{P}/oogwit_{n}.webp", quality=92)
Image.open(L + "/iris_links.png").save(P + "/iris.webp", quality=95, exact=True)
Image.open(L + "/glans.png").save(P + "/glans.webp", quality=95, exact=True)
x0, y0, x1, y1 = mouth["vak"]
Image.open(L + "/mond_binnenkant.png").convert("RGB").crop((x0, y0, x1, y1)).save(P + "/mond.webp", quality=92)
# kaakmasker: wit = het deel onder de liplijn dat met de onderlip meebeweegt
JAW = mouth["liplijn"] + [(940, 1262), (905, 1345), (832, 1395), (742, 1414), (650, 1398), (588, 1352), (556, 1302)]
SS = 4; mk = Image.new("L", ((x1 - x0) * SS, (y1 - y0) * SS), 0)
ImageDraw.Draw(mk).polygon([((x - x0) * SS, (y - y0) * SS) for x, y in JAW], fill=255)
# Rood = het hele deel onder de liplijn (zakt mee). Groen = hetzelfde, maar aan de onder- en zijkant iets
# kleiner: alleen dat stuk wordt uit de bovenste tekenbeurt weggelaten, zodat er aan de rand geen naad ontstaat.
cxm = sum(p[0] for p in mouth["liplijn"]) / len(mouth["liplijn"]); cym = sum(p[1] for p in mouth["liplijn"]) / len(mouth["liplijn"])
low = JAW[len(mouth["liplijn"]):]
inner = []
for (x, y) in low:
    dx, dy = cxm - x, cym - y; n = (dx * dx + dy * dy) ** 0.5
    inner.append((x + dx / n * 16, y + dy / n * 16))
mk2 = Image.new("L", mk.size, 0)
ImageDraw.Draw(mk2).polygon([((x - x0) * SS, (y - y0) * SS) for x, y in list(mouth["liplijn"]) + inner], fill=255)
size = (x1 - x0, y1 - y0)
Image.merge("RGB", (mk.resize(size, Image.LANCZOS), mk2.resize(size, Image.LANCZOS), Image.new("L", size, 0))).save(P + "/kaakmasker.png")
rig = {"breedte": W, "hoogte": HC, "ogen": eyes, "mond": {"vak": mouth["vak"], "liplijn": mouth["liplijn"], "kaak": JAW}}
json.dump(rig, open(P + "/rig.json", "w"))
print(json.dumps(rig))
