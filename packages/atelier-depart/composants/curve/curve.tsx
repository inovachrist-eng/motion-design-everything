import { voyage, arrive } from '../rhythm/rhythm.ts';
import { AFFICHE, TEXTE, usePolices } from '../polices/polices.ts';

/** De vrais chiffres dans le temps : la ligne avance, et le nombre avec elle. */
export default function Curve({ t, points, unite = '', start: debut = 0.3, duration: duree = 2.4, repere, color: couleur = '#ff5a1f', ink: encre = '#f4f1ea', x = 0.09, y = 0.16, width: largeur = 0.82, height: hauteur = 0.66, zero = true }: {
  t: number; points: { nom: string; valeur: number }[]; unite?: string; start?: number; duration?: number; repere?: { nom: string; texte: string; a?: number }; color?: string; ink?: string; x?: number; y?: number; width?: number; height?: number; zero?: boolean;
}) {
  usePolices();
  const [L, H] = [window.innerWidth, window.innerHeight];
  const [X, Y, l, h] = [x * L, y * H, largeur * L, hauteur * H];
  const petit = Math.min(L, H);
  const v = points.map((p) => p.valeur);
  const haut = Math.max(...v);
  const bas = zero ? Math.min(0, ...v) : Math.min(...v);
  const ecart = haut - bas || 1;
  const px = (i: number) => X + (i / Math.max(1, points.length - 1)) * l;
  const py = (val: number) => Y + h - ((val - bas) / ecart) * h * 0.82;
  const k = voyage(t, debut, duree) * (points.length - 1);
  const i = Math.min(points.length - 2, Math.floor(k));
  const reste = k - i;
  const ici = points.length < 2 ? v[0]! : v[i]! + (v[i + 1]! - v[i]!) * reste;
  const bout: [number, number] = [px(k), py(ici)];
  const trace = [...points.slice(0, i + 1).map((p, n) => [px(n), py(p.valeur)]), bout];
  const d = trace.map(([a, b], n) => `${n ? 'L' : 'M'}${a!.toFixed(1)} ${b!.toFixed(1)}`).join('');
  const entier = v.every((n) => Number.isInteger(n));
  const ecrit = (n: number) => n.toLocaleString('fr-FR', { maximumFractionDigits: entier ? 0 : 1, minimumFractionDigits: entier ? 0 : 1 });
  const p = arrive(t, debut - 0.25, 0.5);
  const cible = repere ? points.findIndex((q) => q.nom === repere.nom) : -1;
  const dit = repere ? arrive(t, repere.a ?? debut + duree, 0.5) : 0;
  // Le nombre passe de l'autre côté du trait avant de sortir de l'image.
  const adroite = bout[0] > L * 0.72;
  const pas = Math.ceil(points.length / 7);
  return (
    <svg viewBox={`0 0 ${L} ${H}`} style={{ position: 'absolute', inset: 0, opacity: p }}>
      <defs><linearGradient id="courbe-sol" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stopColor={couleur} stopOpacity="0.42" /><stop offset="1" stopColor={couleur} stopOpacity="0" /></linearGradient></defs>
      <path d={`${d}L${bout[0]} ${Y + h}L${X} ${Y + h}Z`} fill="url(#courbe-sol)" />
      <path d={d} fill="none" stroke={couleur} strokeWidth={petit * 0.011} strokeLinejoin="round" strokeLinecap="round" />
      {points.map((q, n) => (n % pas === 0 || n === points.length - 1) && (n === points.length - 1 || points.length - 1 - n >= pas * 0.6) && (
        <text key={n} x={px(n)} y={Y + h + petit * 0.06} textAnchor={n === 0 ? 'start' : n === points.length - 1 ? 'end' : 'middle'} fill={encre} opacity={n <= k + 0.02 ? 0.92 : 0.35} fontFamily={TEXTE} fontSize={petit * 0.036}>{q.nom}</text>
      ))}
      {repere && cible >= 0 && dit > 0 && (
        <g opacity={dit}>
          <circle cx={px(cible)} cy={py(v[cible]!)} r={petit * 0.02 * dit} fill="none" stroke={encre} strokeWidth={petit * 0.005} />
          <text x={px(cible)} y={py(v[cible]!) - petit * 0.05} textAnchor={cible < points.length * 0.25 ? 'start' : cible > points.length * 0.75 ? 'end' : 'middle'} fill={encre} fontFamily={TEXTE} fontSize={petit * 0.042}>{repere.texte}</text>
        </g>
      )}
      <circle cx={bout[0]} cy={bout[1]} r={petit * 0.016} fill={couleur} />
      <text x={bout[0] + (adroite ? -1 : 1) * petit * 0.035} y={bout[1] - petit * 0.045} textAnchor={adroite ? 'end' : 'start'} fill={encre} fontFamily={AFFICHE} fontWeight="800" fontSize={petit * 0.15} letterSpacing="-0.03em">{ecrit(ici)}{unite && <tspan fontSize={petit * 0.07} dx={petit * 0.012}>{unite}</tspan>}</text>
    </svg>
  );
}
