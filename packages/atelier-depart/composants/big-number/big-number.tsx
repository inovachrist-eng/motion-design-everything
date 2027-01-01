import { arrive, voyage } from '../rhythm/rhythm.ts';

/** « 1240 » s'écrit « 1 240 » ; un texte reste comme il est. */
const lisible = (v: string) => (/^\d+([.,]\d+)?$/.test(v) ? Number(v.replace(',', '.')).toLocaleString('fr-FR') : v);

export default function BigNumber({ t, valeur, signe, unite, size: taille = 420, color: couleur = '#ff5a1f', couleurUnite = '#ffffff', start: debut = 0.2, end: fin, arrivee = 'leve', relief = 0, couleurRelief = '#8f2a08', font: police = "Bahnschrift, 'Segoe UI', sans-serif", ombre }: { t: number; valeur: string; signe?: string; unite?: string; size?: number; color?: string; couleurUnite?: string; start?: number; end?: number; arrivee?: 'leve' | 'tombe' | 'deja-la'; relief?: number; couleurRelief?: string; font?: string; ombre?: string }) {
  const p = arrivee === 'deja-la' ? 1 : arrivee === 'tombe' ? Math.min(1, Math.max(0, (t - debut) / 0.42)) ** 3 : arrive(t, debut, 0.6);
  const choc = arrivee === 'tombe' && t > debut + 0.42 ? Math.exp(-(t - debut - 0.42) * 9) : 0;
  const u = arrive(t, debut + (arrivee === 'tombe' ? 0.5 : 0.22), 0.5);
  const sortie = fin === undefined ? 0 : voyage(t, fin, 0.45);
  // La taille demandée est celle du chiffre dessiné, pas de sa ligne.
  const px = taille / 0.7;
  const epais = Array.from({ length: Math.round(relief / 2) }, (_, i) => `${(i + 1) * 1.4}px ${(i + 1) * 2}px 0 ${couleurRelief}`);
  return (
    <div style={{ fontFamily: police, fontWeight: 700, whiteSpace: 'nowrap', opacity: 1 - sortie, transform: `translateY(${-sortie * 90}px)` }}>
      <div style={{ color: couleur, fontSize: px, lineHeight: 0.8, letterSpacing: '-0.02em', textShadow: [...epais, ...(ombre ? [`0 0 ${taille * 0.12}px ${ombre}`] : [])].join(', ') || undefined, opacity: arrivee === 'leve' ? Math.min(1, p * 1.5) : t >= debut || arrivee === 'deja-la' ? 1 : 0, transform: arrivee === 'tombe' ? `translateY(${(p - 1) * 1300 + choc * 16}px) scaleY(${1 - choc * 0.1})` : `translateY(${(1 - p) * 0.12}em) scale(${1 + 0.006 * Math.sin(t * 2)})`, transformOrigin: '50% 100%' }}>
        {lisible(String(valeur))}{signe && <span style={{ fontSize: '0.56em', marginLeft: '0.12em' }}>{signe}</span>}
      </div>
      {unite && <div style={{ color: couleurUnite, fontSize: Math.max(64, taille * 0.32), lineHeight: 1.08, marginTop: taille * 0.14, whiteSpace: 'pre-line', textShadow: ombre ? `0 0 30px ${ombre}, 0 0 12px ${ombre}` : undefined, opacity: u, transform: `translateY(${(1 - u) * 40}px)` }}>{unite}</div>}
    </div>
  );
}
