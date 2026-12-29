import { useLayoutEffect, useRef } from 'react';
import { voyage } from '../rythme/rythme.ts';

type Cadre = 'plein' | 'serre' | 'gauche' | 'droite' | 'haut' | 'bas' | 'bulle' | 'parti';
interface Boite { x: number; y: number; l: number; h: number; rond: number; zoom: number; visY: number; vu: number }
interface Clip { url: string; count: number; fps: number; width?: number; height?: number }
const mix = (a: number, b: number, k: number) => a + (b - a) * k;

/** Où la personne se tient, en pixels de l'image. Debout ou couché, la place libre reste la plus grande. */
function boite(cadre: Cadre, L: number, H: number, coin: string): Boite {
  const m = Math.min(L, H) * 0.055;
  const debout = H > L;
  const plein = { x: 0, y: 0, l: L, h: H, rond: 0, zoom: 1, visY: 0.4, vu: 1 };
  switch (cadre) {
    case 'serre': return { ...plein, zoom: 1.42 };
    case 'gauche': case 'droite': {
      const l = debout ? L * 0.46 : L * 0.36;
      return { x: cadre === 'gauche' ? m : L - m - l, y: debout ? H * 0.5 : m, l, h: debout ? H * 0.42 : H - 2 * m, rond: m * 0.7, zoom: 1.12, visY: 0.38, vu: 1 };
    }
    case 'haut': case 'bas': return { ...plein, y: cadre === 'haut' ? 0 : H * 0.46, h: H * 0.54, zoom: 1.05, visY: 0.45 };
    case 'bulle': {
      const d = Math.min(L, H) * (debout ? 0.36 : 0.32);
      return { x: coin.includes('gauche') ? m : L - m - d, y: coin.includes('haut') ? m : H - m - d, l: d, h: d, rond: d / 2, zoom: 1.7, visY: 0.52, vu: 1 };
    }
    case 'parti': return { ...plein, vu: 0 };
    default: return plein;
  }
}

/** La personne filmée. Elle se déplace dans l'image pour laisser la place à ce qu'elle raconte. */
export default function Presentateur({ t, video, debut = 0, visage = { x: 0.5, y: 0.4 }, cadres = [{ a: 0, cadre: 'plein' }], coupes = [], respiration = 0.03, coin = 'bas-droite', duree }: {
  t: number; video: Clip; debut?: number; visage?: { x: number; y: number }; cadres?: { a: number; cadre: Cadre; sec?: number }[]; coupes?: number[]; respiration?: number; coin?: string; duree?: number;
}) {
  const toile = useRef<HTMLCanvasElement>(null);
  const fin = video.count / video.fps;
  // Un fondu demande quelques images de plus que la scène : la dernière tient ce temps-là, pas davantage.
  const sec = debut + t;
  const instant = sec > fin - 0.02 && sec < fin + 0.6 ? fin - 0.02 : sec;
  useLayoutEffect(() => { (window as unknown as { MDE: { play(c: HTMLCanvasElement, v: Clip, s: number): void } }).MDE.play(toile.current!, video, instant); });

  const [L, H] = [window.innerWidth, window.innerHeight];
  const suite = [...cadres].sort((a, b) => a.a - b.a);
  let b = boite(suite[0]?.cadre ?? 'plein', L, H, coin);
  for (const c of suite.slice(1)) {
    const k = voyage(t, c.a, c.sec ?? 0.75);
    if (k <= 0) continue;
    const vers = boite(c.cadre, L, H, coin);
    b = Object.fromEntries(Object.entries(vers).map(([n, v]) => [n, mix(b[n as keyof Boite], v, k)])) as unknown as Boite;
  }
  if (b.vu < 0.005) return <canvas ref={toile} style={{ display: 'none' }} />;
  // Un plan sur deux est un peu plus serré : le saut de la coupe devient un changement de cadre voulu.
  const passees = coupes.filter((c) => t >= c - 1e-4).length;
  const zoom = b.zoom * (passees % 2 ? 1.13 : 1) * (1 + respiration * Math.min(1, t / (duree || 10)));
  const [vl, vh] = [video.width ?? 1920, video.height ?? 1080];
  const e = Math.max(b.l / vl, b.h / vh) * zoom;
  const tenu = (v: number, taille: number, place: number) => Math.min(0, Math.max(place - taille, v));
  const x = tenu(b.l / 2 - visage.x * vl * e, vl * e, b.l);
  const y = tenu(b.h * b.visY - visage.y * vh * e, vh * e, b.h);
  const pose = 1 - Math.min(1, (b.l * b.h) / (L * H) / 0.98);
  return (
    <div style={{ position: 'absolute', left: b.x, top: b.y, width: b.l, height: b.h, borderRadius: b.rond, overflow: 'hidden', opacity: b.vu, boxShadow: pose > 0.02 && b.rond > 1 ? `0 ${40 * pose}px ${110 * pose}px rgba(0,0,0,${0.5 * pose}), 0 ${8 * pose}px ${22 * pose}px rgba(0,0,0,${0.35 * pose})` : undefined }}>
      <canvas ref={toile} style={{ position: 'absolute', left: 0, top: 0, width: vl * e, height: vh * e, transform: `translate(${x}px, ${y}px)` }} />
    </div>
  );
}
