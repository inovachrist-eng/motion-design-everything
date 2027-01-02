import { AFFICHE, MONO } from './atelier/polices/polices.ts';
export const borne = (x: number, a = 0, b = 1) => Math.min(b, Math.max(a, x));
export const mix = (a: number, b: number, k: number) => a + (b - a) * k;
export const doux = (k: number) => { const x = borne(k); return x * x * (3 - 2 * x); };
export const sort = (k: number) => 1 - (1 - borne(k)) ** 4;
export const entre = (t: number, a: number, d: number) => borne((t - a) / d);
export type Police = 'affiche' | 'mono';
export const FAMILLE: Record<Police, string> = { affiche: AFFICHE, mono: MONO };
let c: CanvasRenderingContext2D | undefined;
/** Width of a text, in pixels, as it will be drawn. */
export function large(texte: string, px: number, police: Police = 'affiche', serre = police === 'affiche' ? -0.03 : 0): number {
  c ??= document.createElement('canvas').getContext('2d')!;
  c.font = `${police === 'affiche' ? 800 : 500} ${px}px "${FAMILLE[police]}"`;
  c.letterSpacing = `${serre * px}px`;
  return c.measureText(texte).width;
}
export const style = (px: number, police: Police, couleur: string): Record<string, unknown> => ({
  fontFamily: `"${FAMILLE[police]}"`, fontWeight: police === 'affiche' ? 800 : 500, fontSize: px, letterSpacing: police === 'affiche' ? '-0.03em' : 0,
  fontVariantLigatures: 'none', fontKerning: 'normal', color: couleur, whiteSpace: 'pre', lineHeight: 1,
});
/** How many letters are typed. A person does not type like a clock: the same small unevenness each time. */
export const frappes = (t: number, debut: number, cadence: number, n: number) => {
  let i = 0, quand = debut;
  while (i < n && t >= quand) { i++; quand += cadence * (0.75 + 0.5 * Math.abs(Math.sin(i * 12.9898) * 43758.5453 % 1)); }
  return i;
};
