import { type Ctx, plein, useToile } from '../dessin/dessin.ts';
import { borne, composer, coup, type Ecriture, flou, lettre, mix, type Mot, mou, tombe } from '../gestes/gestes.ts';
import { AFFICHE, usePolices } from '../polices/polices.ts';
import { arrive, ressort } from '../rythme/rythme.ts';

export type Geste = 'claque' | 'tombe' | 'coupe' | 'etire' | 'tourne' | 'leve' | 'resserre';
export type GestureEn = 'slam' | 'drop' | 'slice' | 'stretch' | 'spin' | 'rise' | 'snap';
const GESTURE_MAP: Record<GestureEn, Geste> = { slam: 'claque', drop: 'tombe', slice: 'coupe', stretch: 'etire', spin: 'tourne', rise: 'leve', snap: 'resserre' };
interface Reglages {
  mot?: string; word?: string;
  geste?: Geste | GestureEn; gesture?: Geste | GestureEn;
  debut?: number; start?: number;
  fin?: number; end?: number;
  taille?: number; size?: number;
  cadre?: number; frame?: number;
  largeur?: number; width?: number;
  x?: number; y?: number;
  couleur?: string; color?: string;
  accent?: string;
  fond?: string; background?: string;
  police?: string; font?: string;
  poids?: number; weight?: number;
  obturateur?: number; shutter?: number;
}

type Dessin = (c: Ctx, q: number, m: Mot, o: { couleur: string; accent: string; ecrit: Ecriture; mot: string }) => void;
const debout = (c: Ctx, m: Mot, f: (l: Mot['lettres'][number], i: number) => void) => m.lettres.forEach((l, i) => { c.save(); c.translate(l.x + l.largeur / 2, m.hauteur / 2); f(l, i); c.restore(); });

/** Chaque geste montre ce que dit le mot. `q` : les secondes depuis son début ; l'impact est à 0. */
const GESTES: Record<Geste, Dessin> = {
  claque(c, q, m, o) {
    if (q < -0.16) return;
    const k = tombe(q, 0, 0.16);
    // L'onde du choc : le contour du mot part vers nous et s'efface.
    for (let i = 0; i < 3; i++) {
      const p = arrive(q, 0.01 + i * 0.05, 0.75);
      if (q <= 0 || p >= 1) continue;
      c.save(); c.scale(1 + p * (0.34 + i * 0.3), 1 + p * (0.34 + i * 0.3)); c.globalAlpha = (1 - p) ** 1.4; c.strokeStyle = o.accent; c.lineWidth = m.taille * 0.018;
      debout(c, m, (l) => lettre(c, l, true)); c.restore();
    }
    const s = mix(4.2, 1, k) * (1 - 0.05 * mou(q, 0, 34));
    c.rotate(mix(-0.2, -0.045, k) + 0.045 * arrive(q, 0, 0.5) + 0.012 * mou(q, 0, 40)); c.scale(s, s); c.globalAlpha = borne((q + 0.16) / 0.05); c.fillStyle = o.couleur;
    debout(c, m, (l) => lettre(c, l));
  },
  tombe(c, q, m, o) {
    c.fillStyle = o.couleur;
    debout(c, m, (l, i) => {
      const choc = i * 0.055;
      const k = tombe(q, choc, 0.3);
      if (k <= 0) return;
      const e = 0.42 * mou(q, choc) * (i % 2 ? 0.8 : 1);
      c.translate(0, -(1 - k) * 1150); c.rotate((1 - k) * (i % 2 ? 0.5 : -0.4)); c.scale(1 + e * 0.6, 1 - e);
      lettre(c, l);
    });
  },
  coupe(c, q, m, o) {
    if (q < 0) return;
    c.fillStyle = o.couleur;
    // Trois lames en biais, qui se recollent d'un coup sec.
    const [w, h, n] = [m.largeur * 0.75, m.hauteur * 1.3, 4];
    const ouvert = (1 - arrive(q, 0.05, 0.34)) + 0.1 * coup(q, 0.42, 12) * (q > 0.42 ? 1 : 0);
    for (let i = 0; i < n; i++) {
      const [a, b] = [-w + (2 * w * i) / n, -w + (2 * w * (i + 1)) / n];
      const sens = i % 2 ? 1 : -1;
      c.save(); c.translate(sens * -0.2 * h * ouvert, sens * h * 0.8 * ouvert);
      c.beginPath(); c.moveTo(a + h * 0.3 - 0.6, -h); c.lineTo(b + h * 0.3 + 0.6, -h); c.lineTo(b - h * 0.3 + 0.6, h); c.lineTo(a - h * 0.3 - 0.6, h); c.closePath(); c.clip();
      c.fillStyle = ouvert > 0.02 && i % 2 ? o.accent : o.couleur;
      debout(c, m, (l) => lettre(c, l)); c.restore();
    }
  },
  etire(c, q, m, o) {
    if (q < 0) return;
    c.fillStyle = o.couleur;
    // Une vague tire chaque lettre vers le haut, le mot garde les pieds au sol et sa largeur.
    const larg = m.lettres.map((_, i) => 1 + 0.55 * Math.sin(Math.min(q, 1.4) * 9 - i * 0.9) * Math.exp(-2.1 * q));
    const total = m.lettres.reduce((s, l, i) => s + l.largeur * larg[i]!, 0);
    const aise = m.lettres.reduce((s, l) => s + l.largeur, 0) / total;
    let x = -m.largeur / 2;
    m.lettres.forEach((l, i) => {
      const e = larg[i]! * aise;
      c.save(); c.translate(x + (l.largeur * e) / 2, m.hauteur / 2);
      c.scale(e, arrive(q, i * 0.03, 0.3) * (1 + 0.95 * (1 - e) + 0.5 * coup(q, i * 0.03, 5) * (q > i * 0.03 ? 1 : 0)));
      lettre(c, l); c.restore(); x += (l.largeur * e * m.largeur) / m.lettres.reduce((s, y) => s + y.largeur, 0);
    });
  },
  tourne(c, q, m, o) {
    if (q < 0) return;
    debout(c, m, (l, i) => {
      const a = (1 - ressort(q, i * 0.045, 7)) * Math.PI * 1.5;
      const face = Math.cos(a), cote = Math.sin(a);
      // L'épaisseur d'abord, puis la face : la lettre est un bloc qui pivote.
      c.fillStyle = o.accent;
      const e = m.taille * 0.13 * cote;
      for (let k = 14; k > 0; k--) { c.save(); c.translate((e * k) / 14, 0); c.scale(Math.abs(face) < 0.02 ? 0.02 : face, 1); lettre(c, l); c.restore(); }
      c.fillStyle = o.couleur; c.scale(Math.abs(face) < 0.02 ? 0.02 : face, 1); lettre(c, l);
    });
  },
  leve(c, q, m, o) {
    c.fillStyle = o.couleur;
    c.beginPath(); c.rect(-m.largeur, -m.hauteur * 0.58, m.largeur * 2, m.hauteur * 1.16); c.clip();
    debout(c, m, (l, i) => { const p = arrive(q, i * 0.04, 0.55); c.translate(0, (1 - p) * m.hauteur * 1.3); c.rotate((1 - p) * 0.22); lettre(c, l); });
  },
  resserre(c, q, m, o) {
    if (q < 0) return;
    const p = arrive(q, 0, 0.8);
    c.fillStyle = o.couleur; c.globalAlpha = borne(q / 0.12);
    m.lettres.forEach((l) => { const x = l.x + l.largeur / 2; c.save(); c.translate(x * mix(2.6, 1, p), m.hauteur / 2); c.scale(mix(1.25, 1, p), mix(1.25, 1, p)); lettre(c, l); c.restore(); });
  },
};
/** Au bout de ce temps, plus rien ne va vite : une seule image suffit. */
const CALME = 1.1;

export function dessinerMot(ctx: Ctx, t: number, r: Reglages) {
  const mot = r.mot ?? r.word ?? '';
  const rawGeste = r.geste ?? r.gesture ?? 'claque';
  const geste: Geste = (rawGeste in GESTURE_MAP ? GESTURE_MAP[rawGeste as GestureEn] : rawGeste) as Geste;
  const debut = r.debut ?? r.start ?? 0;
  const fin = r.fin ?? r.end;
  const taille = r.taille ?? r.size ?? 640;
  const cadre = r.cadre ?? r.frame ?? 0.86;
  const largeur = r.largeur ?? r.width ?? 86;
  const couleur = r.couleur ?? r.color ?? '#17130f';
  const accent = r.accent ?? '#ff4a1c';
  const police = r.police ?? r.font ?? AFFICHE;
  const poids = r.poids ?? r.weight ?? 800;
  const obturateur = r.obturateur ?? r.shutter ?? 1 / 60;
  const [l, h] = [ctx.canvas.width, ctx.canvas.height];
  const ecrit: Ecriture = { police, poids, largeur };
  const q0 = t - debut;
  const part = fin === undefined ? 0 : borne((t - fin) / 0.18) ** 3;
  if (part >= 1) return;
  const vite = q0 < CALME || part > 0;
  flou(ctx, t, (c, s) => {
    const sortie = fin === undefined ? 0 : borne((s - fin) / 0.18) ** 3;
    c.save(); c.translate(l * (r.x ?? 0.5), h * (r.y ?? 0.5));
    // Il sort en venant vers nous : la scène suivante naît derrière lui.
    if (sortie) { c.globalAlpha = 1 - sortie; c.scale(1 + sortie * 3, 1 + sortie * 3); }
    const m = composer(c, mot, taille * (h / 1080), ecrit, l * cadre);
    c.font = m.police; c.fontStretch = m.fontStretch; c.letterSpacing = m.letterSpacing;
    c.lineJoin = 'round';
    GESTES[geste](c, s - debut, m, { couleur, accent, ecrit, mot });
    c.restore();
  }, vite ? 12 : 1, obturateur, [debut, fin ?? Infinity]);
}

export default function MotQuiAgit({ t, fond, background, ...r }: Reglages & { t: number }) {
  usePolices();
  const bg = fond ?? background;
  const ref = useToile((ctx) => { if (bg) { ctx.fillStyle = bg; ctx.fillRect(0, 0, ctx.canvas.width, ctx.canvas.height); } dessinerMot(ctx, t, r); });
  return <canvas ref={ref} style={plein} />;
}
