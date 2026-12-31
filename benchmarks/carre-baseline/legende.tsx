import { usePolices } from './atelier/polices/polices.ts';
import { frappes, style } from './outils.ts';
/** What is said, large, and the very lines of film.mdsl that draw this picture. No cursor here: it is in the scene. */
export default function Legende({ t, titre, source, couleur, debut, taille, code: corps, ecrit }: { t: number; titre: string; source: string | number; couleur: string; debut: number; taille: number; code: number; ecrit: number }) {
  usePolices();
  const lignes = titre.split('|'), tout = lignes.join('').length, n = debut <= 0 ? tout : frappes(t, debut, 0.045, tout);
  const code = typeof source === 'string' ? source : '', m = code ? Math.floor(code.length * Math.min(1, Math.max(0, (t - debut - (debut <= 0 ? 0 : 0.5)) / ecrit))) : 0;
  const blanc = couleur.toLowerCase() >= '#e0' && couleur !== '#14151a';
  const ombre = blanc ? '0 2px 26px rgba(0,0,0,.45), 0 0 4px rgba(0,0,0,.35)' : 'none';
  let reste = n;
  return <div style={{ position: 'absolute', inset: 0, textShadow: ombre }}>
    <div style={{ position: 'absolute', left: 96, top: 92 }}>{lignes.map((l, i) => { const k = Math.min(l.length, Math.max(0, reste)); reste -= l.length; return <div key={i} style={{ ...style(taille, 'affiche', couleur), height: taille * 0.98 }}>{l.slice(0, k)}</div>; })}</div>
    <div style={{ position: 'absolute', left: 100, bottom: 88, ...style(corps, 'mono', couleur), lineHeight: 1.38 }}>
      <span>{code.slice(0, m)}</span><span style={{ visibility: 'hidden' }}>{code.slice(m)}</span>
    </div>
  </div>;
}
