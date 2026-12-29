import { createElement } from 'react';
import { createRoot } from 'react-dom/client';
import { atelierFileUrl, pictureUrl } from '@services/api/client';
import type { AtelierCard } from '@services/api/types/AtelierCard';
import type { AtelierFilm } from '@services/api/types/AtelierFilm';
import type { AtelierKind } from '@services/api/types/AtelierKind';
import { iconOf } from './kinds';

/** Hue in degrees, strength from 0 (grey) to 1. */
export interface Tint { hue: number; strength: number }
export interface Poster { image?: HTMLImageElement; tint: Tint }
export const GREY: Tint = { hue: 230, strength: 0.05 };

/** The same colour, readable on a dark page as on a light one. */
export const tone = ({ hue, strength }: Tint, dark: boolean, alpha = 1, light = 0) => `hsl(${hue.toFixed(0)} ${(strength * 100).toFixed(0)}% ${(dark ? 66 : 44) + light}% / ${alpha})`;

/** The colour one keeps of a picture: the strong ones count, the dull ones do not. */
export function tintOf(pixels: Uint8ClampedArray): Tint {
  let [x, y, all, strong] = [0, 0, 0, 0];
  for (let i = 0; i < pixels.length; i += 4) {
    const [r, g, b] = [pixels[i], pixels[i + 1], pixels[i + 2]];
    const [top, low] = [Math.max(r, g, b), Math.min(r, g, b)];
    const span = top - low;
    if (span < 12) continue;
    const hue = (top === r ? ((g - b) / span) % 6 : top === g ? (b - r) / span + 2 : (r - g) / span + 4) * (Math.PI / 3);
    const weight = (span / top) * span;
    x += Math.cos(hue) * weight; y += Math.sin(hue) * weight; all += weight; strong += (span / top) * weight;
  }
  if (all < pixels.length * 0.4) return GREY;
  return { hue: ((Math.atan2(y, x) * 180) / Math.PI + 360) % 360, strength: Math.min(0.78, Math.max(0.35, strong / all)) };
}

export async function posterOf(film: AtelierFilm): Promise<Poster> {
  if (!film.has_video) return { tint: GREY };
  const image = new Image();
  image.src = pictureUrl(film);
  await image.decode();
  const small = Object.assign(document.createElement('canvas'), { width: 32, height: 18 }).getContext('2d', { willReadFrequently: true })!;
  small.drawImage(image, 0, 0, 32, 18);
  return { image, tint: tintOf(small.getImageData(0, 0, 32, 18).data) };
}

/** The sign of a kind as a picture. Drawn by the React already on the page: its server twin alone weighs more than this whole screen. */
export async function signOf(kind: AtelierKind, color: string) {
  const root = createRoot(document.createElement('div'));
  const svg = await new Promise<string>((done) => root.render(createElement(iconOf[kind], { size: 64, color, strokeWidth: 2.2, ref: (el: SVGSVGElement | null) => { if (el) done(el.outerHTML); } })));
  root.unmount();
  const image = new Image();
  image.src = `data:image/svg+xml,${encodeURIComponent(svg)}`;
  await image.decode();
  return image;
}

export const PICTURE = /\.(webp|jpe?g|png|svg)$/i;
/** The picture that shows an item: its own, else that of the last film it served in. */
export function pictureOf(card: AtelierCard, films: AtelierFilm[]): string | undefined {
  if (card.show && PICTURE.test(card.show)) return atelierFileUrl(card);
  const film = films.find((f) => f.has_video && card.films.includes(f.id));
  return film && card.kind === 'composant' ? pictureUrl(film) : undefined;
}

/** Its summary is already written in the picture: no need to say it twice. */
export const saysItself = (card: AtelierCard) => card.kind === 'lecon' || card.kind === 'skill';
