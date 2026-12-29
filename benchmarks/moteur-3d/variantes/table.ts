/** Seulement le bruit lu dans une texture préparée. */
import { monde, plans, type Scene } from './commun.ts';

export const ouvre = (place: HTMLElement, scene: Scene) =>
  scene.plans ? plans(place, scene, { flouUneFois: false }) : monde(place, scene, { largeur: 1280, passeRapide: false, essais: { serrees: false, table: true } });
