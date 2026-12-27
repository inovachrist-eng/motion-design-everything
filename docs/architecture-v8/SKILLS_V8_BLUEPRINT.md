# MDE v8 — Blueprint des skills

- Statut : **validé le 2026-12-26**. Aucun skill n'a été créé, modifié ou retiré.
- Suite de [SKILLS_AUDIT.md](../archives/audit-v8/SKILLS_AUDIT.md) ; format et règles dans [ARCHITECTURE_V8.md](ARCHITECTURE_V8.md).

## 1. Principes

1. **Une règle chiffrée n'existe qu'à un endroit** : `documentary.rules.json`. Les skills en reçoivent un tableau généré, jamais recopié à la main.
2. **Un skill enseigne à choisir ; le compilateur fait respecter.** Pas de liste d'interdits que la machine sait déjà vérifier.
3. **Aucun skill ne cite une fonction absente du moteur.** Un test compile chaque exemple JSON.
4. **Aucune interdiction sans issue réelle.** L'ancienne règle « personnage SVG interdit » ne laissait que la 3D.
5. **Un seul emplacement source** : `skills/`. Les autres dossiers d'agents reçoivent une copie générée.
6. **Court** : 150 lignes par skill au plus, détails dans `references/`.

## 2. Organisation

```text
skills/mde/SKILL.md                     point d'entrée : quel skill, dans quel ordre
skills/mde-documentary-director/        narration → actes, scènes, beats, registres
skills/mde-spatial-choreographer/       placement, caméra, continuité
skills/mde-rive-character-director/     acteurs ; actif seulement avec un .riv validé
skills/mde-visual-auditor-repair/       diagnostics → corrections
```

Ordre : `director` → `choreographer` → (`rive`) → `mde_check` → `auditor-repair`.

| Skill | Peut modifier | Ne touche pas |
|---|---|---|
| Director | Actes, scènes, beats, `show`, assets | `camera`, `sharedKey` |
| Choreographer | `camera`, `place`, `size`, `lifecycle`, `sharedKey`, `exitMotion` | Narration, données |
| Rive director | `pose`, `emotion`, regard des acteurs | Le reste |
| Auditor | Ce que cite le diagnostic | Règles, seuils, profil |

## 3. `mde-documentary-director`

**Description (déclencheur)** : « Transforme une narration alignée en découpage documentaire `mde/v8`. À utiliser pour créer ou restructurer un documentaire MDE. »

### Méthode

1. **Lire tout le texte** avant d'écrire une scène. Résumer la thèse en une phrase.
2. **Découper en actes** selon les retournements du récit.
3. **Découper en séquences** de 15 à 60 s : un lieu mental, une question.
4. **Étiqueter chaque phrase** avec sa fonction cognitive.
5. **Choisir le registre** avec la matrice ci-dessous.
6. **Écrire les beats**, `say` cité mot pour mot.
7. **Chercher les médias** et remplir leur fiche. Rien de convaincant : changer l'image prévue, pas inventer une source.
8. **Relire la courbe visuelle** (§ 3.3), puis lancer `mde_check`.

### 3.1 Fonction → registre

| `function` | Ce que le spectateur doit faire | Premier choix | Si indisponible | À éviter |
|---|---|---|---|---|
| `figure` | Retenir un chiffre | `number` seul, grand | Chiffre sur photo sobre | Chiffre dans un bloc 3D |
| `comparison` | Voir un écart | `bar-chart`, échelle commune | `balance` | Deux cartes côte à côte |
| `trend` | Suivre une évolution | `line-chart` annotée | `timeline` | Barres sans axe |
| `context` | Se situer | `clip` ou `photo` réels | Carte, document | Image générée présentée comme réelle |
| `testimony` | Entendre quelqu'un | `quote` + source | Document d'origine | Visage inventé d'une personne réelle |
| `mechanism` | Comprendre un enchaînement | `flow` construit étape par étape | `tree`, `matrix` | Schéma complet d'un coup |
| `question` | Se demander | `text` court, beaucoup de vide | Acteur `think` | Icône point d'interrogation |
| `statement` | Retenir une idée | `text` sur fond calme | Photo tenue | Paragraphe |
| `rupture` | Être surpris | Changement net de registre ou d'échelle | Silence visuel ≤ 5 s | Accumulation d'effets |

Un acteur Rive (`explain`, `react`) complète `mechanism`, `question` et `testimony` quand le profil l'autorise. Il commente ; il ne remplace jamais une donnée.

### 3.2 Exemple

> « La Banque du Japon détient environ la moitié de cette dette. »

| Mauvais | Bon |
|---|---|
| Deux monolithes 3D, « BoJ » et « Dette », caméra en orbite | La barre `jp-debt` déjà à l'écran se partage en deux ; la moitié BoJ se colore sur le mot « moitié » |

### 3.3 Respiration

Noter chaque beat de 1 (calme) à 3 (dense), puis vérifier :
- jamais plus de trois 3 d'affilée ;
- au moins un 1 par minute ;
- un changement de registre au moins toutes les 20 à 30 s ;
- chaque acte finit sur un beat calme ou une question.

Ces repères aident à relire. Seules les règles du linter bloquent.

### 3.4 Éthique

- Toute donnée porte sa source ; sinon elle ne va pas à l'écran.
- Pas de portrait dessiné d'une personne réelle avec des propos qui lui sont attribués. On utilise la citation sourcée.
- Une illustration ne passe jamais pour une archive.

## 4. `mde-spatial-choreographer`

**Description** : « Règle le placement, la caméra et la continuité d'un storyboard `mde/v8` déjà découpé. »

### Méthode

1. **Un sujet par beat.** S'il y en a deux, l'un devient secondaire (`size: "body"`) ou le beat est coupé.
2. **Garder 25 à 35 % d'espace libre.** On enlève un élément avant de réduire une police.
3. **Relier les scènes d'une séquence**, dans cet ordre de préférence : objet porté (`sharedKey`), travelling vers le sujet suivant, coupe franche.
4. **Choisir la caméra en dernier.**
5. **Donner une sortie à chaque objet.**

### Quand bouger la caméra

| Situation | Mode |
|---|---|
| Il faut lire ou comparer | `hold` |
| Un détail devient le sujet | `push` |
| Le détail reprend sa place dans l'ensemble | `pull` |
| L'idée suivante est à côté | `track` |
| Un élément hors cadre change le sens | `reveal` |
| Deux plans se répondent | `rack` |

**Test** : compléter « la caméra bouge parce que… ». Si la réponse est « pour que ça vive », choisir `hold`.

`hold` n'est pas une faute : pendant ce temps, c'est le contenu qui évolue (une barre pousse, un mot s'accentue).

### Continuité

- Porter un objet seulement si c'est **la même idée** : le chiffre qui devient sa barre, la photo qui devient une vignette.
- Une paire non prise en charge est une erreur : choisir un travelling.
- Une coupe franche convient à une `rupture`.

## 5. `mde-rive-character-director`

**Description** : « Dirige les acteurs Rive d'un storyboard `mde/v8`. Inactif si aucun contrat `.rive.json` validé n'existe. »

**Porte d'entrée** : lire le contrat avec `mde_guide`. Absent → répondre que les acteurs ne sont pas disponibles et s'arrêter. Ni SVG de remplacement, ni 3D.

| Règle de jeu | Raison |
|---|---|
| Une intention par beat : une pose et une émotion | Deux gestes en 3 s se brouillent |
| La pose arrive 100 à 200 ms avant le mot | Effet naturel |
| Le regard va vers l'objet du beat | Guide l'attention |
| Hors champ dès que la donnée doit être lue | L'acteur ne concurrence pas le graphique |
| Retour à `neutral` entre deux réactions | Évite l'agitation |

Clignements et respiration appartiennent au moteur : le skill ne les écrit pas.

## 6. `mde-visual-auditor-repair`

**Description** : « Lit les diagnostics et planches-contacts d'un projet `mde/v8` et propose les corrections minimales. »

### Boucle

1. `mde_check`. Regrouper les diagnostics par `rootCause` : une cause peut en produire dix.
2. Corriger dans l'ordre : structure → temps → espace → récit → style.
3. Appliquer **la plus petite modification** avec `mde_apply`.
4. Relancer `mde_check` et `mde_preview` sur les scènes touchées.
5. Trois tentatives sur la même cause : s'arrêter, montrer l'image et expliquer.

### Regarder les images

Pour chaque beat, répondre à partir de l'image et non du JSON :
- Qu'est-ce qu'on voit en premier ? Est-ce le sujet ?
- Comprend-on l'idée sans le son ?
- Un élément est-il coupé, masqué, illisible ou en trop ?
- Quel lien avec l'image précédente ?

### Interdits

- Assouplir une règle, changer de profil ou passer en `draft` pour faire disparaître une erreur.
- Allonger un beat pour éviter le linter.
- Remplacer un registre par un autre uniquement pour satisfaire un quota : on revient au Director.
- Annoncer « corrigé » sans nouvelle image.

## 7. Règles chiffrées

La version de référence est le tableau du § 9 d'[ARCHITECTURE_V8.md](ARCHITECTURE_V8.md#9-validateur), puis `documentary.rules.json` une fois créé. Chaque skill reçoit un bloc généré :

```markdown
<!-- mde:rules:start profile=documentary.no-actor -->
…tableau généré, ne pas modifier…
<!-- mde:rules:end -->
```

`docs:check` échoue si un bloc diffère du fichier de règles, **ou si un genre d'objet existe dans le code sans figurer dans le catalogue** : ce second contrôle aurait signalé l'oubli de `spatial-world`.

## 8. Anti-stagnation

| Mauvais réflexe | Remède |
|---|---|
| Faire osciller la caméra | Faire évoluer le contenu |
| Ajouter des étiquettes | Couper le beat en deux idées |
| Changer de layout à chaque scène | Garder l'objet et changer ce qu'il montre |
| Prolonger un clip en boucle | Trouver un second plan ou raccourcir |
| Renommer un genre pour paraître varié | Sans effet : la règle mesure l'image |

## 9. Vérifier les skills

| Test | Réussite |
|---|---|
| Exemples | Tous les JSON compilent ou produisent l'erreur annoncée |
| Contradictions | Aucun seuil écrit en dur hors du bloc généré |
| Déclenchement | 20 demandes types, au moins 18 ouvrent le bon skill |
| Efficacité | 3 narrations de 90 s jamais vues, 2 tailles de modèle : zéro erreur bloquante en 3 corrections au plus |
| Dérive 3D | Sur ces 6 storyboards : 3D ≤ 10 %, aucune donnée uniquement en 3D |
| Aveugle | Extraits comparés sans indication de version par toi, éventuellement un second spectateur |

Le dernier test tranche : un storyboard valide peut rester ennuyeux.

## 10. Devenir des skills actuels

La décision par skill est au § 6 de [SKILLS_AUDIT.md](../archives/audit-v8/SKILLS_AUDIT.md). Ordre prévu :

1. Créer les nouveaux sans toucher aux anciens.
2. Les tester sur l'extrait pilote.
3. Retirer du registre ceux qui sont remplacés, en les déplaçant dans `skills/_archive/`.
4. Aucune suppression définitive sans ton accord.

**Les consignes qui poussent au tout-3D restent actives d'ici là.** Un documentaire lancé avant le lot 4 avec les skills actuels risque de refaire la v6.
