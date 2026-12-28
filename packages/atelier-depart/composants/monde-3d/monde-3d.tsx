import { useLayoutEffect, useRef } from 'react';
import { heures, lieux, vueDe, type Reglages } from './lieux.ts';
import { ouvreToile, type Toile } from './toile.ts';

interface Props extends Reglages { t: number; duree: number; image?: string; finesse?: 'normale' | 'haute' }

const lit = async (src: string) => { const i = new Image(); i.src = src; await i.decode(); return i; };

/** Un lieu en vraie 3D, filmé. L'image ne dépend que des réglages et de `t`. */
export function Monde3d({ t, duree, image, finesse = 'normale', ...reglages }: Props) {
  const place = useRef<HTMLCanvasElement>(null);
  const toile = useRef<{ de: string; t?: Toile }>({ de: '' });
  const largeur = finesse === 'haute' ? 1600 : 1280;

  useLayoutEffect(() => {
    const ici = toile.current;
    const dessine = () => ici.t?.dessine(t, duree, vueDe(reglages, t, duree));
    const de = `${reglages.lieu} ${largeur} ${image ?? ''}`;
    if (ici.de === de) return dessine();
    ici.de = de;
    ici.t = undefined;
    const ouvre = (photo?: HTMLImageElement) => { ici.t = ouvreToile(place.current!, lieux[reglages.lieu], { largeur, ...(photo ? { image: photo } : {}) }); dessine(); };
    if (image) (window as unknown as { MDE: { wait(p: Promise<unknown>): void } }).MDE.wait(lit(image).then(ouvre));
    else ouvre();
  });

  const ton = heures[reglages.moment ?? 'soir'].horizon.map((x) => Math.round(255 * Math.min(1, x) ** (1 / 2.2))).join(',');
  return (
    <div style={{ position: 'absolute', inset: 0, overflow: 'hidden', background: `rgb(${ton})` }}>
      <canvas ref={place} style={{ position: 'absolute', inset: 0, width: '100%', height: '100%' }} />
      <div style={{ position: 'absolute', inset: 0, background: 'radial-gradient(ellipse at 50% 46%, transparent 52%, rgba(6,5,12,.42) 100%)' }} />
    </div>
  );
}

export default Monde3d;
