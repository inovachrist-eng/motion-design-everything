import { usePolices } from './atelier/polices/polices.ts';
import { doux, entre, frappes, large, mix, sort, style } from './outils.ts';
/** The cursor alone, then the line it types, then its fall. */
export default function Ouverture({ t, texte, bleu, encre, papier }: { t: number; texte: string; bleu: string; encre: string; papier: string }) {
  usePolices();
  const px = 236, l = large(texte, px), x0 = 960 - l / 2, base = 620;
  const n = frappes(t, 2.2, 0.082, texte.length), ecrit = large(texte.slice(0, n), px);
  const va = sort(entre(t, 1.92, 0.24));
  const h = mix(660, 226, va), w = mix(132, 34, va);
  let x = mix(960, x0 + ecrit + (n ? 24 : 0), va), y = mix(540, base - 84, va);
  const vu = t < 0.5 || (t > 0.95 && t < 1.45) || (t > 1.75 && t < 3.75) || t > 4.05;
  // It leans back, then lets go: the picture follows it down.
  const recul = doux(entre(t, 4.45, 0.35)), chute = entre(t, 4.85, 0.75), suit = doux(entre(t, 4.95, 0.72));
  const angle = -9 * recul * (1 - chute) + 9 * chute * (1 - suit);
  y += 760 * chute * chute * (1 - suit) - 14 * recul * (1 - chute);
  x = mix(x, 960, suit);
  const gros = mix(1, 660 / 226, suit), part = -1250 * suit * suit;
  // The picture stops following: the cursor leaves by the bottom, and comes in by the top of the next scene.
  y = mix(y, 540, suit) + 1250 * entre(t, 5.7, 0.3) ** 2;
  return <div style={{ position: 'absolute', inset: 0, background: papier, overflow: 'hidden' }}>
    <div style={{ ...style(px, 'affiche', encre), position: 'absolute', left: x0, top: base - 195, transform: `translateY(${part}px)` }}>{texte.slice(0, n)}</div>
    {vu && <div style={{ position: 'absolute', left: x - w / 2, top: y - h / 2, width: w, height: h, background: bleu, transform: `rotate(${angle}deg) scale(${mix(1, gros * 1.15, suit)}, ${gros})` }} />}
  </div>;
}
