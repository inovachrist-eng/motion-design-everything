import { plein, toile, useToile } from '../dessin/dessin.ts';
import { aleatoire } from '../gestes/gestes.ts';
import { TEXTE, usePolices } from '../polices/polices.ts';

interface Reglages { vignette?: number; grain?: number; cadence?: number; repere?: string; couleur?: string; color?: string; bandes?: number }
let bruit: string | undefined;
function grainee() {
  if (bruit) return bruit;
  const g = toile(512, 512), hasard = aleatoire(11), d = g.createImageData(512, 512);
  for (let i = 0; i < d.data.length; i += 4) { const v = hasard() * 255; d.data[i] = d.data[i + 1] = d.data[i + 2] = v; d.data[i + 3] = 255; }
  g.putImageData(d, 0, 0); bruit = `url(${g.canvas.toDataURL()})`;
  return bruit;
}

/** Le dernier calque de toutes les scènes : le même regard sur tout le film. */
export default function Finition({ film, vignette = 0.13, grain = 0.05, cadence = 24, repere, couleur, color, bandes = 0 }: Reglages & { t: number; film: number }) {
  usePolices();
  const ink = couleur ?? color ?? '#ffffff';
  const ref = useToile((c, l, h) => {
    if (vignette > 0) { const g = c.createRadialGradient(l / 2, h * 0.46, h * 0.45, l / 2, h / 2, l * 0.66); g.addColorStop(0, 'rgb(20 8 24 / 0)'); g.addColorStop(1, `rgb(20 8 24 / ${vignette})`); c.fillStyle = g; c.fillRect(0, 0, l, h); }
    if (bandes > 0) { c.fillStyle = '#000'; c.fillRect(0, 0, l, h * bandes); c.fillRect(0, h * (1 - bandes), l, h * bandes); }
    // Assez grand pour être lu : un repère de deux millimètres ne sert à personne.
    if (repere) { c.font = `700 ${h * 0.03}px "${TEXTE}"`; c.fillStyle = ink; c.globalAlpha = 0.9; c.fillText(repere, l * 0.04, h * (0.93 - bandes)); c.globalAlpha = 1; }
  });
  // Le grain change d'image en image, toujours de la même façon pour la même seconde.
  const place = aleatoire(Math.floor(film * cadence) + 1), [x, y] = [place() * 512, place() * 512];
  return (
    <>
      <canvas ref={ref} style={plein} />
      {grain > 0 && <div style={{ ...plein, opacity: grain, mixBlendMode: 'overlay', backgroundImage: grainee(), backgroundPosition: `${x}px ${y}px` }} />}
    </>
  );
}
