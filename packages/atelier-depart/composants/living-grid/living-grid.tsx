import { type Ctx, melange, plein, useToile } from '../drawing/drawing.ts';
import { borne, flou, mix } from '../gestes/gestes.ts';
import { arrive, voyage } from '../rhythm/rhythm.ts';

interface Reglages { image?: string; colonnes?: number; start?: number; onde?: number; revele?: number; grossit?: number; background?: string; points?: string; accent?: string; ombre?: string; pas?: number; shutter?: number; centre?: [number, number] }

const images = new Map<string, { gris?: Uint8ClampedArray; l: number; h: number; attente?: Promise<unknown> }>();
/** La photo, lue une fois en gris à la taille de la trame. */
function lire(src: string, l: number, h: number) {
  const cle = `${l}x${h}|${src.length}|${src.slice(-80)}`;
  let x = images.get(cle);
  if (!x) {
    const nouvelle: NonNullable<typeof x> = { l, h };
    const i = new Image(); i.src = src;
    nouvelle.attente = i.decode().then(() => {
      const c = document.createElement('canvas'); c.width = l; c.height = h;
      const g = c.getContext('2d', { willReadFrequently: true })!;
      const e = Math.max(l / i.naturalWidth, h / i.naturalHeight);
      g.drawImage(i, (l - i.naturalWidth * e) / 2, (h - i.naturalHeight * e) / 2, i.naturalWidth * e, i.naturalHeight * e);
      const d = g.getImageData(0, 0, l, h).data;
      const gris = new Uint8ClampedArray(l * h);
      for (let k = 0; k < gris.length; k++) gris[k] = 0.3 * d[k * 4]! + 0.59 * d[k * 4 + 1]! + 0.11 * d[k * 4 + 2]!;
      nouvelle.gris = gris;
    });
    images.set(cle, nouvelle); x = nouvelle;
  }
  return x;
}

/** Une boule éclairée et son ombre, quand aucune photo n'est donnée : la clarté du point (x, y), en hauteurs d'image. */
function boule(x: number, y: number, t: number): number {
  const [cx, cy, r] = [0.16 * Math.sin(t * 1.5), 0.02 - 0.05 * Math.abs(Math.sin(t * 3.2)), 0.33];
  const [dx, dy] = [(x - cx) / r, (y - cy) / r];
  const d2 = dx * dx + dy * dy;
  const a = t * 1.1 + 0.6, [lx, ly, lz] = [-0.62 * Math.cos(a), -0.6, 0.5 + 0.25 * Math.sin(a)];
  if (d2 < 1) {
    const z = Math.sqrt(1 - d2), n = Math.hypot(lx, ly, lz);
    const f = Math.max(0, (dx * lx + dy * ly + z * lz) / n);
    return 0.04 + 0.86 * f + 0.6 * f ** 24;
  }
  const o = Math.hypot((x - cx - 0.12) / 0.42, (y - 0.4) / 0.085);
  return 0.8 - 0.12 * (y + 0.5) - 0.62 * borne(1.25 - o);
}

export function dessinerTrame(ctx: Ctx, t: number, r: Reglages) {
  const { image, colonnes = 64, start: debut = 0, onde = 0.9, revele = 1, grossit, background: fond = '#ffc93c', points = '#17130f', accent = '#ff3b1f', centre = [0.5, 0.5] } = r;
  const [l, h] = [ctx.canvas.width, ctx.canvas.height];
  const cote = l / colonnes, lignes = Math.ceil(h / cote);
  const photo = image ? lire(image, colonnes, lignes) : undefined;
  const q = t - debut;
  ctx.fillStyle = fond; ctx.fillRect(0, 0, l, h);
  // La fin : les points grossissent jusqu'à ne laisser que leur couleur, et la scène suivante part de là.
  const plein = grossit === undefined ? 0 : voyage(t, grossit, 0.5);
  if (plein >= 1) { ctx.fillStyle = points; ctx.fillRect(0, 0, l, h); return; }
  for (let j = 0; j < lignes; j++) for (let i = 0; i < colonnes; i++) {
    const [x, y] = [(i + 0.5) * cote, (j + 0.5) * cote];
    const loin = Math.hypot(x / l - centre[0], ((y / h - centre[1]) * h) / l);
    // L'onde part du centre : chaque point naît, passe par le carré, puis prend sa taille dans l'image.
    const p = arrive(q, loin * onde, 0.5);
    if (p <= 0) continue;
    const vague = Math.sin(borne((q - loin * onde) / 0.7) * Math.PI);
    const clair = photo ? (photo.gris?.[j * colonnes + i] ?? 128) / 255 : boule((x - l / 2) / h, (y - h / 2) / h, q);
    const vu = voyage(q, loin * onde + 0.12, Math.max(0.05, revele * 0.6));
    const taille = mix(0.34, 0.06 + 0.98 * Math.sqrt(borne(1 - clair)), vu) * p + 0.22 * vague * (1 - vu);
    const d = cote * mix(taille, 1.5, plein * borne(1.4 - loin));
    const rond = mix(0.5, 0.12, borne(vague * 1.4) * (1 - plein));
    ctx.fillStyle = vague > 0.02 && vu < 1 ? melange(accent, points, vu) : points;
    ctx.beginPath(); ctx.roundRect(x - d / 2, y - d / 2, d, d, d * rond); ctx.fill();
  }
}

export default function TrameVivante({ t, ...r }: Reglages & { t: number }) {
  const ref = useToile((ctx) => {
    if (r.image) {
      const co = r.colonnes ?? 64, x = lire(r.image, co, Math.ceil(ctx.canvas.height / (ctx.canvas.width / co)));
      // La photo arrive : l'image du film attend, puis se redessine avec elle.
      if (!x.gris) (window as unknown as { MDE: { wait(p: Promise<unknown>): void } }).MDE.wait(x.attente!.then(() => dessinerTrame(ctx, t, r)));
    }
    flou(ctx, t, (c, s) => dessinerTrame(c, s, r), r.pas ?? 4, r.shutter ?? 1 / 60, [r.start ?? 0, Infinity]);
  });
  return <canvas ref={ref} style={plein} />;
}
