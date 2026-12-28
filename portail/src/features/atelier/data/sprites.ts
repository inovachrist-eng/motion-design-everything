import { createElement } from 'react';
import { createRoot } from 'react-dom/client';
import type { AtelierKind } from '@services/api/types/AtelierKind';
import { colorOf, iconOf } from './kinds';

const SIZE = 160;
export interface Sprites { sharp: HTMLCanvasElement; soft: HTMLCanvasElement; glow: HTMLCanvasElement }

const canvas = (size = SIZE) => Object.assign(document.createElement('canvas'), { width: size, height: size });
const mix = (hex: string, with_: number, share: number) => { const n = parseInt(hex.slice(1), 16); const c = [n >> 16, (n >> 8) & 255, n & 255].map((v) => Math.round(v + (with_ - v) * share)); return `rgb(${c.join(' ')})`; };

async function icon(kind: AtelierKind, color: string) {
  // Drawn by the React already on the page: its server twin alone weighs more than this whole screen.
  const root = createRoot(document.createElement('div'));
  const svg = await new Promise<string>((done) => root.render(createElement(iconOf[kind], { size: 64, color, strokeWidth: 2, ref: (el: SVGSVGElement | null) => { if (el) done(el.outerHTML); } })));
  root.unmount();
  const img = new Image();
  img.src = `data:image/svg+xml,${encodeURIComponent(svg)}`;
  await img.decode();
  return img;
}

/** A lit ball with its sign, painted once; the network then only lays pictures down. `soft` is the same, out of focus. */
export async function paint(kind: AtelierKind, proven: boolean): Promise<Sprites> {
  const color = colorOf[kind];
  const [sharp, soft, glow] = [canvas(), canvas(), canvas()];
  const g = sharp.getContext('2d')!;
  const [c, r] = [SIZE / 2, SIZE * 0.4];
  const body = g.createRadialGradient(c - r * 0.4, c - r * 0.5, r * 0.05, c, c, r);
  if (proven) { body.addColorStop(0, mix(color, 255, 0.72)); body.addColorStop(0.36, color); body.addColorStop(1, mix(color, 0, 0.62)); }
  else { body.addColorStop(0, mix(color, 20, 0.45)); body.addColorStop(0.5, mix(color, 14, 0.76)); body.addColorStop(1, mix(color, 8, 0.9)); }
  g.fillStyle = body; g.beginPath(); g.arc(c, c, r, 0, 7); g.fill();
  // Light coming from behind, on the lower right edge.
  g.lineWidth = SIZE * 0.022; g.strokeStyle = mix(color, 255, proven ? 0.55 : 0.2); g.beginPath(); g.arc(c, c, r - g.lineWidth / 2, -0.35, 1.75); g.stroke();
  g.globalAlpha = 0.5; g.beginPath(); g.arc(c, c, r - g.lineWidth / 2, 1.75, 5.93); g.lineWidth = SIZE * 0.008; g.stroke(); g.globalAlpha = 1;
  const s = SIZE * 0.36;
  g.drawImage(await icon(kind, proven ? '#0b0d16' : mix(color, 255, 0.45)), c - s / 2, c - s / 2, s, s);
  const b = soft.getContext('2d')!; b.filter = 'blur(5px)'; b.drawImage(sharp, 0, 0);
  const l = glow.getContext('2d')!; const halo = l.createRadialGradient(c, c, 0, c, c, c); halo.addColorStop(0, mix(color, 255, 0.35)); halo.addColorStop(0.35, color); halo.addColorStop(1, 'transparent'); l.fillStyle = halo; l.fillRect(0, 0, SIZE, SIZE);
  return { sharp, soft, glow };
}
