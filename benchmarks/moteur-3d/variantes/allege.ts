/** Le vide est traversé d'abord en petit, le flou est fait une seule fois. Même image attendue. */
import { monde, plans, type Scene } from './commun.ts';

export const ouvre = (place: HTMLElement, scene: Scene) =>
  scene.plans ? plans(place, scene, { flouUneFois: true }) : monde(place, scene, { largeur: 1280, passeRapide: true, essais: { serrees: false } });
