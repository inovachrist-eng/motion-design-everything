import { useLayoutEffect, useRef } from 'react';

/** Un tracé SVG dans un carré de 100 × 100, centré en 50, 50. */
export interface Forme { d: string; couleur?: string; trait?: string; epaisseur?: number; opacite?: number }
export type Ctx = CanvasRenderingContext2D;

const traces = new Map<string, Path2D>();
const trace = (d: string) => { let p = traces.get(d); if (!p) { p = new Path2D(d); traces.set(d, p); } return p; };

/** Dessine l'objet, son centre en (x, y). */
export function dessiner(ctx: Ctx, formes: Forme[], x: number, y: number, taille: number, angle = 0) {
  ctx.save();
  ctx.translate(x, y); ctx.rotate(angle); ctx.scale(taille / 100, taille / 100); ctx.translate(-50, -50);
  ctx.lineCap = 'round'; ctx.lineJoin = 'round';
  const avant = ctx.globalAlpha;
  for (const f of formes) {
    ctx.globalAlpha = avant * (f.opacite ?? 1);
    if (f.couleur) { ctx.fillStyle = f.couleur; ctx.fill(trace(f.d)); }
    if (f.trait) { ctx.strokeStyle = f.trait; ctx.lineWidth = f.epaisseur ?? 3; ctx.stroke(trace(f.d)); }
  }
  ctx.restore();
}

export function toile(l: number, h: number): Ctx {
  const c = document.createElement('canvas');
  c.width = Math.ceil(l); c.height = Math.ceil(h);
  return c.getContext('2d')!;
}

/** L'objet dessiné une fois, pour être recopié des milliers de fois. `teinte` le recouvre d'une couleur. */
export function empreinte(formes: Forme[], taille: number, teinte?: { couleur: string; force: number }): HTMLCanvasElement {
  const g = toile(taille * 1.3, taille * 1.3);
  dessiner(g, formes, taille * 0.65, taille * 0.65, taille);
  if (teinte) { g.globalCompositeOperation = 'source-atop'; g.globalAlpha = teinte.force; g.fillStyle = teinte.couleur; g.fillRect(0, 0, taille * 2, taille * 2); }
  return g.canvas;
}
export function poser(ctx: Ctx, image: HTMLCanvasElement, x: number, y: number, taille: number, angle = 0) {
  const c = taille * 1.3;
  ctx.save(); ctx.translate(x, y); if (angle) ctx.rotate(angle); ctx.drawImage(image, -c / 2, -c / 2, c, c); ctx.restore();
}

/** La même couleur, invisible : un dégradé vers « transparent » passerait par le gris. */
export const vide = (couleur: string) => (couleur.startsWith('#') ? `${couleur.slice(0, 7)}00` : couleur.replace(')', ' / 0)'));
export const lueur = (ctx: Ctx, x: number, y: number, r: number, couleur: string, force: number) => {
  if (r <= 0 || force <= 0) return;
  const g = ctx.createRadialGradient(x, y, 0, x, y, r);
  g.addColorStop(0, couleur); g.addColorStop(1, vide(couleur));
  ctx.save(); ctx.globalAlpha *= Math.min(1, force); ctx.fillStyle = g; ctx.fillRect(x - r, y - r, r * 2, r * 2); ctx.restore();
};

/** Entre deux couleurs (`#rgb`, `#rrggbb`, `#rrggbbaa`, `rgb(...)`, `rgba(...)`). */
export function melange(a: string, b: string, k: number): string {
  const lire = (c: string): [number, number, number] => {
    const s = c.trim();
    if (s.startsWith('#')) {
      const hex = s.slice(1);
      if (hex.length === 3 || hex.length === 4) {
        return [parseInt(hex[0]! + hex[0]!, 16), parseInt(hex[1]! + hex[1]!, 16), parseInt(hex[2]! + hex[2]!, 16)];
      }
      if (hex.length >= 6) {
        return [parseInt(hex.slice(0, 2), 16), parseInt(hex.slice(2, 4), 16), parseInt(hex.slice(4, 6), 16)];
      }
    }
    const m = /^rgba?\(\s*([\d.]+)[,\s]+([\d.]+)[,\s]+([\d.]+)/i.exec(s);
    if (m) return [Number(m[1]), Number(m[2]), Number(m[3])];
    return [0, 0, 0];
  };
  const [u, v] = [lire(a), lire(b)];
  const t = Math.min(1, Math.max(0, k));
  return `rgb(${u.map((x, i) => Math.round(x + (v[i]! - x) * t)).join(' ')})`;
}
/** Toujours le même nombre entre 0 et 1 pour le même rang. */
export const sort = (n: number) => { const s = Math.sin(n * 127.1 + 11.7) * 43758.5453; return s - Math.floor(s); };

/** Une toile plein cadre, redessinée à chaque image. */
export function useToile(peindre: (ctx: Ctx, l: number, h: number) => void) {
  const ref = useRef<HTMLCanvasElement>(null);
  useLayoutEffect(() => {
    const c = ref.current;
    if (!c) return;
    const [l, h] = [c.clientWidth || window.innerWidth, c.clientHeight || window.innerHeight];
    if (c.width !== l || c.height !== h) { c.width = l; c.height = h; }
    const ctx = c.getContext('2d')!;
    ctx.setTransform(1, 0, 0, 1, 0, 0);
    ctx.globalAlpha = 1;
    ctx.globalCompositeOperation = 'source-over';
    ctx.filter = 'none';
    ctx.shadowBlur = 0;
    ctx.fontStretch = 'normal';
    ctx.letterSpacing = '0px';
    ctx.clearRect(0, 0, l, h);
    peindre(ctx, l, h);
  });
  return ref;
}
export const plein = { position: 'absolute', inset: 0, width: '100%', height: '100%' } as const;
