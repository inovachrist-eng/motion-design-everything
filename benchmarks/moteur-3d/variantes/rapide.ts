/** Formes serrées et passe rapide : ce qui est proposé. */
import { monde, plans, type Scene } from './commun.ts';

export const ouvre = (place: HTMLElement, scene: Scene) =>
  scene.plans ? plans(place, scene, { flouUneFois: true }) : monde(place, scene, { largeur: 1280, passeRapide: true, essais: { serrees: true, voisins: 0, pas: 300 } });
