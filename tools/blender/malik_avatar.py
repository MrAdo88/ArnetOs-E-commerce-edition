"""Bouwt de 3D-buste van Malik (Urban Creator) in Blender, volledig met code.

Origineel, gestileerd ontwerp; geen externe assets of textures. Draaien in Blender (5.x):
    exec(open(r"<repo>/tools/blender/malik_avatar.py").read())
Maakt een nieuwe scene "Malik" (de andere scenes blijven ongemoeid) met:
- meshes: Malik_Head (gezicht, ogen-leden, wenkbrauwen, mond, oren), Malik_Eye.L/R,
  Malik_Hair, Malik_Body (nek, hoodie, koordjes), Malik_Headphones, Malik_Earrings
- skelet Malik_Rig: root, spine, neck, head, jaw, eye.L, eye.R
- shape keys op Malik_Head: blink.L, blink.R, smile, frown, brows_up, brows_down,
  viseme_A, viseme_E, viseme_O, viseme_U, viseme_M
Het gezicht kijkt naar -Y (glTF: +Z vooruit).
"""
import math
import random

import bmesh
import bpy
from mathutils import Matrix, Vector
from mathutils.bvhtree import BVHTree

random.seed(7)

# ---------------------------------------------------------------- kleuren
def lin(hexstr):
    h = hexstr.lstrip("#")
    out = []
    for i in (0, 2, 4):
        c = int(h[i:i + 2], 16) / 255
        out.append(c / 12.92 if c <= 0.04045 else ((c + 0.055) / 1.055) ** 2.4)
    return (*out, 1.0)


MATS = {
    "Skin": ("#734329", 0.0, 0.55),
    "Stubble": ("#633823", 0.0, 0.7),
    "Lip": ("#7d4638", 0.0, 0.45),
    "MouthInner": ("#2a1212", 0.0, 0.6),
    "Hair": ("#201914", 0.0, 0.75),
    "Lash": ("#140f0c", 0.0, 0.8),
    "EyeWhite": ("#f2eee8", 0.0, 0.15),
    "Iris": ("#3a2416", 0.0, 0.1),
    "Pupil": ("#070505", 0.0, 0.05),
    "Hoodie": ("#6d4bd1", 0.0, 0.85),
    "HoodieDark": ("#5a3db3", 0.0, 0.9),
    "String": ("#eeeaf6", 0.0, 0.7),
    "Accent": ("#f6b14b", 0.3, 0.35),
    "Phones": ("#1d1d24", 0.2, 0.4),
    "Cushion": ("#2c2c35", 0.0, 0.8),
    "Gold": ("#f2c46b", 1.0, 0.25),
}


def make_mat(name):
    full = "Malik_" + name
    m = bpy.data.materials.get(full) or bpy.data.materials.new(full)
    m.use_nodes = True
    bsdf = next(n for n in m.node_tree.nodes if n.type == "BSDF_PRINCIPLED")
    hexc, metal, rough = MATS[name]
    bsdf.inputs["Base Color"].default_value = lin(hexc)
    bsdf.inputs["Metallic"].default_value = metal
    bsdf.inputs["Roughness"].default_value = rough
    m.diffuse_color = lin(hexc)
    m.use_backface_culling = False
    return m


# ---------------------------------------------------------------- hulpjes
def g(v):
    return math.exp(-v * v)


def smooth(e0, e1, x):
    t = min(1.0, max(0.0, (x - e0) / (e1 - e0)))
    return t * t * (3 - 2 * t)


C = Vector((0.0, 0.0, 0.45))          # midden van het hoofd
RX, RY, RZ = 0.086 * 1.02, 0.098, 0.118


def head_offset(x, y, z):
    """Eenheidsbol-punt -> vervormd hoofdpunt (relatief t.o.v. C)."""
    X, Y, Z = x * RX, y * RY, z * RZ
    low = smooth(0.15, -0.85, z)
    X *= 1 - 0.20 * low
    Y *= (1 - 0.30 * low) if y > 0 else (1 - 0.16 * low)
    front = max(0.0, -y)
    Y -= 0.010 * g(x / 0.35) * g((z + 0.80) / 0.22) * front           # kin
    Y -= 0.024 * 1.15 * g(x / 0.16) * g((z + 0.14) / 0.17) * front ** 3  # neus
    Y -= 0.006 * g(x / 0.10) * g((z + 0.26) / 0.08) * front ** 3       # neuspunt
    Y += 0.006 * g((abs(x) - 0.38) / 0.15) * g((z - 0.10) / 0.11) * front  # oogkas
    Y -= 0.004 * g((abs(x) - 0.32) / 0.30) * g((z - 0.27) / 0.08) * front  # wenkbrauwboog
    X += math.copysign(0.004, x) * g((abs(x) - 0.75) / 0.2) * g((z + 0.15) / 0.25)  # jukbeen
    return Vector((X, Y, Z))


class Builder:
    """Verzamelt vertices/faces/materiaalindex en vertexgroepen voor één mesh."""

    def __init__(self):
        self.v, self.f, self.mi = [], [], []
        self.groups = {}
        self.mats = []

    def mat(self, name):
        if name not in self.mats:
            self.mats.append(name)
        return self.mats.index(name)

    def add(self, verts, faces, mat, group=None, weight=1.0):
        o = len(self.v)
        self.v.extend(Vector(p) for p in verts)
        idx = self.mat(mat) if isinstance(mat, str) else None
        for k, fc in enumerate(faces):
            self.f.append(tuple(i + o for i in fc))
            self.mi.append(idx if idx is not None else self.mat(mat[k]))
        if group:
            self.groups.setdefault(group, {})
            for i in range(o, len(self.v)):
                self.groups[group][i] = weight
        return o

    def build(self, name, coll, smooth_shade=True):
        me = bpy.data.meshes.new(name)
        me.from_pydata([tuple(p) for p in self.v], [], self.f)
        me.update()
        bm = bmesh.new()
        bm.from_mesh(me)
        bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
        bm.to_mesh(me)
        bm.free()
        for m in self.mats:
            me.materials.append(make_mat(m))
        for p, i in zip(me.polygons, self.mi):
            p.material_index = i
            p.use_smooth = smooth_shade
        ob = bpy.data.objects.new(name, me)
        coll.objects.link(ob)
        for gname, ws in self.groups.items():
            vg = ob.vertex_groups.get(gname) or ob.vertex_groups.new(name=gname)
            for i, w in ws.items():
                vg.add([i], w, "REPLACE")
        return ob


def bm_prim(kind, **kw):
    bm = bmesh.new()
    if kind == "uv":
        bmesh.ops.create_uvsphere(bm, u_segments=kw["u"], v_segments=kw["v"], radius=1.0)
    elif kind == "ico":
        bmesh.ops.create_icosphere(bm, subdivisions=kw["sub"], radius=1.0)
    elif kind == "cyl":
        bmesh.ops.create_cone(bm, cap_ends=kw.get("caps", True), cap_tris=False,
                              segments=kw["seg"], radius1=kw["r1"], radius2=kw["r2"], depth=kw["d"])
    verts = [v.co.copy() for v in bm.verts]
    faces = [tuple(v.index for v in f.verts) for f in bm.faces]
    bm.free()
    return verts, faces


def grid_faces(rows, cols):
    f = []
    for i in range(rows):
        for j in range(cols):
            a = i * (cols + 1) + j
            f.append((a, a + 1, a + cols + 2, a + cols + 1))
    return f


# ---------------------------------------------------------------- scene
scene = bpy.data.scenes.get("Malik") or bpy.data.scenes.new("Malik")
bpy.context.window.scene = scene
for ob in list(scene.collection.all_objects):
    bpy.data.objects.remove(ob, do_unlink=True)
for store in (bpy.data.meshes, bpy.data.armatures, bpy.data.cameras, bpy.data.lights):
    for d in list(store):
        if d.name.startswith("Malik_") and d.users == 0:
            store.remove(d)
coll = scene.collection

# ---------------------------------------------------------------- hoofd (basis)
sv, sf = bm_prim("uv", u=64, v=40)
head_base = [C + head_offset(*p) for p in sv]
bvh = BVHTree.FromPolygons([tuple(p) for p in head_base], sf)


def surf_y(x, z):
    hit = bvh.ray_cast(Vector((x, -1.0, z)), Vector((0, 1, 0)))
    return hit[0].y if hit[0] is not None else C.y - RY


H = Builder()
mouth_z = C.z - 0.058
skin_faces = []
for fc in sf:
    cen = sum((head_base[i] for i in fc), Vector()) / len(fc) - C
    stub = cen.z < -0.046 and cen.z > -0.125 and cen.y < 0.03
    skin_faces.append("Stubble" if stub else "Skin")
H.add(head_base, sf, skin_faces, group="head")
HEAD_N = len(head_base)

# oren
for side in (1, -1):
    ev, ef = bm_prim("uv", u=12, v=8)
    m = Matrix.Translation(C + Vector((side * RX * 0.96, 0.008, -0.004))) @ \
        Matrix.Rotation(side * 0.25, 4, "Z") @ Matrix.Diagonal((0.009, 0.018, 0.027, 1))
    H.add([m @ p for p in ev], ef, "Skin", group="head")

# ogen (positie)
EYE_R = 0.0165 * 1.02
EYES = {}
for side, tag in ((1, "L"), (-1, "R")):
    ex, ez = side * 0.034, C.z + 0.012
    EYES[tag] = Vector((ex, surf_y(ex, ez) + EYE_R * 0.55, ez))

# oogleden (boven bewegen, onder vast) -------------------------------------
LID_ROWS, LID_COLS, LID_A = 6, 12, 1.25


def lid_verts(center, e_top, e_bot, rl):
    out = []
    for i in range(LID_ROWS + 1):
        e = e_top + (e_bot - e_top) * i / LID_ROWS
        for j in range(LID_COLS + 1):
            a = -LID_A + 2 * LID_A * j / LID_COLS
            d = Vector((math.sin(a) * math.cos(e), -math.cos(a) * math.cos(e), math.sin(e)))
            out.append(center + rl * d)
    return out


lid_mats = ["Skin"] * ((LID_ROWS - 1) * LID_COLS) + ["Lash"] * LID_COLS
LID = {}
UP_OPEN, UP_CLOSED = 0.40, -0.58
LOW_TOP, LOW_TOP_SMILE = -0.62, -0.42
for tag, c in EYES.items():
    up = H.add(lid_verts(c, 1.35, UP_OPEN, EYE_R * 1.1), grid_faces(LID_ROWS, LID_COLS), lid_mats, "head")
    lo = H.add(lid_verts(c, -1.35, LOW_TOP, EYE_R * 1.08), grid_faces(LID_ROWS, LID_COLS), "Skin", "head")
    LID[tag] = (up, lo)

# wenkbrauwen -------------------------------------------------------------
BROW_N = 9


def brow_verts(side, lift=0.0, inner_drop=0.0):
    out = []
    for k in range(BROW_N):
        t = k / (BROW_N - 1)
        x = side * (0.013 + 0.048 * t)
        z = C.z + 0.036 + 0.006 * math.sin(math.pi * t * 0.9) - 0.004 * t + lift - inner_drop * (1 - t)
        h = 0.0085 * (1 - 0.45 * t)
        y = surf_y(x, z)
        out += [Vector((x, y - 0.0028, z + h / 2)), Vector((x, y + 0.002, z + h / 2)),
                Vector((x, y + 0.002, z - h / 2)), Vector((x, y - 0.0028, z - h / 2))]
    return out


def brow_faces():
    f = []
    for k in range(BROW_N - 1):
        a, b = 4 * k, 4 * (k + 1)
        for s in range(4):
            f.append((a + s, a + (s + 1) % 4, b + (s + 1) % 4, b + s))
    f.append((0, 1, 2, 3))
    e = 4 * (BROW_N - 1)
    f.append((e + 3, e + 2, e + 1, e))
    return f


BROW = {}
for side, tag in ((1, "L"), (-1, "R")):
    BROW[tag] = H.add(brow_verts(side), brow_faces(), "Hair", "head")

# mond --------------------------------------------------------------------
MN = 24


def mouth_verts(w=0.025, h=0.0022, c=0.0, pucker=0.0, dz=0.0, lip=1.0):
    out = [Vector((0, surf_y(0, mouth_z + dz) + 0.006 - pucker * 0.5, mouth_z + dz))]
    for kind in ("in55", "in100", "mid", "out"):
        for n in range(MN):
            t = 2 * math.pi * n / MN
            ct, st = math.cos(t), math.sin(t)
            ltv = (0.0045 if st >= 0 else 0.0055) * lip
            lt = 0.0035
            if kind == "in55":
                fw, fh = w * 0.55, h * 0.55
            elif kind == "in100":
                fw, fh = w, h
            elif kind == "mid":
                fw, fh = w + lt * 0.5, h + ltv * 0.5
            else:
                fw, fh = w + lt, h + ltv
            x = fw * ct
            z = mouth_z + dz + fh * st + c * ct * ct
            sy = surf_y(x, z)
            y = {"in55": sy + 0.0045, "in100": sy + 0.0012,
                 "mid": sy - 0.0028 * lip, "out": sy + 0.0006}[kind] - pucker * (0.4 if kind == "out" else 1.0)
            out.append(Vector((x, y, z)))
    return out


def mouth_faces():
    f, mats = [], []
    for n in range(MN):
        f.append((0, 1 + n, 1 + (n + 1) % MN))
        mats.append("MouthInner")
    for r, mat in ((0, "MouthInner"), (1, "Lip"), (2, "Lip")):
        a, b = 1 + r * MN, 1 + (r + 1) * MN
        for n in range(MN):
            m = (n + 1) % MN
            f.append((a + n, b + n, b + m, a + m))
            mats.append(mat)
    return f, mats


mf, mm = mouth_faces()
MOUTH = H.add(mouth_verts(), mf, mm, "head")

# kaak-gewichten: onderkant gezicht en onderlip volgen de kaak
H.groups.setdefault("jaw", {})
for i, p in enumerate(H.v):
    rel = p - C
    w = smooth(mouth_z + 0.002, mouth_z - 0.018, p.z) * smooth(0.045, -0.01, rel.y)
    if MOUTH <= i < MOUTH + 1 + 4 * MN:
        w = smooth(mouth_z + 0.001, mouth_z - 0.004, p.z)
    if w > 0.001:
        H.groups["jaw"][i] = w
        H.groups["head"][i] = 1 - w

head = H.build("Malik_Head", coll)

# ---------------------------------------------------------------- shape keys
head.shape_key_add(name="Basis", from_mix=False)


def key(name, updates):
    sk = head.shape_key_add(name=name, from_mix=False)
    sk.value = 0.0  # Blender 5 zet nieuwe keys standaard op 1.0
    sk.slider_min, sk.slider_max = 0.0, 1.0
    for start, verts in updates:
        for k, p in enumerate(verts):
            sk.data[start + k].co = p


key("blink.L", [(LID["L"][0], lid_verts(EYES["L"], 1.35, UP_CLOSED, EYE_R * 1.1))])
key("blink.R", [(LID["R"][0], lid_verts(EYES["R"], 1.35, UP_CLOSED, EYE_R * 1.1))])
key("smile", [(MOUTH, mouth_verts(w=0.028, h=0.0026, c=0.0055)),
              (LID["L"][1], lid_verts(EYES["L"], -1.35, LOW_TOP_SMILE, EYE_R * 1.08)),
              (LID["R"][1], lid_verts(EYES["R"], -1.35, LOW_TOP_SMILE, EYE_R * 1.08))])
key("frown", [(MOUTH, mouth_verts(w=0.023, h=0.002, c=-0.0045))])
key("brows_up", [(BROW["L"], brow_verts(1, lift=0.0075)), (BROW["R"], brow_verts(-1, lift=0.0075))])
key("brows_down", [(BROW["L"], brow_verts(1, lift=-0.003, inner_drop=0.004)),
                   (BROW["R"], brow_verts(-1, lift=-0.003, inner_drop=0.004))])
key("viseme_A", [(MOUTH, mouth_verts(w=0.022, h=0.0135, dz=-0.004))])
key("viseme_E", [(MOUTH, mouth_verts(w=0.029, h=0.0065, dz=-0.001))])
key("viseme_O", [(MOUTH, mouth_verts(w=0.0135, h=0.012, dz=-0.003, pucker=0.004))])
key("viseme_U", [(MOUTH, mouth_verts(w=0.0095, h=0.0055, dz=-0.001, pucker=0.007))])
key("viseme_M", [(MOUTH, mouth_verts(w=0.024, h=0.0004, lip=1.15))])

# ---------------------------------------------------------------- ogen
for tag, c in EYES.items():
    E = Builder()
    ev, ef = bm_prim("uv", u=20, v=14)
    rot = Matrix.Rotation(math.radians(90), 4, "X")  # pool +Z -> -Y
    verts = [c + (rot @ p) * EYE_R for p in ev]
    mats = []
    for fc in ef:
        d = (sum((verts[i] for i in fc), Vector()) / len(fc) - c).normalized()
        ang = math.acos(max(-1, min(1, -d.y)))
        mats.append("Pupil" if ang < 0.16 else "Iris" if ang < 0.40 else "EyeWhite")
    E.add(verts, ef, mats, "eye." + tag)
    E.build("Malik_Eye." + tag, coll)

# ---------------------------------------------------------------- haar
HR = Builder()
cap_v, cap_f = bm_prim("uv", u=40, v=24)


def hairline(y):
    return 0.05 - 0.40 * y


def cap_point(p, extra=0.0):
    n = p.normalized()
    return C + head_offset(*n) * (1.035 + 0.07 * max(0.0, n.z) + extra)


keep = [p.normalized().z > hairline(p.normalized().y) - 0.05 for p in cap_v]
remap, cv = {}, []
for i, p in enumerate(cap_v):
    if keep[i]:
        remap[i] = len(cv)
        cv.append(cap_point(p))
cf = [tuple(remap[i] for i in fc) for fc in cap_f if all(keep[i] for i in fc)]
HR.add(cv, cf, "Hair", "head")

curls = 0
N = 260
for k in range(N):
    zf = 1 - 2 * (k + 0.5) / N
    r = math.sqrt(1 - zf * zf)
    ph = k * math.pi * (3 - math.sqrt(5))
    n = Vector((r * math.cos(ph), r * math.sin(ph), zf))
    if n.z < hairline(n.y) or random.random() < 0.15:
        continue
    pos = cap_point(n, extra=0.02 + 0.03 * random.random())
    s = 0.017 + 0.007 * random.random()
    iv, ifc = bm_prim("ico", sub=1)
    rm = Matrix.Rotation(random.random() * 6.28, 4, Vector((random.random(), random.random(), 1)).normalized())
    HR.add([pos + (rm @ p) * Vector((s, s, s * 0.85)) for p in iv], ifc, "Hair", "head")
    curls += 1
HR.build("Malik_Hair", coll)

# ---------------------------------------------------------------- lichaam
B = Builder()
nv, nf = bm_prim("cyl", seg=20, r1=0.043, r2=0.040, d=0.17, caps=False)
neck_v = [Vector((p.x, p.y + 0.012, p.z + 0.345)) for p in nv]
o = B.add(neck_v, nf, "Skin")
for i, p in enumerate(neck_v):
    t = smooth(0.30, 0.40, p.z)
    B.groups.setdefault("neck", {})[o + i] = 1 - t if p.z > 0.30 else 1.0
    if t > 0:
        B.groups.setdefault("head", {})[o + i] = t
    s = smooth(0.30, 0.26, p.z)
    if s > 0:
        B.groups["neck"][o + i] = 1 - s
        B.groups.setdefault("spine", {})[o + i] = s

tv, tf = bm_prim("uv", u=40, v=24)
TC, TR = Vector((0, 0.012, 0.13)), Vector((0.20, 0.11, 0.17))
tverts = []
for p in tv:
    q = Vector((p.x * TR.x, p.y * TR.y, p.z * TR.z))
    if p.z > 0:
        q.z *= 1 - 0.45 * p.x * p.x
    tverts.append(TC + q)
bm = bmesh.new()
for p in tverts:
    bm.verts.new(p)
bm.verts.ensure_lookup_table()
for fc in tf:
    bm.faces.new([bm.verts[i] for i in fc])
bmesh.ops.bisect_plane(bm, geom=bm.verts[:] + bm.edges[:] + bm.faces[:], plane_co=(0, 0, 0.0),
                       plane_no=(0, 0, 1), clear_inner=True)
bmesh.ops.holes_fill(bm, edges=bm.edges[:], sides=0)
torso_v = [v.co.copy() for v in bm.verts]
torso_f = [tuple(v.index for v in f.verts) for f in bm.faces]
bm.free()
B.add(torso_v, torso_f, "Hoodie", "spine")
tbvh = BVHTree.FromPolygons([tuple(p) for p in torso_v], torso_f)


def torso_y(x, z):
    hit = tbvh.ray_cast(Vector((x, -1.0, z)), Vector((0, 1, 0)))
    return hit[0].y if hit[0] is not None else -0.1


# capuchon-kraag (torus) en capuchon achter
tor = []
SEG, RING = 28, 10
for i in range(SEG):
    a = 2 * math.pi * i / SEG
    for j in range(RING):
        b = 2 * math.pi * j / RING
        r = 0.072 + 0.024 * math.cos(b)
        p = Vector((r * math.cos(a), r * math.sin(a) * 1.2, 0.022 * math.sin(b)))
        p = Matrix.Rotation(-0.22, 3, "X") @ p
        tor.append(p + Vector((0, 0.028, 0.292)))
torf = [(i * RING + j, i * RING + (j + 1) % RING, ((i + 1) % SEG) * RING + (j + 1) % RING,
         ((i + 1) % SEG) * RING + j) for i in range(SEG) for j in range(RING)]
B.add(tor, torf, "HoodieDark", "spine")
hv, hf = bm_prim("uv", u=20, v=12)
B.add([Vector((0, 0.09, 0.275)) + Vector((p.x * 0.10, p.y * 0.05, p.z * 0.075)) for p in hv], hf,
      "HoodieDark", "spine")

# koordjes
for side in (1, -1):
    top = Vector((side * 0.022, 0, 0.268))
    bot = Vector((side * 0.030, 0, 0.180))
    top.y = torso_y(top.x, top.z) - 0.004
    bot.y = torso_y(bot.x, bot.z) - 0.004
    d = bot - top
    cv_, cf_ = bm_prim("cyl", seg=8, r1=0.0032, r2=0.0032, d=d.length)
    rot = Vector((0, 0, 1)).rotation_difference(d.normalized()).to_matrix().to_4x4()
    m = Matrix.Translation((top + bot) / 2) @ rot
    B.add([m @ p for p in cv_], cf_, "String", "spine")
    av, af = bm_prim("cyl", seg=8, r1=0.0045, r2=0.0045, d=0.013)
    m = Matrix.Translation(bot + d.normalized() * 0.006) @ rot
    B.add([m @ p for p in av], af, "Accent", "spine")
B.build("Malik_Body", coll)

# ---------------------------------------------------------------- koptelefoon
P = Builder()
CUPZ = C.z + 0.008
BAND_X, BAND_Z = 0.113, 0.165
ARC, TUBE = 36, 8
band = []
for i in range(ARC + 1):
    a = math.pi * i / ARC
    cen = Vector((BAND_X * math.cos(a), 0.004, CUPZ + BAND_Z * math.sin(a)))
    nrm = Vector((math.cos(a) / BAND_X, 0, math.sin(a) / BAND_Z)).normalized()
    for j in range(TUBE):
        b = 2 * math.pi * j / TUBE
        band.append(cen + nrm * 0.006 * math.cos(b) + Vector((0, 0.014 * math.sin(b), 0)))
bandf = [(i * TUBE + j, i * TUBE + (j + 1) % TUBE, (i + 1) * TUBE + (j + 1) % TUBE, (i + 1) * TUBE + j)
         for i in range(ARC) for j in range(TUBE)]
P.add(band, bandf, "Phones", "head")
for side in (1, -1):
    rot = Matrix.Rotation(math.radians(90), 4, "Y")
    for r, d, off, mat in ((0.033, 0.022, 0.104, "Phones"), (0.030, 0.008, 0.091, "Cushion"),
                           (0.034, 0.005, 0.117, "Accent")):
        cv_, cf_ = bm_prim("cyl", seg=28, r1=r, r2=r, d=d)
        m = Matrix.Translation(Vector((side * off, 0.004, CUPZ))) @ rot
        P.add([m @ p for p in cv_], cf_, mat, "head")
P.build("Malik_Headphones", coll)

# ---------------------------------------------------------------- oorbellen
ER = Builder()
for side in (1, -1):
    ring = []
    for i in range(14):
        a = 2 * math.pi * i / 14
        for j in range(6):
            b = 2 * math.pi * j / 6
            r = 0.0055 + 0.0013 * math.cos(b)
            ring.append(Vector((side * (RX * 0.96 + 0.004) + 0.0013 * math.sin(b),
                                0.010 + r * math.cos(a), C.z - 0.036 + r * math.sin(a))))
    rf = [(i * 6 + j, i * 6 + (j + 1) % 6, ((i + 1) % 14) * 6 + (j + 1) % 6, ((i + 1) % 14) * 6 + j)
          for i in range(14) for j in range(6)]
    ER.add(ring, rf, "Gold", "head")
ER.build("Malik_Earrings", coll)

# ---------------------------------------------------------------- skelet
arm_data = bpy.data.armatures.new("Malik_Rig")
arm = bpy.data.objects.new("Malik_Rig", arm_data)
coll.objects.link(arm)
bpy.context.view_layer.objects.active = arm
arm.select_set(True)
bpy.ops.object.mode_set(mode="EDIT")
eb = arm_data.edit_bones


def bone(name, head_p, tail_p, parent=None):
    b = eb.new(name)
    b.head, b.tail = Vector(head_p), Vector(tail_p)
    if parent:
        b.parent = eb[parent]
    return b


bone("root", (0, 0, 0), (0, 0, 0.08))
bone("spine", (0, 0, 0.08), (0, 0.01, 0.26), "root").use_connect = True
bone("neck", (0, 0.01, 0.26), (0, 0.01, 0.37), "spine").use_connect = True
bone("head", (0, 0.01, 0.37), (0, 0.01, 0.60), "neck").use_connect = True
bone("jaw", (0, 0.0, C.z - 0.02), (0, C.y - RY + 0.01, C.z - 0.095), "head")
for tag, c in EYES.items():
    bone("eye." + tag, tuple(c), tuple(c + Vector((0, -0.03, 0))), "head")
bpy.ops.object.mode_set(mode="OBJECT")

for ob in coll.objects:
    if ob.type == "MESH":
        ob.parent = arm
        mod = ob.modifiers.new("Armature", "ARMATURE")
        mod.object = arm

# ---------------------------------------------------------------- camera, licht, wereld
cam_data = bpy.data.cameras.new("Malik_Cam")
cam_data.lens = 85
cam = bpy.data.objects.new("Malik_Cam", cam_data)
coll.objects.link(cam)
cam.location = (0.0, -1.55, 0.43)
cam.rotation_euler = (math.radians(89), 0, 0)
scene.camera = cam


def light(name, kind, loc, energy, color=(1, 1, 1), size=0.5):
    ld = bpy.data.lights.new(name, kind)
    ld.energy = energy
    ld.color = color
    if hasattr(ld, "size"):
        ld.size = size
    lo = bpy.data.objects.new(name, ld)
    coll.objects.link(lo)
    lo.location = loc
    lo.rotation_euler = (Vector((0, 0, 0.42)) - Vector(loc)).to_track_quat("-Z", "Y").to_euler()
    return lo


light("Malik_Key", "AREA", (-0.6, -0.9, 0.9), 60, (1.0, 0.95, 0.9), 0.6)
light("Malik_Fill", "AREA", (0.8, -0.7, 0.5), 22, (0.85, 0.9, 1.0), 0.8)
light("Malik_Rim", "AREA", (0.3, 0.8, 0.9), 45, (0.8, 0.7, 1.0), 0.5)

world = bpy.data.worlds.get("Malik_World") or bpy.data.worlds.new("Malik_World")
world.use_nodes = True
bg = next(n for n in world.node_tree.nodes if n.type == "BACKGROUND")
bg.inputs[0].default_value = (0.05, 0.05, 0.07, 1)
bg.inputs[1].default_value = 0.6
scene.world = world
scene.render.resolution_x = scene.render.resolution_y = 512
scene.render.film_transparent = True

tris = sum(len(p.vertices) - 2 for ob in coll.objects if ob.type == "MESH" for p in ob.data.polygons)
print({"curls": curls, "triangles": tris,
       "shape_keys": [k.name for k in head.data.shape_keys.key_blocks],
       "bones": [b.name for b in arm_data.bones]})
