# Varianten: eerst de compressieblokjes wegwerken (verkleinen), dan in stappen vergroten.
import sys, time
import numpy as np, torch
from PIL import Image, ImageFilter
from spandrel import ModelLoader

src_path, w4, w2, out_dir = sys.argv[1:5]
src = Image.open(src_path).convert("RGB")
a = np.asarray(src).astype(np.float32)
rows = np.where(a.mean(axis=(1, 2)) > 12)[0]
src = src.crop((0, int(rows[0]), src.width, int(rows[-1]) + 1))
m4 = ModelLoader().load_from_file(w4); m4.eval()
m2 = ModelLoader().load_from_file(w2); m2.eval()
def run(model, im):
    x = torch.from_numpy(np.asarray(im).astype(np.float32) / 255).permute(2, 0, 1)[None]
    with torch.no_grad():
        y = model(x)
    return Image.fromarray((y[0].permute(1, 2, 0).clamp(0, 1).numpy() * 255).round().astype(np.uint8))
H = 2048; W = round(src.width * H / src.height)
ref = src.resize((W, H), Image.LANCZOS)
ref.save(out_dir + "/ref.png")
box = (int(W * 0.2), int(H * 0.36), int(W * 0.88), int(H * 0.68))
variants = {}
t = time.time()
for name, f in [("A_half", 0.5), ("B_040", 0.4), ("C_033", 1 / 3)]:
    small = src.resize((round(src.width * f), round(src.height * f)), Image.LANCZOS)
    big = run(m4, small)
    if big.height < H:  # nog een stap
        big = run(m2, big) if big.height * 2 >= H * 0.95 else run(m4, big)
    out = big.resize((W, H), Image.LANCZOS)
    out.save(f"{out_dir}/{name}.png"); variants[name] = out
    print(name, small.size, "->", big.size, "%.0fs" % (time.time() - t))
gap = 20
crops = [ref.crop(box)] + [v.crop(box) for v in variants.values()]
sheet = Image.new("RGB", (crops[0].width * 2 + gap, crops[0].height * 2 + gap), "#111")
for i, c in enumerate(crops): sheet.paste(c, ((i % 2) * (c.width + gap), (i // 2) * (c.height + gap)))
sheet.save(out_dir + "/gezichten.png")
