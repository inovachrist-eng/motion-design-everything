import { useMemo } from 'react';
import { voyage } from '../rhythm/rhythm.ts';
import { dessiner, empreinte, plein, poser, sort, useToile, vide, type Forme } from '../drawing/drawing.ts';

export default function CountedCrowd({ t, nombre, formes, recul = 0.8, dureeRecul = 1.7, gros = 900, serre = 1.15, vie = 'balance', background: fond = '#10222e', calme = 0.55, end: fin }: { t: number; nombre: number; formes: Forme[]; recul?: number; dureeRecul?: number; gros?: number; serre?: number; vie?: 'balance' | 'tourne' | 'aucune'; background?: string; calme?: number; end?: number }) {
  const n = Math.round(nombre);
  const [L, H] = [window.innerWidth, window.innerHeight];
  const { tous, d, image, heros } = useMemo(() => {
    // Des rangées presque égales : le compte est exact et le cadre plein.
    const rangs = Math.max(1, Math.round(Math.sqrt((n * H) / L)));
    const tous = Array.from({ length: rangs }, (_, r) => {
      const [a, b] = [Math.floor((r * n) / rangs), Math.floor(((r + 1) * n) / rangs)];
      return Array.from({ length: b - a }, (_, c) => {
        // Un peu de désordre, toujours le même : une foule, pas un tableau.
        const i = a + c;
        return { x: ((c + 0.5 + (r % 2 ? 0.25 : -0.25) + (sort(i) - 0.5) * 0.5) * L) / (b - a), y: ((r + 0.5 + (sort(i + 0.3) - 0.5) * 0.75) * H) / rangs, a: (sort(i + 0.7) - 0.5) * 0.9, i };
      });
    }).flat();
    const d = Math.min(L / (n / rangs), H / rangs) * serre;
    const but = { x: L * 0.5, y: H * 0.5 };
    const heros = tous.reduce((m, o) => (Math.hypot(o.x - but.x, o.y - but.y) < Math.hypot(m.x - but.x, m.y - but.y) ? o : m));
    return { tous, d, heros, image: empreinte(formes, Math.min(420, Math.max(48, d * 1.6))) };
  }, [n, formes, serre, L, H]);
  const ref = useToile((ctx) => {
    ctx.fillStyle = fond; ctx.fillRect(0, 0, L, H);
    const z = voyage(t, recul, dureeRecul);
    // Le recul est régulier pour l'œil : c'est le rapport des tailles qui avance.
    const S = Math.exp(Math.log((gros / d) * (1 - 0.05 * Math.min(1, t / Math.max(0.1, recul)))) * (1 - z) + Math.log(1.03 - 0.03 * voyage(t, recul + dureeRecul, 3)) * z);
    const [cx, cy, rot] = [L / 2 + (heros.x - L / 2) * z, H / 2 + (heros.y - H / 2) * z, -0.4 * (1 - z)];
    const [co, si] = [Math.cos(rot), Math.sin(rot)];
    const chute = fin === undefined ? 0 : Math.max(0, t - fin);
    const taille = d * S;
    for (const o of tous) {
      const [dx, dy] = [(o.x - heros.x) * S, (o.y - heros.y) * S];
      const f = Math.max(0, chute - sort(o.i * 3.3) * 0.25);
      const [x, y] = [cx + dx * co - dy * si, cy + dx * si + dy * co + 4200 * f * f];
      if (x < -taille || x > L + taille || y < -taille || y > H + taille) continue;
      const onde = Math.sin(t * 2.1 - o.x * 0.004 + o.y * 0.002);
      const a = rot + (vie === 'tourne' ? sort(o.i) * 6.28 * (o === heros ? 0 : 1) + t * (1.5 + sort(o.i + 0.5)) : vie === 'balance' ? onde * 0.16 : 0) + (o === heros ? 0 : o.a);
      ctx.globalAlpha = 1 - z * 0.3 * (1 - onde) * 0.5;
      if (taille > 300) dessiner(ctx, formes, x, y, taille, a); else poser(ctx, image, x, y, taille, a);
    }
    ctx.globalAlpha = 1;
    // La foule s'assombrit au centre pour que le chiffre posé dessus se lise.
    const ombre = calme * voyage(t, recul + dureeRecul * 0.55, 0.8) * (1 - Math.min(1, chute * 3));
    if (ombre > 0) {
      const g = ctx.createRadialGradient(0, 0, 0, 0, 0, 1);
      g.addColorStop(0, fond); g.addColorStop(0.55, fond); g.addColorStop(1, vide(fond));
      ctx.save(); ctx.globalAlpha = ombre; ctx.translate(L / 2, H / 2); ctx.scale(L * 0.52, H * 0.56); ctx.fillStyle = g; ctx.fillRect(-1, -1, 2, 2); ctx.restore();
    }
  });
  return <canvas ref={ref} style={plein} />;
}
