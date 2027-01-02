import { usePolices } from './atelier/polices/polices.ts';
import { doux, entre, frappes, large, mix, sort, style } from './outils.ts';
/** `$acent` names nothing: the cursor loses its colour. The compiler says where; one letter, and the colour is back. */
export default function Faute({ t, titre, avant, juste, ou, conseil, bleu, encre, papier }: { t: number; titre: string; avant: string; juste: string; ou: string; conseil: string; bleu: string; encre: string; papier: string }) {
  usePolices();
  const px = 188, x0 = 104, y0 = 610, pas = large('0', px, 'mono');
  const n = frappes(t, 0.15, 0.06, avant.length), trou = [...avant].findIndex((l, i) => l !== juste[i]);
  const ecarte = sort(entre(t, 4.0, 0.16)), repare = t >= 4.0;
  const fuit = doux(entre(t, 4.55, 0.35)), pres = mix(1, 1.02, doux(entre(t, 3.9, 2.4)));
  const saute = doux(entre(t, 3.2, 0.42));
  const cx = mix(x0 + n * pas, x0 + trou * pas, saute) + (repare ? pas * ecarte : 0) + 10 + (avant.length - trou) * pas * fuit;
  // Once right, the line is alive again: the cursor goes back to its end and waits.
  const gris = '#9a9a98', couleur = t < 1.15 || t > 4.06 ? bleu : gris;
  const vu = t < 1.3 || (t > 3.1 && t < 5.15) || (t > 5.4 && t < 5.8) || t % 0.5 < 0.3;
  const vague = sort(entre(t, 1.3, 0.35)) * (1 - entre(t, 4.0, 0.2)), debut = avant.indexOf('$'), long = (avant.length - debut) * pas;
  const onde = Array.from({ length: Math.floor((long * vague) / 22) + 1 }, (_, i) => `${i ? 'L' : 'M'}${i * 22} ${i % 2 ? 4 : 24}`).join('');
  const lignes = titre.split('|'), a = [frappes(t, 0.9, 0.045, lignes[0].length), frappes(t, 2.0, 0.05, lignes[1].length)];
  return <div style={{ position: 'absolute', inset: 0, background: papier, overflow: 'hidden', transform: `scale(${pres})`, transformOrigin: '0% 60%' }}>
    <div style={{ position: 'absolute', left: 96, top: 92 }}>{lignes.map((l, i) => <div key={i} style={{ ...style(168, 'affiche', encre), height: 165 }}>{l.slice(0, a[i])}</div>)}</div>
    {[...avant].slice(0, n).map((l, i) => <div key={i} style={{ ...style(px, 'mono', i >= debut && t > 4.06 ? bleu : encre), position: 'absolute', left: x0 + i * pas + (i >= trou ? pas * ecarte : 0), top: y0 }}>{l}</div>)}
    {repare && <div style={{ ...style(px, 'mono', bleu), position: 'absolute', left: x0 + trou * pas, top: y0, opacity: ecarte }}>{juste[trou]}</div>}
    <svg style={{ position: 'absolute', left: x0 + debut * pas, top: y0 + 196, overflow: 'visible' }} width={long} height={30}>{vague > 0 && <path d={onde} fill="none" stroke={encre} strokeWidth={8} strokeLinejoin="round" />}</svg>
    {vu && <div style={{ position: 'absolute', left: cx - 14, top: y0 - 14, width: 30, height: 216, background: couleur }} />}
    <div style={{ position: 'absolute', left: 104, bottom: 88, ...style(56, 'mono', encre), opacity: entre(t, 1.7, 0.15) }}>{ou}<span style={{ color: bleu, opacity: entre(t, 2.6, 0.15) }}>{`   ${conseil}`}</span></div>
  </div>;
}
