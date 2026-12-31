import { usePolices } from './atelier/polices/polices.ts';
import { doux, entre, frappes, large, mix, sort, style } from './outils.ts';
/** The cursor alone again, the name, and back to the first picture. */
export default function Fin({ t, nom, phrase, pied, bleu, encre, papier }: { t: number; nom: string; phrase: string; pied: string; bleu: string; encre: string; papier: string }) {
  usePolices();
  const px = 262, l = large(nom, px), x0 = 960 - l / 2 - 20, top = 330;
  const retour = doux(entre(t, 5.35, 0.5)), va = sort(entre(t, 0.92, 0.22)) * (1 - retour);
  const n = frappes(t, 1.1, 0.06, nom.length), garde = t < 5.3 ? n : Math.max(0, Math.ceil(nom.length * (1 - entre(t, 5.2, 0.25))));
  const h = mix(660, 250, va), w = mix(132, 38, va), x = mix(960, x0 + large(nom.slice(0, garde), px) + 28, va), y = mix(540, top + 124, va);
  const vu = t < 2.2 || t > 5 || t % 1 < 0.5 || t > 5;
  const p = frappes(t, 2.4, 0.034, phrase.length), sort2 = 1 - entre(t, 5.1, 0.2);
  return <div style={{ position: 'absolute', inset: 0, background: papier, overflow: 'hidden' }}>
    <div style={{ ...style(px, 'affiche', encre), position: 'absolute', left: x0, top }}>{nom.slice(0, garde)}</div>
    <div style={{ ...style(80, 'affiche', encre), position: 'absolute', left: x0 + 10, top: 660, opacity: sort2 }}>{phrase.slice(0, p)}</div>
    <div style={{ ...style(56, 'mono', bleu), position: 'absolute', left: x0 + 12, bottom: 96, opacity: entre(t, 3.8, 0.2) * sort2 }}>{pied}</div>
    {vu && <div style={{ position: 'absolute', left: x - w / 2, top: y - h / 2, width: w, height: h, background: bleu }} />}
  </div>;
}
