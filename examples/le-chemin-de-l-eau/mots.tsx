/** Une phrase qui arrive mot à mot, portée par le plan. */
type P = { t: number; duree: number; texte: string; de?: number; x?: number; y?: number; taille?: number; droite?: boolean; couleur?: string };
export default function Mots({ t, duree, texte, de = 0.5, x = 130, y = 760, taille = 104, droite, couleur = '#fff4e0' }: P) {
  const fin = Math.min(1, Math.max(0, (duree - 0.15 - t) / 0.45));
  return (
    <div style={{ position: 'absolute', [droite ? 'right' : 'left']: x, top: y, maxWidth: 1660, textAlign: droite ? 'right' : 'left', font: `600 ${taille}px/1.04 "Bricolage Grotesque", Georgia, serif`, letterSpacing: '-0.02em', color: couleur, opacity: fin, textShadow: '0 2px 34px rgba(10,6,20,.55)' }}>
      {texte.split(' ').map((m, i) => {
        const k = Math.min(1, Math.max(0, (t - de - i * 0.13) / 0.8)), e = 1 - (1 - k) ** 4;
        return <span key={i} style={{ display: 'inline-block', marginRight: '0.24em', opacity: e, transform: `translateY(${((1 - e) * 0.5).toFixed(3)}em) rotate(${((1 - e) * 3).toFixed(2)}deg)`, transformOrigin: '0 100%' }}>{m}</span>;
      })}
    </div>
  );
}
