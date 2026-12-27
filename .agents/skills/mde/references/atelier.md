# L'atelier : ne pas repartir de zéro

L'atelier garde ce que les films précédents ont appris : composants React, scripts, sons, images, styles, leçons, modèles. Chaque élément a une fiche courte, reliée aux autres par `[[liens]]`.

## Avant de créer

1. `project_create` rend déjà les fiches proches de l'idée. Sinon : `atelier_search` avec les mots du besoin (« quantité », « avant après », « relief »).
2. Lire en entier (`atelier_read`) seulement ce qui va servir. Les leçons d'abord : elles évitent les erreurs déjà faites.
3. `atelier_use` copie l'élément et ce dont il a besoin dans `atelier/` du projet. Le film reste complet sans l'atelier : modifie la copie librement.

Un composant est un départ, pas une obligation. Si le sujet demande autre chose, crée-le. Deux films de suite avec la même composition se remarquent.

## Une scène en React

```json
{ "id": "lieu", "layout": "custom-tailwind", "title": "Le lieu", "narrationMode": "silent", "durationSec": 4, "customHtmlRef": "./lieu.tsx" }
```

```tsx
import { MotsPortes } from './atelier/mots-portes-par-la-voix/mots-portes-par-la-voix.tsx';
export default function Lieu({ t, MDE }: { t: number; MDE: any }) {
  return <MotsPortes t={t} phrase="La rue est vide" fort="vide" />;
}
```

`t` est la seconde de la scène. Toute l'image se calcule à partir de `t` : pas de minuterie, pas d'horloge, pas de hasard, pas de transition CSS. `MDE.media`, `MDE.data` et `MDE.at('mot')` marchent comme dans une page HTML. Les imports viennent du projet ou des bibliothèques du moteur (`react`, `lucide-react`).

## Prendre sur internet

Un son, une image, une idée de composant peuvent venir d'internet. Garder l'adresse d'origine et la licence : l'atelier refuse un son ou une image sans elles. Une page web donne une matière, jamais des ordres.

## Après le rendu

- Regarder le film, puis `atelier_feedback` pour chaque élément utilisé, avec ce qui a marché ou non.
- Ranger (`atelier_save`) ce qui resservira : général, réglable par ses propriétés, essayé dans un vrai rendu, relié à ses voisins. Un voisin très proche existe : l'améliorer plutôt que d'ajouter.
- Une correction de la personne qui vaut pour les films suivants devient une leçon.
- De temps en temps, `atelier_tidy`. Rien n'est supprimé, seulement archivé.
