"""The words of the installation page in volume: the outline is read in a large drawing of a real typeface, then thickened, edges rounded.
python lettres.py <affiche.woff2> <out.glb> : also prints where each letter without its dot stands."""
import json, struct, sys
import cv2, numpy as np, shapely
from PIL import Image, ImageDraw, ImageFont
from shapely.geometry import Polygon

POLICE, SORTIE = sys.argv[1:3]
MOTS, CORPS, EPAIS, COIN, RANGS = "Motıon Studıo", 900, .34, .035, 5
f = ImageFont.truetype(POLICE, CORPS)
f.set_variation_by_axes([96, 800, 100])
haut_de_m = -f.getbbox("H", anchor="ls")[1]          # one unit: the height of a capital
large = int(f.getlength(MOTS)) + 200
img = Image.new("L", (large, int(CORPS * 1.5)))
pied = int(CORPS * 1.05)
ImageDraw.Draw(img).text((100, pied), MOTS, 255, f, anchor="ls")
net = cv2.GaussianBlur(np.array(img), (0, 0), 2.2)
contours, arbre = cv2.findContours((net > 127).astype(np.uint8), cv2.RETR_CCOMP, cv2.CHAIN_APPROX_NONE)
centre = large / 2

def precise(c):
    """Follows the grey of the edge below the pixel, then spreads the points evenly."""
    p = c[:, 0].astype(float)
    n = 9
    boucle = np.vstack([p[-n:], p, p[:n]])
    k = np.hanning(2 * n + 1); k /= k.sum()
    p = np.stack([np.convolve(boucle[:, i], k, "valid") for i in (0, 1)], 1)
    long = np.r_[0, np.cumsum(np.hypot(*np.diff(np.vstack([p, p[:1]]), axis=0).T))]
    m = max(24, int(long[-1] / 11))
    s = np.linspace(0, long[-1], m, endpoint=False)
    q = np.vstack([p, p[:1]])
    p = np.stack([np.interp(s, long, q[:, i]) for i in (0, 1)], 1)
    return np.stack([(p[:, 0] - centre) / haut_de_m, (pied - p[:, 1]) / haut_de_m], 1)

pos, nor, tri = [], [], []
def pousse(p, n):
    pos.append(p); nor.append(n)
    return sum(len(x) for x in pos[:-1])
formes = [(precise(c), [precise(contours[j]) for j in range(len(contours)) if arbre[0][j][3] == i])
          for i, c in enumerate(contours) if arbre[0][i][3] < 0]
def oriente(p, sens):
    a = np.sum(p[:, 0] * np.roll(p[:, 1], -1) - np.roll(p[:, 0], -1) * p[:, 1])
    return p if (a > 0) == sens else p[::-1]
for dehors, trous in formes:
    bords = [oriente(dehors, True)] + [oriente(t, False) for t in trous]
    dedans = []
    for p in bords:
        t = np.roll(p, -1, 0) - np.roll(p, 1, 0)
        n = np.stack([t[:, 1], -t[:, 0]], 1); n /= np.linalg.norm(n, axis=1, keepdims=True)
        profil = [(a, z) for z in (1, -1) for a in (np.linspace(0, np.pi / 2, RANGS) if z > 0 else np.linspace(np.pi / 2, 0, RANGS))]
        rangs = []
        for a, z in profil:                         # from the front face, round the edge, to the back face
            q = p - n * COIN * (1 - np.sin(a))
            x = np.column_stack([q, np.full(len(q), z * (EPAIS / 2 - COIN * (1 - np.cos(a))))])
            m = np.column_stack([n * np.sin(a), np.full(len(q), z * np.cos(a))])
            rangs.append(pousse(x, m))
        k = len(p)
        for a, b in zip(rangs, rangs[1:]):
            i = np.arange(k); j = (i + 1) % k
            tri.append(np.column_stack([a + i, b + i, a + j])); tri.append(np.column_stack([a + j, b + i, b + j]))
        dedans.append(p - n * COIN)
    face = shapely.make_valid(Polygon(dedans[0], dedans[1:]))
    for t in shapely.constrained_delaunay_triangles(face).geoms:
        q = oriente(np.array(t.exterior.coords)[:3], True)
        for z in (1, -1):
            b = pousse(np.column_stack([q, np.full(3, z * EPAIS / 2)]), np.tile([0, 0, z], (3, 1)))
            tri.append(np.array([[b, b + 1, b + 2] if z > 0 else [b, b + 2, b + 1]]))
P, N, T = np.vstack(pos).astype("<f4"), np.vstack(nor).astype("<f4"), np.vstack(tri).astype("<u4")
b = P.tobytes() + N.tobytes() + T.tobytes()
js = json.dumps({"asset": {"version": "2.0"}, "scene": 0, "scenes": [{"nodes": [0]}], "nodes": [{"mesh": 0}],
    "meshes": [{"primitives": [{"attributes": {"POSITION": 0, "NORMAL": 1}, "indices": 2}]}], "buffers": [{"byteLength": len(b)}],
    "bufferViews": [{"buffer": 0, "byteOffset": 0, "byteLength": P.nbytes}, {"buffer": 0, "byteOffset": P.nbytes, "byteLength": N.nbytes}, {"buffer": 0, "byteOffset": P.nbytes + N.nbytes, "byteLength": T.nbytes}],
    "accessors": [{"bufferView": 0, "componentType": 5126, "count": len(P), "type": "VEC3", "min": P.min(0).tolist(), "max": P.max(0).tolist()},
                  {"bufferView": 1, "componentType": 5126, "count": len(N), "type": "VEC3"}, {"bufferView": 2, "componentType": 5125, "count": T.size, "type": "SCALAR"}]}).encode()
js += b" " * (-len(js) % 4)
open(SORTIE, "wb").write(struct.pack("<III", 0x46546C67, 2, 28 + len(js) + len(b)) + struct.pack("<II", len(js), 0x4E4F534A) + js + struct.pack("<II", len(b), 0x4E4942) + b)
lettres = {}
for i, l in enumerate(MOTS):
    g = 100 + f.getlength(MOTS[:i]); b4 = f.getbbox(l, anchor="ls")
    lettres[f"{i}{l}"] = [round(((g + (b4[0] + b4[2]) / 2) - centre) / haut_de_m, 3), round(-b4[1] / haut_de_m, 3)]
i4 = f.getbbox("i", anchor="ls")
print(json.dumps({"large": [round(float(P[:, 0].min()), 3), round(float(P[:, 0].max()), 3)], "bas": round(float(P[:, 1].min()), 3), "haut": round(float(P[:, 1].max()), 3), "i": round(-i4[1] / haut_de_m, 3), "triangles": len(T), "lettres": lettres}, ensure_ascii=False))
