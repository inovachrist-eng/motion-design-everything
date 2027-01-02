/**
 * Small solid objects made of boxes, cylinders and balls, projected here and drawn as SVG faces.
 * They turn slowly, and they are built piece by piece. Everything depends on the angle and the progress given.
 */
type P3 = [number, number, number];
type Solid = { c: string; /** Lines drawn on the faces: columns, rows. */ g?: [number, number] } & (
  | { k: 'box'; at: P3; w: number; h: number; d: number }
  /** A roof: a box whose top is a ridge along z (or x). */
  | { k: 'roof'; at: P3; w: number; h: number; d: number }
  | { k: 'cyl'; at: P3; r: number; h: number; top?: number }
  | { k: 'ball'; at: P3; r: number }
);
const C = { red: '#C83E2B', cream: '#F2E6CF', stone: '#CDBFA8', gold: '#E3A93C', blue: '#35588A', dark: '#2A2F3D', green: '#4C8A70' };
const box = (x: number, y: number, z: number, w: number, h: number, d: number, c: string, g?: [number, number]): Solid => ({ k: 'box', at: [x, y, z], w, h, d, c, ...(g ? { g } : {}) });
const roof = (x: number, y: number, z: number, w: number, h: number, d: number, c: string): Solid => ({ k: 'roof', at: [x, y, z], w, h, d, c });
const cyl = (x: number, y: number, z: number, r: number, h: number, c: string, top?: number): Solid => ({ k: 'cyl', at: [x, y, z], r, h, c, ...(top !== undefined ? { top } : {}) });
const ball = (x: number, y: number, z: number, r: number, c: string): Solid => ({ k: 'ball', at: [x, y, z], r, c });
const range = (n: number) => Array.from({ length: n }, (_, i) => i);
const pawn = (x: number, z: number, s: number, c: string) => [cyl(x, 0, z, 17 * s, 7 * s, c), cyl(x, 7 * s, z, 14 * s, 46 * s, c, 7 * s), ball(x, 64 * s, z, 14 * s, c)];
const coins = (x: number, z: number, n: number) => range(n).map((i) => cyl(x + (i % 3) - 1, i * 9, z, 21, 7.5, C.gold));

/** Centred on x and z, standing on y = 0, about 170 units wide. Listed in the order they are built. */
const MODELS: Record<string, () => Solid[]> = {
  landmark: () => [box(0, 0, 0, 170, 9, 110, C.stone), box(0, 9, 0, 156, 9, 98, C.stone), box(0, 18, -10, 118, 62, 56, C.cream), ...range(5).map((i) => cyl(-60 + i * 30, 18, 36, 7.5, 62, C.cream)), box(0, 80, 0, 146, 13, 92, C.stone), roof(0, 93, 0, 150, 36, 94, C.red)],
  house: () => [box(0, 0, 0, 104, 66, 84, C.cream), box(-20, 0, 43, 22, 40, 2, C.dark), box(24, 24, 43, 26, 22, 2, C.blue, [2, 2]), box(36, 84, -18, 14, 44, 14, C.stone), roof(0, 66, 0, 122, 46, 98, C.red)],
  building: () => [box(-52, 0, -26, 40, 104, 40, C.blue, [4, 10]), box(46, 0, -30, 42, 84, 42, C.stone, [4, 8]), box(-2, 0, -6, 46, 142, 44, C.red, [4, 13]), box(-46, 0, 34, 42, 54, 38, C.cream, [4, 5]), box(48, 0, 32, 44, 38, 40, C.gold, [4, 3])],
  factory: () => [box(0, 0, 0, 150, 48, 92, C.cream, [7, 2]), ...range(3).map((i) => roof(-50 + i * 50, 48, 0, 48, 26, 92, C.red)), cyl(58, 48, -22, 10, 84, C.stone, 8), cyl(30, 48, -30, 8, 62, C.stone, 6.5)],
  coins: () => [...coins(-54, -8, 4), ...coins(-6, -22, 11), ...coins(46, -6, 7), ...coins(-22, 34, 2), ...coins(26, 36, 4)],
  banknote: () => range(7).map((i) => box((i % 2) * 5 - 2, i * 10, (i % 3) * 3, 132, 8, 74, i % 2 ? C.green : '#5E9C82')),
  users: () => [...pawn(-52, -22, 1, C.blue), ...pawn(52, -22, 1, C.dark), ...pawn(0, -34, 1.12, C.stone), ...pawn(-28, 26, 1.2, C.cream), ...pawn(30, 26, 1.28, C.red)],
  user: () => pawn(0, 0, 1.9, C.red),
  'trending-up': () => range(5).map((i) => box(-68 + i * 34, 0, 0, 28, 24 + i * i * 5 + i * 8, 44, i === 4 ? C.red : [C.stone, C.cream, C.gold, C.blue][i]!)),
  'trending-down': () => range(5).map((i) => box(-68 + i * 34, 0, 0, 28, 24 + (4 - i) ** 2 * 5 + (4 - i) * 8, 44, i === 4 ? C.red : [C.blue, C.gold, C.cream, C.stone][i]!)),
  mountain: () => range(6).flatMap((r) => range(r % 2 ? 4 : 5).map((i) => box((i - (r % 2 ? 1.5 : 2)) * 37, r * 21, 0, 35, 19, 34, (i * 3 + r) % 4 ? C.red : '#A93323'))),
  zap: () => [ball(-34, 62, 0, 50, C.red), ball(48, 48, 18, 34, C.blue), ball(24, 112, -20, 22, C.gold), ball(-72, 18, 26, 15, C.cream), ball(82, 100, 0, 11, C.red)],
  hourglass: () => [cyl(0, 0, 0, 50, 10, C.red), cyl(0, 10, 0, 36, 28, C.gold, 15), cyl(0, 38, 0, 15, 26, C.cream, 6), cyl(0, 64, 0, 6, 28, C.cream, 20), cyl(0, 92, 0, 20, 26, C.gold, 38), cyl(0, 118, 0, 50, 10, C.red), ...[-1, 1].map((s) => cyl(s * 42, 10, 0, 3.5, 108, C.dark))],
  scale: () => [cyl(0, 0, 0, 40, 9, C.dark), cyl(0, 9, 0, 6, 108, C.gold), box(0, 112, 0, 150, 7, 8, C.gold), ball(0, 124, 0, 9, C.red), ...[-1, 1].flatMap((s) => [box(s * 68, 58, 0, 2, 54, 2, C.dark), cyl(s * 68, 50, 0, 20, 8, s < 0 ? C.red : C.blue, 32)])],
  vote: () => [box(0, 0, 0, 104, 82, 78, C.blue), box(0, 82, 0, 112, 8, 86, C.dark), box(0, 90, 0, 56, 46, 3, C.cream)],
  newspaper: () => range(6).map((i) => box((i % 3) * 4 - 4, i * 12, (i % 2) * 5, 128, 10, 90, i === 5 ? C.cream : i % 2 ? C.stone : '#E2D6BE')),
};
const ALIAS: Record<string, string> = { 'hand-coins': 'coins', wallet: 'coins', 'piggy-bank': 'coins', receipt: 'banknote' };
export const hasModel = (icon: string): boolean => (ALIAS[icon] ?? icon) in MODELS;

const channel = (hex: string, i: number) => parseInt(hex.slice(1 + i * 2, 3 + i * 2), 16);
/** Towards white above 0, towards a deep blue-black below. */
export function shade(hex: string, k: number): string {
  const to = k > 0 ? [255, 250, 240] : [16, 14, 30];
  return `#${[0, 1, 2].map((i) => Math.round(channel(hex, i) + (to[i]! - channel(hex, i)) * Math.abs(k)).toString(16).padStart(2, '0')).join('')}`;
}

const SVG = 'http://www.w3.org/2000/svg';
let gradients = 0;

/** `update(angle, built)`: angle in radians, built(i) from 0 to 1 for the i-th piece. */
export function drawModel(icon: string, parent: Element, centre: [number, number], size: number): { count: number; update(angle: number, built: (i: number) => number): void } {
  const solids = MODELS[ALIAS[icon] ?? icon]!();
  const k = size / 215;
  const pitch = 0.42;
  const [cp, sp] = [Math.cos(pitch), Math.sin(pitch)];
  const ground = centre[1] + size * 0.33;
  const el = (tag: string, attrs: Record<string, string>, to: Element) => { const e = document.createElementNS(SVG, tag); for (const [a, v] of Object.entries(attrs)) e.setAttribute(a, v); to.append(e); return e; };
  const id = `g${gradients++}`;
  const defs = el('defs', {}, parent);
  const shadow = el('radialGradient', { id: `${id}s` }, defs);
  for (const [o, a] of [['0', '.4'], ['.55', '.17'], ['1', '0']]) el('stop', { offset: o!, 'stop-color': '#0A0C14', 'stop-opacity': a! }, shadow);
  const floor = el('ellipse', { cx: String(centre[0] + 14 * k), cy: String(ground + 6 * k), rx: String(108 * k), ry: String(44 * k), fill: `url(#${id}s)` }, parent);
  const tint = new Map<string, string>();
  const gradient = (c: string, round: boolean) => {
    const key = `${c}${round}`;
    if (!tint.has(key)) {
      const name = `${id}-${tint.size}`;
      const g = el(round ? 'radialGradient' : 'linearGradient', { id: name, ...(round ? { cx: '.35', cy: '.28', r: '.8' } : {}) }, defs);
      for (const [o, v] of round ? [['0', 0.45], ['.45', 0], ['1', -0.5]] as const : [['0', -0.12], ['.3', 0.22], ['1', -0.42]] as const) el('stop', { offset: String(o), 'stop-color': shade(c, v) }, g);
      tint.set(key, `url(#${name})`);
    }
    return tint.get(key)!;
  };
  const at = ([x, y, z]: P3, a: number): [number, number, number] => {
    const [xr, zr] = [x * Math.cos(a) + z * Math.sin(a), -x * Math.sin(a) + z * Math.cos(a)];
    const far = 1 + (zr * cp + y * sp) / 1500;
    return [centre[0] + xr * k * far, ground - (y * cp - zr * sp) * k * far, zr * cp + y * sp];
  };
  const middle = (s: Solid): P3 => [s.at[0], s.at[1] + (s.k === 'ball' ? 0 : s.h / 2), s.at[2]];
  // The swing is small: one order holds for the whole shot.
  const order = solids.map((_, i) => i).sort((i, j) => {
    const [a, b] = [solids[i]!, solids[j]!];
    const [ya, yb] = [a.at[1] + (a.k === 'ball' ? -a.r : a.h), b.at[1] + (b.k === 'ball' ? -b.r : b.h)];
    if (a.k !== 'ball' && b.at[1] >= ya - 0.5 && b.k !== 'ball') return -1;
    if (b.k !== 'ball' && a.at[1] >= yb - 0.5 && a.k !== 'ball') return 1;
    return at(middle(a), 0.5)[2] - at(middle(b), 0.5)[2];
  });
  // The rule above is not a total order: settle it by repeated insertion.
  const settled: number[] = [];
  for (const i of order) settled.push(i);
  const pieces = settled.map((i) => { const g = el('g', {}, parent); return { i, s: solids[i]!, g, paths: range(solids[i]!.k === 'ball' ? 1 : 7).map(() => el('path', {}, g)) }; });
  const pts = (list: [number, number, number][]) => `M${list.map((p) => `${p[0].toFixed(1)} ${p[1].toFixed(1)}`).join('L')}Z`;

  return { count: solids.length, update(angle, built) {
    floor.setAttribute('opacity', built(0).toFixed(3));
    for (const { i, s, g, paths } of pieces) {
      const p = built(i);
      g.setAttribute('opacity', Math.min(1, p * 2.5).toFixed(3));
      if (p <= 0) continue;
      const drop = (1 - p) * 70;
      const [x, y0, z] = s.at;
      const y = y0 + drop;
      if (s.k === 'ball') {
        const c = at([x, y, z], angle);
        const r = s.r * k * p;
        paths[0]!.setAttribute('d', `M${c[0] - r} ${c[1]}a${r} ${r} 0 1 0 ${2 * r} 0a${r} ${r} 0 1 0 ${-2 * r} 0Z`);
        paths[0]!.setAttribute('fill', gradient(s.c, true));
        continue;
      }
      if (s.k === 'cyl') {
        const [low, high] = [at([x, y, z], angle), at([x, y + s.h, z], angle)];
        const [r1, r2] = [s.r * k, (s.top ?? s.r) * k];
        paths[0]!.setAttribute('d', `M${low[0] - r1} ${low[1]}A${r1} ${r1 * sp} 0 0 0 ${low[0] + r1} ${low[1]}L${high[0] + r2} ${high[1]}A${r2} ${r2 * sp} 0 0 1 ${high[0] - r2} ${high[1]}Z`);
        paths[0]!.setAttribute('fill', gradient(s.c, false));
        paths[1]!.setAttribute('d', `M${high[0] - r2} ${high[1]}A${r2} ${r2 * sp} 0 1 0 ${high[0] + r2} ${high[1]}A${r2} ${r2 * sp} 0 1 0 ${high[0] - r2} ${high[1]}Z`);
        paths[1]!.setAttribute('fill', shade(s.c, 0.3));
        continue;
      }
      const [w, d] = [s.w / 2, s.d / 2];
      const v = (sx: number, up: number, sz: number) => at([x + sx * w, y + up * s.h, z + sz * d], angle);
      type Face = { q: [number, number, number][]; light: number };
      const faces: Face[] = [
        { q: [v(-1, 0, 1), v(1, 0, 1), v(1, 1, 1), v(-1, 1, 1)], light: 0.02 },
        { q: [v(1, 0, 1), v(1, 0, -1), v(1, 1, -1), v(1, 1, 1)], light: -0.34 },
        { q: [v(-1, 0, -1), v(-1, 0, 1), v(-1, 1, 1), v(-1, 1, -1)], light: -0.16 },
      ];
      if (s.k === 'box') faces.push({ q: [v(-1, 1, 1), v(1, 1, 1), v(1, 1, -1), v(-1, 1, -1)], light: 0.32 });
      else {
        const [f, b] = [v(0, 1, 1), v(0, 1, -1)];
        faces.splice(0, 3, { q: [v(-1, 0, 1), v(1, 0, 1), f], light: 0.04 }, { q: [v(1, 0, 1), v(1, 0, -1), b, f], light: -0.28 }, { q: [v(-1, 0, -1), v(-1, 0, 1), f, b], light: 0.16 });
      }
      const seen = faces.filter(({ q: [a, b, c] }) => (b![0] - a![0]) * (c![1] - a![1]) - (b![1] - a![1]) * (c![0] - a![0]) < 0);
      paths.forEach((e, n) => {
        const f = n < 4 ? seen[n] : undefined;
        if (f) { e.setAttribute('d', pts(f.q)); e.setAttribute('fill', shade(s.c, f.light)); e.setAttribute('stroke', shade(s.c, f.light)); return; }
        const wall = s.g && s.k === 'box' ? seen.filter((q) => q.light < 0.3)[n - 4] : undefined;
        if (n < 4 || !wall) { e.setAttribute('d', ''); return; }
        const [a, b, c, dd] = wall.q as [number, number, number][];
        const lerp = (p1: number[], p2: number[], t: number) => [p1[0]! + (p2[0]! - p1[0]!) * t, p1[1]! + (p2[1]! - p1[1]!) * t];
        const lines: string[] = [];
        const [nx, ny] = s.g!;
        for (let q = 1; q < nx; q++) { const [m, l] = [lerp(a!, b!, q / nx), lerp(dd!, c!, q / nx)]; lines.push(`M${m[0]!.toFixed(1)} ${m[1]!.toFixed(1)}L${l[0]!.toFixed(1)} ${l[1]!.toFixed(1)}`); }
        for (let q = 1; q < ny; q++) { const [m, l] = [lerp(a!, dd!, q / ny), lerp(b!, c!, q / ny)]; lines.push(`M${m[0]!.toFixed(1)} ${m[1]!.toFixed(1)}L${l[0]!.toFixed(1)} ${l[1]!.toFixed(1)}`); }
        e.setAttribute('d', lines.join(''));
        e.setAttribute('fill', 'none');
        e.setAttribute('stroke', shade(s.c, wall.light - 0.22));
        e.setAttribute('stroke-width', String(1.1 * k));
      });
    }
  } };
}
