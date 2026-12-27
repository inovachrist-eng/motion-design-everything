# MDE v8 — Architecture

- Statut : **validé le 2026-12-26**. Aucun code v8 n'existe.
- Date : 2026-12-26. S'appuie sur [AUDIT_COMPLET.md](../archives/audit-v8/AUDIT_COMPLET.md) ; les identifiants `GOV-`, `V5-`, `V6-`, `RIV-`, `REN-`, `AUD-` y renvoient.
- Suite : [rendu et Rive](HYBRID_RENDER_AND_RIVE_SPEC.md), [skills](SKILLS_V8_BLUEPRINT.md), [feuille de route](ROADMAP_AND_MIGRATION.md).

## 1. Décisions

| # | Décision | Raison |
|---|---|---|
| D1 | **L'unité de composition devient la séquence**, un plateau continu qui contient plusieurs scènes | Aujourd'hui, une scène = une page = un MP4 : aucun objet ne peut passer de l'une à l'autre (V5-05) |
| D2 | **L'auteur n'écrit ni seconde ni coordonnée.** Il cite le texte prononcé et déclare des intentions | Supprime les ancres fictives (GOV-06) et la caméra à l'aveugle (V6-02) |
| D3 | **Un seul compilateur-validateur, en TypeScript** | Voir § 3 |
| D4 | **Les règles se mesurent sur ce qui est affiché**, jamais sur un nom choisi par l'auteur | C'est la faille qui a produit la v6 (GOV-01) |
| D5 | **Le moteur seul écrit les transformations** des objets | Élimine la classe de bugs du badge central (V5-01) |
| D6 | **La v8 fonctionne sans personnage.** Rive s'active quand un `.riv` valide existe | Aucun rig disponible (RIV-04) |
| D7 | Nouveaux packages à côté de l'existant, pas de réécriture en place | La chaîne v5 reste utilisable jusqu'au bout |

## 2. Les 6 couches

```text
1 Authoring     mde/v8 (JSON) · SDK atomique · MCP
      ↓
2 Compiler      parse → types → références → alignement audio → mesure → résolution → IR en ticks
      ↓
3 Validator     structure · temps · espace · linter documentaire
      ↓
4 Choreography  caméra · magic move · placement (appelée par le compilateur)
      ↓
5 Runtime       plateau 2.5D · vidéo · Rive · 3D courte → segments → MP4
      ↓
6 Visual QA     images clés · diagnostics · patch → retour en 1
```

| Couche | Emplacement | Entrée → sortie | Interdit |
|---|---|---|---|
| 1 | `packages/mde-core/authoring`, `apps/mcp-server` | intention → `mde/v8` | Calculer une position ou un temps |
| 2–4 | `packages/mde-core` | `mde/v8` + mesures → IR + diagnostics | Lancer Chrome ou FFmpeg, lire l'horloge |
| 5a | `packages/mde-stage` (navigateur) | IR + tick → image | Prendre une décision de mise en scène |
| 5b | `packages/mde-render` (Node) | IR → segments → MP4 | Modifier l'IR |
| 6 | `packages/mde-qa` | IR + images → diagnostics | Corriger en silence |

`mde-core` est une bibliothèque de fonctions pures. Les accès disque, `ffprobe`, Chrome et l'alignement audio passent par des **sondes** fournies en entrée. On peut donc tester tout le compilateur sans navigateur.

## 3. Frontière Rust / TypeScript

**Mesures** (i5-7300U, 2 cœurs, une série courte) :

| Étape | Coût |
|---|---|
| Validation TypeScript de la v5 entière, sans disque | 33 ms au premier passage, 2 à 3 ms ensuite |
| Capture 2D, par image | ≈ 0,115 s, plus ≈ 12 s de démarrage |
| Rendu complet v6 | ≤ 0,133 s par image, d'après les dates de fichiers |

Même au pire, valider pèse 33 ms face à environ 40 minutes de rendu. Porter ce noyau en Rust ne ferait gagner aucun temps visible, et maintenir deux validateurs a déjà créé des règles divergentes (RUST-01).

| | Rôle en v8 |
|---|---|
| **TypeScript** | Format, compilateur, IR, validateur, linter, chorégraphie, plateau, rendu, MCP |
| **Rust, inchangé** | Plan de contrôle existant : `ms-api`, `ms-db`, `ms-runtime`, `ms-metrics`, `ms-analyzer`, `ms-worker-host` |
| **Rust, retiré du parcours** | `ms-mde-core` et `mde-native`, gelés puis supprimés au lot 5 |

**Ce qui rouvrirait la question** : compilation d'un projet de 60 min au-delà de 2 s, ou plus de 5 % du temps de rendu. L'IR étant du JSON pur produit par des fonctions pures, un portage resterait possible sans toucher au format.

Les idées utiles de Rust sont gardées comme **règles du compilateur** : propriété, durée de vie et libération garantie (§ 7).

## 4. Format `mde/v8`

Quatre niveaux : `acts → sequences → scenes → beats`.
- **Acte** : partie du récit. **Séquence** : un plateau continu, 15 à 60 s. **Scène** : une idée. **Beat** : une intention visuelle, 2,5 à 6 s.
- **`say`** : l'extrait exact de la narration. Le compilateur en déduit début et durée. Mis bout à bout, les `say` doivent couvrir tout le texte : un oubli ou un doublon est une erreur. Un `say` vide est un **intermède** : il occupe le silence entre deux mots ; plusieurs intermèdes de suite se le partagent.
- **`on`** : le mot qui déclenche une action à l'intérieur du beat.

### Exemple v8

```json
{
  "$schema": "mde/v8",
  "title": "La dette japonaise est-elle magique ?",
  "tokensRef": "./tokens.mde.json",
  "transcriptRef": "./audio/transcript.aligned.json",
  "profile": "documentary.no-actor",
  "assets": {
    "tokyoStreet": { "src": "./media/tokyo-street.mp4", "manifest": "./media/tokyo-street.media.json" }
  },
  "acts": [{
    "key": "prologue",
    "sequences": [{
      "key": "paradox",
      "scenes": [
        {
          "key": "shock-number",
          "idea": "La dette japonaise atteint un niveau hors norme",
          "beats": [{
            "key": "number",
            "say": "La dette publique du Japon représente 207 % de son PIB.",
            "function": "figure",
            "show": [
              { "key": "debt-jp", "kind": "number", "value": 207, "unit": "% du PIB",
                "place": "center", "size": "hero", "on": "207 %",
                "lifecycle": "morph-carrier", "sharedKey": "jp-debt" }
            ],
            "camera": { "mode": "hold", "subject": "debt-jp", "framing": "close" }
          }]
        },
        {
          "key": "compare-france",
          "idea": "C'est presque le double de la France",
          "beats": [
            {
              "key": "bars",
              "say": "En France, on est à 112 %.",
              "function": "comparison",
              "show": [
                { "key": "chart", "kind": "bar-chart", "unit": "% du PIB", "source": "À renseigner",
                  "data": [
                    { "id": "jp", "label": "Japon", "value": 207, "sharedKey": "jp-debt" },
                    { "id": "fr", "label": "France", "value": 112, "on": "France" }
                  ],
                  "place": "main", "lifecycle": "ephemeral", "exitMotion": "recede" }
              ],
              "camera": { "mode": "reveal", "subject": "chart.fr", "framing": "medium" }
            },
            {
              "key": "street",
              "say": "Et pourtant, à Tokyo, personne ne panique.",
              "function": "context",
              "show": [
                { "key": "tokyo", "kind": "clip", "asset": "tokyoStreet",
                  "must": ["rue", "passants"], "place": "full",
                  "lifecycle": "ephemeral", "exitMotion": "cut-with-scene" }
              ],
              "camera": { "mode": "push", "subject": "tokyo", "framing": "wide" }
            }
          ]
        }
      ]
    }]
  }]
}
```

Le texte des `say` illustre le format ; il devra reprendre la transcription réelle. `"source": "À renseigner"` ferait échouer la compilation, volontairement.

### Avant / après, même idée

| | v5 | v6 | v8 |
|---|---|---|---|
| Lien entre `207 %` et le graphique | Aucun, deux pages | Aucun, une carte et un bloc | `sharedKey: "jp-debt"` : le chiffre devient la barre |
| Temps | `durationSec: 10.99`, `atSec` | `atSec: 0.8`, `atWord: "pilot"` | Phrase et mot cités, résolus ou refusés |
| Caméra | `cameraMove: "zoom-in"`, effet d'entrée | 23 waypoints `eye`/`target` | `mode` + `subject` + `framing` |
| Position | Fixée par le layout | `[240, 0, -1760]` | `place: "main"` |
| Fin de vie | Coupe | `exitSec`, disparition sèche | `lifecycle` + `exitMotion` |

### Valeurs autorisées

- `function` : `figure`, `comparison`, `trend`, `context`, `testimony`, `mechanism`, `question`, `statement`, `rupture`.
- `place` : `full`, `main`, `center`, `left`, `right`, `inset`, `lower`. Les rectangles réels viennent des tokens et du format (16:9 ou 9:16).
- `size` : `hero`, `title`, `body`, `label`.
- `exitMotion` : `recede`, `slide-out`, `collapse`, `dissolve`, `cut-with-scene`.
- `kind` : les layouts 2D conservés deviennent des genres d'objets (`bar-chart`, `line-chart`, `donut`, `balance`, `flow`, `matrix`, `timeline`, `tree`), plus `number`, `text`, `quote`, `clip`, `photo`, `document`, `actor`, `scene3d`.

Un champ inconnu est une erreur. Une couleur hexadécimale aussi : on cite un rôle (`accent`, `ink`…).

## 5. Compilation

| Phase | Travail | Échec typique |
|---|---|---|
| 1. Parse | Schéma strict | `MDE8_UNKNOWN_FIELD` |
| 2. Types | Données requises selon `kind` | `MDE8_CHART_MISSING_SOURCE` |
| 3. Références | Assets, sujets caméra, `sharedKey` par paires | `MDE8_SHAREDKEY_UNPAIRED` |
| 4. Alignement | `say` et `on` → ticks | `MDE8_WORD_NOT_FOUND` |
| 5. Mesure | Sonde Chrome : boîtes réelles des textes et des panneaux, polices locales chargées | `MDE8_FONT_MISSING` |
| 6. Résolution | Placement, caméra, trajectoires, entrées et sorties | `MDE8_FRAMING_IMPOSSIBLE` |
| 7. Contrats | `requires`, `invariants`, `ensures` | `MDE8_CONTRACT_*` |
| 8. IR | Pistes en ticks, ressources, segments, empreintes | — |

La phase 5 est essentielle : sans largeur de texte réelle, aucun contrôle de débordement n'est honnête. Ses résultats sont mis en cache par texte, police et taille.

## 6. IR et temps

**240 000 ticks par seconde**, toujours entiers.

| Base | Ticks par unité |
|---|---|
| 24 / 25 / 30 / 60 images/s | 10 000 / 9 600 / 8 000 / 4 000 |
| 23,976 / 29,97 images/s | 10 010 / 8 008 |
| Échantillon audio 48 kHz | 5 |

Une heure fait 864 000 000 ticks : exact en JavaScript, sans dérive. Les secondes n'existent qu'à l'affichage. Une image `n` correspond au tick `n × ticksParImage`, jamais à une somme de durées.

```ts
type Tick = number; // entier, vérifié à la construction

interface IrProject {
  schema: 'mde/v8-ir';
  fps: { num: number; den: number };
  totalTicks: Tick;
  sequences: IrSequence[];
  resources: IrResource[];
}

interface IrSequence {
  key: string;
  start: Tick;
  end: Tick;                  // exclu
  objects: IrObject[];
  camera: Track<CameraPose>;  // trajectoire résolue
  moves: IrMagicMove[];
  segments: IrSegment[];      // plages d'images à rendre
}

interface IrObject {
  key: string;
  kind: string;
  register: 'editorial' | 'media' | 'actor' | 'spatial3d'; // déduit, jamais déclaré
  owner: string;              // beat propriétaire
  life: { enter: Tick; settled: Tick; exitStart: Tick; exit: Tick };
  lifecycle: 'ephemeral' | 'morph-carrier' | 'act-anchor';
  z: number;                  // plan de profondeur
  box: Track<Rect>;           // boîte mesurée puis résolue
  opacity: Track<number>;
  slots: Record<string, Rect>;
}
```

Une `Track` est une liste de clés en ticks avec un easing nommé. L'état au tick `t` est une **fonction pure de `t`** : c'est ce qui autorise le rendu par segments et la reprise.

## 7. Cycle de vie et propriété

| `lifecycle` | Fin de vie | Règle vérifiée |
|---|---|---|
| `ephemeral` (défaut) | Sort avec son beat ou sa scène | `exitMotion` obligatoire ; `exit` ≤ fin de la scène |
| `morph-carrier` | Devient un autre objet | Exactement un objet de destination, dans la scène suivante |
| `act-anchor` | Repère d'acte discret | Un seul à la fois, zone réservée, aucun chevauchement, fin = fin d'acte |

**Ressources.** Chaque vidéo, instance Rive, contexte 3D ou police a un propriétaire et une fenêtre `[acquire, release)`. Le compilateur refuse :
- un usage hors de la fenêtre ;
- une ressource sans propriétaire ou sans usage ;
- un pic simultané au-delà de 2 vidéos, 3 acteurs Rive ou 1 contexte 3D.

Le test de charge vérifie ensuite que le runtime a libéré autant de ressources qu'il en a acquis.

## 8. Contrats

Le moteur d'expressions actuel (`contract-engine.ts`, sans `eval`) est réutilisé et étendu.

| Type | Vérifié | Exemple |
|---|---|---|
| `requires` | Avant résolution | Un `bar-chart` a une unité, une source et au moins 2 valeurs |
| `invariants` | À chaque clé de l'IR | Aucun texte important hors de la zone de sécurité |
| `ensures` | Après résolution | À la fin d'un *magic move*, l'objet porté coïncide avec sa destination (≤ 1 px) |

Les contrats vivent avec chaque genre d'objet, dans le code. L'auteur ne peut ni en désactiver ni en assouplir.

## 9. Validateur

### Structure, temps, espace (bloquants)

- **Structure** : clé orpheline, valeur factice, asset inutilisé ou absent, input Rive inexistant.
- **Temps** : `say` non couvert, mot introuvable, beat hors de 1,5–8 s, chevauchement impossible.
- **Espace** : texte hors zone, texte sous 22 px effectifs à 1080p, collision entre objets non parents, sujet masqué à plus de 5 %, mot seul en dernière ligne d'un titre.

### Linter documentaire

**L'unique source des seuils est `packages/mde-core/rules/documentary.rules.json`** ; ce tableau l'explique, et les skills en afficheront une copie générée.

| Règle | Seuil | Mesuré sur | Niveau |
|---|---|---|---|
| Part de 3D | ≤ 15 % du film, ≤ 8 s par plan | Temps d'écran | Erreur |
| 3D sans rôle | `purpose` parmi `relief`, `emblem`, `data-to-world` | Objet | Erreur |
| Donnée en 3D sans lecture 2D | Interdit | Objet | Erreur |
| Part d'éditorial et data | 35–45 % | Temps d'écran | Avertissement |
| Part de médias réels | 20–30 % ; erreur sous 10 % | Temps d'écran | Avertissement / erreur |
| Part d'acteurs | 15–25 % | Temps d'écran | Avertissement |
| Même composition d'affilée | ≤ 2 beats | Signature mesurée : genres, zones, cadrage | Erreur |
| Même genre dominant | ≤ 25 % des beats d'un acte | Objets affichés | Avertissement |
| Plan figé | ≤ 3 s sans **changement de contenu ni mouvement motivé** | IR | Erreur |
| Respiration | ≤ 5 s, une par minute au plus, `statement` ou `rupture` | IR | Dérogation à la règle précédente |
| Caméra sans motif | Tout mouvement cite un sujet nouveau ou un beat déclencheur | IR | Erreur |
| Oscillation | Plus d'un retour en arrière en 10 s, sans coupe de séquence entre les deux | Trajectoire résolue | Erreur |
| Espace libre | ≥ 25 % de l'image, hors plein cadre | Boîtes mesurées | Avertissement |
| Scènes liées | ≥ 40 % des passages dans une séquence portés par un *magic move* ou un travelling | IR | Avertissement |

**Profil `documentary.no-actor`** (défaut actuel) : la part des acteurs est redistribuée en éditorial **45–65 %** et médias **25–40 %** ; le plafond 3D passe à **10 %**. Ces trois chiffres sont ma proposition.

**Contrôle des règles elles-mêmes** : la v6 convertie doit être refusée par au moins 4 règles distinctes. La v5 (éditorial ≈ 60 %, vidéo 21,6 %) ne doit pas l'être sur ses proportions : trop de 2D avertit, trop de 3D bloque.

### Précisions apportées au lot 1

- `until: "scene"` prolonge un objet jusqu'à la fin de sa scène ; par défaut il sort avec son beat.
- `reviewed` sur un mot de la transcription : relu à l'oreille, il est accepté malgré une confiance faible. `generated` sur une fiche média : image non réelle.
- La caméra ne dézoome jamais sous 1 : un texte ne peut donc pas passer sous 22 px. L'espace libre est garanti par les zones, sans règle dédiée.
- Lot 2 : `check` estime les largeurs de texte ; `render` les mesure dans Chrome avant de compiler.
- Lot 2 : chaque idée non reliée a son propre emplacement sur le plateau. Pour y aller, il faut un `track` ; un `hold` est refusé.
- Lot 2 : un élément de graphique ou de schéma peut citer un mot d'un beat suivant de sa scène, si l'objet a `until: "scene"`.
- Avec `check`, les largeurs de texte sont **estimées**. Le mot seul en fin de titre n'est donc qu'un avertissement, et le masquage du sujet sera contrôlé dans le navigateur (lot 3).
- La règle du genre dominant s'applique à partir de 8 beats par acte ; en dessous, un pourcentage n'a pas de sens.

## 10. Diagnostics

```json
{
  "code": "MDE8_TEXT_OUT_OF_SAFE_AREA",
  "severity": "error",
  "category": "spatial",
  "sceneKey": "compare-france",
  "objectKey": "chart.fr",
  "propertyPath": "acts[0].sequences[0].scenes[1].beats[0].show[0]",
  "rootCause": "Le label « France » dépasse de 38 px à droite pendant le mouvement reveal.",
  "measured": { "overflowPx": 38, "atTick": 1840000 },
  "suggestedFix": { "intent": "Élargir le cadrage", "patch": [{ "op": "setCameraIntent", "scene": "compare-france", "beat": "bars", "framing": "wide" }] }
}
```

- `measured` est obligatoire pour une erreur temporelle ou spatiale.
- `suggestedFix` **ne propose jamais de changer de registre** (leçon de GOV-04).
- `--allow-invalid` disparaît. Un brouillon peut être rendu avec erreurs, mais uniquement en profil `draft`, avec un bandeau visible.

## 11. SDK et MCP

Toute modification passe par une transaction : `{ baseRevision, ops[] }` → compilation → nouvelle révision, ou refus sans effet.

| Opération | Effet |
|---|---|
| `upsertScene`, `removeScene`, `moveScene` | Structure |
| `upsertBeat`, `splitBeat` | Découpage |
| `upsertObject`, `removeObject` | Contenu |
| `setCameraIntent` | Caméra |
| `bindMagicMove`, `unbindMagicMove` | Continuité |
| `replaceAsset` | Média |

Le serveur MCP expose une cinquantaine d'outils. Le parcours v8 en compte **neuf** : `mde_guide`, `mde_create`, `mde_read`, `mde_apply`, `mde_check`, `mde_preview`, `mde_render`, `mde_status`, `mde_media_search`. Les anciens restent disponibles jusqu'au lot 5, sans être présentés par défaut.

## 12. Hors périmètre

Éditeur visuel, rendu distribué, format vertical optimisé, génération de fichiers `.riv`, voix de synthèse nouvelle. Le format les laisse possibles.
