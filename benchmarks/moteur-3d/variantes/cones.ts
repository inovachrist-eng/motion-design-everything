/** Seulement la passe rapide, sans les blocs voisins, avec assez de pas pour boucher les trous des crêtes. */
import { monde, plans, type Scene } from './commun.ts';

export const ouvre = (place: HTMLElement, scene: Scene) =>
  scene.plans ? plans(place, scene, { flouUneFois: true }) : monde(place, scene, { largeur: 1280, passeRapide: true, essais: { serrees: false, voisins: 0, pas: 300 } });
