# Stap 3: binnenkant van de mond (bijgemaakt) en het overzicht van alle lagen.
import sys, json
import numpy as np
from PIL import Image, ImageFilter, ImageDraw
m = Image.open(sys.argv[1]).convert("RGB"); L = sys.argv[2]; dest = sys.argv[3]
W, H = m.size; SS = 3
x0, y0, x1, y1 = 540, 1200, 960, 1420; w, h = (x1 - x0) * SS, (y1 - y0) * SS
yy, xx = np.mgrid[0:h, 0:w].astype(np.float32); u = xx / w; v = yy / h
cav = np.array([28, 6, 10], np.float32) + (np.array([96, 26, 32], np.float32) - np.array([28, 6, 10], np.float32)) * np.clip(v * 1.2 - 0.1, 0, 1)[..., None] ** 1.4
img = Image.fromarray(np.clip(cav, 0, 255).astype(np.uint8)); d = ImageDraw.Draw(img, "RGBA")
# tong
tong = Image.new("RGBA", (w, h), (0, 0, 0, 0)); td = ImageDraw.Draw(tong)
td.ellipse([w * 0.2, h * 0.46, w * 0.8, h * 1.05], fill=(214, 104, 112, 255))
td.ellipse([w * 0.34, h * 0.5, w * 0.62, h * 0.72], fill=(236, 140, 146, 255))
tong = tong.filter(ImageFilter.GaussianBlur(SS * 7)); img.paste(tong, (0, 0), tong)
# boventanden: één doorlopende, licht gebogen rij met zachte naden (geen losse blokjes)
teeth = Image.new("RGBA", (w, h), (0, 0, 0, 0)); t2 = ImageDraw.Draw(teeth)
pts_top, pts_bot = [], []
for k in range(41):
    u_ = k / 40; bend = (u_ * 2 - 1) ** 2
    xk = w * (0.13 + 0.74 * u_)
    pts_top.append((xk, h * (0.10 - 0.02 * bend))); pts_bot.append((xk, h * (0.36 - 0.10 * bend)))
t2.polygon(pts_top + pts_bot[::-1], fill=(246, 243, 236, 255))
teeth = teeth.filter(ImageFilter.GaussianBlur(SS * 1.6))
ta = np.asarray(teeth).astype(np.float32)
uu = (xx / w - 0.13) / 0.74
shade = 1 - 0.20 * (uu * 2 - 1) ** 2                      # naar de mondhoeken donkerder
seam = 1 - 0.10 * np.clip(1 - np.abs(((uu * 8) % 1) - 0.5) * 2 * 6, 0, 1) * np.clip((v - 0.14) / 0.1, 0, 1)   # zachte naden
ta[..., :3] *= (shade * seam)[..., None]
ta[..., :3] *= (1 - 0.10 * np.clip((0.2 - v) / 0.1, 0, 1))[..., None]
teeth = Image.fromarray(np.clip(ta, 0, 255).astype(np.uint8), "RGBA"); img.paste(teeth, (0, 0), teeth)
sh = Image.new("RGBA", (w, h), (0, 0, 0, 0)); ImageDraw.Draw(sh).rectangle([0, 0, w, h * 0.2], fill=(20, 4, 8, 150)); sh = sh.filter(ImageFilter.GaussianBlur(SS * 10)); img.paste(sh, (0, 0), sh)
img = img.resize((x1 - x0, y1 - y0), Image.LANCZOS)
mouth = Image.new("RGBA", (W, H), (0, 0, 0, 0)); mouth.paste(img.convert("RGBA"), (x0, y0)); mouth.save(L + "/mond_binnenkant.png")
LIP = [(566, 1280), (620, 1288), (700, 1284), (760, 1276), (830, 1268), (880, 1246), (926, 1227)]
json.dump({"vak": [x0, y0, x1, y1], "liplijn": LIP}, open(L + "/mond.json", "w"), indent=1)

# overzicht
def checker(size, s=32):
    c = Image.new("RGB", size, (58, 58, 64)); dd = ImageDraw.Draw(c)
    for y in range(0, size[1], s):
        for x in range((y // s % 2) * s, size[0], s * 2): dd.rectangle([x, y, x + s - 1, y + s - 1], fill=(82, 82, 90))
    return c
bg = Image.open(L + "/achtergrond.png").convert("RGB"); fg = Image.open(L + "/personage_met_ooggaten.png"); eyes = Image.open(L + "/oogbollen.png"); comp = Image.open(L + "/samengesteld.png")
c1 = checker((W, H)); c1.paste(fg, (0, 0), fg)
tiles = [("1. Achtergrond (vast)", bg), ("2. ARIA los (met ooggaten)", c1), ("Alles samen", comp), ("Master (ter vergelijking)", m)]
sc = 0.5; tw, th = int(W * sc), int(H * sc)
sheet = Image.new("RGB", (tw * 4 + 60, th + 50), "#0d0f14"); dd = ImageDraw.Draw(sheet)
for i, (name, im) in enumerate(tiles):
    sheet.paste(im.resize((tw, th), Image.LANCZOS), (i * (tw + 20), 50)); dd.text((i * (tw + 20) + 6, 14), name, fill=(235, 240, 255))
sheet.save(dest + "/lagen-overzicht.png")
# details: oogbollen en mond
box = (360, 860, 1060, 1060); e = checker((box[2] - box[0], box[3] - box[1]), 20); ec = eyes.crop(box); e.paste(ec, (0, 0), ec)
mb = mouth.crop((x0, y0, x1, y1)).convert("RGB")
det = Image.new("RGB", (700 * 2 + 40 + 840, 400 + 50), "#0d0f14"); dd = ImageDraw.Draw(det)
det.paste(e.resize((1400, 400), Image.LANCZOS), (0, 50)); dd.text((6, 14), "3. Oogbollen met nieuwe bruine irissen (zitten onder het gezicht)", fill=(235, 240, 255))
det.paste(mb.resize((800, 419), Image.LANCZOS).crop((0, 0, 800, 400)), (1440, 50)); dd.text((1446, 14), "4. Binnenkant van de mond (bijgemaakt)", fill=(235, 240, 255))
det.save(dest + "/lagen-details.png")
