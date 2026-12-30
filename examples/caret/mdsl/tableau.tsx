import { usePolices } from './atelier/polices/polices.ts';
import { doux, entre, frappes, mix, sort, style } from './outils.ts';
/** A painting cut out by study_picture. The cursor reads it like a scanner, then goes and stands behind the boy. */
export default function Tableau({ t, fond, sujet, traits, titre, credit, bleu, encre }: { t: number; fond: string; sujet: string; traits: string; titre: string; credit: string; bleu: string; encre: string }) {
  usePolices();
  const L = 2100, H = (L * 2184) / 1280, monte = doux(entre(t, 0, 4.4)), pousse = doux(entre(t, 2.6, 4.4));
  const ox = -430, oy = mix(-1240, -262, monte);
  const passe = mix(-160, 2080, doux(entre(t, 0.7, 2.0)));
  const pres = 1 + 0.075 * pousse, loin = 1 + 0.02 * pousse, balance = Math.sin(t * 1.5) * 5;
  const retour = sort(entre(t, 3.0, 0.7)), cx = t < 3.0 ? passe : mix(2080, 905, retour);
  const plein = { position: 'absolute', left: ox, top: 0, width: L, height: H, maxWidth: 'none' } as const;
  const bas = `translate(${balance * -0.6}px, ${oy * 0.94 - 60}px) scale(${loin})`, haut = `translate(${balance}px, ${oy}px) scale(${pres})`;
  const origine = `${620 - ox}px ${430 - oy}px`;
  const barre = <div style={{ position: 'absolute', left: cx - 66, top: 90, width: 132, height: 900, background: bleu }} />;
  const lignes = titre.split('|'), n = frappes(t, 3.6, 0.06, lignes.join('').length);
  let reste = n;
  return <div style={{ position: 'absolute', inset: 0, background: '#0b0d14', overflow: 'hidden' }}>
    <img src={traits} style={{ ...plein, transform: haut, transformOrigin: origine, clipPath: `inset(0 0 ${100 - 100 * sort(entre(t, 0, 0.9))}% 0)` }} />
    <div style={{ position: 'absolute', inset: 0, clipPath: `inset(0 ${Math.max(0, 1920 - (t < 3 ? passe : 2100))}px 0 0)` }}>
      <img src={fond} style={{ ...plein, transform: bas, transformOrigin: origine }} />
      <img src={fond} style={{ ...plein, left: ox + L - 2, transform: `${bas} scaleX(-1)`, transformOrigin: 'center' }} />
      {t >= 3 && barre}
      <img src={sujet} style={{ ...plein, transform: haut, transformOrigin: origine }} />
    </div>
    {t < 3 && barre}
    <div style={{ position: 'absolute', left: 1130, top: 200 }}>{lignes.map((l, i) => { const k = Math.min(l.length, Math.max(0, reste)); reste -= l.length; return <div key={i} style={{ ...style(190, 'affiche', encre), height: 184 }}>{l.slice(0, k)}</div>; })}</div>
    <div style={{ position: 'absolute', right: 96, bottom: 72, ...style(30, 'affiche', encre), letterSpacing: 0, opacity: entre(t, 4.6, 0.4) }}>{credit}</div>
  </div>;
}
