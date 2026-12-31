# Plan après la 0.7.7 : les gros chantiers, dans l'ordre

Écrit le 31 décembre 2026, à partir de la « Synthèse directrice Motion Studio v0.7.5 », des audits de la 0.7.5 et de la 0.7.6, et du code de `main` en 0.7.6. La partie « déjà fait » reprend le CHANGELOG de la 0.7.6 ; dans le code, j'ai vérifié le `settb`, le mode léger, les alias et le paquet.

## Déjà fait par la 0.7.6 ou la 0.7.7

- **FFmpeg** : `settb=1/fps` après chaque `concat` avant `xfade` (le crash cut + dissolve), limiteur `alimiter` et fondu de fin global, `check_sound` sans plafond de 16 coups et avec les coups à `t = 0`, NAT64 `64:ff9b::/96` et `64:ff9c::/96`, `project_preview(around)` à 12 images, `wait_sec` plafonné à 150 s.
- **MCP** : `atelier_use` dédupliqué, `atelier_feedback` par lots, `sound_find` compact, `project_get` sans la liste des fichiers par défaut ; en 0.7.7 le mode léger revient seul (les familles ouvertes expiraient jamais).
- **Fenêtre** : barre IA à gauche, élévation tonale et espacements 4/8 px, aperçu adaptatif Proxy / HD, nouvel atelier et catalogue de plugins.
- **Langage** : `anchor`, `pivot`, `polygon plane xy` + `holes`, `default object`, unités `b`/`beat`, `soundbeds` complets ; en 0.7.7 un réglage de `direction` inconnu est refusé et la durée annoncée est celle de la vidéo.

## Ce que je recommande d'attaquer, dans cet ordre

### 1. Finir l'anglais, sans repli (petit, à faire d'abord)

**Pourquoi d'abord :** c'est ta règle (« on adopte entièrement, sans garder l'ancien »), et chaque film écrit aujourd'hui avec `mot-qui-agit` ou `geste claque` ajoute de la dette. C'est mécanique, sûr à tester, et ça rend la doc et les IA plus simples. La 0.7.7 l'a fait pour les 8 sons ; il reste :

- les **26 composants** de l'atelier (`ATELIER_COMPONENT_ALIASES` dans `packages/artistique/src/scene-use.ts`, `alias_of` dans `crates/ms-films/src/atelier.rs`) : renommer les dossiers de `packages/atelier-depart` vers l'anglais (`kinetic-word`, `finish`, `big-number`…), puis retirer les tables ;
- les **22 props** et les **7 gestes** (`ATELIER_PROP_ALIASES`, `GESTURE_VALUE_ALIASES`) : renommer dans le code des composants, puis retirer les tables ;
- les **symboles WGSL** français gardés à côté des anglais (`fn forme`, `fn eclaire`, `TOUR`, `hasard3`) : les retirer du préambule, et refuser l'ancien nom avec le bon ;
- les **dossiers d'un projet** (`donnees/`, `voix/`, `sorties/`, `medias/`) et la suggestion `aide :` des diagnostics anglais ;
- les **clés des fiches** de l'atelier (`nom`, `resume`, `mots`, `etat`…).

Une PR pour les composants, props et gestes ensemble (ils se répondent), une autre pour WGSL et les dossiers.

### 2. Sortir le 2D de Chromium (le plus gros gain sur ton PC)

**Pourquoi :** sur ton i5-7300U à 7,9 Go, la scène `distortion`, 100 % 2D, coûte 224 ms par image, autant qu'une scène 3D, et Chromium prend 1,6 à 1,9 Go. `crates/ms-2d` (vello_cpu, harfrust) existe depuis la 0.7.6 et `ms-scene` sait déjà poser des calques 2D au-dessus de la 3D. Il manque :

1. un chemin de rendu où une scène faite seulement de `layer text`, `layer shape` et `mask` ne lance pas Chromium du tout ;
2. une mesure avant/après sur le même film (`benchmarks/`), et le même film comparé image par image ;
3. ensuite seulement, porter les composants de l'atelier les plus utilisés (titre, grand chiffre, mot qui agit).

### 3. Le son en Rust jusqu'au bout

`ms-audio` mesure, fait la FFT et sait masteriser, mais le rendu limite encore avec `alimiter` de FFmpeg. Brancher `ms-audio master` à la fin du rendu, puis **mesurer** la crête vraie après l'AAC (`≤ -1 dBTP` garanti, pas estimé). Ensuite `cue hit 3.85s` (caler un son sur son coup, pas son début) et la voix comme `audioTrack` avec `$voice.<mot>` et le ducking, au lieu de 7 `cue`.

### 4. Encodage et cache

Un re-rendu sans changement a pris 84 s au lieu de 2 s, et changer les scènes 4 à 6 a recalculé les scènes 1 à 3. À faire : une empreinte du film entier qui réutilise la vidéo telle quelle, des groupes de scènes en `-c copy` dès que rien n'a changé dedans, et des points de reprise par scène (qui donnent aussi la vraie pause/reprise). Non mesuré ici : il faut ton PC ou la CI Windows.

### 5. Le langage MDSL

Dans cet ordre, parce que chacun sert au suivant : pistes par canal (`animate size { 0s 0.02, 2.2s 0.36 ease spring }`) et courbes nommées ; `group` ; continuité entre scènes (`camera from prev`, `keep object hero`) ; `bpm` par scène ou `tempoMap` ; primitives 2D natives (qui vont avec le point 2).

### 6. Un seul validateur

`validate_mde` (TypeScript) et `ms-mde-lang` divergent encore par endroits. Suivre les étapes 2 à 5 de `docs/architecture/artistique-rust.md` : Rust devient la référence, TypeScript l'appelle.

### 7. Le rendu 3D

PBR complet, ombres de contact (SSAO), brume de profondeur, tone mapping ACES, puis des préréglages de matières et d'éclairage appelables par l'IA, et une vérification par l'image (objet qui flotte, qui traverse, surexposé).

### 8. Catalogue de plugins signé

La 0.7.7 n'accepte que `https://`, mais l'empreinte d'une archive vient toujours du même catalogue. La suite : signer le catalogue avec une clé Ed25519, comme les listes des mises à jour (`crates/ms-maj/src/cle.rs`), et refuser un catalogue non signé.

## Ce qui n'a pas été vérifié ici

- Aucun rendu réel sous Windows, ni avec de vraies IA : la CI Windows et ton PC le diront.
- Les tests Windows de `applique` ont été compilés et passés à clippy pour Windows, pas exécutés.
- Quatre tests des paquets échouent dans ma machine parce que Chrome n'y est pas installé ; ils échouent pareil sur `main`.
