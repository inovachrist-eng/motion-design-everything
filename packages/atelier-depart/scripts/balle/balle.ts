import { type Ctx, melange, vide } from '../drawing/drawing.ts';

/** Une boule lisse, éclairée d'en haut à gauche : reflet doux, ombre propre, lumière qui remonte du sol. `ecrase` : 0 au repos, 0,4 au choc. */
export function balle(c: Ctx, x: number, y: number, r: number, couleur: string, sol = '#f4ede0', ecrase = 0, plat = 0) {
  if (r <= 0) return;
  c.save(); c.translate(x, y + r * ecrase); c.scale(1 + ecrase * 0.55, 1 - ecrase);
  const rond = () => { c.beginPath(); c.arc(0, 0, r, 0, Math.PI * 2); c.fill(); };
  c.fillStyle = couleur; rond();
  if (plat < 1) {
    c.globalAlpha *= 1 - plat;
    let g = c.createRadialGradient(-r * 0.36, -r * 0.42, r * 0.05, -r * 0.12, -r * 0.14, r * 1.22);
    const [clair, sombre] = [melange(couleur, '#ffffff', 0.42), melange(couleur, '#1c0618', 0.62)];
    g.addColorStop(0, clair); g.addColorStop(0.32, couleur); g.addColorStop(0.66, melange(couleur, '#1c0618', 0.26)); g.addColorStop(1, sombre);
    c.fillStyle = g; rond();
    g = c.createRadialGradient(r * 0.1, r * 1.25, r * 0.2, r * 0.1, r * 1.0, r * 0.95);
    g.addColorStop(0, sol); g.addColorStop(1, vide(sol));
    c.globalAlpha *= 0.42; c.fillStyle = g; rond(); c.globalAlpha /= 0.42;
    g = c.createRadialGradient(-r * 0.4, -r * 0.47, 0, -r * 0.4, -r * 0.47, r * 0.3);
    g.addColorStop(0, '#ffffff'); g.addColorStop(0.35, '#ffffffb0'); g.addColorStop(1, '#ffffff00');
    c.fillStyle = g; rond();
  }
  c.restore();
}

/** Son ombre au sol : nette et sombre au contact, large et pâle quand elle monte. `haut` : distance au sol en rayons. */
export function ombreAuSol(c: Ctx, x: number, sol: number, r: number, haut: number, encre = '#2a1a10') {
  const e = 1 + Math.max(0, haut) * 0.35, f = 0.55 / (1 + Math.max(0, haut) * 1.1);
  c.save(); c.translate(x + r * 0.16 * e, sol); c.scale(1.25 * e, 0.2 * e);
  const g = c.createRadialGradient(0, 0, 0, 0, 0, r * 1.25);
  g.addColorStop(0, encre); g.addColorStop(0.35, melange(encre, encre, 0).replace(')', ' / 0.6)')); g.addColorStop(1, vide(encre));
  c.globalAlpha *= f; c.fillStyle = g; c.fillRect(-r * 1.3, -r * 1.3, r * 2.6, r * 2.6); c.restore();
}

/** Hauteur d'un rebond, en part de son sommet : 0 au début et à la fin, 1 au milieu. */
export const saut = (t: number, de: number, a: number) => { const k = Math.min(1, Math.max(0, (t - de) / (a - de))); return 4 * k * (1 - k); };
