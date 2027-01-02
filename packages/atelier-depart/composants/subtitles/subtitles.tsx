import { arrive } from '../rhythm/rhythm.ts';
import { AFFICHE, usePolices } from '../polices/polices.ts';

interface Dit { w: string; start: number; end: number }

/** Les mots qui se lisent ensemble : un souffle, un signe ou trop de lettres ouvre un nouveau groupe. */
export function groupes(mots: Dit[], lettres: number): Dit[][] {
  const tous: Dit[][] = [];
  for (const m of mots) {
    const g = tous.at(-1);
    const avant = g?.at(-1);
    const long = g?.reduce((s, x) => s + x.w.length + 1, 0) ?? 0;
    if (!g || !avant || long + m.w.length > lettres || /[.!?…,;:]$/.test(avant.w) || m.start - avant.end > 0.35) tous.push([m]);
    else g.push(m);
  }
  return tous;
}

/** Ce que dit la voix, mot par mot, au moment où elle le dit. */
export default function Subtitles({ t, x = 0.5, y, size: taille, lettres = 18, color: couleur = '#ffffff', accent = '#ffd23f', forts = [], cacher = [], font: police = AFFICHE, contour = 'rgba(0,0,0,.78)' }: {
  t: number; x?: number; y?: number; size?: number; lettres?: number; color?: string; accent?: string; forts?: string[]; cacher?: { de: number; a: number }[]; font?: string; contour?: string;
}) {
  usePolices();
  const [L, H] = [window.innerWidth, window.innerHeight];
  const debout = H > L;
  const px = taille ?? (debout ? L * 0.088 : H * 0.082);
  const mots = (window as unknown as { MDE: { words: Dit[] } }).MDE.words;
  if (cacher.some((c) => t >= c.de && t < c.a)) return null;
  const tous = groupes(mots, lettres);
  const n = tous.findLastIndex((g) => g[0]!.start <= t + 0.04);
  const g = tous[n];
  // Rien à l'écran pendant un silence : le groupe reste une demi-seconde, puis s'en va.
  if (!g || t > Math.min(g.at(-1)!.end + 0.5, tous[n + 1]?.[0]!.start ?? Infinity)) return null;
  const nu = (m: string) => m.toLowerCase().replace(/[^\p{L}\p{N}%]/gu, '');
  return (
    <p style={{ position: 'absolute', left: `${6 + Math.max(0, 2 * x - 1) * 100}%`, right: `${6 + Math.max(0, 1 - 2 * x) * 100}%`, top: `${(y ?? (debout ? 0.68 : 0.84)) * 100}%`, transform: 'translateY(-50%)', margin: 0, textAlign: 'center', fontFamily: police, fontWeight: 760, fontStretch: '88%', fontSize: px, lineHeight: 1.04, letterSpacing: '-0.022em', textWrap: 'balance' }}>
      {g.map((m, i) => {
        // Tout le groupe est là dès le premier mot : la ligne ne bouge pas pendant qu'on la lit.
        const p = arrive(t, g[0]!.start - 0.05 + i * 0.03, 0.22);
        const vient = t < m.start - 0.04;
        const fort = forts.some((f) => nu(f) === nu(m.w));
        const dit = t >= m.start - 0.04 && (t < m.end + 0.04 || i === g.length - 1);
        return (
          <span key={`${n}-${i}`}>
            <span style={{ display: 'inline-block', color: (fort && !vient) || dit ? accent : couleur, opacity: Math.min(1, p * 2.5) * (vient ? 0.62 : 1), transform: `translateY(${(1 - p) * 0.22}em) scale(${0.92 + 0.08 * p})`, fontSize: fort ? '1.14em' : undefined, paintOrder: 'stroke fill', WebkitTextStroke: `${px * 0.13}px ${contour}`, textShadow: `0 ${px * 0.07}px ${px * 0.32}px rgba(0,0,0,.55)` }}>{m.w}</span>{' '}
          </span>
        );
      })}
    </p>
  );
}
