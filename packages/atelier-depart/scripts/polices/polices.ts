import { useLayoutEffect, useState } from 'react';
import { flushSync } from 'react-dom';
import affiche from './affiche.woff2';
import livre from './livre.woff2';
import mono from './mono.woff2';
import texte from './texte.woff2';

/** Bricolage Grotesque, variable : graisse de 200 à 800, largeur de 75 à 100 %. Pour les grands mots. */
export const AFFICHE = 'MDE Affiche';
/** Inter gras : ce qui se lit en petit. */
export const TEXTE = 'MDE Texte';
/** EB Garamond gras : le ton d'un livre. */
export const LIVRE = 'MDE Livre';
/** JetBrains Mono, variable : graisse de 100 à 800. Du code, un appareil, des chiffres qui courent sans bouger. */
export const MONO = 'MDE Mono';

const faces = [
  new FontFace(AFFICHE, `url(${affiche})`, { weight: '200 800', stretch: '75% 100%' }),
  new FontFace(TEXTE, `url(${texte})`, { weight: '700' }),
  new FontFace(LIVRE, `url(${livre})`, { weight: '700' }),
  new FontFace(MONO, `url(${mono})`, { weight: '100 800' }),
];
let pretes = false;
const chargees = Promise.all(faces.map((f) => { document.fonts.add(f); return f.load(); })).then(() => { pretes = true; });

/** À appeler dans un composant qui écrit : l'image n'est prise qu'une fois la police arrivée. */
export function usePolices(): boolean {
  const [, redessine] = useState(pretes);
  useLayoutEffect(() => {
    if (pretes) return;
    (window as unknown as { MDE: { wait(p: Promise<unknown>): void } }).MDE.wait(chargees.then(() => flushSync(() => redessine(true))));
  }, []);
  return pretes;
}
