import { arrive } from '../rythme/rythme.ts';

const nu = (m: string) => m.toLowerCase().replace(/[^\p{L}\p{N}]/gu, '');

export function MotsPortes({ t, phrase, fort, moments, debut = 0.2, taille = 132, couleur = 'currentColor', accent = '#ff6a3d', police = 'inherit', largeur = 1400 }: { t: number; phrase: string; fort?: string; moments?: number[]; debut?: number; taille?: number; couleur?: string; accent?: string; police?: string; largeur?: number }) {
  return (
    <p style={{ margin: 0, maxWidth: largeur, fontFamily: police, fontWeight: 750, fontSize: taille, lineHeight: 1.02, letterSpacing: '-0.035em', color: couleur, textWrap: 'balance' }}>
      {phrase.split(/\s+/).map((mot, i) => {
        const p = arrive(t, (moments?.[i] ?? debut + i * 0.09) - 0.06, 0.62);
        return (
          <span key={i}>
            <span style={{ display: 'inline-block', opacity: Math.min(1, p * 1.6), filter: p < 1 ? `blur(${(1 - p) * 14}px)` : undefined, transform: `translateY(${(1 - p) * 0.42}em) rotate(${(1 - p) * 3}deg)`, transformOrigin: '0 100%', color: fort && nu(mot) === nu(fort) ? accent : undefined }}>{mot}</span>{' '}
          </span>
        );
      })}
    </p>
  );
}

export default MotsPortes;
