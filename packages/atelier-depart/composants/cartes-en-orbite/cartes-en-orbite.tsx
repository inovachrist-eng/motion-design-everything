import type { ReactNode } from 'react';
import { arrive, souffle, voyage } from '../rythme/rythme.ts';

export function CartesEnOrbite({ t, cartes, etapes = [{ a: 0, devant: 0 }], rayon = 720, largeur = 460, hauteur = 600 }: { t: number; cartes: ReactNode[]; etapes?: { a: number; devant: number }[]; rayon?: number; largeur?: number; hauteur?: number }) {
  const pas = 360 / cartes.length;
  let angle = -(etapes[0]?.devant ?? 0) * pas;
  for (const e of etapes.slice(1)) {
    // Par le chemin le plus court.
    const vers = -e.devant * pas;
    const ecart = ((((vers - angle) % 360) + 540) % 360) - 180;
    angle += ecart * voyage(t, e.a, 1.1);
  }
  return (
    <div style={{ position: 'absolute', inset: 0, display: 'grid', placeItems: 'center', perspective: 1700 }}>
      <div style={{ position: 'relative', width: largeur, height: hauteur, transformStyle: 'preserve-3d', transform: `rotateX(${-4 + souffle(t, 9) * 1.2}deg)` }}>
        {cartes.map((carte, i) => {
          const a = ((i * pas + angle + souffle(t, 13) * 2) * Math.PI) / 180;
          const p = arrive(t, i * 0.08, 0.9);
          const r = rayon * (0.6 + 0.4 * p);
          // Chaque carte reste tournée vers nous : même au fond, on voit ce qu'elle montre.
          return (
            <div key={i} style={{ position: 'absolute', inset: 0, borderRadius: 28, overflow: 'hidden', opacity: p, filter: `brightness(${0.68 + 0.32 * Math.cos(a)})`, boxShadow: '0 50px 90px -30px rgb(0 0 0 / 60%)', transform: `translate3d(${Math.sin(a) * r}px, ${(1 - Math.cos(a)) * -34}px, ${(Math.cos(a) - 1) * r * 0.75}px) rotateY(${Math.sin(a) * -24}deg)` }}>{carte}</div>
          );
        })}
      </div>
    </div>
  );
}

export default CartesEnOrbite;
