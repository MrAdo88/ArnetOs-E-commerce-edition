"""Bake the registered ARIA portrait, expression art and sleeve to WebP layers.
Usage: python bake.py master.png expression.png arm.png output_directory
Coordinates are in the approved 1254-square portrait space.
"""
from pathlib import Path
import sys
from PIL import Image, ImageDraw, ImageFilter
import numpy as np
from scipy.ndimage import distance_transform_edt

master, expression, sleeve, destination = sys.argv[1:]
out = Path(destination)
out.mkdir(parents=True, exist_ok=True)
size = (1254, 1254)
art = Image.open(master).convert("RGB").resize(size, Image.Resampling.LANCZOS)
# Portrait outline includes flyaways and both curls. Backfill only needs to
# withstand small head turns; this plate is never panned.
outline = [(481,0),(455,70),(401,111),(357,182),(319,267),(284,383),
 (271,513),(265,647),(253,717),(265,793),(293,849),(334,883),(380,905),
 (412,948),(404,960),(355,958),(323,975),(309,1035),(280,1073),
 (271,1100),(188,1115),(103,1153),(49,1208),(30,1254),(1254,1254),
 (1254,1195),(1204,1158),(1093,1109),(1058,1040),(1050,996),(1027,962),
 (978,947),(904,943),(902,862),(961,828),(1019,789),(1045,728),
 (1044,655),(1020,596),(1030,502),(1010,409),(993,307),(953,224),
 (895,160),(900,85),(873,26),(850,0)]
mask = Image.new("L",size)
ImageDraw.Draw(mask).polygon(outline,fill=255)
# Refine background gaps around dark locks using local blue chroma, while
# retaining the approved cool rim light. Torso and face are always preserved.
rgb = np.asarray(art).astype(float)
y,x = np.indices(mask.size)
blue = np.clip((rgb[:,:,2]-rgb[:,:,0]-25)/55,0,1)
outer = ((x<400)|(x>898)) & (y<950)
alpha = np.array(mask.filter(ImageFilter.GaussianBlur(1))).astype(float)/255
alpha *= 1-blue*outer
alpha = np.uint8(alpha*255)
char = art.convert("RGBA")
char.putalpha(Image.fromarray(alpha))
nearest = distance_transform_edt(alpha>10,return_distances=False,return_indices=True)
bg = np.asarray(art)[tuple(nearest)]
def save(image,name,side):
    image.thumbnail((side,side),Image.Resampling.LANCZOS)
    image.save(out/name,"WEBP",quality=91,method=6)
save(art.copy(),"portrait.webp",960)
save(Image.fromarray(bg),"room.webp",960)
save(char,"character.webp",960)
# Only the eyelids and internal mouth are sampled by the renderer.
aux = Image.open(expression).convert("RGB").resize(size)
save(aux.crop((400,520,880,940)),"features.webp",520)
save(Image.open(sleeve).convert("RGBA"),"arm.webp",512)
