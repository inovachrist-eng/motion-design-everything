import { type Ctx, plein, useToile } from '../dessin/dessin.ts';
import { borne, composer, coup, flou, lettre } from '../gestes/gestes.ts';
import { AFFICHE, usePolices } from '../polices/polices.ts';
import { arrive } from '../rythme/rythme.ts';

interface Reglages {
  mots?: { mot: string; a: number }[]; words?: { mot: string; a: number }[];
  debut?: number; start?: number;
  vitesse?: number; speed?: number;
  accelere?: number; tour?: number;
  forme?: 'rond' | 'carre' | 'mixte';
  couleurs?: string[]; colors?: string[];
  ecart?: number; decalage?: number;
  police?: string; font?: string;
  taille?: number; size?: number;
  obturateur?: number; shutter?: number;
  encre?: string; ink?: string;
  ouvre?: number; open?: number;
  ferme?: number; close?: number;
  couleurFin?: string; endColor?: string;
}

/** Le mot séparé en rouge, vert et bleu, qui se recolle : le coup du temps fort. */
export function eclatCouleur(c: Ctx, force: number, dessin: (c: Ctx) => void, encre: string) {
  if (force < 0.004) { c.fillStyle = encre; dessin(c); return; }
  const d = force * c.canvas.width * 0.012;
  for (const [x, y, teinte] of [[-d, 0, '#ff2a2a'], [d, d * 0.35, '#20e3ff']] as const) { c.save(); c.translate(x, y); c.globalAlpha *= 0.85; c.fillStyle = teinte; dessin(c); c.restore(); }
  c.fillStyle = encre; dessin(c);
}

export function dessinerTunnel(ctx: Ctx, t: number, r: Reglages) {
  const mots = r.mots ?? r.words ?? [];
  const debut = r.debut ?? r.start ?? 0;
  const vitesse = r.vitesse ?? r.speed ?? 1.5;
  const accelere = r.accelere ?? 0;
  const tour = r.tour ?? 0.16;
  const forme = r.forme ?? 'mixte';
  const couleurs = r.couleurs ?? r.colors ?? ['#ff3b1f', '#17130f', '#ffc93c', '#2b37ff', '#fff6e6'];
  const ecart = r.ecart ?? 1.55;
  const decalage = r.decalage ?? 0.06;
  const police = r.police ?? r.font ?? AFFICHE;
  const taille = r.taille ?? r.size ?? 420;
  const encre = r.encre ?? r.ink ?? '#ffffff';
  const ouvre = r.ouvre ?? r.open;
  const ferme = r.ferme ?? r.close;
  const couleurFin = r.couleurFin ?? r.endColor ?? '#f4ede0';
  const [l, h] = [ctx.canvas.width, ctx.canvas.height];
  const q = Math.max(0, t - debut);
  const avance = vitesse * q + 0.5 * accelere * q * q;
  const n = 15;
  // Il s'ouvre comme un œil au milieu de la scène d'avant, et se ferme sur une dernière forme qui devient le fond de la suivante.
  const loin = Math.hypot(l, h) / 2;
  const oeil = ouvre === undefined ? 1 : borne((t - ouvre) / 0.42) ** 2.6;
  if (oeil <= 0) return;
  if (oeil < 1) { ctx.beginPath(); ctx.arc(l / 2, h / 2, loin * oeil, 0, Math.PI * 2); ctx.clip(); }
  ctx.fillStyle = couleurs[(((Math.floor(-avance) - n) % couleurs.length) + couleurs.length) % couleurs.length]!; ctx.fillRect(0, 0, l, h);
  // De la plus grande à la plus petite : chaque forme est `ecart` fois plus grande que celle qu'elle contient. Le zoom ne finit jamais.
  for (let i = 0; i < n; i++) {
    const frac = avance - Math.floor(avance);
    const e = ecart ** (n - i + frac - 9.2);
    const cote = e * h;
    if (cote < 2) break;
    const id = Math.floor(avance) + i;
    const profond = 1 / (0.55 + e);
    ctx.save();
    ctx.translate(l / 2 + Math.sin(q * 1.3 + i * 0.25) * decalage * h * profond, h / 2 + Math.cos(q * 1.7 + i * 0.25) * decalage * 0.7 * h * profond);
    ctx.rotate((id * 0.18 + q * tour * 2) * (forme === 'rond' ? 0 : 1));
    const rond = forme === 'rond' || (forme === 'mixte' && id % 2 === 0) ? 0.5 : 0.24;
    const tracer = (x: number) => { ctx.beginPath(); ctx.roundRect(-x / 2, -x / 2, x, x, x * rond); ctx.fill(); };
    // Une ombre autour de chaque bord : on regarde dans un puits, pas une cible. Des voiles empilés coûtent bien moins qu'un flou.
    ctx.fillStyle = 'rgb(0 0 0 / 0.045)';
    for (let v = 10; v > 0; v--) tracer(cote * (1 + 0.014 * v));
    ctx.fillStyle = couleurs[id % couleurs.length]!; tracer(cote); ctx.restore();
  }
  const fini = ferme === undefined ? 0 : borne((t - ferme) / 0.5);
  const fermer = () => { if (fini > 0) { ctx.fillStyle = couleurFin; ctx.beginPath(); ctx.arc(l / 2, h / 2, loin * 1.02 * fini ** 3, 0, Math.PI * 2); ctx.fill(); } };
  const rangMot = mots.findLastIndex((m) => t >= m.a);
  const m = mots[rangMot];
  if (!m) { fermer(); return; }
  const p = arrive(t, m.a, 0.35), fin = mots[rangMot + 1]?.a;
  const part = fin === undefined ? 0 : borne((t - fin + 0.1) / 0.1) ** 2;
  ctx.save(); ctx.translate(l / 2, h / 2);
  const s = (0.35 + 0.65 * p) * (1 + 0.05 * (t - m.a)) * (1 + part * 1.6); ctx.scale(s, s); ctx.globalAlpha = 1 - part;
  const mot = composer(ctx, m.mot, taille * (h / 1080), { police, poids: 800, largeur: 86 }, l * 0.84);
  ctx.font = mot.police; ctx.fontStretch = mot.fontStretch; ctx.letterSpacing = mot.letterSpacing;
  const ecrire = (c: Ctx) => mot.lettres.forEach((x) => { c.save(); c.translate(x.x + x.largeur / 2, mot.hauteur / 2); lettre(c, x); c.restore(); });
  // Le mot flotte devant le puits.
  ctx.fillStyle = 'rgb(0 0 0 / 0.07)';
  for (let v = 1; v <= 9; v++) { ctx.save(); ctx.translate(v * 1.2, v * 3.4); ecrire(ctx); ctx.restore(); }
  eclatCouleur(ctx, coup(t, m.a, 9), ecrire, encre);
  ctx.restore();
  fermer();
}

export default function TunnelDeFormes({ t, duree, duration, ...r }: Reglages & { t: number; duree?: number; duration?: number }) {
  usePolices();
  const fin = duree ?? duration ?? Infinity;
  const ref = useToile((ctx) => flou(ctx, t, (c, s) => dessinerTunnel(c, s, r), 8, r.obturateur ?? r.shutter ?? 1 / 60, [r.debut ?? r.start ?? 0, fin]));
  return <canvas ref={ref} style={plein} />;
}
