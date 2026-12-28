/** What a scene written in JSON (`use`, `layers`) is drawn with. Bundled in the page by scene-use.ts. */
import { createContext, createElement, useContext, useLayoutEffect, useRef } from 'react';

const Time = createContext(0);
const fill = { position: 'absolute', inset: 0, width: '100%', height: '100%' };
const side = { gauche: 'flex-start', droite: 'flex-end', haut: 'flex-start', bas: 'flex-end' };

/** One component with its settings. It always receives `t`, the second of the scene, `duree`, `film`, the second of the whole film, and `temps`, its beat when `direction.bpm` is given. */
export function Part({ of, props, place, marge = 110, style, de = 0, a = Infinity }) {
  const t = useContext(Time);
  if (t < de || t >= a) return null;
  const film = (window.MDE.startSec ?? 0) + t;
  const drawn = createElement(of, { duree: window.MDE.durationSec, film, temps: window.MDE.bpm ? (film * window.MDE.bpm) / 60 : undefined, ...props, t });
  if (!place) return style ? <div style={{ position: 'absolute', inset: 0, ...style }}>{drawn}</div> : drawn;
  const words = place.split('-');
  const pick = (...names) => side[words.find((w) => names.includes(w))] ?? 'center';
  return (
    <div style={{ position: 'absolute', inset: 0, display: 'flex', padding: marge, justifyContent: pick('gauche', 'droite'), alignItems: pick('haut', 'bas'), textAlign: words.includes('droite') ? 'right' : words.includes('gauche') ? 'left' : 'center' }}>
      <div style={{ position: 'relative', ...style }}>{drawn}</div>
    </div>
  );
}

export const Scene = ({ t, children }) => <Time.Provider value={t}><div style={{ position: 'absolute', inset: 0, overflow: 'hidden' }}>{children}</div></Time.Provider>;

const closer = (t, duree, zoom) => `scale(${1 + zoom * (duree ? t / duree : 0)})`;

export function Image({ t, duree, src, centre = '50% 50%', zoom = 0 }) {
  return <img src={src} alt="" style={{ ...fill, objectFit: 'cover', objectPosition: centre, transformOrigin: centre, transform: closer(t, duree, zoom) }} />;
}

export function Video({ t, duree, src, debut = 0, centre = '50% 50%', zoom = 0 }) {
  const canvas = useRef(null);
  useLayoutEffect(() => { window.MDE.play(canvas.current, src, debut + t); });
  return <canvas ref={canvas} style={{ ...fill, objectFit: 'cover', objectPosition: centre, transformOrigin: centre, transform: closer(t, duree, zoom) }} />;
}

/** Drawn by the 3D engine, under the page: the page only says what to draw. The engine refuses a word it does not know: what every component receives stays here. */
export function Scene3d({ t, duree, film, temps, ...scene }) {
  window.__scene3d = scene;
  return null;
}

/** The same engine, from the dark. */
export function SceneHdr(props) {
  return Scene3d({ lieu: 'vide', ...props });
}

export function Fond({ couleur, vers, angle = 180 }) {
  return <div style={{ ...fill, background: vers ? `linear-gradient(${angle}deg, ${couleur}, ${vers})` : couleur }} />;
}
