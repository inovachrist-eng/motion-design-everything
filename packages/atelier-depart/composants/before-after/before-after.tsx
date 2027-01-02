import type { ReactNode } from 'react';
import { voyage } from '../rhythm/rhythm.ts';
import { TEXTE, usePolices } from '../polices/polices.ts';

const Vue = ({ de }: { de: ReactNode }) => (typeof de === 'string' ? <img src={de} alt="" style={{ position: 'absolute', inset: 0, width: '100%', height: '100%', objectFit: 'cover' }} /> : <div style={{ position: 'absolute', inset: 0 }}>{de}</div>);

/** Le même cadre, avant et après : la limite passe, et l'œil compare au même endroit. */
export default function BeforeAfter({ t, avant, apres, passages = [{ a: 0.8, vers: 1 }], depart = 0, words = ['Before', 'After'], biais = 0.12, lumiere = '#ffffff', ink = '#ffffff' }: {
  t: number; avant: ReactNode; apres: ReactNode; passages?: { a: number; vers: number; sec?: number }[]; depart?: number; words?: string[]; biais?: number; lumiere?: string; ink?: string;
}) {
  usePolices();
  const [L, H] = [window.innerWidth, window.innerHeight];
  let k = depart;
  for (const p of passages) k += (p.vers - k) * voyage(t, p.a, p.sec ?? 1.3);
  const b = (biais * H) / 2;
  const x = -b + k * (L + 2 * b);
  const zone = `polygon(0 0, ${x + b}px 0, ${x - b}px 100%, 0 100%)`;
  const dit = (n: number) => (n === 0 ? 1 - Math.min(1, Math.max(0, (k - 0.72) / 0.14)) : Math.min(1, Math.max(0, (k - 0.28) / 0.14)));
  const px = Math.min(L, H) * 0.052;
  return (
    <div style={{ position: 'absolute', inset: 0, overflow: 'hidden' }}>
      <Vue de={avant} />
      <div style={{ position: 'absolute', inset: 0, clipPath: zone }}><Vue de={apres} /></div>
      {k > 0.002 && k < 0.998 && <svg viewBox={`0 0 ${L} ${H}`} style={{ position: 'absolute', inset: 0, filter: `drop-shadow(0 0 ${px * 0.5}px ${lumiere})` }}><path d={`M${x + b} 0L${x - b} ${H}`} stroke={lumiere} strokeWidth={px * 0.09} /></svg>}
      {/* Après arrive par la gauche : chaque mot reste sur l'image qu'il nomme. */}
      {[1, 0].map((n) => words[n] && <div key={n} style={{ position: 'absolute', bottom: px * 1.3, [n ? 'left' : 'right']: px * 1.5, color: ink, fontFamily: TEXTE, fontSize: px, opacity: dit(n), textShadow: '0 2px 24px rgba(0,0,0,.7), 0 1px 4px rgba(0,0,0,.6)' }}>{words[n]}</div>)}
    </div>
  );
}
