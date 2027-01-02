import { arrive } from '../rhythm/rhythm.ts';

/** Le vrai dessin d'un son, sous les yeux au moment où on l'entend. */
export default function SoundWave({ t, film = 0, onde, forme = 'ligne', start: debut = 0, son, color: couleur = '#f4f1ea', accent = '#ff5a1f', secondes = 3.2, height: hauteur = 0.34, y = 0.5, x = 0.5, rayon = 0.2 }: {
  t: number; film?: number; onde: { parSeconde: number; hauteurs: number[] }; forme?: 'ligne' | 'cercle'; start?: number; son?: number; color?: string; accent?: string; secondes?: number; height?: number; y?: number; x?: number; rayon?: number;
}) {
  const [L, H] = [window.innerWidth, window.innerHeight];
  const p = arrive(t, debut, 0.8);
  // La seconde du son : celle du film pour la voix du film, ou comptée depuis « son ».
  const ici = son === undefined ? film : son + t;
  const lue = (sec: number) => {
    const n = sec * onde.parSeconde;
    const i = Math.floor(n);
    const a = onde.hauteurs[i] ?? 0;
    return i < 0 ? 0 : a + ((onde.hauteurs[i + 1] ?? 0) - a) * (n - i);
  };
  const doux = (sec: number) => (lue(sec - 0.02) + 2 * lue(sec) + lue(sec + 0.02)) / 4;
  if (p <= 0) return null;
  if (forme === 'cercle') {
    const n = 132;
    const r = rayon * Math.min(L, H);
    // Le son part du bas et s'éloigne des deux côtés : le cercle entier est la dernière seconde.
    return (
      <svg viewBox={`0 0 ${L} ${H}`} style={{ position: 'absolute', inset: 0 }}>
        {Array.from({ length: n }, (_, i) => {
          const loin = Math.min(i, n - i) / (n / 2);
          const v = doux(ici - loin * 1.1) * (1 - loin * 0.55) * p;
          const angle = (i / n) * Math.PI * 2 + Math.PI / 2;
          const [c, s] = [Math.cos(angle), Math.sin(angle)];
          const bout = r + 3 + v * hauteur * r * 1.6;
          return <line key={i} x1={x * L + c * r} y1={y * H + s * r} x2={x * L + c * bout} y2={y * H + s * bout} stroke={loin < 0.14 ? accent : couleur} strokeOpacity={1 - loin * 0.6} strokeWidth={(r * Math.PI * 2) / n * 0.52} strokeLinecap="round" />;
        })}
      </svg>
    );
  }
  const n = 74;
  const pas = L / n;
  const decale = (ici * n) / secondes;
  return (
    <svg viewBox={`0 0 ${L} ${H}`} style={{ position: 'absolute', inset: 0 }}>
      {Array.from({ length: n + 2 }, (_, i) => {
        const rang = Math.floor(decale) + i - n / 2;
        const sec = (rang * secondes) / n;
        const px = (rang - decale + n / 2) * pas;
        // Au milieu, le son est proche et entier ; vers les bords, il s'éloigne.
        const loin = Math.abs(px / L - 0.5) * 2;
        const h = Math.max(pas * 0.4, doux(sec) * hauteur * H * (1 - loin * loin * 0.55)) * p;
        const dit = sec <= ici;
        return <rect key={rang} x={px - pas * 0.29} y={y * H - h / 2} width={pas * 0.58} height={h} rx={pas * 0.29} fill={dit ? accent : couleur} opacity={(dit ? 1 : 0.5) * (1 - loin ** 3)} />;
      })}
    </svg>
  );
}
