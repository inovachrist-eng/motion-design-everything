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

export interface Measured { width: number; lines: string[] }
export interface MeasureProbe {
  basis: 'estimate' | 'browser';
  /** Wraps `text` at `maxWidth` and returns the widest line. A word wider than `maxWidth` stays whole. */
  measure(text: string, px: number, maxWidth: number): Measured;
}

/** Rounded-up average advances of a bold serif: it overestimates rather than hides an overflow. */
const advance = (ch: string): number =>
  /[ilj'’.,:;!|]/.test(ch) ? 0.34 : /[mwMW%@]/.test(ch) ? 0.98 : /[A-ZÀ-Ý]/.test(ch) ? 0.76 : /\s/.test(ch) ? 0.28 : 0.6;

export const estimateProbe: MeasureProbe = {
  basis: 'estimate',
  measure(text, px, maxWidth) {
    const width = (s: string) => [...s].reduce((sum, ch) => sum + advance(ch) * px, 0);
    const lines: string[] = [];
    let line = '';
    // Plain spaces only: a no-break space keeps "207 %" together.
    for (const word of text.split(/ +/)) {
      const next = line ? `${line} ${word}` : word;
      if (line && width(next) > maxWidth) {
        lines.push(line);
        line = word;
      } else line = next;
    }
    if (line) lines.push(line);
    return { width: Math.ceil(Math.max(0, ...lines.map(width))), lines };
  },
};

export interface TextItem { text: string; px: number; box: Rect; isTitle: boolean }
export interface Placed { box: Rect; slots: Record<string, Rect>; texts: TextItem[]; overflow: { text: string; px: number } | null }

const nf = new Intl.NumberFormat('fr-FR');
export const formatValue = (value: number, unit?: string): string => (unit ? `${nf.format(value)}\u00a0${unit}` : nf.format(value));

function block(probe: MeasureProbe, text: string, px: number, area: Rect, isTitle: boolean): { item: TextItem; over: number } {
  const m = probe.measure(text, px, area.w);
  const h = Math.ceil(m.lines.length * px * 1.15);
  const box = { x: area.x + (area.w - m.width) / 2, y: area.y + (area.h - h) / 2, w: m.width, h };
  return { item: { text: m.lines.join('\n'), px, box, isTitle }, over: Math.max(m.width - area.w, h - area.h, 0) };
}

/** Turns a semantic place into rectangles, using measured text. */
export function placeObject(o: SceneObject, probe: MeasureProbe): Placed {
  const area = PLACE_RECT[o.place];
  const texts: TextItem[] = [];
  let overflow: Placed['overflow'] = null;
  const write = (text: string, px: number, r: Rect, isTitle = false) => {
    const { item, over } = block(probe, text, px, r, isTitle);
    texts.push(item);
    if (over > 0 && (!overflow || over > overflow.px)) overflow = { text, px: Math.ceil(over) };
    return item.box;
  };

  if (o.kind === 'number' || o.kind === 'text' || o.kind === 'quote') {
    const size = o.size ?? (o.kind === 'number' ? 'hero' : 'title');
    const zone = o.place === 'full' ? SAFE : area;
    const content = o.kind === 'number' ? formatValue(o.value, o.unit) : o.text;
    if (o.kind !== 'quote') return { box: write(content, SIZE_PX[size], zone, size === 'title'), slots: {}, texts, overflow };
    const quoteBox = write(content, SIZE_PX[size], { ...zone, h: zone.h - 70 }, false);
    const authorBox = write(o.author, SIZE_PX.body, { ...zone, y: quoteBox.y + quoteBox.h + 10, h: 60 });
    const x = Math.min(quoteBox.x, authorBox.x);
    const w = Math.max(quoteBox.x + quoteBox.w, authorBox.x + authorBox.w) - x;
    return { box: { x, y: quoteBox.y, w, h: authorBox.y + authorBox.h - quoteBox.y }, slots: {}, texts, overflow };
  }

  const slots: Record<string, Rect> = {};
  const parts = partsOf(o);
  const zone = o.place === 'full' ? SAFE : area;
  const rows = o.kind === 'matrix';
  parts.forEach((p, i) => {
    slots[p.id] = rows
      ? { x: zone.x, y: zone.y + (zone.h * i) / parts.length, w: zone.w, h: zone.h / parts.length }
      : { x: zone.x + (zone.w * i) / parts.length, y: zone.y, w: zone.w / parts.length, h: zone.h };
    const s = slots[p.id]!;
    if (rows) write(p.label, SIZE_PX.label, { ...s, w: s.w * 0.4 });
    else write(p.label, SIZE_PX.label, { x: s.x + 12, y: s.y + s.h - 104, w: s.w - 24, h: 100 });
  });
  return { box: area, slots, texts, overflow };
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
