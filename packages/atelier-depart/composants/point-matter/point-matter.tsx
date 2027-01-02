import { useMemo } from 'react';
import { arrive, souffle, voyage } from '../rhythm/rhythm.ts';

const DOR = Math.PI * (3 - Math.sqrt(5));

export function PointMatter({ t, total = 400, parts, regroupe = 1.5, width: largeur = 1920, height: hauteur = 1080, grain = 9 }: { t: number; total?: number; parts: { part: number; couleur: string }[]; regroupe?: number; width?: number; height?: number; grain?: number }) {
  const points = useMemo(() => {
    let avant = 0;
    return parts.flatMap(({ part, couleur }, g) => {
      const n = Math.round(total * part);
      const rang = avant;
      avant += n;
      const cx = (largeur * (g + 1)) / (parts.length + 1);
      return Array.from({ length: n }, (_, i) => {
        const tout = Math.sqrt((rang + i + 0.5) / total);
        // Mélangés d'abord en un seul nuage, puis chacun dans sa masse.
        const a = (rang + i) * DOR * 7;
        const r = Math.sqrt(i + 0.5) * grain * 1.5;
        return { couleur, x0: largeur / 2 + Math.cos(a) * tout * largeur * 0.4, y0: hauteur / 2 + Math.sin(a) * tout * hauteur * 0.4, x1: cx + Math.cos(i * DOR) * r, y1: hauteur / 2 + Math.sin(i * DOR) * r, retard: tout * 0.5 };
      });
    });
  }, [parts, total, largeur, hauteur, grain]);
  return (
    <svg viewBox={`0 0 ${largeur} ${hauteur}`} style={{ position: 'absolute', inset: 0, width: '100%', height: '100%' }}>
      {points.map((p, i) => {
        const v = voyage(t, regroupe + p.retard, 1.3);
        const vie = 1 - v * 0.8;
        return <circle key={i} cx={p.x0 + (p.x1 - p.x0) * v + souffle(t, 7, i) * 9 * vie} cy={p.y0 + (p.y1 - p.y0) * v + souffle(t, 9, i * 1.7) * 9 * vie} r={(grain / 2) * arrive(t, p.retard, 0.6)} fill={p.couleur} />;
      })}
    </svg>
  );
}

export default PointMatter;
