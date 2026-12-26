import type { CameraPose, Rect } from './ir.ts';
import { partsOf, type SceneObject } from './schema.ts';

export const STAGE = { w: 1920, h: 1080 };
export const SAFE: Rect = { x: 96, y: 54, w: 1728, h: 972 };

export const PLACE_RECT: Record<SceneObject['place'], Rect> = {
  full: { x: 0, y: 0, w: 1920, h: 1080 },
  main: { x: 192, y: 234, w: 1536, h: 690 },
  center: { x: 384, y: 270, w: 1152, h: 540 },
  left: { x: 144, y: 234, w: 780, h: 690 },
  right: { x: 996, y: 234, w: 780, h: 690 },
  inset: { x: 1488, y: 54, w: 336, h: 162 },
  lower: { x: 192, y: 942, w: 1536, h: 84 },
};
export const SIZE_PX = { hero: 200, title: 84, body: 40, label: 28 } as const;
/** A sentence on its own needs more presence than a chart label. */
const CAPTION_PX = 58;

/** Each idea gets its own spot on the stage; the camera travels between spots. */
export const STATION_PITCH = 2160;
export const LINE_HEIGHT = 1.1;

export type Face = 'display' | 'text';
export interface MeasureProbe {
  basis: 'estimate' | 'browser';
  /** Width of one unwrapped line, in stage pixels. */
  width(text: string, px: number, face: Face): number;
}

/** Rounded-up average advances of a bold serif: it overestimates rather than hides an overflow. */
const advance = (ch: string): number =>
  /[ilj'’.,:;!|]/.test(ch) ? 0.34 : /[mwMW%@]/.test(ch) ? 0.98 : /[A-ZÀ-Ý]/.test(ch) ? 0.76 : /\s/.test(ch) ? 0.28 : 0.6;

export const estimateProbe: MeasureProbe = {
  basis: 'estimate',
  width: (text, px) => [...text].reduce((sum, ch) => sum + advance(ch) * px, 0),
};

export type TextRole = 'value' | 'unit' | 'title' | 'body' | 'label' | 'detail' | 'author';
/** What is measured is what is drawn: the stage places these boxes as they are. */
export interface TextItem { id: string; role: TextRole; part?: string; text: string; px: number; face: Face; box: Rect }
export type Shape =
  | { type: 'bar'; part: string; rect: Rect; tone: string }
  | { type: 'axis'; from: [number, number]; to: [number, number] }
  | { type: 'polyline'; points: { part: string; at: [number, number] }[] }
  | { type: 'node'; part: string; rect: Rect; result: boolean }
  | { type: 'link'; from: string; to: string; start: [number, number]; end: [number, number] };
export interface Placed { box: Rect; slots: Record<string, Rect>; texts: TextItem[]; shapes: Shape[]; overflow: { text: string; px: number } | null }

const nf = new Intl.NumberFormat('fr-FR', { maximumFractionDigits: 6 });
export const formatValue = (value: number): string => nf.format(value).replace(/\u202f/g, '\u00a0');

function wrap(probe: MeasureProbe, text: string, px: number, face: Face, maxWidth: number): { lines: string[]; width: number } {
  const lines: string[] = [];
  let line = '';
  // Plain spaces only: a no-break space keeps "207 %" together.
  for (const word of text.split(/ +/)) {
    const next = line ? `${line} ${word}` : word;
    if (line && probe.width(next, px, face) > maxWidth) {
      lines.push(line);
      line = word;
    } else line = next;
  }
  if (line) lines.push(line);
  return { lines, width: Math.ceil(Math.max(0, ...lines.map((l) => probe.width(l, px, face)))) };
}

const union = (list: Rect[]): Rect => {
  const x = Math.min(...list.map((r) => r.x));
  const y = Math.min(...list.map((r) => r.y));
  return { x, y, w: Math.max(...list.map((r) => r.x + r.w)) - x, h: Math.max(...list.map((r) => r.y + r.h)) - y };
};

/** Column of each node: the longest path that leads to it. */
function columnsOf(nodes: { id: string }[], links: [string, string][]): Map<string, number> {
  const col = new Map(nodes.map((n) => [n.id, 0]));
  // A cycle would grow forever; as many passes as nodes is enough without one.
  for (let pass = 0; pass < nodes.length; pass++) {
    for (const [a, b] of links) if (col.has(a) && col.has(b)) col.set(b, Math.min(nodes.length - 1, Math.max(col.get(b)!, col.get(a)! + 1)));
  }
  return col;
}

/** Turns a semantic place into rectangles, texts and shapes, using measured text. */
export function placeObject(o: SceneObject, probe: MeasureProbe): Placed {
  const zone = o.place === 'full' ? SAFE : PLACE_RECT[o.place];
  const slots: Record<string, Rect> = {};
  const texts: TextItem[] = [];
  const shapes: Shape[] = [];
  let overflow: Placed['overflow'] = null;
  /** Centres `text` in `r`, wrapped. */
  const write = (id: string, role: TextRole, text: string, px: number, face: Face, r: Rect, part?: string): Rect => {
    const m = wrap(probe, text, px, face, r.w);
    const h = Math.ceil(m.lines.length * px * LINE_HEIGHT);
    const over = Math.ceil(Math.max(m.width - r.w, h - r.h, 0));
    if (over > 0 && (!overflow || over > overflow.px)) overflow = { text, px: over };
    const box = { x: r.x + (r.w - m.width) / 2, y: r.y + (r.h - h) / 2, w: m.width, h };
    texts.push({ id, role, ...(part ? { part } : {}), text: m.lines.join('\n'), px, face, box });
    return box;
  };
  const done = (box: Rect): Placed => ({ box, slots, texts, shapes, overflow });

  if (o.kind === 'number') {
    const px = SIZE_PX[o.size ?? 'hero'] * (o.size === undefined || o.size === 'hero' ? 1.5 : 1);
    const unitPx = Math.max(SIZE_PX.label, Math.round(px * 0.17));
    const unitH = o.unit ? unitPx * LINE_HEIGHT * 1.6 : 0;
    const value = write('value', 'value', formatValue(o.value), px, 'display', { ...zone, h: zone.h - unitH });
    if (!o.unit) return done(value);
    return done(union([value, write('unit', 'unit', o.unit, unitPx, 'text', { x: zone.x, y: value.y + value.h, w: zone.w, h: unitH })]));
  }
  if (o.kind === 'text') {
    const size = o.size ?? 'title';
    const large = size === 'hero' || size === 'title';
    return done(write('text', large ? 'title' : 'body', o.text, size === 'body' ? CAPTION_PX : SIZE_PX[size], size === 'label' ? 'text' : 'display', zone));
  }
  if (o.kind === 'quote') {
    const quote = write('text', 'body', `«\u00a0${o.text}\u00a0»`, SIZE_PX[o.size ?? 'title'], 'display', { ...zone, h: zone.h - 80 });
    return done(union([quote, write('author', 'author', o.author, SIZE_PX.label, 'text', { x: zone.x, y: quote.y + quote.h + 20, w: zone.w, h: 60 })]));
  }

  const parts = partsOf(o);
  if (o.kind === 'bar-chart' || o.kind === 'line-chart') {
    const colW = zone.w / o.data.length;
    const values = o.data.map((d) => d.value);
    const valuePx = [84, 64, 48, 36].find((px) => o.data.every((d) => probe.width(formatValue(d.value), px, 'display') + probe.width(o.unit, px * 0.45, 'text') + px * 0.2 <= colW * 0.96)) ?? 28;
    const head = valuePx * LINE_HEIGHT + 14;
    const plot = { top: zone.y + head, bottom: zone.y + zone.h - 76 };
    const bars = o.kind === 'bar-chart';
    // Bars are always read from zero; a line may use its own range.
    const lo = bars ? Math.min(0, ...values) : Math.min(...values);
    const hi = bars ? Math.max(0, ...values) : Math.max(...values);
    const y = (v: number) => plot.bottom - ((v - lo) / (hi - lo || 1)) * (plot.bottom - plot.top) * (bars ? 1 : 0.9) - (bars ? 0 : 20);
    if (bars) shapes.push({ type: 'axis', from: [zone.x, y(0)], to: [zone.x + zone.w, y(0)] });
    const points: { part: string; at: [number, number] }[] = [];
    o.data.forEach((d, i) => {
      const cx = zone.x + colW * (i + 0.5);
      const top = Math.min(y(d.value), bars ? y(0) : Infinity);
      const w = Math.min(280, colW * 0.6);
      slots[d.id] = { x: zone.x + colW * i, y: zone.y, w: colW, h: zone.h };
      if (bars) shapes.push({ type: 'bar', part: d.id, rect: { x: cx - w / 2, y: top, w, h: Math.max(2, Math.abs(y(d.value) - y(0))) }, tone: d.tone ?? 'secondary' });
      else points.push({ part: d.id, at: [cx, y(d.value)] });
      const value = formatValue(d.value);
      const [vw, uw, gap] = [probe.width(value, valuePx, 'display'), probe.width(o.unit, valuePx * 0.45, 'text'), valuePx * 0.2];
      const left = cx - (vw + gap + uw) / 2;
      const vy = top - head;
      write(`${d.id}.value`, 'value', value, valuePx, 'display', { x: left, y: vy, w: Math.ceil(vw), h: Math.ceil(valuePx * LINE_HEIGHT) }, d.id);
      write(`${d.id}.unit`, 'unit', o.unit, valuePx * 0.45, 'text', { x: left + vw + gap, y: vy + valuePx * 0.4, w: Math.ceil(uw), h: Math.ceil(valuePx * 0.45 * LINE_HEIGHT) }, d.id);
      write(`${d.id}.label`, 'label', d.label, SIZE_PX.body, 'text', { x: slots[d.id]!.x + 12, y: plot.bottom + 16, w: colW - 24, h: 60 }, d.id);
    });
    if (!bars) shapes.push({ type: 'polyline', points });
    return done(zone);
  }
  if (o.kind === 'flow') {
    const col = columnsOf(o.nodes, o.links);
    const count = Math.max(...col.values()) + 1;
    const colW = zone.w / count;
    for (const n of o.nodes) {
      const c = col.get(n.id)!;
      const peers = o.nodes.filter((x) => col.get(x.id) === c);
      const rowH = zone.h / peers.length;
      // A node nothing leaves from is what the diagram leads to.
      const result = !o.links.some(([a]) => a === n.id) && o.links.some(([, b]) => b === n.id);
      const w = Math.min(result ? 660 : 600, colW - 110);
      const labelPx = result ? 180 : 72;
      const h = Math.min(rowH - 40, (n.detail ? 110 : 60) + labelPx * LINE_HEIGHT);
      const rect = { x: zone.x + colW * (c + 0.5) - w / 2, y: zone.y + rowH * (peers.indexOf(n) + 0.5) - h / 2, w, h };
      slots[n.id] = rect;
      shapes.push({ type: 'node', part: n.id, rect, result });
      const label = write(`${n.id}.label`, 'label', n.label, labelPx, 'display', { x: rect.x + 24, y: rect.y + 16, w: w - 48, h: h - 32 - (n.detail ? 52 : 0) }, n.id);
      if (n.detail) write(`${n.id}.detail`, 'detail', n.detail, 34, 'text', { x: rect.x + 24, y: label.y + label.h + 6, w: w - 48, h: 46 }, n.id);
    }
    for (const [from, to] of o.links) {
      const [a, b] = [slots[from], slots[to]];
      if (a && b) shapes.push({ type: 'link', from, to, start: [a.x + a.w, a.y + a.h / 2], end: [b.x, b.y + b.h / 2] });
    }
    return done(zone);
  }

  // Kinds the stage does not draw yet keep a simple geometry, enough to be checked.
  const rows = o.kind === 'matrix';
  parts.forEach((p, i) => {
    const s = slots[p.id] = rows
      ? { x: zone.x, y: zone.y + (zone.h * i) / parts.length, w: zone.w, h: zone.h / parts.length }
      : { x: zone.x + (zone.w * i) / parts.length, y: zone.y, w: zone.w / parts.length, h: zone.h };
    write(`${p.id}.label`, 'label', p.label, SIZE_PX.label, 'text', rows ? { ...s, w: s.w * 0.4 } : { x: s.x + 12, y: s.y + s.h - 104, w: s.w - 24, h: 100 }, p.id);
  });
  return done(PLACE_RECT[o.place]);
}

/** Moves a placed object to its station. */
export function shiftPlaced(p: Placed, dx: number): Placed {
  if (!dx) return p;
  const r = (x: Rect): Rect => ({ ...x, x: x.x + dx });
  const pt = ([x, y]: [number, number]): [number, number] => [x + dx, y];
  return {
    ...p, box: r(p.box),
    slots: Object.fromEntries(Object.entries(p.slots).map(([k, v]) => [k, r(v)])),
    texts: p.texts.map((t) => ({ ...t, box: r(t.box) })),
    shapes: p.shapes.map((s): Shape => {
      if (s.type === 'bar' || s.type === 'node') return { ...s, rect: r(s.rect) };
      if (s.type === 'axis') return { ...s, from: pt(s.from), to: pt(s.to) };
      if (s.type === 'link') return { ...s, start: pt(s.start), end: pt(s.end) };
      return { ...s, points: s.points.map((q) => ({ ...q, at: pt(q.at) })) };
    }),
  };
}

/** Share of the frame the subject should fill on its limiting side. */
export const FRAMING = { wide: 0.38, medium: 0.55, close: 0.72 } as const;
export const MAX_ZOOM = 3;

/**
 * Pose that frames `subject`. The camera never zooms out past the whole stage: a subject already
 * larger than its target share is simply shown entirely. Null when the frame would need zoom > MAX_ZOOM.
 */
export function framePose(subject: Rect, framing: keyof typeof FRAMING): CameraPose | null {
  const share = Math.max(subject.w / STAGE.w, subject.h / STAGE.h);
  if (share <= 0) return null;
  const zoom = Math.max(1, FRAMING[framing] / share);
  if (zoom > MAX_ZOOM) return null;
  const halfW = STAGE.w / zoom / 2;
  const halfH = STAGE.h / zoom / 2;
  const clamp = (v: number, lo: number, hi: number) => Math.min(Math.max(v, lo), hi);
  return {
    cx: clamp(subject.x + subject.w / 2, halfW, STAGE.w - halfW),
    cy: clamp(subject.y + subject.h / 2, halfH, STAGE.h - halfH),
    zoom,
  };
}

export const project = (r: Rect, pose: CameraPose): Rect => ({
  x: (r.x - pose.cx) * pose.zoom + STAGE.w / 2, y: (r.y - pose.cy) * pose.zoom + STAGE.h / 2,
  w: r.w * pose.zoom, h: r.h * pose.zoom,
});
export const overlapArea = (a: Rect, b: Rect): number =>
  Math.max(0, Math.min(a.x + a.w, b.x + b.w) - Math.max(a.x, b.x)) * Math.max(0, Math.min(a.y + a.h, b.y + b.h) - Math.max(a.y, b.y));
export const contains = (outer: Rect, r: Rect, tolerance = 0.5): boolean =>
  r.x >= outer.x - tolerance && r.y >= outer.y - tolerance
  && r.x + r.w <= outer.x + outer.w + tolerance && r.y + r.h <= outer.y + outer.h + tolerance;
