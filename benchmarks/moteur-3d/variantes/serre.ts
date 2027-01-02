/** Seulement les formes serrées : la même image que `reference`, au point près. */
import { monde, plans, type Scene } from './commun.ts';

export const ouvre = (place: HTMLElement, scene: Scene) =>
  scene.plans ? plans(place, scene, { flouUneFois: false }) : monde(place, scene, { largeur: 1280, passeRapide: false, essais: { serrees: true } });
