// Le showreel : 10 s, 120 battements par minute, cinq plans de 2 s. Les mouvements sont calculés ici une fois, et lus par les deux moteurs.
import fs from 'node:fs'; const ICI = import.meta.dirname, L = JSON.parse(fs.readFileSync(ICI + '/lettres/mesures.json'));
const ORANGE = '#ff4d12', CREME = '#f4eee2', ENCRE = '#14161c', BLEU = '#1c37e8', TAU = Math.PI * 2;
const r4 = (x) => +x.toFixed(4), b01 = (x) => Math.min(1, Math.max(0, x)), S = (a, b, x) => { const k = b01((x - a) / (b - a)); return k * k * (3 - 2 * k); };
const mix = (a, b, k) => a + (b - a) * k, sort = (k) => 1 - (1 - b01(k)) ** 4, depasse = (k) => { k = b01(k) - 1; return 1 + 2.4 * k ** 3 + 1.4 * k * k; };
const HZ = 60, DUREE = 2;
/** Un objet qui suit une fonction du temps : une clé par soixantième, sans celles qui ne disent rien. */
function suit(f) {
  const k = []; for (let i = 0; i <= DUREE * HZ; i++) { const a = i / HZ, o = f(a); k.push({ a: r4(a), position: o.p.map(r4), ...(o.r ? { tourne: o.r.map(r4) } : {}), taille: r4(o.e ?? 1), elan: 'droit' }); }
  const id = (x) => JSON.stringify([x.position, x.tourne, x.taille]);
  return k.filter((x, i) => i === 0 || i === k.length - 1 || id(x) !== id(k[i - 1]) || id(x) !== id(k[i + 1]));
}
const camera = (f) => { const k = []; for (let i = 0; i <= DUREE * 30; i++) { const a = i / 30, o = f(a); k.push({ a: r4(a), position: o.p.map(r4), regard: o.r.map(r4), focale: r4(o.f ?? 1.5) }); } return k; };
/** Où va chaque lettre d'un mot centré. */
function mot(texte, cap, serre = 0) {
  let x = 0; const l = [...texte].map((c) => { if (c === ' ') { x += .32; return null; } const m = L[c], o = { c, x: x + m.gauche + m.large / 2, y: m.bas * cap, h: m.haut * cap }; x += m.avance + serre; return o; });
  return Object.assign(l.filter(Boolean).map((o) => ({ ...o, x: (o.x - x / 2) * cap })), { large: x * cap });
}
const lettre = (o, matiere, f, plus) => { const cles = suit(f); return { ...plus, fichier: `../lettres/${o.c}.glb`, taille: r4(o.h), position: cles[0].position, pose: false, matiere, cles }; };
// Le moteur pose une sphère sur son point le plus bas : on lui donne donc le centre moins le rayon.
const balle = (r, matiere, f, plus) => { const cles = suit((t) => { const { p: [x, y, z] } = f(t); return { p: [x, y - r, z] }; }); return { forme: 'sphere', taille: 2 * r, position: cles[0].position, pose: false, matiere, cles, ...plus }; };
const ombre = (t, d) => Math.exp(-t * d);
const plastique = (couleur) => ({ nom: 'plastique', couleur }), laque = (couleur) => ({ nom: 'laque', couleur });
const plans = [];

{ // 1. WEIGHT : six lettres tombent, une par croche ; la balle les fait sauter puis vient remplir l'image.
  const M = mot('WEIGHT', 1.5), coup = (i) => .06 + i * .25 - (i ? .06 : 0), TB = 1.5, R = .5, bx = M[2].x + .28, FIN = [-.55, 1.02, 7.5];
  const cam = (t) => { let y = 0; for (let i = 0; i < 7; i++) { const d = t - (i < 6 ? coup(i) : TB); if (d > 0) y += (i < 6 ? .04 : .09) * ombre(d, 14) * Math.sin(d * 62); } const k = S(0, 2, t); return { p: [mix(-1.9, FIN[0], k), mix(.75, FIN[1], k) + y, mix(8.9, FIN[2], k)], r: [mix(-.1, 0, k), 1.35 + y * .6, 0], f: 1.45 }; };
  plans.push({ nom: '1-weight', sol: 'studio', moment: 'jour', couleur: CREME, brume: .004, soleil: { cote: 38, hauteur: 42, force: .85 }, lumieres: [{ position: [-3, 4, 4], couleur: '#fff3e4', force: .7 }], reflets: 1, eclat: .12, flou_mouvement: .5, trajet: camera(cam),
    objets: [...M.map((o, i) => lettre(o, plastique(ENCRE), (t) => {
      const d = t - coup(i), s = i % 2 ? 1 : -1; if (d < 0) return { p: [o.x, o.y + 7 * (1 - b01((d + .3) / .3) ** 2), 0], r: [0, 0, s * 9 * b01(-d / .3)] };
      let y = .17 * Math.abs(Math.sin(d * 19)) * ombre(d, 9), rz = s * 5 * ombre(d, 7) * Math.cos(d * 24), rx = 0; const e = Math.abs(o.x - bx), h = (t - TB - e * .035) / .62;
      if (h > 0) { y += 4 * (1.25 - e * .16) * h * (1 - h); rz -= Math.sign(o.x - bx) * 26 * h; rx = -22 * h; } return { p: [o.x, o.y + y, 0], r: [rx, 0, rz] };
    }, i ? { de: r4(coup(i) - .3) } : {})), balle(R, laque(ORANGE), (t) => {
      const y0 = 1.5 + R; if (t < TB) return { p: [bx, y0 + 7 * (1 - b01((t - TB + .32) / .32) ** 2), 0] };
      const u = b01((t - TB) / .42), c = cam(t).p, k = u * u * .35 + u * .65; return { p: [mix(bx, c[0], k), mix(y0, c[1], k) + 1.1 * 4 * u * (1 - u) * (1 - u * .5), mix(0, c[2] - .64, k)] };
    }, { de: 1.18 })] });
}
{ // 2. TIMING : la caméra sort de la balle ; à chaque rebond, une onde traverse un champ de pistons et soulève le mot.
  const V = 7.2, H0 = .9, R = .42, coups = [.5, 1, 1.5], onde = (d, t) => coups.reduce((s, c) => { const x = d - V * (t - c); return s + (t < c ? 0 : (.85 * Math.exp(-((x / .62) ** 2)) - .3 * Math.exp(-(((x + 1.05) / .7) ** 2))) / (1 + .22 * d) * S(0, .05, t - c)); }, 0);
  const yb = (t) => H0 + R + (t < .5 ? 3.1 * (1 - (S(.05, .5, t) * .25 + .75 * b01((t - .05) / .45) ** 2)) : t < 1.5 ? 4 * 2.3 * ((t % .5) / .5) * (1 - (t % .5) / .5) : 3.6 * (1 - (1 - b01((t - 1.5) / .5)) ** 2));
  const M = mot('TIMING', 1.35, .03), A = .66, objets = [];
  for (let q = -14; q <= 14; q++) for (let r = -14; r <= 14; r++) { const x = A * (q + r / 2), z = A * r * .866, d = Math.hypot(x, z); if (d > 7.4) continue; objets.push({ forme: 'cylindre', taille: [.57, 1.9, .57], position: [r4(x), -1, r4(z)], pose: false, matiere: plastique(BLEU), cles: suit((t) => ({ p: [x, H0 - 1.9 + onde(d, t), z] })).filter((k, i, l) => i % 2 === 0 || i === l.length - 1) }); }
  objets.push(...M.map((o) => lettre(o, plastique(CREME), (t) => { const d = Math.hypot(o.x, 2.35), h = onde(d, t), p = onde(d, t - .03); return { p: [o.x, H0 + o.y + Math.max(h, p, 0) * 1.5, 2.35], r: [(h - p) * -60, 0, (h - p) * -70 * Math.sign(o.x)] }; })));
  objets.push(balle(R, laque(ORANGE), (t) => ({ p: [0, yb(t), 0] })));
  const cam = (t) => { const a = mix(-.62, .5, S(.1, 1.6, t)), d = mix(9.6, 8.6, S(.4, 1.5, t)), k = S(0, .55, t) ** .75, z = S(1.45, 1.88, t) ** 1.3, B = [0, yb(t), 0], loin = [Math.sin(a) * d, mix(5.6, 4.4, S(.4, 1.6, t)), Math.cos(a) * d];
    const pres = [0, yb(t), .56], fin = [0, yb(t), 3]; const p = loin.map((x, i) => mix(mix(pres[i], x, k), fin[i], z)), r = [0, 1.15, .7].map((x, i) => mix(mix(B[i], x, k), B[i], z)); return { p, r, f: mix(1.45, 1.6, z) }; };
  plans.push({ nom: '2-timing', sol: 'studio', moment: 'jour', couleur: '#2b46f0', brume: .004, soleil: { cote: -42, hauteur: 46, force: .9 }, lumieres: [{ position: [-3, 6, 4], couleur: '#fff3e4', force: .8 }], reflets: 1, eclat: .12, flou_mouvement: .5, trajet: camera(cam), objets });
}
{ // 3. FLOW : la balle éclate en 240 000 grains, qui tournent et écrivent le mot.
  const cam = (t) => { const k = sort(t / .7), z = S(1.55, 2, t) ** 2, a = mix(-.5, .22, S(.1, 1.6, t)) * k, d = mix(mix(3, 5.4, k), .9, z); return { p: [Math.sin(a) * d, .5 * k * (1 - z), Math.cos(a) * d], r: [0, 0, 0], f: 1.6 }; };
  const code = fs.readFileSync(ICI + '/grains.wgsl', 'utf8');
  plans.push({ nom: '3-flow', lieu: 'vide', fond: ['#0a0c12', '#020305', '#12151d'], eclat: .9, flou_mouvement: .5, trajet: camera(cam),
    objets: [balle(.42, { nom: 'lampe', couleur: ORANGE }, () => ({ p: [0, 0, 0] }), { a: .06, lueur: 1.1 })],
    nuees: [{ genre: 'points', forme: ['code', 'image'], code, image: '../lettres/flow.png', nombre: 240000, taille: .0065, couleur: ['#ff2f05', '#ff8a2a'], eclat: 1.25, grandeur: 1, de: .03, cles: [{ a: .5, forme: 'code', grandeur: 1, eclat: 1.25 }, { a: 1.12, forme: 'image', grandeur: 1.15, eclat: 2.1 }, { a: 1.55, desordre: 0, eclat: 2.1 }, { a: 2, desordre: 1.5, eclat: 2.4, elan: 'lance' }] },
      { genre: 'points', forme: 'nuage', nombre: 1600, taille: .011, grandeur: 3.4, souffle: .05, couleur: ['#4a63ff', '#ffffff'], eclat: .5 }] });
}
{ // 4. DEPTH : un tube laqué s'enroule autour des lettres, devant puis derrière.
  const M = mot('DEPTH', 1.6, .1), Y0 = .75, demi = M.large / 2 + .3, tete = (t) => S(-.25, 1.75, t);
  const P = (u) => { const w = TAU * (5 * u + .1); return [mix(-demi, demi, u), Y0 + .78 + 1.12 * Math.cos(w), .72 * Math.sin(w)]; };
  const cam = (t) => { const k = S(-.3, 2.3, t), a = mix(-.86, .52, k), d = mix(8.6, 6.9, S(0, 2, t)); return { p: [Math.sin(a) * d, mix(2.9, 1.0, k), Math.cos(a) * d], r: [mix(-.5, .25, k), 1.5, 0], f: 1.35 }; };
  const code = fs.readFileSync(ICI + '/tube.wgsl', 'utf8').replaceAll('DEMI', demi.toFixed(4)).replaceAll('Y0', (Y0 + .78).toFixed(4));
  plans.push({ nom: '4-depth', lieu: 'vide', sol: 'poli', fond: ['#10131c', '#05060a', '#1b2030'], reflets: 1, eclat: .4, flou_mouvement: .5, soleil: { cote: -30, hauteur: 48, couleur: '#ffffff', force: .3 }, lumieres: [{ position: [-4, 4.5, 4], couleur: '#fff0dc', force: .75 }, { position: [5, 5, -4], couleur: '#4a63ff', force: 1.5 }], trajet: camera(cam),
    objets: [...M.map((o, i) => lettre(o, plastique(CREME), (t) => { const k = depasse((t - .02 - i * .13) / .55); return { p: [o.x, Y0 + o.y + .05 * Math.sin(t * 2.4 + i), 0], r: [0, mix(-115, 0, k), 0], e: mix(.72, 1, k) }; })), balle(.24, laque(ORANGE), (t) => ({ p: P(tete(t)) }))],
    nuees: [{ genre: 'voile', code, nombre: 24, fil: 420, couleur: [ORANGE, ORANGE], opaque: 1, brillance: .8, eclat: 1, taille: .01 }] });
}
{ // 5. Le silence, puis le nom. La balle devient le point final.
  const M = mot('CLAUDE', 1.5), R = .2, bx = M.large / 2 + .3, dx = -.25, T = .5, N = mot('MOTION DESIGNER', .4, .07);
  const yb = (t) => R + (t < T ? 5.2 * (1 - (.3 * b01(t / T) + .7 * b01(t / T) ** 2)) : t < .8 ? .55 * 4 * ((t - T) / .3) * (1 - (t - T) / .3) : t < .96 ? .12 * 4 * ((t - .8) / .16) * (1 - (t - .8) / .16) : 0);
  const cam = (t) => { const d = t - T, y = d > 0 ? .1 * ombre(d, 13) * Math.sin(d * 58) : 0, k = sort((t - T) / 1.4); return { p: [mix(.9, 0, k), 2.35 + y, mix(9.2, 8.1, k)], r: [0, .42 + y * .6, 0], f: 1.45 }; };
  plans.push({ nom: '5-claude', sol: 'studio', moment: 'jour', couleur: CREME, brume: .004, soleil: { cote: 38, hauteur: 42, force: .85 }, lumieres: [{ position: [-3, 4, 4], couleur: '#fff3e4', force: .7 }], reflets: 1, eclat: .12, flou_mouvement: .5, trajet: camera(cam),
    objets: [...M.map((o, i) => lettre(o, plastique(ENCRE), (t) => { const j = 5 - i, k = (t - T - j * .035) / .42, p = depasse(k), a = b01(k); return { p: [mix(bx, o.x, p) + dx, k <= 0 ? -3 : o.y + 1.1 * 4 * a * (1 - a) * (1 - a), 0], r: [0, 0, -170 * (1 - sort(k))], e: mix(.15, 1, sort(k)) }; })),
      ...N.map((o, i) => lettre(o, plastique(i < 6 ? ORANGE : ENCRE), (t) => { const k = (t - .86 - i * .012) / .34, p = depasse(k); return { p: [o.x, k <= 0 ? -1 : o.y - .6 * (1 - p), 2.15], r: [-80 * (1 - sort(k)), 0, 0] }; })),
      balle(R, laque(ORANGE), (t) => ({ p: [bx + dx, yb(t), 0] }))] });
}
for (const { nom, ...p } of plans) fs.writeFileSync(`${ICI}/plans/${nom}.json`, JSON.stringify(p));
console.log(plans.map((p) => `${p.nom} ${p.objets.length} objets ${(JSON.stringify(p).length / 1024) | 0} Ko`).join('\n'));
