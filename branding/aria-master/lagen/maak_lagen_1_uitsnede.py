# Stap 1 van de lagen: ARIA losmaken van de achtergrond en de achtergrond erachter invullen.
import sys
import numpy as np
from PIL import Image, ImageFilter, ImageDraw
m = Image.open(sys.argv[1]).convert("RGB"); out = sys.argv[2]
W, H = m.size
a = np.asarray(m).astype(np.float32)
R, G, B = a[..., 0], a[..., 1], a[..., 2]
lum = 0.3 * R + 0.59 * G + 0.11 * B
blue = B - np.maximum(R, G) * 0.5 - R * 0.5
core = Image.fromarray((((blue < 22) | (lum < 22)) * 255).astype(np.uint8))
core = core.filter(ImageFilter.MaxFilter(9)).filter(ImageFilter.MinFilter(9))
d = ImageDraw.Draw(core)
# met de hand nagetrokken: hoodie en schouders, en de buitenrand van het (blauw aangelichte) haar
HOODIE = [(0, 1850), (105, 1800), (100, 1770), (140, 1700), (185, 1635), (245, 1598), (340, 1588), (480, 1578), (612, 1572), (612, 1640), (1040, 1640), (1040, 1545), (1100, 1556), (1200, 1574), (W, 1580), (W, H), (0, H)]
HAIR = [(135, 1010), (118, 800), (150, 600), (200, 410), (262, 285), (372, 185), (440, 105), (540, 25), (640, 0), (1090, 0), (1150, 70), (1205, 190), (1225, 330), (1285, 470), (W, 590), (W, 1150), (1200, 1150), (700, 700), (250, 1100)]
d.polygon(HOODIE, fill=255); d.polygon(HAIR, fill=255)
# losse eilandjes in de achtergrond weg: alleen wat aan het personage vastzit telt
seed = core.copy(); ImageDraw.floodfill(seed, (660, 1100), 128)
solid = np.asarray(seed) == 128
solid_img = Image.fromarray((solid * 255).astype(np.uint8))
# gaten dichten (alles wat niet vanaf de rand bereikbaar is, hoort bij ARIA)
inv = Image.fromarray(((~solid) * 255).astype(np.uint8)); canvas = Image.new("L", (W + 2, H + 2), 255); canvas.paste(inv, (1, 1))
ImageDraw.floodfill(canvas, (0, 0), 64)
reach = np.asarray(canvas.crop((1, 1, W + 1, H + 1))) == 64
# Alleen kleine gaatjes dichten. Grote ingesloten stukken (tussen de krullen en de hals) zijn achtergrond.
holes = Image.fromarray(((~reach & ~solid) * 255).astype(np.uint8)).copy()   # kopie: anders is het beeld alleen-lezen
keep_open = np.zeros((H, W), bool)
for _ in range(5000):
    idx = np.argwhere(np.asarray(holes) == 255)
    if len(idx) == 0: break
    y, x = idx[0]; ImageDraw.floodfill(holes, (int(x), int(y)), 128)
    region = np.asarray(holes) == 128
    if region.sum() > 2500: keep_open |= region
    holes = Image.fromarray(np.where(region, 0, np.asarray(holes)).astype(np.uint8)).copy()
filled = (~reach) & ~keep_open
print("grote ingesloten stukken achtergrond losgemaakt: %d pixels" % keep_open.sum())
hard = Image.fromarray((filled * 255).astype(np.uint8))
alpha = hard.filter(ImageFilter.MaxFilter(7)).filter(ImageFilter.GaussianBlur(5))
alpha.save(out + "/alpha_personage.png")
fg = m.copy(); fg.putalpha(alpha); fg.save(out + "/personage.png")

# achtergrond invullen achter ARIA: van grof naar fijn (push-pull)
hole = np.asarray(hard.filter(ImageFilter.MaxFilter(33))) > 0     # ruime marge: geen haarrandjes in de achtergrond
def fill(img, hole):
    h, w = hole.shape
    if not hole.any() or min(h, w) < 4: 
        out_ = img.copy(); 
        if hole.any(): out_[hole] = img[~hole].mean(axis=0) if (~hole).any() else 0
        return out_
    wgt = (~hole).astype(np.float32)[..., None]
    h2, w2 = (h + 1) // 2, (w + 1) // 2
    pad = np.zeros((h2 * 2, w2 * 2, 3), np.float32); pw = np.zeros((h2 * 2, w2 * 2, 1), np.float32)
    pad[:h, :w] = img * wgt; pw[:h, :w] = wgt
    s = pad.reshape(h2, 2, w2, 2, 3).sum(axis=(1, 3)); sw = pw.reshape(h2, 2, w2, 2, 1).sum(axis=(1, 3))
    small = s / np.maximum(sw, 1e-6); small_hole = sw[..., 0] < 0.5
    small = fill(small, small_hole)
    upimg = np.asarray(Image.fromarray(np.clip(small, 0, 255).astype(np.uint8)).resize((w2 * 2, h2 * 2), Image.BILINEAR)).astype(np.float32)[:h, :w]
    out_ = img.copy(); out_[hole] = upimg[hole]
    return out_
bg = fill(a.copy(), hole)
bg_img = Image.fromarray(np.clip(bg, 0, 255).astype(np.uint8))
soft = Image.fromarray((hole * 255).astype(np.uint8)).filter(ImageFilter.GaussianBlur(14))
smooth = bg_img.filter(ImageFilter.GaussianBlur(22))
bg_img = Image.composite(smooth, bg_img, soft)
bg_img.save(out + "/achtergrond.png")
# controle: achtergrond + personage moet weer de master geven
re = bg_img.copy(); re.paste(fg, (0, 0), fg)
diff = np.abs(np.asarray(re).astype(np.float32) - a)
print("hercompositie: gemiddeld verschil %.3f, max %.0f, pixels >12: %.3f%%" % (diff.mean(), diff.max(), 100 * (diff.max(axis=2) > 12).mean()))
chk = Image.new("RGB", (W, H), (255, 0, 255)); chk.paste(fg, (0, 0), fg)
sheet = Image.new("RGB", (W * 3 + 40, H), "#111"); sheet.paste(bg_img, (0, 0)); sheet.paste(chk, (W + 20, 0)); sheet.paste(re, (W * 2 + 40, 0))
sheet.resize((sheet.width // 2, H // 2)).save(out + "/stap1.png")
