import { useLayoutEffect, useRef } from 'react';
import { ouvreToile, type Toile, type Vue } from './toile.ts';

const lit = async (src: string) => { const i = new Image(); i.src = src; await i.decode(); return i; };
const RIEN: Vue = { ro: [0, 0, 1], ta: [0, 0, 0], soleil: [0, 1, 0], lumiere: [0, 0, 0], horizon: [0, 0, 0], zenith: [0, 0, 0] };

/** Une image entière peinte par la carte graphique. `code` : un shader avec son `main`. `matiere` : l'adresse d'une photo, ou une toile dessinée une fois. */
export function Peinture({ t, duree, code, p, matiere, cle = '', exposition = 1, largeur = 1920 }: { t: number; duree: number; code: string; p: number[]; matiere: string | (() => HTMLCanvasElement); cle?: string; exposition?: number; largeur?: number }) {
  const place = useRef<HTMLCanvasElement>(null);
  const toile = useRef<{ de?: string; t?: Toile }>({});
  useLayoutEffect(() => {
    const ici = toile.current;
    const dessine = () => ici.t?.dessine(t, duree, { ...RIEN, exposition, p });
    const de = typeof matiere === 'string' ? matiere : `dessin ${cle}`;
    if (ici.de === de) return dessine();
    ici.de = de;
    ici.t = undefined;
    const ouvre = (image: TexImageSource) => { ici.t = ouvreToile(place.current!, { formes: code, page: true }, { largeur, image }); dessine(); };
    if (typeof matiere === 'string') (window as unknown as { MDE: { wait(p: Promise<unknown>): void } }).MDE.wait(lit(matiere).then(ouvre));
    else ouvre(matiere());
  });
  return <canvas ref={place} style={{ position: 'absolute', inset: 0, width: '100%', height: '100%' }} />;
}
