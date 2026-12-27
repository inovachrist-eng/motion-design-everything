/** The "mde/v9" look: sets in several planes, moods, and the passages from one set to the next. */
import type { IrStation, IrTransition, Mood } from '../../mde-core/src/staging.ts';
import { STAGE } from '../../mde-core/src/layout.ts';
import type { Tick } from '../../mde-core/src/ticks.ts';
import { THEME } from './theme.ts';

export interface Look { base: string; surface: string; edge: string; sheet: [string, string]; sun: string; tones: Record<string, string>; /** Fills that carry light text. */ fill: string; plate: string; /** The side of large letters. */ depth: string; /** The marker under a word: the text drawn over it stays readable. */ marker: string }
export const LOOKS: Record<Mood, Look> = {
  paper: { base: 'radial-gradient(ellipse 85% 85% at 42% 38%, #FBF5EA, #EADFCB)', surface: '#FFFDF8', edge: '#CDBDA0', sheet: ['#E4D6BD', '#D9C8AA'], sun: '#E9C7B4', tones: THEME.tones, fill: '#C83E2B', plate: '#B93322', depth: '#C83E2B', marker: '#F3B3A3' },
  night: { base: 'radial-gradient(ellipse 85% 90% at 58% 35%, #223458, #0B1222)', surface: '#22345A', edge: '#0A1020', sheet: ['#182644', '#101A31'], sun: '#2D446F', tones: { ink: '#F8F1E4', muted: '#C3CBDB', accent: '#FF7A5C', secondary: '#8FB8EA', positive: '#7FD0A6', warning: '#F2BC62' }, fill: '#C83E2B', plate: '#B93322', depth: '#C83E2B', marker: '#2F5EA8' },
  accent: { base: 'radial-gradient(ellipse 85% 90% at 45% 35%, #C03A28, #84200F)', surface: '#701709', edge: '#470C03', sheet: ['#9E2A1A', '#8C2212'], sun: '#D0513B', tones: { ink: '#FFF6E8', muted: '#FFD8CB', accent: '#FFD37A', secondary: '#FFE9C9', positive: '#CDEFD4', warning: '#FFD37A' }, fill: '#1B2238', plate: '#1B2238', depth: '#4E1006', marker: '#1B2238' },
};

const clamp = (v: number) => Math.min(1, Math.max(0, v));
const smooth = (p: number) => { const x = clamp(p); return x * x * (3 - 2 * x); };
const swift = (p: number) => { const x = clamp(p); return x < 0.5 ? 8 * x ** 4 : 1 - (-2 * x + 2) ** 4 / 2; };
const mix = (a: number, b: number, p: number) => a + (b - a) * p;

function div(parent: Element, css: Partial<CSSStyleDeclaration>): HTMLElement {
  const e = document.createElement('div');
  Object.assign(e.style, { position: 'absolute' }, css);
  parent.append(e);
  return e;
}

/** Slow drift of a set over its whole life, from -1 to 1, one way then the other. */
export const drift = (s: IrStation, t: Tick): number => (s.index % 2 ? -1 : 1) * (2 * clamp((t - s.start) / Math.max(1, s.end - s.start)) - 1);

export interface Set { s: IrStation; root: HTMLElement; lens: HTMLElement; dress(t: Tick, away: number): void; veil: HTMLElement }

export function buildSet(s: IrStation, parent: Element, decor: string | undefined): Set {
  const look = LOOKS[s.mood];
  const root = div(parent, { left: '0', top: '0', width: `${STAGE.w}px`, height: `${STAGE.h}px`, overflow: 'hidden', background: look.base });
  root.dataset.station = String(s.originX);
  const planes: { e: HTMLElement; depth: number; grow: number }[] = [];
  const plane = (depth: number, css: Partial<CSSStyleDeclaration>, grow = 0) => { const e = div(root, css); planes.push({ e, depth, grow }); return e; };
  if (!s.full) {
    const way = s.index % 4;
    // A low sun, then paper sheets laid one over the other: each plane slides at its own speed.
    const r = [430, 330, 520, 380][way]!;
    plane(0.25, { left: `${[1240, 180, 760, 1330][way]}px`, top: `${[-90, -60, -250, 330][way]}px`, width: `${r * 2}px`, height: `${r * 2}px`, borderRadius: '50%', background: look.sun, opacity: '.55', marginLeft: `${-r / 3}px` });
    const cuts = [
      ['polygon(0 62%, 100% 86%, 100% 100%, 0 100%)', 'polygon(0 90%, 100% 72%, 100% 100%, 0 100%)'],
      ['polygon(0 84%, 100% 60%, 100% 100%, 0 100%)', 'polygon(0 74%, 100% 92%, 100% 100%, 0 100%)'],
      ['polygon(0 0, 17% 0, 5% 100%, 0 100%)', 'polygon(97% 0, 100% 0, 100% 100%, 82% 100%)'],
      ['polygon(80% 0, 100% 0, 100% 100%, 93% 100%)', 'polygon(0 78%, 100% 90%, 100% 100%, 0 100%)'],
    ][way]!;
    cuts.forEach((clip, i) => {
      if (decor && i) return;
      const holder = plane(0.5 + i * 0.4, { left: '-160px', top: '-90px', width: `${STAGE.w + 320}px`, height: `${STAGE.h + 180}px`, filter: 'drop-shadow(0 -10px 22px rgba(10,12,24,.22))' });
      div(holder, { inset: '0', background: look.sheet[i]!, clipPath: clip });
    });
    if (decor) {
      const img = document.createElement('img');
      img.src = decor;
      Object.assign(img.style, { position: 'absolute', left: '0', top: '0', width: '100%', height: '100%' });
      plane(0.8, { left: '-115px', top: '-65px', width: `${STAGE.w + 230}px`, height: `${STAGE.h + 130}px` }, 0.05).append(img);
    }
  }
  const lens = div(root, { left: '0', top: '0', transformOrigin: '0 0' });
  const veil = div(root, { inset: '0', background: '#070A13', opacity: '0', pointerEvents: 'none', display: 'none' });
  return { s, root, lens, veil, dress(t, away) {
    const u = drift(s, t);
    for (const p of planes) p.e.style.transform = `translate(${(-(u * 46 + away) * p.depth).toFixed(2)}px,${(u * 10 * p.depth).toFixed(2)}px) scale(${(1 + p.grow * (u * (s.index % 2 ? -1 : 1) + 1)).toFixed(4)})`;
  } };
}

/** The tilt of what stands on a set, in degrees. A full picture stays flat: its edges would show. */
export const tilt = (s: IrStation, t: Tick): number => (s.full ? 0 : drift(s, t) * 3.2);

/** Places the two sets of a passage. `bars` are the coloured sheets some passages carry. */
export function passage(x: IrTransition, a: Set, b: Set, bars: HTMLElement[], t: Tick): void {
  const raw = clamp((t - x.start) / Math.max(1, x.end - x.start));
  const p = swift(raw);
  const [A, B] = [a.root.style, b.root.style];
  const { w, h } = STAGE;
  const under = (first: Set, second: Set) => { first.root.style.zIndex = '1'; second.root.style.zIndex = '2'; };
  const dim = (s: Set, v: number) => { s.veil.style.display = v > 0 ? '' : 'none'; s.veil.style.opacity = String(v); };
  const bar = (i: number, css: Partial<CSSStyleDeclaration>) => Object.assign(bars[i]!.style, { display: '', zIndex: '3' }, css);
  const side = b.s.index % 2 ? -1 : 1;
  under(a, b);
  switch (x.style) {
    case 'slide':
      A.transform = `translateX(${-side * w * p}px)`; B.transform = `translateX(${side * w * (1 - p)}px)`;
      break;
    case 'rise':
      A.transform = `translateY(${-h * p}px)`; B.transform = `translateY(${h * (1 - p)}px)`;
      break;
    case 'dive':
      // We go through the first picture and find the next one behind it.
      under(b, a);
      A.transform = `scale(${mix(1, 3.4, p * p)})`; A.opacity = String(1 - smooth((raw - 0.3) / 0.4));
      B.transform = `scale(${mix(0.7, 1, p)})`; dim(b, 0.6 * (1 - p));
      break;
    case 'card':
      under(b, a);
      A.transform = `perspective(2000px) translate(${-side * mix(0, 1500, Math.max(0, p - 0.35) / 0.65)}px,${mix(0, -120, p)}px) scale(${mix(1, 0.52, Math.min(1, p / 0.6))}) rotateY(${side * mix(0, 38, p)}deg) rotateZ(${-side * mix(0, 7, p)}deg)`;
      A.borderRadius = '28px'; A.boxShadow = '0 60px 120px rgba(5,8,18,.55)';
      B.transform = `scale(${mix(1.12, 1, p)})`; dim(b, 0.45 * (1 - p));
      break;
    case 'doors':
      B.clipPath = `inset(0 ${50 * (1 - p)}% 0 ${50 * (1 - p)}%)`; B.transform = `scale(${mix(1.18, 1, p)})`;
      A.transform = `scale(${mix(1, 1.06, p)})`; dim(a, 0.5 * p);
      for (const i of [0, 1]) bar(i, { left: `${w / 2 + (i ? 1 : -1) * (w / 2) * p * 1.02 - 13}px`, top: '0', width: '26px', height: `${h}px`, background: i ? '#E3A93C' : '#C83E2B', transform: '', clipPath: '', boxShadow: '0 0 60px rgba(5,8,18,.5)' });
      break;
    case 'window': {
      const m = 1 - p;
      B.clipPath = `inset(${36 * m}% ${34 * m}% ${26 * m}% ${34 * m}% round ${40 * m}px)`; B.transform = `translateY(${120 * m}px) scale(${mix(0.8, 1, p)})`;
      B.opacity = String(smooth(raw / 0.18));
      A.transform = `scale(${mix(1, 1.12, p)})`; dim(a, 0.6 * p);
      break;
    }
    case 'sheet': {
      const at = (d: number) => mix(-30, 130, clamp(p * 1.22 - d));
      const edge = at(0.12);
      B.clipPath = side > 0 ? `polygon(0 0, ${edge}% 0, ${edge - 16}% 100%, 0 100%)` : `polygon(100% 0, ${100 - edge}% 0, ${116 - edge}% 100%, 100% 100%)`;
      A.transform = `translateX(${side * 160 * p}px)`;
      [0, 1].forEach((i) => {
        const [lead, tail] = [at(i ? 0.06 : 0), at(i ? 0.12 : 0.06)];
        const poly = side > 0 ? `polygon(${tail}% 0, ${lead}% 0, ${lead - 16}% 100%, ${tail - 16}% 100%)` : `polygon(${100 - tail}% 0, ${100 - lead}% 0, ${116 - lead}% 100%, ${116 - tail}% 100%)`;
        bar(i, { left: '0', top: '0', width: `${w}px`, height: `${h}px`, background: i ? '#E3A93C' : '#C83E2B', clipPath: poly, transform: '', boxShadow: '' });
      });
      break;
    }
    case 'page':
      under(b, a);
      A.transformOrigin = side > 0 ? '0 50%' : '100% 50%';
      A.transform = `perspective(2600px) rotateY(${-side * 104 * p}deg)`; A.boxShadow = `${side * 40}px 0 90px rgba(5,8,18,.55)`;
      dim(a, 0.55 * p); dim(b, 0.5 * (1 - p));
      break;
  }
}

/** Back to a set simply standing in front of us. */
export function rest(s: Set): void {
  Object.assign(s.root.style, { transform: '', clipPath: '', opacity: '1', borderRadius: '0', boxShadow: '', zIndex: '1', transformOrigin: '50% 50%' });
  s.veil.style.display = 'none';
}

/** The sheet that closes a chapter and opens the next. */
export function curtain(bars: HTMLElement[], closing: number, opening: number): void {
  const p = closing > 0 ? swift(closing) : 1 - swift(opening);
  if (p <= 0) return;
  [0, 1].forEach((i) => {
    const q = clamp(p * 1.25 - (i ? 0.25 : 0)) * 124;
    const from = closing > 0;
    Object.assign(bars[i]!.style, { display: '', zIndex: '3', left: '0', top: '0', width: `${STAGE.w}px`, height: `${STAGE.h}px`, transform: '', boxShadow: '', background: i ? '#121A2E' : '#C83E2B',
      clipPath: from ? `polygon(0 0, ${q}% 0, ${q - 22}% 100%, 0 100%)` : `polygon(100% 0, ${100 - q}% 0, ${122 - q}% 100%, 100% 100%)` });
  });
}
