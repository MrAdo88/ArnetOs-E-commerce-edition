# Stap 2 van de lagen: oogbollen met nieuwe bruine irissen onder het gezicht; ooggaten in de gezichtslaag.
import sys, json
import numpy as np
from PIL import Image, ImageFilter, ImageDraw
m = Image.open(sys.argv[1]).convert("RGB"); out = sys.argv[2]
W, H = m.size
SS = 3  # tekenen op 3× en verkleinen: gladde randen

EYES = {
    "links": {"open": [(410, 986), (432, 957), (462, 942), (500, 937), (545, 942), (575, 959), (596, 985), (606, 1003), (585, 1016), (545, 1027), (495, 1030), (450, 1020), (420, 1002)], "iris": (517, 978), "r": 63, "glans": (538, 960)},
    "rechts": {"open": [(848, 985), (858, 948), (880, 916), (912, 897), (950, 889), (985, 898), (1005, 920), (1012, 940), (998, 962), (965, 988), (920, 1000), (878, 998)], "iris": (912, 940), "r": 63, "glans": (934, 914)},
}

def iris_sprite(r):
    """Bruine iris met pupil en glans, als losse afbeelding (doorzichtig eromheen)."""
    n = (r * 2 + 8) * SS; c = n / 2; R = r * SS
    yy, xx = np.mgrid[0:n, 0:n].astype(np.float32); dx, dy = (xx - c) / R, (yy - c) / R
    d = np.sqrt(dx * dx + dy * dy); ang = np.arctan2(dy, dx)
    rng = np.random.default_rng(7)
    # vezels: fijne straalsgewijze lijntjes
    fib = np.zeros_like(d)
    for k, amp in [(37, 0.5), (61, 0.3), (113, 0.2)]:
        fib += amp * np.sin(ang * k + rng.uniform(0, 6.28) + 3 * np.sin(ang * 5 + k))
    fib = fib * np.clip((d - 0.42) / 0.2, 0, 1) * np.clip((1 - d) / 0.25, 0, 1)
    dark = np.array([20, 9, 6], np.float32); mid = np.array([62, 31, 19], np.float32); light = np.array([122, 68, 38], np.float32)
    t = np.clip((d - 0.44) / 0.5, 0, 1)
    col = dark + (mid - dark) * np.clip(np.sin(t * np.pi), 0, 1)[..., None] ** 1.2
    # onderin lichter (licht valt van boven door de iris), bovenin schaduw van het ooglid
    low = np.clip(dy * 1.1 - 0.05, 0, 1) * np.clip(np.sin(t * np.pi), 0, 1)
    col = col + (light - col) * (low * 0.75)[..., None]
    col = col * (1 + 0.10 * fib)[..., None]
    col = col * (1 - 0.85 * np.clip(-dy * 1.3 + 0.25, 0, 1))[..., None]
    limb = np.clip((d - 0.86) / 0.14, 0, 1); col = col * (1 - 0.72 * limb)[..., None]       # donkere buitenrand
    pup = 1 - np.clip((d - 0.46) / 0.06, 0, 1); col = col * (1 - pup)[..., None] + np.array([6, 4, 5], np.float32) * pup[..., None]
    alpha = np.clip((1 - d) / 0.05, 0, 1)
    img = Image.fromarray(np.dstack([np.clip(col, 0, 255), alpha * 255]).astype(np.uint8), "RGBA")
    return img.resize((n // SS, n // SS), Image.LANCZOS)

def glans_sprite(r):
    n = (r * 2 + 8) * SS; im = Image.new("L", (n, n), 0); d = ImageDraw.Draw(im)
    R = r * SS; c = n / 2
    d.ellipse([c - 0.15 * R, c - 0.18 * R, c + 0.15 * R, c + 0.18 * R], fill=255)
    im = im.filter(ImageFilter.GaussianBlur(SS * 1.2)).resize((n // SS, n // SS), Image.LANCZOS)
    out_ = Image.new("RGBA", im.size, (255, 255, 255, 0)); out_.putalpha(im); return out_

eyeball = Image.new("RGBA", (W, H), (0, 0, 0, 0))
holes = Image.new("L", (W * 1, H * 1), 0)
meta = {}
for name, e in EYES.items():
    poly = e["open"]; xs = [p[0] for p in poly]; ys = [p[1] for p in poly]
    x0, x1, y0, y1 = min(xs) - 30, max(xs) + 30, min(ys) - 30, max(ys) + 30
    w, h = x1 - x0, y1 - y0
    # oogwit: zacht gebroken wit, bovenin schaduw van het ooglid, naar de hoeken iets donkerder
    yy, xx = np.mgrid[0:h, 0:w].astype(np.float32)
    cx, cy = (min(xs) + max(xs)) / 2 - x0, (min(ys) + max(ys)) / 2 - y0
    side = np.abs(xx - cx) / (w / 2); top = np.clip((cy - yy) / (h / 2) + 0.35, 0, 1)
    base = np.array([240, 228, 222], np.float32) * (1 - 0.62 * np.clip(top * 1.25, 0, 1)[..., None] ** 1.1) * (1 - 0.22 * side[..., None] ** 2)
    base[..., 2] *= 1.02
    white = Image.fromarray(np.clip(base, 0, 255).astype(np.uint8)).convert("RGBA")
    eyeball.paste(white, (x0, y0))
    white.convert("RGB").save(f"{out}/oogwit_{name}.png")
    r = e["r"]; ir = iris_sprite(r); gl = glans_sprite(r)
    ir.save(f"{out}/iris_{name}.png")
    eyeball.alpha_composite(ir, (e["iris"][0] - ir.width // 2, e["iris"][1] - ir.height // 2))
    eyeball.alpha_composite(gl, (e["glans"][0] - gl.width // 2, e["glans"][1] - gl.height // 2))
    ImageDraw.Draw(holes).polygon(poly, fill=255)
    meta[name] = {"opening": poly, "iris": e["iris"], "straal": r, "glans": e["glans"], "vak": [x0, y0, x1, y1]}
eyeball.save(out + "/oogbollen.png")
gl.save(out + "/glans.png")
holes = holes.filter(ImageFilter.GaussianBlur(3.5))
fg = Image.open(out + "/personage.png").convert("RGBA")
al = np.asarray(fg.getchannel("A")).astype(np.float32) * (1 - np.asarray(holes).astype(np.float32) / 255)
head = fg.copy(); head.putalpha(Image.fromarray(al.astype(np.uint8))); head.save(out + "/personage_met_ooggaten.png")
json.dump(meta, open(out + "/ogen.json", "w"), indent=1)
bg = Image.open(out + "/achtergrond.png").convert("RGBA")
comp = bg.copy(); comp.alpha_composite(eyeball); comp.alpha_composite(head); comp = comp.convert("RGB"); comp.save(out + "/samengesteld.png")
box = (360, 780, 1100, 1090)
a, b = m.crop(box), comp.crop(box)
s = Image.new("RGB", (a.width * 2, a.height * 4 + 20), "#111"); s.paste(a.resize((a.width * 2, a.height * 2), Image.LANCZOS), (0, 0)); s.paste(b.resize((a.width * 2, a.height * 2), Image.LANCZOS), (0, a.height * 2 + 20)); s.save(out + "/ogen_vergelijk.png")
