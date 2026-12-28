// La musique, calculée : 120 battements par minute, chaque coup à l'instant où l'image frappe.
import fs from 'node:fs'; const F = 48000, N = F * 10, G = new Float32Array(N), D = new Float32Array(N), TAU = Math.PI * 2; let g = 7; const bruit = () => { g = (g * 1664525 + 1013904223) >>> 0; return g / 2147483648 - 1; };
const pose = (t, d, f, cote = 0) => { const a = Math.max(0, Math.round(t * F)); for (let i = 0; i < d * F && a + i < N; i++) { const v = f(i / F, i / F / d); G[a + i] += v * (1 - Math.max(0, cote)); D[a + i] += v * (1 + Math.min(0, cote)); } };
const kick = (t, v = .9) => pose(t, .34, (s) => v * Math.sin(TAU * (46 * s + 7.5 * (1 - Math.exp(-s * 34)))) * Math.exp(-s * 9) + v * .25 * bruit() * Math.exp(-s * 320));
const bois = (t, hz, v = .35, c = 0) => pose(t, .22, (s) => v * (Math.sin(TAU * hz * s) + .5 * Math.sin(TAU * hz * 2.76 * s) * Math.exp(-s * 30)) * Math.exp(-s * 22) + v * .5 * bruit() * Math.exp(-s * 160), c);
const claque = (t, v = .3) => pose(t, .22, (s) => { return v * bruit() * (Math.exp(-s * 26) + .6 * Math.exp(-(((s - .012) * 160) ** 2))); });
const cymbale = (t, v = .07) => { let p = 0; pose(t, .06, (s) => { const b = bruit(), y = b - p; p = b; return v * y * Math.exp(-s * 70); }, .25); };
const souffle = (t, d, v, de, a) => { let l = 0, b = 0; pose(t, d, (s, k) => { const c = Math.min(.7, TAU * (de * (a / de) ** k) / F); b += c * l; l += c * (bruit() - l * .7 - b); return v * l * Math.abs(Math.sin(Math.PI * k ** 1.6)) ** 1.3; }); };
const note = (m) => 440 * 2 ** ((m - 69) / 12);
const corde = (t, d, m, v, c = 0) => { const f = note(m); let l = 0; pose(t, d, (s, k) => { let x = 0; for (const q of [.994, 1, 1.007]) x += ((f * q * s) % 1) * 2 - 1; const co = .05 + .22 * Math.exp(-s * 5); l += co * (x / 3 - l); return v * l * Math.min(1, s * 90) * (1 - k) ** .7; }, c); };
const basse = (t, d, m, v = .34) => { const f = note(m); let l = 0; pose(t, d, (s, k) => { const x = ((f * s) % 1) * 2 - 1; l += (.03 + .09 * Math.exp(-s * 14)) * (x - l); return v * (l * 1.5 + .5 * Math.sin(TAU * f * s)) * Math.min(1, s * 200) * Math.min(1, (1 - k) * 8); }); };
// 1. WEIGHT
[.06, .25, .5, .75, 1, 1.25].forEach((t, i) => { kick(t, .62 + (i === 0) * .3); bois(t, 150 + i * 26, .4, (i - 2.5) * .16); }); kick(1.5, 1); claque(1.5, .4); souffle(1.5, .5, .5, 300, 5000);
// 2. TIMING
[2.5, 3, 3.5].forEach((t) => { kick(t, 1); claque(t, .16); souffle(t, .45, .22, 1800, 300); }); for (let i = 0; i < 12; i++) bois(2.5 + i * .125, note([57, 64, 69, 72, 76, 69, 64, 72, 57, 64, 76, 81][i]), .13, i % 2 ? .4 : -.4);
for (let t = 2; t < 4; t += .125) cymbale(t, t % .25 ? .05 : .09); for (let i = 0; i < 8; i++) basse(2 + i * .25, .2, [33, 33, 45, 33, 36, 36, 48, 43][i]); souffle(3.45, .6, .5, 300, 6000);
// 3. FLOW
kick(4.03, 1); claque(4.03, .3); souffle(4.03, 1.3, .55, 5000, 300); [57, 60, 64, 71].forEach((m, i) => corde(4.03, 2, m, .15, (i - 1.5) * .4)); basse(4.03, 1.9, 33, .3); for (let i = 0; i < 9; i++) bois(5.08 + i * .05, note(76 + [0, 3, 5, 7, 10, 12, 15, 17, 19][i]), .06, (i % 3 - 1) * .5); souffle(5.4, .62, .6, 400, 8000);
// 4. DEPTH
for (let i = 0; i < 4; i++) kick(6 + i * .5, .95); claque(6.5, .28); claque(7.5, .28); for (let t = 6; t < 7.9; t += .125) cymbale(t, .08); for (let i = 0; i < 8; i++) basse(6 + i * .25, .21, [33, 45, 33, 40, 36, 48, 43, 45][i], .38);
[[6, 57, 60, 64], [7, 60, 64, 67]].forEach(([t, ...m]) => m.forEach((x, i) => { corde(t, .3, x + 12, .16, i * .4 - .4); corde(t + .375, .3, x + 12, .14, i * .4 - .4); corde(t + .75, .22, x + 12, .13, i * .4 - .4); })); souffle(7.35, .62, .5, 400, 9000);
// 5. Le silence, puis le nom.
pose(8.05, .42, (s, k) => .05 * Math.sin(TAU * (1500 - 900 * k) * s) * k); kick(8.5, 1.1); claque(8.5, .4); bois(8.5, 120, .5); [45, 57, 61, 64, 69, 76].forEach((m, i) => corde(8.5, 1.5, m, .17, (i - 2.5) * .25)); basse(8.5, 1.4, 33, .34); for (let i = 0; i < 6; i++) bois(8.56 + i * .035, 330 + i * 45, .14, .5 - i * .2); for (let i = 0; i < 14; i++) bois(8.92 + i * .012, 900 + i * 40, .035, i / 7 - 1); bois(8.8, 260, .2); bois(8.96, 300, .1);
let max = 0; for (let i = 0; i < N; i++) { const f = Math.min(1, (N - i) / (F * .12)); G[i] = Math.tanh(G[i] * 1.15) * f; D[i] = Math.tanh(D[i] * 1.15) * f; max = Math.max(max, Math.abs(G[i]), Math.abs(D[i])); }
const o = Buffer.alloc(44 + N * 4); o.write('RIFF'); o.writeUInt32LE(36 + N * 4, 4); o.write('WAVEfmt ', 8); o.writeUInt32LE(16, 16); o.writeUInt16LE(1, 20); o.writeUInt16LE(2, 22); o.writeUInt32LE(F, 24); o.writeUInt32LE(F * 4, 28); o.writeUInt16LE(4, 32); o.writeUInt16LE(16, 34); o.write('data', 36); o.writeUInt32LE(N * 4, 40);
for (let i = 0; i < N; i++) { o.writeInt16LE(G[i] / max * 21500 | 0, 44 + i * 4); o.writeInt16LE(D[i] / max * 21500 | 0, 46 + i * 4); } if (!(max > 0)) throw new Error("son cassé"); fs.writeFileSync(import.meta.dirname + '/musique.wav', o);
