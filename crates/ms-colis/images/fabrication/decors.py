"""The five places of the installation page, drawn by the 3D engine of the project, and the ball alone.
python decors.py <moteur-3d.exe> <mots.glb> <folder> [width, 1960 by default]"""
import json, os, subprocess, sys
MOTEUR, GLB, VERS = (os.path.abspath(a) for a in sys.argv[1:4])
L = int(sys.argv[4]) if len(sys.argv) > 4 else 1960
H = L * 400 // 980
# Same camera and same words everywhere: only the world changes around them. A day goes by, from dawn to night.
# place: moment, material of the words, height, depth, what else is asked of the place
def mat(c, **plus): return {"nom": "mat", "couleur": c, **plus}
LIEUX = {
    "mer": ("aube", mat("#ffffff", lueur=.42), .12, 0, {}),
    "statue": ("aube", mat("#fff6e4", lueur=.34), 0, 0, {}),
    "foret": ("jour", mat("#fff6d8", lueur=.1), 0, 0, {}),
    "desert": ("soir", mat("#ffe9cc", lueur=.22), 0, 0, {}),
    "ville": ("nuit", mat("#fff1cf", lueur=.7), 0, 0, {}),
}
SEULS = sys.argv[5].split(",") if len(sys.argv) > 5 else [*LIEUX, "boule"]
def dessine(nom, scene, *plus):
    f = os.path.join(VERS, nom)
    open(f + ".json", "w", encoding="utf8").write(json.dumps(scene))
    r = subprocess.run([MOTEUR, "--scene", f + ".json", "--vers", f + ".png", "--taille", f"{L}x{H}", *plus], capture_output=True, text=True, encoding="utf8")
    print(nom, r.returncode, (r.stdout + r.stderr).strip()[-300:])
def vue(z): return {"position": [0, 1.25, 12.6 + z], "regard": [0, 1.62, z], "focale": 2.35}
for nom, (moment, matiere, y, z, plus) in LIEUX.items():
    if nom in SEULS:
        dessine(nom, {"lieu": nom, "moment": moment, "eclat": .3, "vue": vue(z), **plus,
            "objets": [{"fichier": GLB, "taille": 1.1, "matiere": matiere, "position": [0, y, z], "pose": False}]})
if "boule" in SEULS:
    dessine("boule", {"moment": "jour", "eclat": 0, "sol": "aucun", "vue": {"position": [0, 0, 9], "regard": [0, 0, 0], "focale": 3},
        "objets": [{"forme": "sphere", "taille": 2, "matiere": {"nom": "plastique", "couleur": "#ff4014"}, "position": [0, -1, 0], "pose": False}]})
# What the installer carries: light pictures, and the ball cut out of its sky by its own circle.
from PIL import Image
import numpy as np
for nom in LIEUX:
    if nom in SEULS:
        Image.open(os.path.join(VERS, nom + ".png")).convert("RGB").save(os.path.join(VERS, nom + ".jpg"), quality=86, subsampling=0)
if "boule" in SEULS:
    b = np.asarray(Image.open(os.path.join(VERS, "boule.png")).convert("RGB")).astype(float)
    dedans = b[..., 0] - b[..., 2] > 60
    y, x = np.nonzero(dedans)
    cx, cy, r = (x.min() + x.max() + 1) / 2, (y.min() + y.max() + 1) / 2, (x.max() - x.min() + 1) / 2
    k = int(r) + 6
    yy, xx = np.mgrid[int(cy) - k:int(cy) + k, int(cx) - k:int(cx) + k]
    d = np.hypot(xx + .5 - cx, yy + .5 - cy)
    # Colours are taken a little inside the edge, where the sky has not mixed in.
    f = np.minimum(1, (r - 2.5) / np.maximum(d, 1e-6))
    sx, sy = (cx + (xx + .5 - cx) * f - .5).round().astype(int), (cy + (yy + .5 - cy) * f - .5).round().astype(int)
    a = np.clip(r - d, 0, 1) * 255
    Image.fromarray(np.dstack([b[sy, sx], a]).astype(np.uint8), "RGBA").resize((256, 256), Image.LANCZOS).save(os.path.join(VERS, "boule-seule.png"))
