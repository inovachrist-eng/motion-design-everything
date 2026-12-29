// Adds to the font of the window the icons that are only drawings: lines of Lucide (ISC) and marks of simple-icons (CC0).
//   node scripts/icones-svg.mjs crates/ms-style/polices/icones.ttf
// Codes from U+F100 on are ours. Those already there are made again, the others are kept.
import { readFileSync, writeFileSync } from 'node:fs';
import { pathToFileURL } from 'node:url';
import path from 'node:path';

const LINES = {
  f100: 'history', f101: 'mic', f102: 'paperclip', f103: 'maximize-2', f104: 'minimize-2', f105: 'redo-2', f106: 'gauge', f107: 'lightbulb',
  f108: 'download', f109: 'link', f10a: 'copy', f10b: 'volume-2', f10c: 'volume-x', f10d: 'audio-lines', f10e: 'layout-template', f10f: 'network',
  f110: 'chevron-left', f111: 'chevron-right', f112: 'log-out', f113: 'plug', f114: 'scan-eye', f115: 'keyboard', f116: 'film', f117: 'rotate-cw', f118: 'server',
};
const MARKS = {
  f140: 'anthropic', f141: 'claude', f142: 'googlegemini', f143: 'githubcopilot', f144: 'cursor', f145: 'moonshotai', f146: 'mistralai', f147: 'qwen',
  f148: 'ollama', f149: 'lmstudio', f14a: 'deepseek', f14b: 'minimax', f14c: 'openrouter', f14d: 'huggingface', f14e: 'nvidia', f14f: 'perplexity', f150: 'xiaomi', f151: 'google', f152: 'meta',
};
const repo = path.join(import.meta.dirname, '..');
const file = process.argv[2];
const font = readFileSync(file);

/** An SVG path as closed or open lines of points, every curve cut in small pieces. */
function flat(d) {
  const t = d.match(/[a-zA-Z]|[-+]?(?:\d*\.\d+|\d+\.?)(?:e[-+]?\d+)?/gi) ?? [];
  // The two flags of an arc may be stuck to the number that follows.
  let i = 0, cmd = '', x = 0, y = 0, x0 = 0, y0 = 0, px = 0, py = 0;
  const out = [];
  let line = [];
  const num = () => Number(t[i++]);
  const flag = () => { const s = t[i]; if (s.length > 1) { t[i] = s.slice(1); return Number(s[0]); } i++; return Number(s); };
  const end = (closed) => { if (line.length > 0) out.push({ points: line, closed }); line = []; };
  const curve = (f, n) => { for (let k = 1; k <= n; k++) line.push(f(k / n)); };
  while (i < t.length) {
    if (/[a-z]/i.test(t[i]) && !/^[-+.\d]/.test(t[i])) cmd = t[i++];
    const r = cmd === cmd.toLowerCase(), ax = r ? x : 0, ay = r ? y : 0;
    const C = cmd.toUpperCase();
    if (C === 'Z') { end(true); x = x0; y = y0; line = []; continue; }
    if (C !== 'M' && line.length === 0) line.push([x, y]);
    if (C === 'M') { end(false); x = ax + num(); y = ay + num(); x0 = x; y0 = y; line.push([x, y]); cmd = r ? 'l' : 'L'; px = x; py = y; continue; }
    if (C === 'L') { x = ax + num(); y = ay + num(); line.push([x, y]); } else if (C === 'H') { x = ax + num(); line.push([x, y]); } else if (C === 'V') { y = ay + num(); line.push([x, y]); } else if (C === 'C' || C === 'S') {
      const smooth = C === 'S';
      const a = smooth ? [2 * x - px, 2 * y - py] : [ax + num(), ay + num()], b = [ax + num(), ay + num()], e = [ax + num(), ay + num()], s = [x, y];
      curve((u) => [0, 1].map((k) => (1 - u) ** 3 * s[k] + 3 * (1 - u) ** 2 * u * a[k] + 3 * (1 - u) * u * u * b[k] + u ** 3 * e[k]), 10);
      [px, py] = b; [x, y] = e; continue;
    } else if (C === 'Q' || C === 'T') {
      const a = C === 'T' ? [2 * x - px, 2 * y - py] : [ax + num(), ay + num()], e = [ax + num(), ay + num()], s = [x, y];
      curve((u) => [0, 1].map((k) => (1 - u) ** 2 * s[k] + 2 * (1 - u) * u * a[k] + u * u * e[k]), 8);
      [px, py] = a; [x, y] = e; continue;
    } else if (C === 'A') {
      let rx = Math.abs(num()), ry = Math.abs(num()); const phi = num() * Math.PI / 180, big = flag(), sweep = flag(), ex = ax + num(), ey = ay + num();
      const [c, s] = [Math.cos(phi), Math.sin(phi)], dx = (x - ex) / 2, dy = (y - ey) / 2, u = c * dx + s * dy, v = -s * dx + c * dy;
      const l = (u / rx) ** 2 + (v / ry) ** 2; if (l > 1) { rx *= Math.sqrt(l); ry *= Math.sqrt(l); }
      const k = (big === sweep ? -1 : 1) * Math.sqrt(Math.max(0, (rx * rx * ry * ry - rx * rx * v * v - ry * ry * u * u) / (rx * rx * v * v + ry * ry * u * u)));
      const cu = k * rx * v / ry, cv = -k * ry * u / rx, cx = c * cu - s * cv + (x + ex) / 2, cy = s * cu + c * cv + (y + ey) / 2;
      const a0 = Math.atan2((v - cv) / ry, (u - cu) / rx); let da = Math.atan2((-v - cv) / ry, (-u - cu) / rx) - a0;
      if (sweep && da < 0) da += 2 * Math.PI; if (!sweep && da > 0) da -= 2 * Math.PI;
      curve((q) => { const a = a0 + da * q; return [cx + rx * Math.cos(a) * c - ry * Math.sin(a) * s, cy + rx * Math.cos(a) * s + ry * Math.sin(a) * c]; }, Math.max(3, Math.ceil(Math.abs(da) / 0.26)));
      x = ex; y = ey;
    } else throw new Error(`path: ${cmd}`);
    px = x; py = y;
  }
  end(false);
  return out;
}
const n = (v) => Number(v ?? 0);
function shape([tag, a]) {
  if (tag === 'path') return flat(a.d);
  if (tag === 'line') return flat(`M${a.x1} ${a.y1}L${a.x2} ${a.y2}`);
  if (tag === 'polyline') return flat(`M${a.points}`);
  if (tag === 'polygon') return flat(`M${a.points}Z`);
  if (tag === 'circle') return flat(`M${n(a.cx) - n(a.r)} ${a.cy}a${a.r} ${a.r} 0 1 0 ${2 * n(a.r)} 0a${a.r} ${a.r} 0 1 0 ${-2 * n(a.r)} 0Z`);
  if (tag === 'rect') { const r = n(a.rx ?? a.ry), w = n(a.width) - 2 * r, h = n(a.height) - 2 * r; return flat(`M${n(a.x) + r} ${a.y}h${w}a${r} ${r} 0 0 1 ${r} ${r}v${h}a${r} ${r} 0 0 1 ${-r} ${r}h${-w}a${r} ${r} 0 0 1 ${-r} ${-r}v${-h}a${r} ${r} 0 0 1 ${r} ${-r}Z`); }
  throw new Error(tag);
}
/** A line two units wide with round ends, as one lozenge by piece: laid over one another, they make one shape. */
function thick({ points, closed }) {
  const all = closed ? [...points, points[0]] : points, out = [];
  const disc = ([x, y]) => Array.from({ length: 16 }, (_, k) => [x + Math.cos(k * Math.PI / 8), y + Math.sin(k * Math.PI / 8)]);
  if (all.length === 1) return [disc(all[0])];
  for (let k = 0; k + 1 < all.length; k++) {
    const [a, b] = [all[k], all[k + 1]], l = Math.hypot(b[0] - a[0], b[1] - a[1]);
    // Round only where the line starts or turns: along a curve, the pieces already touch.
    const c = all[k - 1] ?? (closed ? all.at(-2) : undefined);
    if (!c || Math.cos(0.45) * l * Math.hypot(a[0] - c[0], a[1] - c[1]) > (b[0] - a[0]) * (a[0] - c[0]) + (b[1] - a[1]) * (a[1] - c[1])) out.push(disc(a));
    if (l < 1e-6) continue;
    const [u, v] = [-(b[1] - a[1]) / l, (b[0] - a[0]) / l];
    out.push([[a[0] - u, a[1] - v], [b[0] - u, b[1] - v], [b[0] + u, b[1] + v], [a[0] + u, a[1] + v]]);
  }
  if (!closed) out.push(disc(all.at(-1)));
  const area = (p) => p.reduce((s, q, i) => s + q[0] * p[(i + 1) % p.length][1] - p[(i + 1) % p.length][0] * q[1], 0);
  return out.map((p) => (area(p) > 0 ? p : p.reverse()));
}

const u16 = (v) => { const b = Buffer.alloc(2); b.writeUInt16BE(v & 0xffff); return b; };
const i16 = (v) => { const b = Buffer.alloc(2); b.writeInt16BE(v); return b; };
const u32 = (v) => { const b = Buffer.alloc(4); b.writeUInt32BE(v >>> 0); return b; };
const tables = Object.fromEntries(Array.from({ length: font.readUInt16BE(4) }, (_, k) => { const p = 12 + 16 * k, o = font.readUInt32BE(p + 8); return [font.toString('latin1', p, p + 4), font.subarray(o, o + font.readUInt32BE(p + 12))]; }));
const em = tables.head.readUInt16BE(18);
// Where the drawings of Lucide sit in this font: 24 units are the em, and their foot is the descent.
const foot = tables.hhea.readInt16BE(6);
const place = ([x, y]) => [Math.round(x * em / 24), Math.round((24 - y) * em / 24 + foot)];
function glyph(contours) {
  const c = contours.map((p) => p.map(place).filter((q, i, l) => i === 0 || q[0] !== l[i - 1][0] || q[1] !== l[i - 1][1])).filter((p) => p.length > 2);
  const all = c.flat(), xs = all.map((p) => p[0]), ys = all.map((p) => p[1]);
  let last = -1, px = 0, py = 0;
  const ends = c.map((p) => u16(last += p.length));
  const dx = all.map((p) => { const d = i16(p[0] - px); px = p[0]; return d; }), dy = all.map((p) => { const d = i16(p[1] - py); py = p[1]; return d; });
  const b = Buffer.concat([i16(c.length), i16(Math.min(...xs)), i16(Math.min(...ys)), i16(Math.max(...xs)), i16(Math.max(...ys)), ...ends, u16(0), Buffer.alloc(all.length, 1), ...dx, ...dy]);
  return { b: Buffer.concat([b, Buffer.alloc(-b.length & 3)]), points: all.length, contours: c.length, left: Math.min(...xs) };
}

const cmap = tables.cmap, at = cmap.readUInt32BE(8), pairs = [];
for (let g = 0; g < cmap.readUInt32BE(at + 12); g++) { const p = at + 16 + 12 * g; for (let k = cmap.readUInt32BE(p); k <= cmap.readUInt32BE(p + 4); k++) pairs.push([k, cmap.readUInt32BE(p + 8) + k - cmap.readUInt32BE(p)]); }
const old = (g) => ({ b: tables.glyf.subarray(tables.loca.readUInt32BE(4 * g), tables.loca.readUInt32BE(4 * g + 4)), m: tables.hmtx.subarray(4 * g, 4 * g + 4) });
const kept = pairs.filter(([c]) => c < 0xf100).map(([c, g]) => [c, old(g)]);
let points = tables.maxp.readUInt16BE(6), contours = tables.maxp.readUInt16BE(8);
const add = (code, lines) => { const g = glyph(lines); points = Math.max(points, g.points); contours = Math.max(contours, g.contours); kept.push([parseInt(code, 16), { b: g.b, m: Buffer.concat([u16(em), i16(g.left)]) }]); };
async function drawing(name) {
  const file = path.join(repo, `node_modules/lucide-react/dist/esm/icons/${name}.mjs`);
  // A former name leads to the new one.
  const other = readFileSync(file, 'utf8').match(/^export \{ default \} from '\.\/(.+)\.mjs'/m);
  return other ? drawing(other[1]) : (await import(pathToFileURL(file).href)).__iconData?.node;
}
for (const [code, name] of Object.entries(LINES)) {
  const node = await drawing(name);
  if (!node) throw new Error(`no icon ${name}`);
  add(code, node.flatMap(shape).flatMap(thick));
}
for (const [code, name] of Object.entries(MARKS)) {
  const svg = readFileSync(path.join(repo, `node_modules/simple-icons/icons/${name}.svg`), 'utf8');
  add(code, [...svg.matchAll(/ d="([^"]+)"/g)].flatMap((d) => flat(d[1])).map((l) => l.points));
}
const glyphs = [old(0), ...kept.map((k) => k[1])];
let o = 0;
const loca = Buffer.concat([u32(0), ...glyphs.map((g) => u32(o += g.b.length))]);
const maxp = Buffer.from(tables.maxp); maxp.writeUInt16BE(glyphs.length, 4); maxp.writeUInt16BE(points, 6); maxp.writeUInt16BE(contours, 8);
const hhea = Buffer.from(tables.hhea); hhea.writeUInt16BE(glyphs.length, 34);
const head = Buffer.from(tables.head); head.writeUInt32BE(0, 8);
const made = { ...tables, head, hhea, maxp, loca, glyf: Buffer.concat(glyphs.map((g) => g.b)), hmtx: Buffer.concat(glyphs.map((g) => g.m)),
  cmap: Buffer.concat([u16(0), u16(1), u16(3), u16(10), u32(12), u16(12), u16(0), u32(16 + 12 * kept.length), u32(0), u32(kept.length), ...kept.flatMap(([c], k) => [u32(c), u32(c), u32(k + 1)])]) };
const pad = (b) => Buffer.concat([b, Buffer.alloc(-b.length & 3)]);
const sum = (b) => { const p = pad(b); let s = 0; for (let k = 0; k < p.length; k += 4) s = (s + p.readUInt32BE(k)) >>> 0; return s; };
const tags = Object.keys(made).sort(), power = Math.floor(Math.log2(tags.length));
let where = 12 + 16 * tags.length, headAt = 0;
const dir = tags.map((t) => { const e = Buffer.concat([Buffer.from(t, 'latin1'), u32(sum(made[t])), u32(where), u32(made[t].length)]); if (t === 'head') headAt = where; where += pad(made[t]).length; return e; });
const out = Buffer.concat([u32(0x10000), u16(tags.length), u16(16 * 2 ** power), u16(power), u16(16 * (tags.length - 2 ** power)), ...dir, ...tags.map((t) => pad(made[t]))]);
out.writeUInt32BE((0xb1b0afba - sum(out)) >>> 0, headAt + 8);
writeFileSync(file, out);
console.log(`${kept.length} icons, ${out.length} bytes`);
