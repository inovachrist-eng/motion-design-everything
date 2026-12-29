/** La façon de dessiner du film « Dark in Nubia » : chaque rayon traverse tout le vide, chaque flou est refait. */
import { monde, plans, type Scene } from './commun.ts';

export const ouvre = (place: HTMLElement, scene: Scene) =>
  scene.plans ? plans(place, scene, { flouUneFois: false }) : monde(place, scene, { largeur: 1280, passeRapide: false, essais: { serrees: false } });
