const borne = (x: number) => Math.min(1, Math.max(0, x));

/** De 0 à 1, vite puis doucement. */
export const arrive = (t: number, debut = 0, duree = 0.7) => 1 - (1 - borne((t - debut) / duree)) ** 4;
/** De 0 à 1, doux aux deux bouts. */
export const voyage = (t: number, debut = 0, duree = 1.2) => { const x = borne((t - debut) / duree); return x * x * x * (x * (6 * x - 15) + 10); };
/** Dépasse 1 de peu, puis s'y pose. */
export const ressort = (t: number, debut = 0, vitesse = 9) => { const x = Math.max(0, t - debut); return 1 - Math.exp(-vitesse * 0.62 * x) * Math.cos(vitesse * 0.78 * x); };
/** Entre -1 et 1. */
export const souffle = (t: number, periode = 8, decalage = 0) => Math.sin(((t + decalage) / periode) * Math.PI * 2);
