/**
 * The stage. It runs in the page and draws one sequence. The picture depends on the tick alone:
 * no clock, no randomness, no CSS animation. Any frame can be asked for, in any order.
 */
import { evalTrack, type IrMagicMove, type IrObject, type IrSequence, type Rect } from '../../mde-core/src/ir.ts';
import { ICONS, type IconNode } from '../../mde-core/src/icons.ts';
import { formatValue, LINE_HEIGHT, STAGE, STATION_PITCH, type Face, type Shape, type TextItem } from '../../mde-core/src/layout.ts';
import { TICKS_PER_SEC, type Tick } from '../../mde-core/src/ticks.ts';
import { buildSet, curtain, drift, LOOKS, passage, rest, tilt, type Look, type Set as StageSet } from './depth.ts';
import { drawModel, hasModel, shade } from './solids.ts';
import { THEME } from './theme.ts';

export interface StageAsset { url?: string; frames?: { url: string; count: number }; credit?: string; /** Depth planes, from the farthest to the nearest. */ planes?: { url: string; depth: number }[]; /** Tinted silhouette for each mood. */ decor?: Record<string, string> }
export interface StageInput { sequence: IrSequence; assets: Record<string, StageAsset>; ticksPerFrame: number; /** Draws into a canvas, so that Chrome can encode the film itself. */ canvas?: boolean }

const SVG = 'http://www.w3.org/2000/svg';
const DRAWN = new Set(['number', 'text', 'quote', 'bar-chart', 'line-chart', 'flow', 'timeline', 'donut', 'clip', 'photo']);
const PART = 0.6 * TICKS_PER_SEC;
const FADE = 0.3 * TICKS_PER_SEC;
const PARALLAX = 0.04;
/** How far below its place a card starts. */
const LIFT = 80;

const clamp = (v: number) => Math.min(1, Math.max(0, v));
const smooth = (p: number) => { const x = clamp(p); return x * x * (3 - 2 * x); };
const out = (p: number) => 1 - (1 - clamp(p)) ** 4;
const mix = (a: number, b: number, p: number) => a + (b - a) * p;
const place = (el: HTMLElement, r: Rect) => Object.assign(el.style, { left: `${r.x}px`, top: `${r.y}px`, width: `${r.w}px`, height: `${r.h}px` });

function el<K extends keyof HTMLElementTagNameMap>(tag: K, parent: Element, css: Partial<CSSStyleDeclaration> = {}): HTMLElementTagNameMap[K] {
  const e = document.createElement(tag);
  Object.assign(e.style, { position: 'absolute' }, css);
  parent.append(e);
  return e;
}
function svg(tag: string, parent: Element, attrs: Record<string, string | number>): SVGElement {
  const e = document.createElementNS(SVG, tag);
  for (const [k, v] of Object.entries(attrs)) e.setAttribute(k, String(v));
  parent.append(e);
  return e;
}
const fontCss = (face: Face, px: number): Partial<CSSStyleDeclaration> => ({
  fontFamily: `"${THEME.fonts[face].family}"`, fontWeight: String(THEME.fonts[face].weight), fontSize: `${px}px`,
  lineHeight: String(LINE_HEIGHT), fontVariantNumeric: 'lining-nums', whiteSpace: 'pre', textAlign: 'center',
});

export function measure(items: { text: string; px: number; face: Face }[]): number[] {
  const probe = el('span', document.body, { visibility: 'hidden', left: '0', top: '0' });
  const widths = items.map(({ text, px, face }) => {
    Object.assign(probe.style, fontCss(face, px));
    probe.textContent = text;
    return probe.getBoundingClientRect().width;
  });
  probe.remove();
  return widths;
}

interface Drawn {
  o: IrObject;
  root: HTMLElement;
  motion: HTMLElement;
  update(t: Tick, partP: (id: string) => number): void;
  image?: { img: HTMLImageElement; asset: StageAsset };
}

let input: StageInput;
let root: HTMLElement;
let canvas: DrawableCanvas | null = null;
let world: HTMLElement;
/** Depth look only: one dressed set for each spot, and the two sheets used by passages. */
let sets = new Map<number, StageSet>();
let bars: HTMLElement[] = [];
let dots: HTMLElement;
let drawn: Drawn[] = [];
let travelers: { m: IrMagicMove; root: HTMLElement; set(t: Tick): void }[] = [];
let credits: { text: string; el: HTMLElement; objects: { o: IrObject; light: boolean }[] }[] = [];

const setOf = (o: IrObject): StageSet | undefined => sets.get(o.originX);
const lookOf = (o: IrObject): Look | null => { const s = setOf(o); return s ? LOOKS[s.s.mood] : null; };
/** Captions stand on a solid plate: they read the same on any set or picture. */
const onPlate = (o: IrObject): boolean => lookOf(o) !== null && o.kind === 'text' && o.place === 'lower';

function textColor(o: IrObject, item: TextItem): string {
  const T = lookOf(o)?.tones ?? THEME.tones;
  if (onPlate(o)) return '#FFF6E8';
  if (o.onMedia) return THEME.paper;
  const node = o.shapes.find((s): s is Extract<Shape, { type: 'node' }> => s.type === 'node' && s.part === item.part);
  if (node?.result) return THEME.paper;
  const tone = o.props.tone as string | undefined;
  if (item.role === 'unit' || item.role === 'detail' || item.role === 'author') return T.muted!;
  return T[tone ?? 'ink']!;
}

function drawObject(o: IrObject, parent: HTMLElement): Drawn {
  if (!DRAWN.has(o.kind)) throw new Error(`The stage cannot draw "${o.kind}" yet (object "${o.key}").`);
  // Three nested boxes, one owner each: place, motion, drawing.
  const root = el('div', parent, { left: '0', top: '0', zIndex: String(o.z) });
  root.dataset.obj = o.key;
  const box = o.box[0]!.value;
  const motion = el('div', root, { left: '0', top: '0', transformOrigin: `${box.x + box.w / 2}px ${box.y + box.h / 2}px` });
  motion.dataset.motion = '';
  const content = el('div', motion, { left: '0', top: '0' });
  content.dataset.content = '';
  const updates: ((t: Tick, partP: (id: string) => number) => void)[] = [];
  let image: Drawn['image'];
  const look = lookOf(o);
  const plate = onPlate(o);
  if (plate) {
    const r = o.texts[0]!.box;
    const b = el('div', content, { background: look!.plate, boxShadow: `10px 12px 0 rgba(7,10,19,.35)`, borderLeft: `12px solid ${look!.plate === '#1B2238' ? '#E3A93C' : '#FFF6E8'}` });
    place(b, { x: r.x - 40, y: r.y - 14, w: r.w + 56, h: r.h + 30 });
    updates.push((t) => { b.style.clipPath = `inset(0 ${100 * (1 - smooth((t - o.life.enter) / PART))}% -20px 0)`; });
  }

  if (o.onMedia && !plate) {
    // Keeps light text readable whatever the picture shows.
    const lowest = Math.max(...o.texts.map((x) => x.box.y + x.box.h));
    const h = Math.min(STAGE.h, lowest > STAGE.h * 0.7 ? 340 : STAGE.h);
    el('div', content, { left: `${o.originX}px`, top: `${STAGE.h - h}px`, width: `${STAGE.w}px`, height: `${h}px`, background: h < STAGE.h ? 'linear-gradient(transparent, rgba(9,12,20,.82))' : 'rgba(9,12,20,.45)' });
  }

  if (o.register === 'media') {
    const asset = input.assets[String(o.props.asset)];
    if (!asset) throw new Error(`No file for "${String(o.props.asset)}"`);
    const full = o.place === 'full';
    const frame = el('div', content, { overflow: 'hidden', borderRadius: full ? '0' : '10px' });
    place(frame, box);
    const img = el('img', frame, { left: '0', top: '0', width: '100%', height: '100%', objectFit: 'cover' });
    // The credit is written there, whatever the picture shows.
    if (full && asset.credit) el('div', frame, { left: '0', bottom: '0', width: '100%', height: '130px', background: 'linear-gradient(transparent, rgba(9,12,20,.7))' });
    image = { img, asset };
    if (look && !full) {
      // A print lying in the set: thick paper, lit from the left.
      Object.assign(frame.style, { borderRadius: '4px', border: '14px solid #FFFDF8', boxSizing: 'border-box', rotate: `${setOf(o)!.s.index % 2 ? 1.8 : -1.8}deg`, boxShadow: '12px 14px 0 rgba(7,10,19,.28), 40px 60px 90px rgba(7,10,19,.4)' });
    }
    if (look && asset.planes) {
      const s = setOf(o)!.s;
      const planes = asset.planes.map((p, i) => {
        const e = i ? el('img', frame, { left: '0', top: '0', width: '100%', height: '100%', objectFit: 'cover' }) : img;
        if (i) e.src = p.url;
        return { e, depth: p.depth };
      });
      // The credit stays above every plane.
      const shade0 = frame.children[1];
      if (full && asset.credit && shade0 instanceof HTMLDivElement) frame.append(shade0);
      const k = box.w / STAGE.w;
      updates.push((t) => {
        const u = drift({ ...s, start: o.life.enter, end: o.life.exit, index: s.index }, t);
        const q = clamp((t - o.life.enter) / Math.max(1, o.life.exit - o.life.enter));
        for (const { e, depth } of planes) {
          // Four ways to move through a place: along it, into it, up from the ground, away from it.
          const near = 0.35 + depth;
          const [x, y, z] = [[u * 62 * near, 0, 0.02 * q], [u * 16 * near, 0, 0.13 * q * near], [0, (0.5 - q) * 58 * near, 0.04 * q], [-u * 20 * near, 0, 0.12 * (1 - q) * near]][s.index % 4]!;
          e.style.transform = `translate(${(x! * k).toFixed(2)}px,${(y! * k).toFixed(2)}px) scale(${(1.1 + z!).toFixed(4)})`;
        }
      });
    } else updates.push((t) => {
      const cam = evalTrack(input.sequence.camera, t);
      const drift = o.kind === 'photo' ? 0.05 * clamp((t - o.life.enter) / Math.max(1, o.life.exit - o.life.enter)) : 0;
      const away = full ? Math.max(-1, Math.min(1, (cam.cx - o.originX - STAGE.w / 2) / STAGE.w)) : 0;
      // The picture sits further back than its frame, so it slides more slowly.
      img.style.transform = `translateX(${away * PARALLAX * box.w}px) scale(${1 + 2 * PARALLAX + drift})`;
    });
  }

  const layer: SVGElement | null = o.shapes.length ? svg('svg', content, { width: 1, height: 1, style: 'position:absolute;left:0;top:0;overflow:visible' }) : null;
  const T = look?.tones ?? THEME.tones;
  const surface = look?.surface ?? THEME.surface;
  const fill = look?.fill ?? T.accent!;
  /** Overshoots a little, like a card put down. */
  const land = (p: number) => { const x = clamp(p) - 1; return 1 + 2.4 * x ** 3 + 1.4 * x ** 2; };
  const order = { axis: 2, link: 0, node: 1, bar: 1, polyline: 1, arc: 1, dot: 1, icon: 3 };
  // The sides of a ring all lie under its faces.
  const sides = look && o.kind === 'donut' ? svg('g', layer!, {}) : null;
  for (const s of [...o.shapes].sort((a, b) => order[a.type] - order[b.type])) {
    if (s.type === 'axis') svg('line', layer!, { x1: s.from[0], y1: s.from[1], x2: s.to[0], y2: s.to[1], stroke: T.ink!, 'stroke-width': 3 });
    if (s.type === 'bar' && look) {
      const [dx, dy] = [34, 16];
      const c = T[s.tone]!;
      const [side, top, front] = [shade(c, -0.38), shade(c, 0.3), c].map((f) => svg('path', layer!, { fill: f }));
      const { x, w } = s.rect;
      updates.push((_t, partP) => {
        const h = s.rect.h * partP(s.part);
        const [y, b] = [s.rect.y + s.rect.h - h, s.rect.y + s.rect.h];
        front!.setAttribute('d', `M${x} ${b}V${y}H${x + w}V${b}Z`);
        side!.setAttribute('d', `M${x + w} ${b}V${y}l${dx} ${-dy}V${b - dy}Z`);
        top!.setAttribute('d', `M${x} ${y}l${dx} ${-dy}h${w}l${-dx} ${dy}Z`);
        for (const e of [front, side, top]) e!.setAttribute('opacity', h > 1 ? '1' : '0');
      });
    }
    if (s.type === 'bar' && !look) {
      const r = svg('rect', layer!, { x: s.rect.x, width: s.rect.w, fill: T[s.tone]! });
      updates.push((_t, partP) => {
        const h = s.rect.h * partP(s.part);
        r.setAttribute('y', String(s.rect.y + s.rect.h - h));
        r.setAttribute('height', String(h));
      });
    }
    if (s.type === 'node' && look) {
      const { x, y, w, h } = s.rect;
      const g = svg('g', layer!, {});
      const face = s.result ? fill : surface;
      const back = shade(s.result ? fill : look.edge, s.result ? -0.45 : 0);
      svg('rect', g, { x: x + 26, y: y + 36, width: w, height: h, rx: 22, fill: '#070A13', opacity: 0.16 });
      svg('rect', g, { x: x + 18, y: y + 24, width: w, height: h, rx: 18, fill: '#070A13', opacity: 0.14 });
      // The thickness of the card.
      for (let i = 7; i > 0; i--) svg('rect', g, { x: x + i * 1.6, y: y + i * 2, width: w, height: h, rx: 16, fill: back });
      svg('rect', g, { x, y, width: w, height: h, rx: 16, fill: face });
      if (!s.result) svg('rect', g, { x, y: y + 16, width: 9, height: h - 32, rx: 4, fill: T.accent! });
      updates.push((_t, partP) => {
        const p = partP(s.part);
        g.setAttribute('opacity', String(clamp(p * 2)));
        const k = mix(0.72, 1, land(p));
        g.setAttribute('transform', `translate(${x + w / 2} ${y + h / 2 + LIFT * (1 - p)}) scale(${k} ${k * mix(0.55, 1, p)}) translate(${-x - w / 2} ${-y - h / 2})`);
      });
    }
    if (s.type === 'node' && !look) {
      const { x, y, w, h } = s.rect;
      const ghost = svg('rect', layer!, { x, y, width: w, height: h, rx: 14, fill: 'none', stroke: T.muted!, 'stroke-width': 2, 'stroke-dasharray': '10 10' });
      const r = svg('rect', layer!, { x, y, width: w, height: h, rx: 14, fill: s.result ? T.accent! : THEME.surface, stroke: s.result ? T.accent! : T.ink!, 'stroke-width': 2.5 });
      updates.push((_t, partP) => {
        const p = partP(s.part);
        ghost.setAttribute('opacity', String(0.35 * (1 - p)));
        r.setAttribute('opacity', String(p));
        r.setAttribute('transform', `translate(${x + w / 2} ${y + h / 2}) scale(${mix(0.92, 1, p)}) translate(${-x - w / 2} ${-y - h / 2})`);
      });
    }
    if (s.type === 'link') {
      const [[x1, y1], [x2, y2]] = [s.start, s.end];
      const bend = (x2 - x1) / 2;
      const path = svg('path', layer!, { d: `M${x1} ${y1} C${x1 + bend} ${y1} ${x2 - bend} ${y2} ${x2} ${y2}`, fill: 'none', stroke: T.ink!, 'stroke-width': 4, pathLength: 1, 'stroke-dasharray': '1 1' });
      updates.push((t) => {
        // The line leaves when its target is named, and never before its own source exists.
        const at = Math.max(o.slotEnter[s.to]! - PART / 2, o.slotEnter[s.from]!);
        const p = smooth((t - at) / PART);
        path.setAttribute('stroke-dashoffset', String(1 - p));
        path.setAttribute('opacity', p > 0 ? '1' : '0');
      });
      if (look) {
        // What passes from one to the other keeps passing.
        const drop = svg('circle', layer!, { r: 10, fill: T.accent! });
        updates.push((t) => {
          const at = Math.max(o.slotEnter[s.to]! - PART / 2, o.slotEnter[s.from]!) + PART;
          const q = ((t - at) / (1.5 * TICKS_PER_SEC)) % 1;
          drop.setAttribute('opacity', t < at ? '0' : String(Math.min(1, 5 * q, 5 * (1 - q))));
          if (t < at) return;
          const m = 1 - q;
          const [a, b, c, d] = [m ** 3, 3 * m * m * q, 3 * m * q * q, q ** 3];
          drop.setAttribute('cx', String(a * x1 + b * (x1 + bend) + c * (x2 - bend) + d * x2));
          drop.setAttribute('cy', String((a + b) * y1 + (c + d) * y2));
        });
      }
    }
    if (s.type === 'dot') {
      const dot = svg('circle', layer!, { cx: s.at[0], cy: s.at[1], fill: T[s.tone]! });
      updates.push((_t, partP) => dot.setAttribute('r', String(s.r * partP(s.part))));
    }
    if (s.type === 'arc') {
      const [cx, cy] = s.at;
      const ring = (dx: number, dy: number, stroke: string) => svg('circle', dx || dy ? sides! : layer!, { cx: cx + dx, cy: cy + dy, r: s.r, fill: 'none', stroke, 'stroke-width': s.width, pathLength: 1, transform: `rotate(${s.from * 360 - 90} ${cx + dx} ${cy + dy})` });
      const under = look ? Array.from({ length: 9 }, (_, i) => ring((9 - i) * 1.4, (9 - i) * 3, shade(T[s.tone]!, -0.42))) : [];
      const arc = ring(0, 0, T[s.tone]!);
      // A thin gap of paper separates two shares.
      const share = Math.max(0, s.to - s.from - 3 / (2 * Math.PI * s.r));
      updates.push((_t, partP) => {
        const p = share * partP(s.part);
        for (const e of [...under, arc]) { e.setAttribute('stroke-dasharray', `${p} ${1 - p}`); e.setAttribute('opacity', p > 0 ? '1' : '0'); }
      });
    }
    if (s.type === 'icon' && s.emblem && look) {
      const { x, y, w, h } = s.rect;
      const centre: [number, number] = [x + w / 2, y + h / 2];
      const set = setOf(o)!.s;
      const from = o.life.enter;
      if (hasModel(s.name)) {
        const m = drawModel(s.name, layer!, centre, w);
        const gap = Math.min(0.08, 0.9 / m.count) * TICKS_PER_SEC;
        updates.push((t) => m.update(0.5 + 0.34 * drift(set, t), (i) => out((t - from - i * gap) / PART)));
      } else {
        // Any other icon is struck on a thick medal that turns.
        const r = w * 0.36;
        const g = svg('g', layer!, {});
        const floor = svg('ellipse', g, { cx: centre[0], cy: centre[1] + r + 42, rx: r * 0.8, ry: 20, fill: '#070A13', opacity: 0.22 });
        const face = look.fill;
        const back = [svg('path', g, { fill: shade(face, -0.45) }), svg('ellipse', g, { fill: shade(face, -0.45) })];
        const disc = svg('ellipse', g, { fill: face });
        const rim = svg('ellipse', g, { fill: 'none', stroke: shade(face, 0.35), 'stroke-width': 6 });
        const pic = svg('g', g, { fill: 'none', stroke: '#FFF6E8', 'stroke-width': 1.5, 'stroke-linecap': 'round', 'stroke-linejoin': 'round' });
        const lines = (ICONS[s.name] as IconNode).map(([tag, attrs]) => svg(tag, pic, { ...attrs, pathLength: 1, 'stroke-dasharray': '1 1' }));
        updates.push((t) => {
          const p = out((t - from) / (1.6 * PART));
          const a = mix(-1.5, 0, p) + 0.12 + 0.42 * drift(set, t);
          const [c, off] = [Math.cos(a), -Math.sin(a) * 44];
          const cy = centre[1] - (1 - p) * 60;
          const size = { cy, rx: r * Math.abs(c), ry: r };
          for (const [e, dx] of [[back[1]!, off], [disc, 0]] as const) for (const [k, v] of Object.entries({ ...size, cx: centre[0] + dx })) e.setAttribute(k, String(v));
          back[0]!.setAttribute('d', `M${centre[0]} ${cy - r}h${off}v${2 * r}h${-off}Z`);
          for (const [k, v] of Object.entries({ cx: centre[0], cy, rx: size.rx * 0.88, ry: r * 0.88 })) rim.setAttribute(k, String(v));
          const k = (r * 1.12) / 24;
          pic.setAttribute('transform', `translate(${centre[0]} ${cy}) scale(${k * c} ${k}) translate(-12 -12)`);
          const drawn = smooth((t - from - FADE) / (1.5 * PART));
          for (const line of lines) line.setAttribute('stroke-dashoffset', String(1 - drawn));
          g.setAttribute('opacity', String(clamp(p * 3)));
          floor.setAttribute('rx', String(r * (0.3 + 0.5 * Math.abs(c))));
        });
      }
    }
    if (s.type === 'icon' && !(s.emblem && look)) {
      const badge = look && o.kind === 'timeline';
      if (badge) {
        const [cx, cy, r] = [s.rect.x + s.rect.w / 2, s.rect.y + s.rect.h / 2, s.rect.w / 2 + 14];
        const b = svg('g', layer!, {});
        svg('circle', b, { cx: cx + 20, cy: cy + 26, r, fill: '#070A13', opacity: 0.18 });
        for (let i = 7; i > 0; i--) svg('circle', b, { cx: cx + i * 1.5, cy: cy + i * 1.8, r, fill: shade(look.fill, -0.45) });
        svg('circle', b, { cx, cy, r, fill: look.fill });
        updates.push((_t, partP) => { const p = partP(s.part!); b.setAttribute('opacity', String(clamp(p * 2))); b.setAttribute('transform', `translate(${cx} ${cy}) scale(${mix(0.5, 1, land(p))}) translate(${-cx} ${-cy})`); });
      }
      const k = (badge ? 0.72 * s.rect.w : s.rect.w) / 24;
      if (badge) s.rect = { x: s.rect.x + 0.14 * s.rect.w, y: s.rect.y + 0.14 * s.rect.h, w: 0.72 * s.rect.w, h: 0.72 * s.rect.h };
      const node = o.shapes.find((x): x is Extract<Shape, { type: 'node' }> => x.type === 'node' && x.part === s.part);
      const stroke = o.onMedia || node?.result || badge ? THEME.paper : T[(o.props.tone as string | undefined) ?? 'accent']!;
      const g = svg('g', layer!, { transform: `translate(${s.rect.x} ${s.rect.y}) scale(${k})`, fill: 'none', stroke, 'stroke-width': 1.5, 'stroke-linecap': 'round', 'stroke-linejoin': 'round' });
      const lines = (ICONS[s.name] as IconNode).map(([tag, attrs]) => svg(tag, g, { ...attrs, pathLength: 1, 'stroke-dasharray': '1 1' }));
      const from = s.part ? o.slotEnter[s.part]! : o.life.enter;
      updates.push((t) => {
        // The icon is drawn like a pen would, once its frame is there.
        const p = smooth((t - from - FADE / 2) / (1.5 * PART));
        g.setAttribute('opacity', p > 0 ? '1' : '0');
        for (const line of lines) line.setAttribute('stroke-dashoffset', String(1 - p));
      });
    }
    if (s.type === 'polyline') {
      s.points.slice(1).forEach((b, i) => {
        const a = s.points[i]!;
        const line = svg('line', layer!, { x1: a.at[0], y1: a.at[1], stroke: T.accent!, 'stroke-width': 7, 'stroke-linecap': 'round' });
        updates.push((_t, partP) => {
          const p = partP(b.part);
          line.setAttribute('x2', String(mix(a.at[0], b.at[0], p)));
          line.setAttribute('y2', String(mix(a.at[1], b.at[1], p)));
          line.setAttribute('opacity', p > 0 ? '1' : '0');
        });
      });
      for (const q of s.points) {
        const dot = svg('circle', layer!, { cx: q.at[0], cy: q.at[1], fill: T.accent! });
        updates.push((_t, partP) => dot.setAttribute('r', String(11 * partP(q.part))));
      }
    }
  }

  const given = input.sequence.moves.find((m) => m.from === o.key);
  const received = input.sequence.moves.find((m) => m.to.split('.')[0] === o.key);
  for (const x of o.texts) {
    const d = el('div', content, { ...fontCss(x.face, x.px), color: textColor(o, x) });
    d.dataset.text = x.id;
    d.textContent = x.text;
    place(d, x.box);
    if (x.align) d.style.textAlign = x.align;
    const card = look && o.kind === 'flow';
    if (look && x.face === 'display' && x.px >= 100 && !plate) {
      // Large letters have a thickness, turned the same way as the rest of the set.
      const c = o.onMedia ? '#C83E2B' : o.kind === 'flow' ? shade(look.fill, -0.5) : textColor(o, x) === look.tones.ink ? look.depth : shade(textColor(o, x), -0.5);
      const steps = Math.round(x.px / 17);
      updates.push((t) => {
        const a = 0.9 + 0.7 * drift(setOf(o)!.s, t);
        d.style.textShadow = [...Array.from({ length: steps }, (_, i) => `${(a * (i + 1)).toFixed(1)}px ${(1.25 * (i + 1)).toFixed(1)}px 0 ${c}`), `${(a * steps + 8).toFixed(1)}px ${1.25 * steps + 16}px 34px rgba(7,10,19,.35)`].join(',');
      });
    }
    if (look && o.kind === 'text' && !plate && x.role === 'title') words(d, x, o, look, updates);
    if (look && o.kind === 'number' && x.id === 'value' && Math.abs(Number(o.props.value)) >= 10 && !input.sequence.moves.some((m) => m.to.split('.')[0] === o.key)) {
      const value = Number(o.props.value);
      updates.push((t) => { const p = out((t - o.life.enter) / (1.5 * PART)); d.textContent = p >= 0.995 ? x.text : formatValue(Math.round(value * p)); });
    }
    const bar = o.shapes.find((s): s is Extract<Shape, { type: 'bar' }> => s.type === 'bar' && s.part === x.part);
    const fades = x.part !== undefined && !(x.role === 'label' && (bar || o.kind === 'line-chart'));
    updates.push((t, partP) => {
      let opacity = 1;
      let lift = 0;
      if (fades) {
        const p = partP(x.part!);
        opacity = clamp(p * 1.6);
        if (bar && x.role !== 'label') lift = (1 - p) * bar.rect.h;
        if (card) lift = (1 - p) * LIFT;
      }
      if (received?.content.type === 'text') {
        const mine = received.to.split('.')[1];
        if (x.id === received.content.toId) { opacity = t >= received.end ? 1 : 0; lift = 0; }
        else if (mine && x.part === mine && x.role === 'unit') { opacity = smooth((t - received.end) / (PART / 2)); lift = 0; }
      }
      if (given?.content.type === 'text' && t >= given.start) {
        opacity = x.id === given.content.fromId ? 0 : opacity * (1 - smooth((t - given.start) / (0.4 * (given.end - given.start))));
      }
      d.style.opacity = String(opacity);
      d.style.transform = lift ? `translateY(${lift}px)` : '';
      if (plate) d.style.clipPath = `inset(0 ${100 * (1 - smooth((t - o.life.enter - FADE / 2) / PART))}% 0 0)`;
    });
  }
  if (given?.content.type === 'media' || received?.content.type === 'media') {
    updates.push((t) => { content.style.visibility = (given && t >= given.start) || (received && t < received.end) ? 'hidden' : ''; });
  }
  return { o, root, motion, update: (t, partP) => updates.forEach((u) => u(t, partP)), ...(image ? { image } : {}) };
}

/** A title arrives word by word; a marker then underlines what matters in it. */
function words(d: HTMLElement, x: TextItem, o: IrObject, look: Look, updates: ((t: Tick, partP: (id: string) => number) => void)[]): void {
  const plain = (s: string) => s.toLowerCase().replace(/[^\p{L}\p{N}]+/gu, '');
  // The marked words follow one another: a "de" elsewhere in the title stays plain.
  const list = (s: string) => s.split(/\s+/).map(plain).filter(Boolean);
  const [all, mark] = [list(x.text), list(String(o.props.mark ?? ''))];
  const first = mark.length ? all.findIndex((_, i) => mark.every((m, k) => all[i + k] === m)) : -1;
  if (mark.length && first < 0) throw new Error(`"${o.key}": the words to mark are not in the title.`);
  let seen = -1;
  d.textContent = '';
  let n = 0;
  x.text.split('\n').forEach((line, i) => {
    if (i) d.append('\n');
    let group: HTMLElement | null = null;
    line.split(/( +)/).forEach((w) => {
      if (!w.trim()) { (group ?? d).append(w); return; }
      if (plain(w)) seen += 1;
      const on = first >= 0 && seen >= first && seen < first + mark.length;
      if (on && !group) {
        const g = document.createElement('span');
        Object.assign(g.style, { display: 'inline-block', backgroundImage: `linear-gradient(${look.marker},${look.marker})`, backgroundRepeat: 'no-repeat', backgroundPosition: '0 82%' });
        d.append(g);
        group = g;
        const at = o.life.enter + (n * 0.07 + 0.35) * TICKS_PER_SEC;
        updates.push((t) => { g.style.backgroundSize = `${100 * smooth((t - at) / PART)}% 30%`; });
      }
      if (!on) group = null;
      const e = document.createElement('span');
      e.style.display = 'inline-block';
      e.textContent = w;
      (group ?? d).append(e);
      const at = o.life.enter + n++ * 0.07 * TICKS_PER_SEC;
      updates.push((t) => { const p = out((t - at) / PART); e.style.opacity = String(clamp(p * 1.5)); e.style.transform = p < 1 ? `translateY(${0.55 * (1 - p)}em) rotate(${3 * (1 - p)}deg)` : ''; });
    });
  });
}

function drawTraveler(m: IrMagicMove, parent: HTMLElement): (typeof travelers)[number] {
  const root = el('div', parent, { left: '0', top: '0', zIndex: '10' });
  root.dataset.move = m.sharedKey;
  const find = (k: string) => input.sequence.objects.find((o) => o.key === k.split('.')[0])!;
  const [from, to] = [find(m.from), find(m.to)];
  if (m.content.type === 'media') {
    const url = (o: IrObject) => {
      const u = input.assets[String(o.props.asset)]?.url;
      if (!u) throw new Error(`Magic move "${m.sharedKey}": only photos can be carried for now.`);
      return u;
    };
    const frame = el('div', root, { overflow: 'hidden', borderRadius: '10px' });
    const imgs = [from, to].map((o) => { const i = el('img', frame, { left: '0', top: '0', width: '100%', height: '100%', objectFit: 'cover' }); i.src = url(o); return i; });
    return { m, root, set(t) {
      place(frame, evalTrack(m.path, t));
      imgs[1]!.style.opacity = String(smooth((t - m.start) / (m.end - m.start)));
    } };
  }
  const { fromId, toId } = m.content;
  const [a, b] = [from.texts.find((x) => x.id === fromId)!, to.texts.find((x) => x.id === toId)!];
  const items = a.text === b.text ? [b] : [a, b];
  const els = items.map((x) => {
    const d = el('div', root, { ...fontCss(x.face, x.px), color: textColor(x === a ? from : to, x), width: `${x.box.w}px`, height: `${x.box.h}px` });
    d.textContent = x.text;
    return d;
  });
  return { m, root, set(t) {
    const r = evalTrack(m.path, t);
    const p = smooth((t - m.start) / (m.end - m.start));
    const px = mix(a.px, b.px, p);
    const swap = smooth((p - 0.3) / 0.4);
    items.forEach((x, i) => {
      const s = els[i]!.style;
      s.left = `${r.x + r.w / 2 - x.box.w / 2}px`;
      s.top = `${r.y + r.h / 2 - x.box.h / 2}px`;
      s.transform = `scale(${px / x.px})`;
      s.opacity = String(items.length === 1 ? 1 : i === 0 ? 1 - swap : swap);
    });
  } };
}

export async function load(next: StageInput): Promise<void> {
  input = next;
  document.body.replaceChildren();
  document.body.style.margin = '0';
  root = document.createElement('div');
  root.dataset.stage = '';
  canvas = null;
  if (input.canvas) {
    canvas = document.createElement('canvas') as DrawableCanvas;
    if (!canvas.requestPaint) throw new Error('This Chrome cannot draw a page into a canvas.');
    Object.assign(canvas, { width: Math.round(STAGE.w * devicePixelRatio), height: Math.round(STAGE.h * devicePixelRatio) });
    Object.assign(canvas.style, { display: 'block', width: `${STAGE.w}px`, height: `${STAGE.h}px` });
    canvas.setAttribute('content', 'drawable');
    root.setAttribute('drawable', '');
    canvas.append(root);
    document.body.append(canvas);
  } else document.body.append(root);
  Object.assign(root.style, { width: `${STAGE.w}px`, height: `${STAGE.h}px`, overflow: 'hidden', position: 'relative', background: THEME.paper, textRendering: 'geometricPrecision' });
  const depth = input.sequence.stations.length > 0;
  // Behind the sets: what shows around one that has not filled the frame yet.
  root.style.background = depth ? '#0B1222' : THEME.paper;
  dots = el('div', root, { inset: '0', backgroundImage: `radial-gradient(${THEME.dot} 2px, transparent 2.5px)` });
  dots.style.display = depth ? 'none' : '';
  el('div', root, { inset: '0', background: 'radial-gradient(ellipse at center, transparent 55%, rgba(120,100,70,.13))' });
  world = el('div', root, { left: '0', top: '0', transformOrigin: '0 0' });
  world.dataset.world = '';
  // Above every set, whose own order goes up to 3: a credit is part of what is due to the author.
  const overlay = el('div', root, { left: '0', top: '0', zIndex: '10' });
  const objects = input.sequence.objects;
  sets = new Map(input.sequence.stations.map((s) => {
    const asset = s.decor ? input.assets[s.decor] : undefined;
    const set = buildSet(s, world, asset?.decor?.[s.mood]);
    // The same picture shown as a print already carries its credit.
    if (asset?.credit && !objects.some((o) => o.originX === s.originX && o.props.asset === s.decor)) {
      const c = el('div', set.root, { right: '96px', top: '1034px', fontFamily: `"${THEME.fonts.text.family}"`, fontSize: '22px', lineHeight: '26px', whiteSpace: 'pre', color: LOOKS[s.mood].tones.muted! });
      c.dataset.credit = '';
      c.textContent = asset.credit;
    }
    return [s.originX, set];
  }));
  bars = depth ? [0, 1].map(() => { const b = el('div', world, { display: 'none' }); b.dataset.bar = ''; return b; }) : [];
  const spot = (o: IrObject) => sets.get(o.originX)?.lens ?? world;
  drawn = objects.map((o) => drawObject(o, o.lifecycle === 'act-anchor' ? overlay : spot(o)));
  travelers = input.sequence.moves.map((m) => drawTraveler(m, spot(objects.find((o) => o.key === m.from)!)));

  credits = [];
  for (const o of objects) {
    const source = typeof o.props.source === 'string' ? `Source : ${o.props.source}` : o.register === 'media' ? input.assets[String(o.props.asset)]?.credit : undefined;
    if (!source) continue;
    let c = credits.find((x) => x.text === source);
    if (!c) {
      const d = el('div', overlay, { left: '96px', top: '1034px', fontFamily: `"${THEME.fonts.text.family}"`, fontSize: '22px', lineHeight: '26px', whiteSpace: 'pre' });
      d.dataset.credit = '';
      d.textContent = source;
      credits.push((c = { text: source, el: d, objects: [] }));
    }
    c.objects.push({ o, light: o.register === 'media' && o.place === 'full' });
  }
  await Promise.all([...document.images].filter((i) => i.src).map((i) => i.decode()));
}

/** Which sets are in front of us, and how one gives way to the other. */
function stageSets(t: Tick, cam: { cx: number; cy: number; zoom: number }): void {
  const seq = input.sequence;
  const crossing = seq.transitions.find((x) => t >= x.start && t < x.end);
  const here = crossing ? crossing.to : Math.floor(cam.cx / STATION_PITCH) * STATION_PITCH;
  for (const b of bars) b.style.display = 'none';
  for (const [x, set] of sets) {
    const shown = x === here || x === crossing?.from;
    set.root.style.display = shown ? '' : 'none';
    if (!shown) continue;
    const pose = x === here ? { ...cam, cx: cam.cx - x } : crossing!.pose;
    rest(set);
    set.dress(t, (pose.cx - STAGE.w / 2) * 0.5);
    const a = tilt(set.s, t);
    const turn = a ? `translate(${STAGE.w / 2}px,${STAGE.h / 2}px) perspective(2400px) rotateY(${a.toFixed(3)}deg) rotateX(${(1.2 - Math.abs(a) * 0.3).toFixed(3)}deg) translate(${-STAGE.w / 2}px,${-STAGE.h / 2}px) ` : '';
    set.lens.style.transform = `${turn}translate(${STAGE.w / 2}px, ${STAGE.h / 2}px) scale(${pose.zoom}) translate(${-pose.cx - x}px, ${-pose.cy}px)`;
  }
  if (crossing) passage(crossing, sets.get(crossing.from)!, sets.get(crossing.to)!, bars, t);
  const FOLD = 0.34 * TICKS_PER_SEC;
  if (seq.curtain.out && t > seq.end - FOLD) curtain(bars, (t - seq.end + FOLD) / FOLD, 0);
  else if (seq.curtain.in && t < seq.start + FOLD) curtain(bars, 0, (t - seq.start) / FOLD);
}

export async function renderAt(t: Tick): Promise<void> {
  const seq = input.sequence;
  const cam = evalTrack(seq.camera, t);
  if (sets.size) stageSets(t, cam);
  else world.style.transform = `translate(${STAGE.w / 2}px, ${STAGE.h / 2}px) scale(${cam.zoom}) translate(${-cam.cx}px, ${-cam.cy}px)`;
  const cell = 54 * (1 + (cam.zoom - 1) * 0.5);
  dots.style.backgroundSize = `${cell}px ${cell}px`;
  dots.style.backgroundPosition = `${STAGE.w / 2 - cam.cx * 0.5}px ${STAGE.h / 2 - cam.cy * 0.5}px`;

  const waits: Promise<void>[] = [];
  for (const d of drawn) {
    const { life } = d.o;
    const visible = t >= life.enter && t < life.exit;
    d.root.style.display = visible ? '' : 'none';
    if (!visible) continue;
    d.motion.style.opacity = String(evalTrack(d.o.opacity, t));
    const received = seq.moves.some((m) => m.to.split('.')[0] === d.o.key);
    const enters = !received && !onPlate(d.o) && ['number', 'text', 'quote'].includes(d.o.kind);
    const rise = enters ? (1 - out((t - life.enter) / Math.max(1, life.settled - life.enter))) * 30 : 0;
    const q = life.exit > life.exitStart ? smooth((t - life.exitStart) / (life.exit - life.exitStart)) : 0;
    const leave = d.o.lifecycle === 'morph-carrier' || q === 0 ? ''
      : d.o.exitMotion === 'recede' ? ` scale(${1 - 0.06 * q})`
        : d.o.exitMotion === 'slide-out' ? ` translateX(${-140 * q}px)`
          : d.o.exitMotion === 'collapse' ? ` scaleY(${1 - q})` : '';
    d.motion.style.transform = rise || leave ? `translateY(${rise}px)${leave}` : '';
    d.update(t, (id) => out((t - d.o.slotEnter[id]!) / PART));
    if (d.image) {
      const { img, asset } = d.image;
      const n = asset.frames ? Math.floor((t - life.enter) / input.ticksPerFrame) + 1 : 0;
      if (asset.frames && n > asset.frames.count) throw new Error(`Clip "${d.o.key}" has no frame ${n}`);
      const url = asset.frames ? asset.frames.url.replace('%05d', String(n).padStart(5, '0')) : asset.url!;
      if (img.getAttribute('src') !== url) {
        img.setAttribute('src', url);
        waits.push(img.decode());
      }
    }
  }
  for (const v of travelers) {
    const on = t >= v.m.start && t < v.m.end;
    v.root.style.display = on ? '' : 'none';
    if (on) v.set(t);
  }
  // One credit at a time: the old one leaves as the next object comes in, the new one waits for it.
  const spans = credits.flatMap((c) => c.objects.map(({ o, light }) => ({ c, light, x: o.originX, enter: o.life.enter, exit: o.life.exit }))).sort((x, y) => x.enter - y.enter);
  for (const c of credits) c.el.style.opacity = '0';
  spans.forEach((s, i) => {
    const [before, after] = [spans[i - 1], spans[i + 1]];
    const from = before && before.c !== s.c ? Math.max(s.enter, before.exit) : s.enter;
    const until = after && after.c !== s.c ? Math.min(s.exit, after.enter + FADE) : s.exit;
    const opacity = before?.c === s.c && before.exit >= s.enter ? 1 : clamp((t - from) / FADE);
    const leaving = after?.c === s.c && after.enter <= s.exit ? 1 : clamp((until - t) / FADE);
    if (t < s.enter || t >= s.exit) return;
    // During a travel the credit goes before the edge of its picture reaches it.
    const near = clamp((840 - Math.abs(cam.cx - s.x - STAGE.w / 2)) / 200);
    s.c.el.style.opacity = String(Math.max(Number(s.c.el.style.opacity), Math.min(opacity, leaving, near)));
    const set = sets.get(s.x);
    s.c.el.style.color = s.light ? THEME.paper : set ? LOOKS[set.s.mood].tones.muted! : THEME.tones.muted!;
    s.c.el.style.textShadow = s.light ? '0 0 6px rgba(0,0,0,.9)' : 'none';
  });
  await Promise.all(waits);
}

interface DrawableCanvas extends HTMLCanvasElement { requestPaint(): void; onpaint: (() => void) | null }
type DrawingContext = CanvasRenderingContext2D & { drawElementImage(e: Element, x: number, y: number, w?: number, h?: number): void };

/** Copies the page, as Chrome has just painted it, into the canvas. */
function paint(): Promise<void> {
  const c = canvas!;
  const g = c.getContext('2d', { alpha: false }) as DrawingContext;
  return new Promise((done, fail) => {
    c.onpaint = () => {
      c.onpaint = null;
      try { g.drawElementImage(root, 0, 0); done(); } catch (e) { fail(e); }
    };
    c.requestPaint();
  });
}

/** The graphics chip when it can encode H.264 at constant quality, null otherwise. */
export async function chip(codec: string): Promise<string | null> {
  const proto = CanvasRenderingContext2D.prototype as Partial<DrawingContext>;
  if (typeof VideoEncoder === 'undefined' || !proto.drawElementImage) return null;
  const config = { codec, width: 1920, height: 1080, framerate: 24, bitrateMode: 'quantizer', hardwareAcceleration: 'prefer-hardware', avc: { format: 'annexb' } } as VideoEncoderConfig;
  if (!(await VideoEncoder.isConfigSupported(config).catch(() => null))?.supported) return null;
  const gl = document.createElement('canvas').getContext('webgl');
  const info = gl?.getExtension('WEBGL_debug_renderer_info');
  return gl && info ? String(gl.getParameter(info.UNMASKED_RENDERER_WEBGL)) : 'unknown';
}

/** Draws and encodes a whole segment. Returns H.264 (Annex B) in base64: no picture ever leaves the page. */
export async function encode(o: { ticks: Tick[]; fps: number; codec: string; quantizer: number }): Promise<{ data: string; space: VideoColorSpaceInit | null }> {
  const chunks: Uint8Array[] = [];
  let failure: unknown = null;
  let space: VideoColorSpaceInit | null = null;
  const encoder = new VideoEncoder({
    output: (chunk, meta) => { const b = new Uint8Array(chunk.byteLength); chunk.copyTo(b); chunks.push(b); space ??= meta?.decoderConfig?.colorSpace ?? null; },
    error: (e) => { failure = e; },
  });
  encoder.configure({ codec: o.codec, width: canvas!.width, height: canvas!.height, framerate: o.fps, bitrateMode: 'quantizer', hardwareAcceleration: 'prefer-hardware', latencyMode: 'quality', avc: { format: 'annexb' } } as VideoEncoderConfig);
  let frame: VideoFrame | null = null;
  captured = '';
  for (const [i, t] of o.ticks.entries()) {
    await renderAt(t);
    const timestamp = Math.round((i * 1e6) / o.fps);
    const old: VideoFrame | null = frame;
    if (changedSinceCapture() || !old) { await paint(); frame = new VideoFrame(canvas!, { timestamp }); } else frame = new VideoFrame(old, { timestamp });
    old?.close();
    encoder.encode(frame, { keyFrame: i % 48 === 0, avc: { quantizer: o.quantizer } } as VideoEncoderEncodeOptions);
    while (encoder.encodeQueueSize > 3 && !failure) await new Promise((r) => { encoder.addEventListener('dequeue', r, { once: true }); });
    if (failure) throw failure;
  }
  await encoder.flush();
  frame?.close();
  encoder.close();
  if (failure) throw failure;
  if (chunks.length !== o.ticks.length) throw new Error(`${chunks.length} pictures encoded, ${o.ticks.length} expected`);
  const url = await new Promise<string>((done) => { const r = new FileReader(); r.onload = () => done(r.result as string); r.readAsDataURL(new Blob(chunks as BlobPart[])); });
  return { data: url.slice(url.indexOf(',') + 1), space };
}

/** The canvas as a lossless picture, for checks. */
export async function canvasPicture(t: Tick): Promise<string> {
  await renderAt(t);
  await paint();
  return canvas!.toDataURL('image/png').split(',')[1]!;
}

let captured = '';
/** False when the page is exactly as it was at the last call: everything drawn lives in the document itself. */
export function changedSinceCapture(): boolean {
  const now = root.outerHTML;
  if (now === captured) return false;
  captured = now;
  return true;
}

/** Screen boxes, for checks made on the real picture rather than on the plan. */
export function inspect(selector: string): (Rect & { opacity: number; shown: boolean })[] {
  return [...document.querySelectorAll<HTMLElement>(selector)].map((e) => {
    const r = e.getBoundingClientRect();
    return { x: r.x, y: r.y, w: r.width, h: r.height, opacity: Number(getComputedStyle(e).opacity), shown: e.offsetParent !== null };
  });
}
