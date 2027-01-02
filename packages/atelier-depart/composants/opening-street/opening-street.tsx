import { useMemo } from 'react';
import { voyage } from '../rhythm/rhythm.ts';
import { dessiner, lueur, melange, plein, sort, toile, useToile, vide, type Forme } from '../drawing/drawing.ts';

// Une façade à plat, projetée colonne par colonne : la perspective est juste, sans moteur 3D.
const U = 640, HT = 1000, SOL = 960, FOC = 3150, LAT = 1.68, PORTE = { x: 45, l: 550, h: 440 };

export default function RueQuiSOuvre({ t, nombre, vitrine, enseigne, depart = 0.7, pas = 0.24, nuit = '#0d1a24', mur = '#2c3b45', lumiere = '#ffe9bd', couleurVitrine = '#3a2a1c' }: { t: number; nombre: number; vitrine: Forme[]; enseigne?: Forme[]; depart?: number; pas?: number; nuit?: string; mur?: string; lumiere?: string; couleurVitrine?: string }) {
  const n = Math.round(nombre);
  const LARG = U * (n + 2);
  const prets = useMemo(() => {
    const g = toile(LARG, HT);
    g.fillStyle = mur; g.fillRect(0, 0, LARG, HT);
    for (let y = 0, r = 0; y < 480; y += 24, r++) for (let x = (r % 2) * 32; x < LARG; x += 64) { g.fillStyle = melange(mur, nuit, 0.15 + 0.5 * sort(x * 0.37 + r * 17)); g.fillRect(x + 2, y + 2, 60, 20); }
    for (let i = 0; i < n + 2; i++) {
      const x = i * U;
      for (const fx of [95, 385]) { g.fillStyle = melange(mur, '#ffffff', 0.12); g.fillRect(x + fx - 14, 96, 188, 250); g.fillStyle = nuit; g.fillRect(x + fx, 110, 160, 220); g.fillStyle = melange(mur, '#ffffff', 0.08); g.fillRect(x + fx + 76, 110, 8, 220); }
      g.fillStyle = melange(mur, nuit, i === 0 || i === n + 1 ? 0.25 : 0.6); g.fillRect(x + 6, 420, U - 12, SOL - 420);
      if (i === 0 || i === n + 1) continue; // une maison voisine à chaque bout
      g.fillStyle = melange(mur, '#ffffff', 0.1); g.fillRect(x + 20, SOL - PORTE.h - 84, U - 40, 70);
      if (enseigne) dessiner(g, enseigne, x + U / 2, SOL - PORTE.h - 52, 120);
    }
    const dedans = toile(LARG, HT);
    const f = dedans.createLinearGradient(0, SOL - 520, 0, SOL);
    f.addColorStop(0, lumiere); f.addColorStop(1, melange(lumiere, couleurVitrine, 0.35));
    dedans.fillStyle = f; dedans.fillRect(0, SOL - 560, LARG, 620);
    for (let i = 1; i <= n; i++) {
      dedans.fillStyle = couleurVitrine; dedans.fillRect(i * U + PORTE.x, SOL - 96, PORTE.l, 96);
      for (const h of [215, 330]) dedans.fillRect(i * U + PORTE.x + 24, SOL - h, PORTE.l - 48, 10);
      // Élargis d'avance : la perspective les resserre.
      for (let k = 0; k < 6; k++) { dedans.save(); dedans.translate(i * U + PORTE.x + 150 + (k % 2) * 250, SOL - [150, 268, 382][Math.floor(k / 2)]!); dedans.scale(1.9, 1); dessiner(dedans, vitrine, 0, 0, 106 + 12 * sort(i * 9 + k)); dedans.restore(); }
    }
    return { murs: g.canvas, dedans: dedans.canvas, devant: toile(LARG, HT) };
  }, [n, LARG, vitrine, enseigne, nuit, mur, lumiere, couleurVitrine]);

  const ref = useToile((ctx, L, H) => {
    const CX = L * 0.13, HZ = H * 0.593, HCAM = 0.3;
    const z0 = 2.6 + 0.85 * voyage(t, -0.2, 3) + 0.05 * Math.max(0, t - 1.5);
    const zf = z0 + n + 0.02;
    const ysol = (z: number, h = 0) => HZ + (FOC * (HCAM - h)) / z;
    const xm = (lat: number, z: number) => CX + (FOC * lat) / z;
    // Le rideau le plus lointain se lève en premier : la lumière vient vers nous.
    const ouvert = Array.from({ length: n + 2 }, (_, i) => { const m = i - 1; return m < 0 || m >= n ? 0 : voyage(t, depart + (n - 1 - m) * pas, 0.55); });
    const a = prets.devant;
    a.clearRect(0, 0, LARG, HT); a.drawImage(prets.murs, 0, 0);
    for (let i = 1; i <= n; i++) {
      const x = i * U + PORTE.x, haut = SOL - PORTE.h, bas = PORTE.h * (1 - ouvert[i]! * 0.94);
      a.clearRect(x, haut, PORTE.l, PORTE.h);
      a.save(); a.beginPath(); a.rect(x, haut, PORTE.l, bas); a.clip();
      for (let y = bas; y > -26; y -= 26) { const q = a.createLinearGradient(0, haut + y - 26, 0, haut + y); q.addColorStop(0, melange(mur, '#ffffff', 0.3)); q.addColorStop(1, melange(mur, nuit, 0.35)); a.fillStyle = q; a.fillRect(x, haut + y - 26, PORTE.l, 26); }
      a.restore();
      a.save(); a.globalAlpha = 0.5 * ouvert[i]!; a.fillStyle = lumiere; for (const bx of [x - 9, x + PORTE.l]) a.fillRect(bx, SOL - PORTE.h * ouvert[i]!, 9, PORTE.h * ouvert[i]!); a.restore();
    }
    const ciel = ctx.createLinearGradient(0, 0, 0, H * 0.7); ciel.addColorStop(0, nuit); ciel.addColorStop(1, melange(nuit, mur, 0.7));
    ctx.fillStyle = ciel; ctx.fillRect(0, 0, L, H);
    const rue = ctx.createLinearGradient(0, HZ, 0, H); rue.addColorStop(0, melange(nuit, mur, 0.6)); rue.addColorStop(1, nuit);
    ctx.fillStyle = rue; ctx.fillRect(0, ysol(zf), L, H);
    const large = 2;
    for (let x = Math.floor(xm(LAT, zf)); x < L; x += large) {
      const z = (FOC * LAT) / (x - CX), z2 = (FOC * LAT) / (x + large - CX);
      const s = (z - z0 + 1) * U, ds = Math.max(0.5, (z - z2) * U), e = FOC / z / U;
      if (s < 1 || s > LARG - 2) continue;
      const si = ((FOC * (LAT + 0.035)) / (x - CX) - z0 + 1) * U; // la vitrine est un peu en retrait
      const vu = ouvert[Math.floor(s / U)]! > 0 && si > 1 && si < LARG - 2;
      const colonne = (hd: number, hf: number) => {
        if (vu) ctx.drawImage(prets.dedans, si, SOL - hd, ds, hd, x, ysol(z) - hd * e, large, hd * e);
        ctx.drawImage(a.canvas, s - ds, SOL - hf, ds, hf, x, ysol(z) - hf * e, large, hf * e);
      };
      colonne(560, SOL);
      // Le même mur, retourné sur le pavé mouillé.
      ctx.save(); ctx.globalAlpha = 0.22; ctx.translate(0, 2 * ysol(z)); ctx.scale(1, -1); colonne(440, 560); ctx.restore();
    }
    for (let i = 1; i <= n; i++) {
      const o = ouvert[i]!; if (o <= 0) continue;
      const p = z0 + i - 1 + PORTE.x / U, q = p + PORTE.l / U, loin = 0.95 * o;
      const pts: [number, number][] = [[xm(LAT, p), ysol(p)], [xm(LAT, q), ysol(q)], [xm(LAT - loin, q + 0.1), ysol(q + 0.1)], [xm(LAT - loin, p - 0.25), ysol(p - 0.25)]];
      const g = ctx.createLinearGradient((pts[0]![0] + pts[1]![0]) / 2, (pts[0]![1] + pts[1]![1]) / 2, (pts[2]![0] + pts[3]![0]) / 2, (pts[2]![1] + pts[3]![1]) / 2);
      g.addColorStop(0, lumiere); g.addColorStop(1, vide(lumiere));
      ctx.save(); ctx.globalAlpha = 0.7 * o; ctx.beginPath(); pts.forEach((c, j) => (j ? ctx.lineTo(...c) : ctx.moveTo(...c))); ctx.closePath(); ctx.fillStyle = g; ctx.fill(); ctx.restore();
      lueur(ctx, xm(LAT, (p + q) / 2), ysol((p + q) / 2, 0.35), (FOC / p) * 0.55, lumiere, 0.2 * o);
    }
  });
  return <canvas ref={ref} style={plein} />;
}
