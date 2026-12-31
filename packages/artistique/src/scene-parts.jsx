/** What a scene written in JSON (`use`, `layers`) is drawn with. Bundled in the page by scene-use.ts. */
import { createContext, createElement, useContext, useLayoutEffect, useRef } from 'react';

const Time = createContext(0);
const Scene3dRef = createContext(null);
const fill = { position: 'absolute', inset: 0, width: '100%', height: '100%' };
const side = { gauche: 'flex-start', droite: 'flex-end', haut: 'flex-start', bas: 'flex-end' };

// --- 3D → 2D projection bridge (matches crates/ms-scene Prete::oeil & Atelier::camera) ---
const PROCHE_3D = 0.08;
const FAR_3D = 700;
const DEG = Math.PI / 180;
const clamp = (x, lo, hi) => (x < lo ? lo : x > hi ? hi : x);
const v3Add = (a, b) => [a[0] + b[0], a[1] + b[1], a[2] + b[2]];
const v3Sub = (a, b) => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
const v3Scale = (a, s) => [a[0] * s, a[1] * s, a[2] * s];
const v3Dot = (a, b) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
const v3Cross = (a, b) => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
const v3Len = (a) => Math.hypot(a[0], a[1], a[2]);
const v3Norm = (a) => { const l = v3Len(a) || 1; return [a[0] / l, a[1] / l, a[2] / l]; };
const v3Lerp = (a, b, k) => [a[0] + (b[0] - a[0]) * k, a[1] + (b[1] - a[1]) * k, a[2] + (b[2] - a[2]) * k];
const v3Eq = (a, b) => a[0] === b[0] && a[1] === b[1] && a[2] === b[2];
const toVec3 = (v, fb = [0, 0, 0]) => (Array.isArray(v) && v.length >= 3 ? [Number(v[0]), Number(v[1]), Number(v[2])] : fb);
const trois = (n) => (typeof n === 'number' ? [0, n, 0] : Array.isArray(n) && n.length >= 3 ? [n[0], n[1], n[2]] : [0, 0, 0]);
const mat4Id = () => [1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1];
const mat4Mul = (a, b) => {
  const o = new Array(16);
  for (let c = 0; c < 4; c++) {
    for (let r = 0; r < 4; r++) {
      o[c * 4 + r] = a[r] * b[c * 4] + a[4 + r] * b[c * 4 + 1] + a[8 + r] * b[c * 4 + 2] + a[12 + r] * b[c * 4 + 3];
    }
  }
  return o;
};
const mat4MulV = (m, v) => [
  m[0] * v[0] + m[4] * v[1] + m[8] * v[2] + m[12] * v[3],
  m[1] * v[0] + m[5] * v[1] + m[9] * v[2] + m[13] * v[3],
  m[2] * v[0] + m[6] * v[1] + m[10] * v[2] + m[14] * v[3],
  m[3] * v[0] + m[7] * v[1] + m[11] * v[2] + m[15] * v[3],
];
const mat4RotZ = (a) => {
  const s = Math.sin(a); const c = Math.cos(a);
  return [c, s, 0, 0, -s, c, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1];
};
const mat4LookAtRH = (eye, center, up) => {
  const f = v3Norm(v3Sub(center, eye));
  const s = v3Norm(v3Cross(f, up));
  const u = v3Cross(s, f);
  return [
    s[0], u[0], -f[0], 0,
    s[1], u[1], -f[1], 0,
    s[2], u[2], -f[2], 0,
    -v3Dot(s, eye), -v3Dot(u, eye), v3Dot(f, eye), 1,
  ];
};
const mat4PerspectiveRH = (fovY, aspect, zNear, zFar) => {
  const f = 1 / Math.tan(fovY * 0.5);
  const r = zNear / (zNear - zFar);
  return [
    f / aspect, 0, 0, 0,
    0, f, 0, 0,
    0, 0, zFar / (zNear - zFar), -1,
    0, 0, r * zFar, 0,
  ];
};
const mat4FromSRT = (scale, rotDeg, pos) => {
  // Matches glam Quat::from_euler(EulerRot::YXZ, ry, rx, rz)
  const hx = rotDeg[0] * DEG * 0.5;
  const hy = rotDeg[1] * DEG * 0.5;
  const hz = rotDeg[2] * DEG * 0.5;
  const sx = Math.sin(hx), cx = Math.cos(hx);
  const sy = Math.sin(hy), cy = Math.cos(hy);
  const sz = Math.sin(hz), cz = Math.cos(hz);
  const qx = cy * sx * cz + sy * cx * sz;
  const qy = sy * cx * cz - cy * sx * sz;
  const qz = cy * cx * sz - sy * sx * cz;
  const qw = cy * cx * cz + sy * sx * sz;
  const x2 = qx + qx, y2 = qy + qy, z2 = qz + qz;
  const xx = qx * x2, xy = qx * y2, xz = qx * z2;
  const yy = qy * y2, yz = qy * z2, zz = qz * z2;
  const wx = qw * x2, wy = qw * y2, wz = qw * z2;
  return [
    (1 - (yy + zz)) * scale[0], (xy + wz) * scale[0], (xz - wy) * scale[0], 0,
    (xy - wz) * scale[1], (1 - (xx + zz)) * scale[1], (yz + wx) * scale[1], 0,
    (xz + wy) * scale[2], (yz - wx) * scale[2], (1 - (xx + yy)) * scale[2], 0,
    pos[0], pos[1], pos[2], 1,
  ];
};
const ressort = (k) => (k <= 0 ? 0 : k >= 1 ? 1 : 1 - Math.exp(-6.5 * k) * Math.cos(k * 9.5));
const elan = (nom, k) => (nom === 'droit' ? k : nom === 'rebond' ? ressort(k) : nom === 'lance' ? k * k * k : k * k * (3 - 2 * k));
const entre = (temps, t) => {
  let i = 0;
  for (let idx = 0; idx < temps.length; idx++) if (temps[idx] <= t) i = idx;
  if (i + 1 < temps.length && t > temps[i]) {
    return [i, clamp((t - temps[i]) / Math.max(1e-4, temps[i + 1] - temps[i]), 0, 1)];
  }
  return [i, 0];
};
const virtualTime = (scene, t) => {
  if (Array.isArray(scene.temps) && scene.temps.length > 0) {
    const pts = scene.temps;
    if (t <= pts[0][0]) return pts[0][1];
    const last = pts[pts.length - 1];
    if (t >= last[0]) return last[1];
    for (let i = 0; i < pts.length - 1; i++) {
      const [r0, v0] = pts[i];
      const [r1, v1] = pts[i + 1];
      if (t >= r0 && t <= r1) return v0 + (v1 - v0) * ((t - r0) / Math.max(1e-6, r1 - r0));
    }
  }
  if (typeof scene.vitesse === 'number' && Number.isFinite(scene.vitesse)) return t * scene.vitesse;
  return t;
};
const cadreDe = (scene) => {
  const objets = Array.isArray(scene.objets) ? scene.objets : [];
  const v = scene.vue || {};
  let bas = [Infinity, Infinity, Infinity];
  let haut = [-Infinity, -Infinity, -Infinity];
  if (!v.position || !v.regard) {
    for (const o of objets) {
      const p = toVec3(o.position);
      const sz = typeof o.taille === 'number' ? [o.taille * 0.7, o.taille, o.taille * 0.7] : toVec3(o.taille, [1, 1, 1]);
      bas = [Math.min(bas[0], p[0] - sz[0] / 2), Math.min(bas[1], p[1]), Math.min(bas[2], p[2] - sz[2] / 2)];
      haut = [Math.max(haut[0], p[0] + sz[0] / 2), Math.max(haut[1], p[1] + sz[1]), Math.max(haut[2], p[2] + sz[2] / 2)];
    }
    if (!objets.length) { bas = [-2, 0, -2]; haut = [2, 2, 2]; }
  }
  const foc = typeof v.focale === 'number' ? v.focale : 1.6;
  const ta = v.regard ? toVec3(v.regard) : v3Scale(v3Add(bas, haut), 0.5);
  const ro = v.position ? toVec3(v.position) : (() => {
    const c = v3Sub(haut, bas);
    const dir = v3Norm([-0.34, 0.2, 0.92]);
    const dist = Math.max(1, 1.22 * foc * Math.max(c[1] * 1.1, (c[0] + c[2] * 0.5) / 1.78) + c[2] * 0.5);
    return v3Add(ta, v3Scale(dir, dist));
  })();
  return { ro, ta, foc, roll: 0 };
};
const oeilAt = (scene, t, duree) => {
  const vt = virtualTime(scene, t);
  const d = Math.max(0.1, duree || 5);
  const souffle = Math.sin(vt * 0.4) * 0.004;
  let eye = cadreDe(scene);
  if (Array.isArray(scene.trajet) && scene.trajet.length > 0) {
    const cles = scene.trajet;
    const temps = cles.map((c, i) => (typeof c.a === 'number' ? c.a : (i / Math.max(1, cles.length - 1)) * d));
    let [i, k] = entre(temps, vt);
    const j = Math.min(i + 1, cles.length - 1);
    if (cles.length <= 2) k = k * k * (3 - 2 * k);
    const courbe = (pick) => {
      const a = pick(cles[i]);
      const b = pick(cles[j]);
      const avant = pick(cles[Math.max(0, i - 1)]);
      const apres = pick(cles[Math.min(j + 1, cles.length - 1)]);
      const ma = i === 0 || v3Eq(avant, a) || v3Eq(a, b) ? [0, 0, 0] : v3Scale(v3Sub(b, avant), 0.5);
      const mb = j + 1 >= cles.length || v3Eq(apres, b) || v3Eq(a, b) ? [0, 0, 0] : v3Scale(v3Sub(apres, a), 0.5);
      const k2 = k * k, k3 = k2 * k;
      return [
        a[0] * (2 * k3 - 3 * k2 + 1) + ma[0] * (k3 - 2 * k2 + k) + b[0] * (3 * k2 - 2 * k3) + mb[0] * (k3 - k2),
        a[1] * (2 * k3 - 3 * k2 + 1) + ma[1] * (k3 - 2 * k2 + k) + b[1] * (3 * k2 - 2 * k3) + mb[1] * (k3 - k2),
        a[2] * (2 * k3 - 3 * k2 + 1) + ma[2] * (k3 - 2 * k2 + k) + b[2] * (3 * k2 - 2 * k3) + mb[2] * (k3 - k2),
      ];
    };
    const focOf = (c) => (typeof c.focale === 'number' ? c.focale : eye.foc);
    eye = {
      ro: courbe((c) => toVec3(c.position, eye.ro)),
      ta: courbe((c) => toVec3(c.regard, eye.ta)),
      foc: focOf(cles[i]) + (focOf(cles[j]) - focOf(cles[i])) * k,
      roll: souffle,
    };
  } else {
    const x = clamp(vt / d, 0, 1);
    const k = x * 0.7 + x * x * (3 - 2 * x) * 0.3;
    const f = typeof scene.force === 'number' ? scene.force : 1;
    const dv = v3Sub(eye.ro, eye.ta);
    const loin = v3Len(dv);
    let zoom = scene.cadre === 'moyen' ? 0.72 : scene.cadre === 'proche' ? 0.5 : 1;
    let angle = 0, haut = 0, cote = 0;
    switch (scene.camera || 'avance') {
      case 'recule': zoom *= 1 - 0.3 * f * (1 - k); break;
      case 'tourne': angle = (k - 0.5) * 0.85 * f; break;
      case 'orbite': angle = (k - 0.5) * Math.PI * 2 * f; break;
      case 'monte': haut = k * loin * 0.3 * f; zoom *= 1 - 0.08 * k; break;
      case 'longe': cote = (k - 0.5) * loin * 0.42 * f; break;
      case 'fixe': break;
      default: zoom *= 1 - 0.3 * f * k;
    }
    const s = Math.sin(angle), c = Math.cos(angle);
    const n = Math.max(1e-3, Math.hypot(dv[0], dv[2]));
    const de = [(dv[2] / n) * cote, 0, (-dv[0] / n) * cote];
    const ro = v3Add(v3Add(eye.ta, [(dv[0] * c - dv[2] * s) * zoom, dv[1] * zoom + haut, (dv[0] * s + dv[2] * c) * zoom]), de);
    const ta = v3Add(v3Add(eye.ta, v3Scale(de, 0.8)), [0, haut * 0.12, 0]);
    eye = { ro, ta, foc: eye.foc, roll: souffle };
  }
  if (Array.isArray(scene.secousses)) {
    for (const s of scene.secousses) {
      const a = typeof s.a === 'number' ? s.a : 0;
      const sd = Math.max(0.01, typeof s.duree === 'number' ? s.duree : 0.35);
      const dt = t - a;
      if (dt >= 0 && dt < sd) {
        const amp = (typeof s.force === 'number' ? s.force : 0.2) * Math.pow(1 - dt / sd, 2);
        const off = [Math.sin(dt * 47.3) * amp, Math.cos(dt * 53.7) * amp * 0.7, Math.sin(dt * 37.1) * amp * 0.25];
        eye.ro = v3Add(eye.ro, off);
        eye.ta = v3Add(eye.ta, v3Scale(off, 0.35));
      }
    }
  }
  return eye;
};
const objectMatrixAt = (objets, obj, vt, seen) => {
  if (vt < (obj.de ?? -1) || vt > (obj.a ?? Infinity)) return null;
  let parentMat = mat4Id();
  if (obj.suit) {
    if (seen.has(obj.suit)) return null;
    const parent = objets.find((o) => o.nom === obj.suit);
    if (!parent) return null;
    const nextSeen = new Set(seen);
    nextSeen.add(obj.suit);
    parentMat = objectMatrixAt(objets, parent, vt, nextSeen);
    if (!parentMat) return null;
  }
  const base = toVec3(obj.position);
  let dep = [0, 0, 0];
  let tour = trois(obj.tourne);
  let gros = [1, 1, 1];
  if (Array.isArray(obj.cles) && obj.cles.length > 0) {
    const temps = obj.cles.map((c) => (typeof c.a === 'number' ? c.a : 0));
    const [i, rawK] = entre(temps, vt);
    const j = Math.min(i + 1, obj.cles.length - 1);
    const k = elan(obj.cles[j].elan, rawK);
    const pOf = (c) => (c.position ? v3Sub(toVec3(c.position), base) : [0, 0, 0]);
    const rOf = (c) => (c.tourne !== undefined ? trois(c.tourne) : trois(obj.tourne));
    const gOf = (c) => (typeof c.taille === 'number' ? [c.taille, c.taille, c.taille] : Array.isArray(c.taille) ? toVec3(c.taille, [1, 1, 1]) : [1, 1, 1]);
    dep = v3Lerp(pOf(obj.cles[i]), pOf(obj.cles[j]), k);
    tour = v3Lerp(rOf(obj.cles[i]), rOf(obj.cles[j]), k);
    gros = v3Lerp(gOf(obj.cles[i]), gOf(obj.cles[j]), k);
  }
  tour = [tour[0], tour[1] + (typeof obj.toupie === 'number' ? obj.toupie : 0) * vt, tour[2]];
  let pos = v3Add(base, dep);
  if (Array.isArray(obj.marche) && obj.marche.length >= 2) {
    pos = [pos[0] + obj.marche[0] * vt, pos[1] + Math.abs(Math.sin(vt * 2.6)) * 0.03, pos[2] + obj.marche[1] * vt];
  }
  if (typeof obj.flotte === 'number') pos = [pos[0], pos[1] + obj.flotte * Math.sin(vt * 1.3), pos[2]];
  if (typeof obj.apparait === 'number') {
    const s = ressort(clamp((vt - obj.apparait) / 0.8, 0, 1));
    gros = v3Scale(gros, s);
  }
  return mat4Mul(parentMat, mat4FromSRT(gros, tour, pos));
};
export function create3dBridge(scene, t, duree, stageW, stageH) {
  const width = stageW || window.MDE?.width || window.innerWidth || 1920;
  const height = stageH || window.MDE?.height || window.innerHeight || 1080;
  const eye = oeilAt(scene, t, duree);
  const rapport = width / Math.max(1, height);
  const ouvert = 2 * Math.atan((0.5 / eye.foc) * (rapport < 1 ? Math.min(1 / rapport, 1.5) : 1));
  const view = mat4Mul(mat4RotZ(eye.roll), mat4LookAtRH(eye.ro, eye.ta, [0, 1, 0]));
  const vp = mat4Mul(mat4PerspectiveRH(ouvert, rapport, PROCHE_3D, FAR_3D), view);
  const project = (pt) => {
    const p = toVec3(pt);
    const clip = mat4MulV(vp, [p[0], p[1], p[2], 1]);
    const w = clip[3];
    if (w <= 1e-5) return { x: 0.5, y: 0.5, px: width * 0.5, py: height * 0.5, depth: w, visible: false };
    const ndcX = clip[0] / w;
    const ndcY = clip[1] / w;
    const ndcZ = clip[2] / w;
    const x = (ndcX + 1) * 0.5;
    const y = (1 - ndcY) * 0.5;
    const visible = w > PROCHE_3D && ndcZ >= 0 && ndcZ <= 1 && x >= 0 && x <= 1 && y >= 0 && y <= 1;
    return { x, y, px: x * width, py: y * height, depth: w, visible };
  };
  const anchors = {};
  const objets = Array.isArray(scene.objets) ? scene.objets : [];
  const vt = virtualTime(scene, t);
  for (const obj of objets) {
    if (!obj || typeof obj.nom !== 'string' || !obj.nom) continue;
    const m = objectMatrixAt(objets, obj, vt, new Set());
    if (!m) continue;
    const position = [m[12], m[13], m[14]];
    anchors[obj.nom] = { position, screen: project(position) };
  }
  return { project, anchors, eye };
}

/** One component with its settings. It receives `t`, `time`, `duration`, `film`, and `beat` (when `direction.bpm` is given), plus legacy `duree` and `temps` aliases. */
export function Part({ of, props, place, marge = 110, style, de = 0, a = Infinity }) {
  const t = useContext(Time);
  const scene3dRef = useContext(Scene3dRef);
  if (t < de || t >= a) return null;
  const film = (window.MDE.startSec ?? 0) + t;
  const beat = window.MDE.bpm ? (film * window.MDE.bpm) / 60 : undefined;
  const baseProps = {
    duration: window.MDE.durationSec,
    beat,
    time: t,
    duree: window.MDE.durationSec,
    temps: beat,
    film,
    ...props,
    t,
  };
  const is3dLayer = of === Scene3d || of === SceneHdr;
  if (is3dLayer && scene3dRef) scene3dRef.current = of === SceneHdr ? { lieu: 'vide', ...props } : props;
  const active3d = scene3dRef ? scene3dRef.current : window.__scene3d;
  const finalProps = !is3dLayer && active3d
    ? (() => {
        const { project, anchors } = create3dBridge(active3d, t, window.MDE.durationSec);
        return { ...baseProps, project, anchors };
      })()
    : baseProps;
  const drawn = createElement(of, finalProps);
  if (!place) return style ? <div style={{ position: 'absolute', inset: 0, ...style }}>{drawn}</div> : drawn;
  const words = place.split('-');
  const pick = (...names) => side[words.find((w) => names.includes(w))] ?? 'center';
  return (
    <div style={{ position: 'absolute', inset: 0, display: 'flex', padding: marge, justifyContent: pick('gauche', 'droite'), alignItems: pick('haut', 'bas'), textAlign: words.includes('droite') ? 'right' : words.includes('gauche') ? 'left' : 'center' }}>
      <div style={{ position: 'relative', ...style }}>{drawn}</div>
    </div>
  );
}

export const Scene = ({ t, children }) => {
  const ref = { current: null };
  return (
    <Scene3dRef.Provider value={ref}>
      <Time.Provider value={t}>
        <div style={{ position: 'absolute', inset: 0, overflow: 'hidden' }}>{children}</div>
      </Time.Provider>
    </Scene3dRef.Provider>
  );
};

const closer = (t, duree, zoom) => `scale(${1 + zoom * (duree ? t / duree : 0)})`;

export function Image({ t, duree, src, centre = '50% 50%', zoom = 0 }) {
  return <img src={src} alt="" style={{ ...fill, objectFit: 'cover', objectPosition: centre, transformOrigin: centre, transform: closer(t, duree, zoom) }} />;
}

export function Video({ t, duree, src, debut = 0, centre = '50% 50%', zoom = 0 }) {
  const canvas = useRef(null);
  useLayoutEffect(() => { window.MDE.play(canvas.current, src, debut + t); });
  return <canvas ref={canvas} style={{ ...fill, objectFit: 'cover', objectPosition: centre, transformOrigin: centre, transform: closer(t, duree, zoom) }} />;
}

/** Drawn by the 3D engine, under the page: the page only says what to draw. The engine refuses a word it does not know: what every component receives stays here. */
export function Scene3d({ t, time, duree, duration, film, temps, beat, ...scene }) {
  window.__scene3d = scene;
  return null;
}

/** The same engine, from the dark. */
export function SceneHdr(props) {
  return Scene3d({ lieu: 'vide', ...props });
}

export function Fond({ couleur, vers, angle = 180 }) {
  return <div style={{ ...fill, background: vers ? `linear-gradient(${angle}deg, ${couleur}, ${vers})` : couleur }} />;
}
