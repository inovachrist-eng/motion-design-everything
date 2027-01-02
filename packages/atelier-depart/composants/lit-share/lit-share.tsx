import { useMemo } from 'react';
import { arrive, souffle } from '../rhythm/rhythm.ts';
import { empreinte, lueur, plein, poser, useToile, type Forme } from '../drawing/drawing.ts';

const DOR = Math.PI * (3 - Math.sqrt(5));

export default function LitShare({ t, allumes, total = 100, formes, eteint = '#0b1a24', depart = 0.9, dureeVague = 0.95, x = 0.285, y = 0.5, rayon = 0.45, halo = '#fff1cf', background: fond }: { t: number; allumes: number; total?: number; formes: Forme[]; eteint?: string; depart?: number; dureeVague?: number; x?: number; y?: number; rayon?: number; halo?: string; background?: string }) {
  const { tous, d, clair, sombre } = useMemo(() => {
    const H = window.innerHeight;
    const R = rayon * H;
    const pas = R / Math.sqrt(total);
    const tous = Array.from({ length: total }, (_, i) => ({ a: i * DOR, r: pas * Math.sqrt(i + 0.35), on: true }));
    // Les éteints sont écartés les uns des autres : on les compte d'un coup d'œil.
    const manque = total - Math.round(allumes);
    const pris: { x: number; y: number }[] = [];
    for (let ecart = R; pris.length < manque && ecart > 1; ecart *= 0.92) {
      for (let k = 0; k < total && pris.length < manque; k++) {
        const o = tous[(k * 37 + 13) % total]!;
        const p = { x: Math.cos(o.a) * o.r, y: Math.sin(o.a) * o.r };
        if (!o.on || (ecart > R * 0.3 && o.r > R * 0.92) || pris.some((q) => Math.hypot(q.x - p.x, q.y - p.y) < ecart)) continue;
        o.on = false; pris.push(p);
      }
    }
    if (tous.filter((o) => o.on).length !== Math.round(allumes)) throw new Error('part-allumee : le compte est faux');
    const d = pas * 2;
    return { tous, d, clair: empreinte(formes, 180), sombre: empreinte(formes, 180, { couleur: eteint, force: 0.62 }) };
  }, [allumes, total, formes, eteint, rayon]);
  const ref = useToile((ctx, L, H) => {
    if (fond) { ctx.fillStyle = fond; ctx.fillRect(0, 0, L, H); }
    const [cx, cy, R] = [x * L, y * H, rayon * H];
    lueur(ctx, cx, cy, R * 1.9, halo, 0.2 * arrive(t, depart, 0.9) * (1 + 0.15 * souffle(t, 3)));
    const rot = t * 0.04;
    for (const o of [...tous].reverse()) {
      const p = arrive(t, (o.r / R) * 0.35, 0.45);
      if (p <= 0) continue;
      const quand = depart + dureeVague * (o.r / R);
      const k = o.on ? Math.min(1, Math.max(0, (t - quand) / 0.16)) : 0;
      const secousse = t > quand ? Math.exp(-(t - quand) * 5) : 0;
      const r = o.r * (1.45 - 0.45 * p);
      const [px, py] = [cx + Math.cos(o.a + rot) * r + Math.sin(t * 60 + o.a) * 4 * secousse, cy + Math.sin(o.a + rot) * r];
      const taille = d * p * (1 + (o.on ? 0.18 * secousse : 0));
      const penche = Math.sin((t - quand) * 34) * 0.3 * secousse + 0.05 * souffle(t, 4, o.a);
      if (k > 0) lueur(ctx, px, py, taille * 0.95, halo, 0.34 * k);
      if (k < 1) poser(ctx, sombre, px, py, taille, penche);
      if (k > 0) { ctx.globalAlpha = k; poser(ctx, clair, px, py, taille, penche); ctx.globalAlpha = 1; }
    }
  });
  return <canvas ref={ref} style={plein} />;
}
