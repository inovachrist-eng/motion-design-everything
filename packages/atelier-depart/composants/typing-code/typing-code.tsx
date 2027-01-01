import { arrive, voyage } from '../rhythm/rhythm.ts';

const MOTS_CLES = /^(abstract|as|async|await|break|case|catch|class|const|continue|def|default|del|do|elif|else|enum|except|export|extends|finally|fn|for|from|func|function|go|if|impl|import|in|interface|is|lambda|let|loop|match|mod|mut|new|not|or|and|package|pass|private|pub|public|raise|return|self|static|struct|super|switch|this|throw|trait|try|type|union|use|var|where|while|with|yield|SELECT|FROM|WHERE|JOIN|ON|GROUP|ORDER|BY|INSERT|INTO|VALUES|UPDATE|SET|LIMIT)$/;
const CONSTANTES = /^(true|false|null|undefined|None|True|False|nil|Some|Ok|Err)$/;
type Sorte = 'mot' | 'texte' | 'nombre' | 'remarque' | 'fonction' | 'constante' | 'signe' | 'reste';

/** Découpe une ligne en morceaux colorés. Assez juste pour être lu à l'écran, dans la plupart des langages. */
export function morceaux(ligne: string): [Sorte, string][] {
  const tous: [Sorte, string][] = [];
  const forme = /(\/\/.*|#(?![0-9a-fA-F]{3,8}\b)(?!\[).*|--\s.*|<[!]--.*)|("(?:\\.|[^"\\])*"?|'(?:\\.|[^'\\])*'?|`(?:\\.|[^`\\])*`?)|(\b\d[\d_.]*\w*\b)|([\p{L}_$][\p{L}\p{N}_$]*)(\s*!?\()?|([{}()[\].,;:=+\-*/<>!&|?%@^~]+)|(\s+)|(.)/gu;
  for (const m of ligne.matchAll(forme)) {
    if (m[1]) tous.push(['remarque', m[1]]);
    else if (m[2]) tous.push(['texte', m[2]]);
    else if (m[3]) tous.push(['nombre', m[3]]);
    else if (m[4]) { tous.push([MOTS_CLES.test(m[4]) ? 'mot' : CONSTANTES.test(m[4]) ? 'constante' : m[5] ? 'fonction' : 'reste', m[4]]); if (m[5]) tous.push(['signe', m[5]]); }
    else tous.push([m[6] ? 'signe' : 'reste', m[0]]);
  }
  return tous;
}

/** Du vrai code qui s'écrit, tenu dans l'espace : la ligne qui compte est nette et proche, le reste recule. */
export default function TypingCode({ t, code, start: debut = 0.3, speed: vitesse = 34, regards = [], size: taille, colors: couleurs = {}, inclinaison = 1, width: largeur, x = 0.08, y = 0.46 }: {
  t: number; code: string; start?: number; speed?: number; regards?: { a: number; lignes: number[] }[]; size?: number; colors?: Partial<Record<Sorte, string>>; inclinaison?: number; width?: number; x?: number; y?: number;
}) {
  const teinte: Record<Sorte, string> = { mot: '#ff8a5c', texte: '#9ad8a0', nombre: '#f5c56b', remarque: '#7f8a99', fonction: '#8ec5ff', constante: '#f5c56b', signe: '#aab4c2', reste: '#eef2f7', ...couleurs };
  const lignes = code.replace(/\r/g, '').replace(/\n+$/, '').split('\n');
  const [L, H] = [window.innerWidth, window.innerHeight];
  const long = Math.max(...lignes.map((l) => l.length), 12);
  const place = (largeur ?? 1 - x * 2) * L;
  const px = taille ?? Math.min(place / (long * 0.6), H * 0.075);
  const pas = px * 1.55;
  // Écrire ralentit au bout d'une ligne : la main réfléchit.
  const ecrits = vitesse <= 0 ? Infinity : Math.max(0, (t - debut) * vitesse);
  let avant = 0;
  const debuts = lignes.map((l) => { const d = avant; avant += l.trimStart().length + 5; return d; });
  const active = Math.max(0, debuts.findLastIndex((d) => ecrits >= d));
  const fini = ecrits >= avant - 5;
  const regard = regards.findLastIndex((r) => t >= r.a);
  const vises = regard >= 0 ? regards[regard]!.lignes.map((n) => n - 1) : undefined;
  const milieu = (v?: number[]) => (v?.length ? v.reduce((a, b) => a + b, 0) / v.length : undefined);
  const tout = (lignes.length - 1) / 2;
  // La caméra suit la main quand le code est plus haut que l'image, puis va où l'on regarde.
  const suivi = lignes.length * pas > H * 0.8 ? Math.min(tout * 2, Math.max(0, debuts.reduce((s, d, i) => s + (i ? voyage(ecrits / Math.max(1, vitesse), d / Math.max(1, vitesse), 0.4) : 0), 0))) : tout;
  const de = regard > 0 ? milieu(regards[regard - 1]!.lignes.map((n) => n - 1))! : suivi;
  const k = regard >= 0 ? voyage(t, regards[regard]!.a, 0.7) : 0;
  const centre = vises ? de + (milieu(vises)! - de) * k : suivi;
  const pres = regard > 0 ? 1 : k;
  const entree = arrive(t, debut - 0.3, 0.9);
  return (
    <div style={{ position: 'absolute', inset: 0, perspective: L * 1.1, perspectiveOrigin: '50% 45%' }}>
      <div style={{ position: 'absolute', left: x * L, top: y * H, transformOrigin: '0 0', transformStyle: 'preserve-3d', opacity: Math.min(1, entree * 2), transform: `rotateY(${inclinaison * (9 - 5 * pres)}deg) rotateX(${inclinaison * 3}deg) translateZ(${(1 - entree) * -260 + pres * 70}px) translateY(${-(centre + 0.5) * pas}px)` }}>
        {lignes.map((ligne, i) => {
          const vide = ligne.length - ligne.trimStart().length;
          let reste = Math.max(0, Math.floor(ecrits - debuts[i]!));
          if (ecrits < debuts[i]!) return <div key={i} style={{ height: pas }} />;
          const visee = !vises || vises.includes(i);
          const force = visee ? 1 : 1 - 0.72 * pres;
          return (
            <div key={i} style={{ height: pas, lineHeight: `${pas}px`, fontFamily: "'JetBrains Mono', 'Cascadia Code', Consolas, monospace", fontSize: px, fontWeight: 500, whiteSpace: 'pre', opacity: force, filter: visee ? undefined : `blur(${1.8 * pres}px)`, transform: `translateZ(${visee && vises ? 46 * pres : 0}px)` }}>
              {' '.repeat(vide)}
              {morceaux(ligne.trimStart()).map(([sorte, mot], j) => { const vu = mot.slice(0, Math.max(0, reste)); reste -= mot.length; return <span key={j} style={{ color: teinte[sorte], fontStyle: sorte === 'remarque' ? 'italic' : undefined }}>{vu}</span>; })}
              {i === active && (!fini || t % 1.06 < 0.53) && <span style={{ display: 'inline-block', width: px * 0.09, height: px * 1.12, verticalAlign: 'middle', background: teinte.mot, marginLeft: px * 0.05 }} />}
            </div>
          );
        })}
      </div>
    </div>
  );
}
