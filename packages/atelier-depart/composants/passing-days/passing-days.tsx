import { lueur, melange, plein, sort, useToile } from '../drawing/drawing.ts';

export default function JoursQuiPassent({ t, nombre, depart = 0.3, parJour = 0.7, nuit = '#14263a', aube = '#f0a05a', jour = '#f3e6cb', soleil = '#fffaf0', sol = '#22303a', horizon = 0.78, finit = 'matin' }: { t: number; nombre: number; depart?: number; parJour?: number; nuit?: string; aube?: string; jour?: string; soleil?: string; sol?: string; horizon?: number; finit?: 'matin' | 'nuit' }) {
  const ref = useToile((ctx, L, H) => {
    // Chaque tour : le soleil se lève, passe, se couche. Le dernier s'arrête au matin, ou à la nuit.
    const n = Math.round(nombre);
    const bout = n - (finit === 'matin' ? 0.62 : 0.02);
    const c = Math.min(bout, Math.max(0, (t - depart) / parJour)) + (t > depart + bout * parJour && finit === 'matin' ? 0.012 * Math.min(4, t - depart - bout * parJour) : 0);
    const k = c - Math.floor(c);
    const haut = Math.sin(k * Math.PI);
    const clarte = Math.min(1, Math.max(0, haut * 1.7));
    const sy = H * horizon;
    const ciel = ctx.createLinearGradient(0, 0, 0, sy);
    ciel.addColorStop(0, melange(nuit, jour, clarte)); ciel.addColorStop(1, clarte < 0.6 ? melange(nuit, aube, clarte / 0.6) : melange(aube, jour, (clarte - 0.6) / 0.4));
    ctx.fillStyle = ciel; ctx.fillRect(0, 0, L, H);
    for (let i = 0; i < 90 && clarte < 0.5; i++) { ctx.globalAlpha = (0.5 - clarte) * 1.6 * (0.6 + 0.4 * Math.sin(t * 3 + i)); ctx.fillStyle = soleil; ctx.fillRect(sort(i) * L, sort(i + 0.5) * sy * 0.8, 3, 3); }
    ctx.globalAlpha = 1;
    const [x, y] = [L * (0.08 + 0.84 * k), sy + H * 0.1 - haut * H * 0.68];
    lueur(ctx, x, y, H * 0.5, soleil, 0.55 * clarte);
    ctx.fillStyle = soleil; ctx.beginPath(); ctx.arc(x, y, H * 0.065, 0, Math.PI * 2); ctx.fill();
    ctx.fillStyle = melange(sol, jour, clarte * 0.16); ctx.fillRect(0, sy, L, H - sy);
    // L'ombre du soleil tourne sur le sol.
    lueur(ctx, L - x, sy + 10, H * 0.4, melange(sol, aube, 0.6), 0.35 * clarte);
  });
  return <canvas ref={ref} style={plein} />;
}
