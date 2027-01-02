/** Un grand mot, en haut de l'image, qui arrive en douceur. */
export default function Titre({ t, texte }: { t: number; texte: string }) {
  const k = Math.min(1, Math.max(0, (t - 0.8) / 0.5));
  const doux = 1 - (1 - k) ** 3;
  return (
    <div style={{ position: 'absolute', left: 0, right: 0, top: 130, textAlign: 'center', color: 'white', fontSize: 170, fontWeight: 800, opacity: doux, transform: `translateY(${(1 - doux) * 60}px)` }}>
      {texte}
    </div>
  );
}
