import type { ReactNode } from 'react';
import { souffle, voyage } from '../rhythm/rhythm.ts';

export interface Plan { z: number; contenu: ReactNode; flou?: number; opacite?: number }

/** Remplit son plan, visage ou sujet gardé au point donné. */
export function Photo({ src, centre = '50% 50%' }: { src: string; centre?: string }) {
  return <img src={src} alt="" style={{ position: 'absolute', inset: 0, width: '100%', height: '100%', objectFit: 'cover', objectPosition: centre }} />;
}

export function DepthPlanes({ t, duree, plans, avance = 170, derive = 26, background: fond = '#0b0d12' }: { t: number; duree: number; plans: Plan[]; avance?: number; derive?: number; background?: string }) {
  const p = voyage(t, -duree * 0.35, duree * 1.7);
  const FOCALE = 1100;
  return (
    <div style={{ position: 'absolute', inset: 0, overflow: 'hidden', background: fond, perspective: FOCALE }}>
      <div style={{ position: 'absolute', inset: 0, transformStyle: 'preserve-3d', transform: `translate3d(${(0.5 - p) * derive * 2}px, ${souffle(t, 11) * 4}px, ${p * avance}px) rotateY(${(p - 0.5) * 1.6}deg)` }}>
        {[...plans].sort((a, b) => b.z - a.z).map((plan, i) => (
          // Agrandi de ce que la distance lui enlève, plus une marge pour les bords.
          <div key={i} style={{ position: 'absolute', inset: 0, opacity: plan.opacite ?? 1, filter: plan.flou ? `blur(${plan.flou}px)` : undefined, transform: `translateZ(${-plan.z}px) scale(${((FOCALE + plan.z) / FOCALE) * (plan.z > 200 ? 1.06 : 1)})` }}>{plan.contenu}</div>
        ))}
      </div>
    </div>
  );
}

export default DepthPlanes;
