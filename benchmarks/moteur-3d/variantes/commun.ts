/** Ce que toutes les variantes partagent : ouvrir une scène du banc et la dessiner à un instant. */
import { lieux, vueDe, type Reglages } from '../../../packages/atelier-depart/composants/monde-3d/lieux.ts';
import { ouvreToile, type Essais } from '../../../packages/atelier-depart/composants/monde-3d/toile.ts';

export interface Scene { monde?: Reglages; plans?: number; duree: number; instants: number[] }
export interface Dessin { /** Dessine et n'a fini que lorsque la carte graphique a fini. */ dessine(t: number): void; ferme(): void }

export function monde(place: HTMLElement, scene: Scene, options: { largeur: number; passeRapide: boolean; essais?: Essais }): Dessin {
  const toile = document.createElement('canvas');
  toile.style.cssText = 'position:absolute;inset:0;width:100%;height:100%';
  place.append(toile);
  const o = ouvreToile(toile, lieux[scene.monde!.lieu], options);
  const g = toile.getContext('webgl2')!;
  const un = new Uint8Array(4);
  return {
    dessine(t) {
      o.dessine(t, scene.duree, vueDe(scene.monde!, t, scene.duree));
      // Reading one point waits for the whole picture.
      g.readPixels(0, 0, 1, 1, g.RGBA, g.UNSIGNED_BYTE, un);
    },
    ferme() { o.ferme(); toile.remove(); },
  };
}

/** Une image de montagnes, toujours la même, plus claire quand elle est plus loin. */
function silhouette(n: number, total: number): HTMLCanvasElement {
  const c = document.createElement('canvas');
  c.width = 2400; c.height = 1350;
  const g = c.getContext('2d')!;
  const loin = 1 - n / (total - 1);
  if (n === 0) {
    const ciel = g.createLinearGradient(0, 0, 0, 1350);
    ciel.addColorStop(0, '#26335c'); ciel.addColorStop(0.55, '#c96f4e'); ciel.addColorStop(1, '#f3c58b');
    g.fillStyle = ciel; g.fillRect(0, 0, 2400, 1350);
  }
  const bruit = (x: number) => Math.sin(x * 0.0031 + n * 9) * 0.5 + Math.sin(x * 0.0113 + n * 5) * 0.27 + Math.sin(x * 0.041 + n) * 0.1 + Math.sin(x * 0.17 + n * 3) * 0.03;
  g.fillStyle = `hsl(${18 + loin * 190} ${28 + loin * 12}% ${7 + loin * 34}%)`;
  g.beginPath(); g.moveTo(0, 1350);
  for (let x = 0; x <= 2400; x += 4) g.lineTo(x, 640 + n * 130 - bruit(x) * (190 - n * 12));
  g.lineTo(2400, 1350); g.fill();
  return c;
}

const FOCALE = 1100;
/** Des plans découpés que la caméra traverse. `flouUneFois` : le flou est cuit dans l'image au lieu d'être refait à chaque image. */
export function plans(place: HTMLElement, scene: Scene, options: { flouUneFois: boolean }): Dessin {
  const total = scene.plans!;
  const fond = document.createElement('div');
  fond.style.cssText = `position:absolute;inset:0;overflow:hidden;background:#0b0d12;perspective:${FOCALE}px`;
  const monte = document.createElement('div');
  monte.style.cssText = 'position:absolute;inset:0;transform-style:preserve-3d';
  for (let n = 0; n < total; n++) {
    const z = 900 * (1 - n / (total - 1));
    const flou = n === total - 1 ? 9 : n === 0 ? 3 : 0;
    let c = silhouette(n, total);
    if (flou && options.flouUneFois) {
      const net = c;
      c = document.createElement('canvas');
      c.width = net.width; c.height = net.height;
      const g = c.getContext('2d')!;
      g.filter = `blur(${(flou * net.width) / 1920}px)`;
      g.drawImage(net, 0, 0);
    }
    c.style.cssText = `position:absolute;inset:0;width:100%;height:100%;transform:translateZ(${-z}px) scale(${((FOCALE + z) / FOCALE) * 1.06});${flou && !options.flouUneFois ? `filter:blur(${flou}px)` : ''}`;
    monte.append(c);
  }
  fond.append(monte);
  place.append(fond);
  return {
    dessine(t) {
      const p = t / scene.duree;
      monte.style.transform = `translate3d(${(0.5 - p) * 90}px,0,${p * 170}px) rotateY(${(p - 0.5) * 1.6}deg)`;
    },
    ferme: () => fond.remove(),
  };
}
