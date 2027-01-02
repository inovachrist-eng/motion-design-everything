import type { Ctx } from '../drawing/drawing.ts';

export const borne = (x: number, a = 0, b = 1) => Math.min(b, Math.max(a, x));
export const mix = (a: number, b: number, k: number) => a + (b - a) * k;

/** Une suite de nombres entre 0 et 1, toujours la même pour la même graine. */
export function aleatoire(graine: number): () => number {
  let a = graine >>> 0;
  return () => {
    a = (a + 0x6d2b79f5) >>> 0;
    let x = Math.imul(a ^ (a >>> 15), 1 | a);
    x = (x + Math.imul(x ^ (x >>> 7), 61 | x)) ^ x;
    return ((x ^ (x >>> 14)) >>> 0) / 4294967296;
  };
}

/** Un coup : 1 à l'instant même, puis il retombe. `vif` : plus grand, plus court. */
export const coup = (t: number, debut: number, vif = 7) => (t < debut ? 0 : Math.exp(-vif * (t - debut)));
/** Une chute qui arrive à 1 à l'instant `fin` : lente au départ, rapide à l'impact. */
export const tombe = (t: number, fin: number, duree: number) => borne((t - fin + duree) / duree) ** 2;
/** Écrasement qui rebondit et se calme : 0 au repos, 1 au choc. */
export const mou = (t: number, choc: number, raideur = 26) => (t < choc ? 0 : Math.exp(-7 * (t - choc)) * Math.cos(raideur * (t - choc)));

let essai: Ctx | undefined;
/**
 * Le vrai flou de mouvement : la même image dessinée à plusieurs instants, pendant que l'obturateur est ouvert.
 * `dessin` reçoit une toile vide et l'instant à dessiner. `pas` : 1 quand rien ne va vite, 12 à 16 pour une claque.
 */
export function flou(ctx: Ctx, t: number, dessin: (c: Ctx, t: number) => void, pas = 10, obturateur = 1 / 60, bornes?: [number, number]) {
  if (pas <= 1 || obturateur <= 0) { dessin(ctx, bornes ? borne(t, bornes[0], bornes[1]) : t); return; }
  const { width: l, height: h } = ctx.canvas;
  if (!essai) essai = document.createElement('canvas').getContext('2d')!;
  if (essai.canvas.width !== l || essai.canvas.height !== h) { essai.canvas.width = l; essai.canvas.height = h; }
  // Seize bits par couleur : la somme de douze images reste exacte, sans marches.
  const somme = accumulation(l, h);
  somme.setTransform(1, 0, 0, 1, 0, 0); somme.globalAlpha = 1; somme.clearRect(0, 0, l, h);
  somme.globalCompositeOperation = 'lighter';
  for (let i = 0; i < pas; i++) {
    const raw = t + ((i + 0.5) / pas - 0.5) * obturateur;
    const sampleT = bornes ? borne(raw, bornes[0], bornes[1]) : raw;
    essai.save(); essai.clearRect(0, 0, l, h);
    dessin(essai, sampleT);
    essai.restore();
    somme.globalAlpha = 1 / pas;
    somme.drawImage(essai.canvas, 0, 0);
  }
  ctx.save(); ctx.setTransform(1, 0, 0, 1, 0, 0); ctx.drawImage(somme.canvas, 0, 0); ctx.restore();
}
let accu: Ctx | undefined;
function accumulation(l: number, h: number): Ctx {
  if (!accu || accu.canvas.width !== l || accu.canvas.height !== h) {
    const c = document.createElement('canvas'); c.width = l; c.height = h;
    accu = c.getContext('2d', { colorType: 'float16' } as CanvasRenderingContext2DSettings)!;
  }
  return accu;
}

export interface Lettre { signe: string; x: number; cx: number; largeur: number }
export interface Mot { lettres: Lettre[]; largeur: number; hauteur: number; taille: number; police: string; fontStretch: CanvasFontStretch; letterSpacing: string }
export interface Ecriture { police: string; poids?: number; largeur?: number; serre?: number }
const ETROIT: [number, CanvasFontStretch][] = [[81, 'extra-condensed'], [94, 'condensed'], [99, 'semi-condensed']];

/** Mesure et rend la place de chaque lettre, centrée sur 0. Sauvegarde et restaure l'état du contexte. `cadre` : la largeur à remplir, sans dépasser `taille`. */
export function composer(ctx: Ctx, texte: string, taille: number, e: Ecriture, cadre = Infinity): Mot {
  ctx.save();
  try {
    const poser = (px: number) => {
      ctx.font = `${e.poids ?? 800} ${px}px "${e.police}"`;
      ctx.fontStretch = ETROIT.find(([max]) => (e.largeur ?? 100) <= max)?.[1] ?? 'normal';
      ctx.letterSpacing = `${(e.serre ?? 0.004) * px}px`;
      return ctx.measureText(texte).width;
    };
    let largeur = poser(taille);
    if (largeur > cadre) { taille *= cadre / largeur; largeur = poser(taille); }
    const serre = (e.serre ?? 0.004) * taille;
    largeur -= serre;
    let debut = '';
    const lettres = [...texte].map((signe) => {
      const avant = ctx.measureText(debut + signe).width - ctx.measureText(signe).width;
      debut += signe;
      const x = avant - largeur / 2;
      const w = ctx.measureText(signe).width - serre;
      return { signe, x, cx: x + w / 2, largeur: w };
    });
    const hauteur = ctx.measureText('H').actualBoundingBoxAscent;
    return { lettres, largeur, hauteur, taille, police: ctx.font, fontStretch: ctx.fontStretch, letterSpacing: ctx.letterSpacing };
  } finally {
    ctx.restore();
  }
}
/** Une lettre, posée par son milieu en bas : (0, 0) est le point qui touche le sol. */
export const lettre = (c: Ctx, l: Lettre, trait = false) => { if (trait) c.strokeText(l.signe, -l.largeur / 2, 0); else c.fillText(l.signe, -l.largeur / 2, 0); };
