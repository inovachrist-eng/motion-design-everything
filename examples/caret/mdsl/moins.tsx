import { usePolices } from './atelier/polices/polices.ts';
import { doux, entre, frappes, mix, sort, style } from './outils.ts';
type Mesure = { json: number; mdsl: number; moins: number; texteJson: string; texteMdsl: string };
/** The two texts of this very film, at their true lengths. The cursor is the short one, and it stands up for the next scene. */
export default function Moins({ t, mesure, bleu, encre, papier }: { t: number; mesure: Mesure; bleu: string; encre: string; papier: string }) {
  usePolices();
  const haut = 2300, bas = 990, court = Math.max(60, (haut * mesure.mdsl) / mesure.json);
  // The tall one does not fit: the picture climbs along it, then steps back to show both.
  const pousse = doux(entre(t, 0, 1.9)), recule = doux(entre(t, 2.1, 1.0)), gros = mix(1, 880 / haut, recule);
  const cam = mix(Math.max(0, haut * pousse - 880), 0, recule);
  const h1 = haut * pousse * gros, h2 = court * gros * sort(entre(t, 2.9, 0.4)), w = mix(470, 330, recule);
  const texte = (s: string, c: string) => <div style={{ ...style(17, 'mono', c), whiteSpace: 'pre-wrap', wordBreak: 'break-all', lineHeight: 1.15, padding: 10, opacity: 0.92 }}>{s}</div>;
  const n = Math.round(mesure.moins * sort(entre(t, 3.2, 1.1))), fr = (x: number) => x.toLocaleString('en-US');
  const dit = 'less to write.', k = frappes(t, 3.9, 0.05, dit.length);
  // From 6.0 s: the long one sinks, the words leave, the short one becomes the cursor, where the next scene has it.
  const va = doux(entre(t, 6.1, 0.8)), part = 1 - entre(t, 6.0, 0.3), defile = 34 * Math.max(0, t - 3), coule = 1100 * entre(t, 6.0, 0.6) ** 2;
  const c = { left: mix(96 + w + 60, 1316, va), top: mix(bas - h2, 197, va), width: mix(330, 152, va), height: mix(h2, 748, va) };
  return <div style={{ position: 'absolute', inset: 0, background: papier, overflow: 'hidden' }}>
    <div style={{ position: 'absolute', left: 96, top: bas - h1 + cam + coule, width: w, height: h1, background: encre, overflow: 'hidden' }}><div style={{ transform: `translateY(${-defile}px)` }}>{texte(mesure.texteJson, '#e4e4e2')}</div></div>
    <div style={{ position: 'absolute', left: mix(640, 96 + 330 + 60, recule), top: mix(110, 110, recule), ...style(56, 'mono', encre), lineHeight: 1.3, opacity: part }}>{`film.json\n${fr(Math.round(mesure.json * pousse))} characters`}</div>
    <div style={{ position: 'absolute', left: 96 + 330 + 60 + 330 + 48, bottom: 1080 - bas, ...style(56, 'mono', bleu), lineHeight: 1.3, opacity: entre(t, 3.1, 0.2) * part }}>{`film.mdsl\n${fr(mesure.mdsl)} characters`}</div>
    <div style={{ position: 'absolute', left: 860, top: 300, opacity: t > 3.2 ? part : 0 }}>
      <div style={{ ...style(400, 'affiche', bleu), lineHeight: 0.86, fontVariantNumeric: 'tabular-nums' }}>{n}%</div>
      <div style={style(150, 'affiche', encre)}>{dit.slice(0, k)}</div>
    </div>
    <div style={{ position: 'absolute', ...c, background: bleu, overflow: 'hidden' }}><div style={{ opacity: part }}>{texte(mesure.texteMdsl, '#ffffff')}</div></div>
  </div>;
}
