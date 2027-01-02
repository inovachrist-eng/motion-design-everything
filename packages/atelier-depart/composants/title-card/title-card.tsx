import { arrive, voyage } from '../rhythm/rhythm.ts';
import { AFFICHE, usePolices } from '../polices/polices.ts';

let regle: CanvasRenderingContext2D | undefined;
/** La plus grande taille où les lignes tiennent dans la largeur et la hauteur. */
function taille(lignes: string[], police: string, l: number, h: number) {
  regle ??= document.createElement('canvas').getContext('2d')!;
  regle.font = `800 200px "${police}"`;
  const large = Math.max(1, ...lignes.map((x) => regle!.measureText(x).width));
  return Math.min((l / large) * 200 * 1.03, h / (lignes.length * 0.86));
}

/** Une couleur avale l'image, un mot la remplit, puis tout se retire. Pour la phrase dont on doit se souvenir. */
export default function TitleCard({ t, words, start = 0, end, color = '#ff4d1f', ink = '#120a06', depart = { x: 0.5, y: 0.45 }, forme = 'rond', font = AFFICHE }: {
  t: number; words: string; start?: number; end?: number; color?: string; ink?: string; depart?: { x: number; y: number }; forme?: 'rond' | 'volet' | 'coupe'; font?: string;
}) {
  usePolices();
  const [L, H] = [window.innerWidth, window.innerHeight];
  const entre = forme === 'coupe' ? (t >= start ? 1 : 0) : voyage(t, start, 0.5);
  const sort = end === undefined ? 0 : forme === 'coupe' ? (t >= end ? 1 : 0) : voyage(t, end - 0.42, 0.42);
  if (entre <= 0 || sort >= 1) return null;
  const loin = Math.hypot(Math.max(depart.x, 1 - depart.x) * L, Math.max(depart.y, 1 - depart.y) * H);
  const decoupe = forme === 'volet' ? `inset(${sort * 100}% 0 ${(1 - entre) * 100}% 0)` : `circle(${loin * entre * (1 - sort)}px at ${depart.x * 100}% ${depart.y * 100}%)`;
  const lignes = words.split('\n');
  const px = taille(lignes, font, L * 0.86, H * 0.8);
  let rang = 0;
  return (
    <div style={{ position: 'absolute', inset: 0, background: color, clipPath: forme === 'coupe' ? undefined : decoupe, display: 'grid', placeContent: 'center', justifyItems: 'center' }}>
      {lignes.map((ligne, i) => (
        <div key={i} style={{ fontFamily: font, fontWeight: 800, fontSize: px, lineHeight: 0.86, letterSpacing: '-0.035em', color: ink, whiteSpace: 'nowrap' }}>
          {ligne.split(' ').map((mot, j) => {
            const p = arrive(t, start + (forme === 'coupe' ? 0 : 0.16) + rang++ * 0.09, 0.5);
            return <span key={j} style={{ display: 'inline-block', marginRight: j < ligne.split(' ').length - 1 ? '0.2em' : 0, transform: `translateY(${(1 - p) * 0.75}em) rotate(${(1 - p) * 7}deg)`, opacity: Math.min(1, p * 3) }}>{mot}</span>;
          })}
        </div>
      ))}
    </div>
  );
}
