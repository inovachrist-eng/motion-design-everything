# MDE v8 — Rendu hybride et Rive

- Statut : **validé le 2026-12-26**. Les parties 1 à 4 le sont en partie : voir le [rapport du lot 2](LOT_2_REPORT.md).
- Dépend de [ARCHITECTURE_V8.md](ARCHITECTURE_V8.md) (format, IR, ticks). Les identifiants `V5-`, `V6-`, `RIV-`, `REN-` renvoient à [l'audit](../archives/audit-v8/AUDIT_COMPLET.md).

## 1. Le plateau 2.5D

Une séquence = une page Chrome = un `SpatialStage`. Tous les objets de la séquence y vivent, sur des plans de profondeur, devant une caméra unique.

| Plan `z` | Contenu | Technique |
|---|---|---|
| 0 | Fond, matière | CSS |
| 1 | Clip, photo, document | `<canvas>` alimenté image par image |
| 2 | 3D courte | Canvas WebGL transparent |
| 3 | Graphiques, textes, diagrammes | DOM / SVG |
| 4 | Acteurs | Canvas Rive transparent |
| 5 | Sous-titres, repère d'acte | DOM, **hors caméra** |

Le plan 5 ne bouge jamais : un sous-titre reste lisible quel que soit le mouvement.

**Trois boîtes imbriquées par objet**, chacune avec un seul propriétaire :

```html
<div data-obj="chart">      <!-- position : écrite par le plateau -->
  <div data-motion>         <!-- entrée, sortie, magic move : écrite par le plateau -->
    <div data-content>      <!-- dessin interne : écrit par le composant -->
```

Un effet d'entrée ne peut donc plus effacer la position d'un élément. C'est la correction de fond du badge de la v5 (V5-01).

**Boucle de rendu**

```ts
async function renderAt(tick: Tick) {
  stage.applyTracks(tick);        // positions, opacités, caméra : fonctions pures du tick
  await media.showFrame(tick);    // image vidéo exacte
  actors.advanceTo(tick);         // pas fixes
  scene3d.draw(tick);
  await stage.settled();          // tout est peint avant la capture
}
```

Interdits dans le plateau : `Date.now()`, `Math.random()`, `requestAnimationFrame`, animations CSS, `<video>` en lecture libre, police chargée depuis le réseau.

## 2. Caméra par intention

```ts
cameraIntent: {
  mode: 'hold' | 'push' | 'pull' | 'track' | 'reveal' | 'rack';
  subject: string;                         // clé d'objet, ou "chart.fr"
  framing: 'wide' | 'medium' | 'close';
  transitionStyle?: 'smooth' | 'snappy' | 'cut';
  continuity?: 'carry' | 'reset';          // défaut : carry
}
```

| Mode | Sens | Usage |
|---|---|---|
| `hold` | Cadre fixe | Laisser lire |
| `push` / `pull` | Se rapprocher / s'éloigner | Insister / replacer dans le contexte |
| `track` | Aller d'un sujet au suivant | Enchaîner deux idées |
| `reveal` | Élargir pour faire entrer un élément | Comparaison, retournement |
| `rack` | Mise au point d'un plan à l'autre | Avant-plan / arrière-plan |

**Résolution**
1. Lire la boîte mesurée du sujet.
2. Calculer le zoom pour qu'il occupe la part visée : `wide` montre tout l'espace de l'idée (pas de zoom, pour ne pas faire respirer le cadre à chaque légende), `medium` 45–65 %, `close` 65–80 % de la dimension limitante.
3. Garder la zone de sécurité (5 % par bord) et 25 % d'espace libre.
4. Repartir de la position **et de la vitesse** précédentes, pour éviter les à-coups.
5. Durée du mouvement : 0,6 à 1,8 s selon la distance.
6. Contrôler toute la trajectoire à chaque image, pas seulement l'arrivée. Échec → `MDE8_FRAMING_IMPOSSIBLE`, avec l'image fautive.

Aucun roulis. L'inclinaison en perspective est limitée à 6° et réservée au plateau 2.5D.

## 3. Magic Move

Deux objets partagent un `sharedKey`. Le premier est `morph-carrier` ; le second reçoit.

| Paire | Ce qui se passe |
|---|---|
| Même genre (texte → texte, photo → photo) | Position, taille et couleur interpolées ; fondu croisé court du contenu |
| `number` → barre, point ou part de graphique | Le chiffre voyage jusqu'à l'étiquette, la forme grandit depuis lui |
| `photo` / `clip` → vignette | Recadrage continu, sans déformer l'image |
| Autre paire | **Erreur de compilation**, avec la liste des paires possibles |

- Durée 0,5 à 0,9 s, à cheval sur la fin d'un beat et le début du suivant.
- Le texte n'est jamais étiré : sa taille de police est recalculée.
- Portée : **une séquence**. Entre séquences, la continuité passe par un raccord de composition (§ 7).
- Contrat final : l'objet porté coïncide avec sa destination à 1 px près.

## 4. Vidéo et photos

- Les images sont extraites en amont par FFmpeg, à la cadence du projet, puis affichées une par une. Pas de lecture libre, donc pas d'image perdue.
- Le cache d'extraction est limité à la fenêtre du segment et libéré ensuite.
- **La boucle avec gel disparaît** (V5-03) : si un clip est plus court que son temps d'écran, la compilation échoue et propose un autre plan ou un beat plus court.

**Fiche obligatoire par média** (`*.media.json`) :

```json
{
  "sha256": "…",
  "origin": "URL de la page source",
  "author": "…",
  "license": "CC-BY-SA-4.0",
  "attribution": "…",
  "subjects": ["rue", "passants"],
  "checkedBy": "human",
  "burnedInText": false,
  "logo": false,
  "identifiablePeople": false
}
```

- Sans licence connue, le média est refusé.
- `must` (storyboard) doit être couvert par `subjects`.
- `checkedBy` vaut `human` ou `vision-model`. Une vérification par IA produit un avertissement tant qu'un humain n'a pas confirmé, au moins avant le rendu final.
- Une image générée est autorisée comme illustration, jamais présentée comme une archive.

## 5. 3D chirurgicale

Trois usages seulement : `relief` (matière, relief), `emblem` (objet-symbole), `data-to-world` (une donnée 2D déjà lue devient une scène).

- 8 s maximum par plan, 1 contexte WebGL à la fois, libéré à la fin du plan.
- Une donnée chiffrée garde toujours sa lecture 2D à l'écran ou juste avant.
- `three` est déjà installé (0.188.0). Il remplace le moteur WebGL maison, dont le décor automatique masquait le sujet (V6-05).
- Aucun objet ajouté par le moteur sans figurer dans le storyboard.
- **Le lot 3D est le dernier.** Si l'extrait pilote est bon sans elle, elle reste désactivée.

## 6. Rive

### État réel

Aucun `.riv` dans le dépôt, et le chargement actuel n'attend pas la promesse de `load()` (RIV-01). La v8 repart d'un nouvel adaptateur, sur la version installée de `@rive-app/canvas-advanced` (2.61.0). Tant qu'aucun rig n'est validé, `kind: "actor"` est refusé avec un message clair, **sans personnage de remplacement**.

### Cahier des charges du rig maître (à remettre au créateur)

| Couche | Entrée | Type | Valeurs |
|---|---|---|---|
| Corps | `pose` | enum | `neutral`, `explain`, `point-left`, `point-right`, `think`, `react` |
| Visage | `emotion` | enum | `neutral`, `curious`, `concerned`, `surprised`, `confident` |
| Bouche | `viseme` | number | 0 à 8 |
| Regard | `lookX`, `lookY` | number | −1 à 1 |
| Micro-vie | `breath`, `blink` | number | 0 à 1, pilotés par MDE |
| Identité | `skin`, `hair`, `outfit`, `accessory` | enum | Variantes du rig |
| Couleurs | `primary`, `secondary` | color | Tokens du projet |

- Un *artboard* nommé `Actor`, une *state machine* nommée `Main`, un *view model* nommé `ActorVM`.
- Les couches doivent être indépendantes : changer d'émotion ne relance pas la pose.
- **Aucune transition aléatoire** dans le fichier.
- Pas de ressemblance avec une personne réelle.

### Contrat

Au premier import, MDE lit les propriétés du `.riv` et produit `*.rive.json` : noms, types, valeurs, empreinte. Le compilateur compare chaque demande à ce fichier.

- Entrée absente ou de mauvais type → `MDE8_RIVE_INPUT_MISMATCH`, compilation refusée.
- Empreinte différente → contrat à régénérer.

### Temps déterministe

- L'acteur avance par pas fixes de `1/fps`, dans l'ordre : appliquer les entrées du tick, puis `advanceAndApply(1/fps)`, puis dessiner.
- Une *state machine* garde un état : on ne peut pas sauter directement à une image. Pour démarrer un segment au milieu, on **rejoue tous les pas depuis l'entrée de l'acteur, sans dessiner**.
- Les clignements viennent d'une graine calculée sur la clé de l'objet.
- **Test d'acceptation** : l'image 200 obtenue en continu et par rejeu doit être identique.

### Synchronisation des lèvres

Sans phonèmes, on ne prétend pas en avoir. Deux niveaux déclarés : `viseme` si l'alignement fournit les phonèmes, sinon `energy` (ouverture selon le volume). Le rapport indique lequel a servi.

### Mémoire WASM

| Objet | Partage | Libération |
|---|---|---|
| Module WASM | 1 par page | Fermeture de la page |
| `File` | 1 par `.riv`, compté | `unref()` |
| `Artboard`, `StateMachineInstance` | 1 par acteur | `delete()` |
| `ViewModelInstance` | 1 par acteur | Une seule libération ; `delete()` ou `unref()` à trancher par test |

- Libération dans l'ordre inverse de la création, dans un `finally`.
- Maximum 3 acteurs simultanés.
- **Test de fuite** : 200 cycles création / libération ; la mémoire WASM ne doit plus croître après les 20 premiers.

## 7. Rendu segmenté, 30 à 60 min

```text
IR → segments de 10 s max → Chrome → segment.mp4 + segment.json
                                          ↓
                     assemblage sans réencodage → audio maître ajouté une fois
```

**Découpage.** Une séquence est coupée en segments de 10 s au plus, aux limites d'images exactes. Comme l'état dépend seulement du tick, deux segments voisins se raccordent sans différence visible ; un test compare l'image de jonction aux deux modes de rendu.

**Raccord entre séquences.** Coupe franche par défaut. Un fondu devient un petit segment dédié. Si FFmpeg échoue, **le rendu s'arrête avec l'erreur** : plus de repli silencieux (REN-03).

**Empreinte d'un segment** : IR utile du segment, contenu des médias et polices, versions du plateau, de Chrome et de FFmpeg, profil. Tout ce qui change l'image change l'empreinte.

**Reprise après incident**
1. Écriture dans `segment.tmp`, contrôle du nombre d'images, puis renommage.
2. Le journal `render.jsonl` note chaque segment terminé.
3. Au redémarrage, on relit le journal, on vérifie les fichiers et on rend uniquement ce qui manque.

**Cache**
- Un segment du rendu en cours est **épinglé** : jamais supprimé (REN-01).
- Le nettoyage a lieu après un rendu réussi, sur les plus anciens, y compris les fichiers intermédiaires (REN-04).
- Avant de démarrer, MDE estime l'espace requis et refuse de commencer s'il manque.

**Parallélisme.** Un seul Chrome par défaut sur cette machine (2 cœurs, 7,9 Go). Un deuxième est autorisé seulement avec plus de 3 Go libres, et si le banc d'essai prouve un gain. Le navigateur est remplacé tous les 20 segments.

**Profils**

| Profil | Taille | Images/s | Validation | Usage |
|---|---|---|---|---|
| `draft` | 640×360 | 12 | Erreurs affichées, bandeau visible | Rythme |
| `preview` | 1280×720 | 24 | Bloquante | Extrait pilote |
| `production` | 1920×1080 | Celle du projet | Bloquante | Livraison |
| `final` | 1920×1080, qualité supérieure | Celle du projet | Bloquante + images contrôlées | Master |

L'IR reste identique entre profils ; seules les images échantillonnées changent.

## 8. Audio

- Une seule piste maître, ajoutée à la fin. Aucun audio par segment, donc aucune dérive cumulée.
- La durée du film est celle de la narration, en ticks.
- Contrôle : écart audio / vidéo ≤ 1 image à la fin et sur 5 points répartis.

**Alignement au mot : prérequis non satisfait aujourd'hui.** Aucun paquet Python d'alignement testé (`whisper`, `faster-whisper`, `whisperX`) n'est présent, et le blueprint de l'entraînement 3 n'a des mots que sur les 30 premières secondes (GOV-06).

| Option | Avantage | Limite |
|---|---|---|
| Outil local de type `whisper.cpp` (recommandé) | Gratuit, privé, une seule passe par film | Installation et modèle à télécharger, avec ton accord ; vitesse à mesurer ici |
| Service en ligne | Rapide | Payant, la voix quitte la machine |
| Correction manuelle | Aucune dépendance | Réaliste sur 90 s, pas sur 60 min |

Le format `transcript.aligned.json` ne dépend pas de l'outil :

```json
{ "audioSha256": "…", "sampleRate": 48000, "words": [{ "w": "dette", "start": 48000, "end": 67200, "confidence": 0.94 }] }
```

Un mot sous 0,6 de confiance ne peut pas servir d'ancre sans relecture.

## 9. Contrôle visuel

Après chaque séquence, le plateau capture l'entrée, le milieu et la sortie de chaque beat, puis vérifie :

| Contrôle | Méthode |
|---|---|
| Débordement, collision, texte trop petit | Boîtes DOM réelles après caméra |
| Sujet masqué | Test de recouvrement sur les plans supérieurs |
| Contraste | Pixels réels derrière le texte |
| Image vide ou figée | Différence entre images |
| Objet oublié | Comparaison entre l'IR et les objets visibles |

Sortie : `qa.json` au format commun de diagnostics, plus une planche-contact. Les corrections sont **proposées**, puis appliquées par transaction ; trois tentatives au maximum avant de rendre la main.

Ces contrôles ne jugent pas la beauté du film. Une revue humaine reste obligatoire sur l'extrait pilote.

## 10. Ordres de grandeur mesurés

Mesures du moteur **actuel**, i5-7300U, profil `preview`, un seul passage :

| Mesure | Valeur |
|---|---|
| Démarrage d'un rendu | ≈ 12 s |
| Image 2D supplémentaire | ≈ 0,115 s |
| Image 3D supplémentaire | Non mesurable : 31,3 s pour 1 s de film, 28,6 s pour 4 s |

Extrapolation : 60 min à 24 images/s font 86 400 images, soit environ **2 h 45** pour la capture 2D. C'est lent mais tenable grâce à la reprise. Le rendu 1080p sera probablement plus long ; le lot 0 le mesurera.

Piste à tester avant d'optimiser autre chose : réutiliser l'image précédente quand rien n'a changé.
