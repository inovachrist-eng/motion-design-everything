# Décisions Architecturales (ADR) — Motion Studio

> Journal des décisions structurantes issues de l'audit du 2026-12-25.

---

## ADR-001 — Unification progressive du Dual-Engine sans réécriture totale

- **Problème identifié** : Le dépôt contient deux moteurs déconnectés — le Control Plane Rust (`crates/*`) dont le renderer ne génère que des rectangles unis `lavfi`, et le moteur Artistique (`packages/artistique` + `scripts/render-artistique.mjs`) qui produit les vraies vidéos mais hors contrôle Rust/DB/UI.
- **Options envisagées** :
  1. Supprimer le backend Rust et tout passer en Node.js.
  2. Réécrire le moteur de rendu HTML/vidéo en Rust.
  3. Conserver les deux rôles complémentaires et les reconnecter progressivement (Phase 1 sur Artistique, Phase 4 supervision par `ms-worker-host`).
- **Solution choisie** : **Option 3**.
- **Raisonnement** : Le backend Rust (SQLite, métriques, analyzer, sécurité, tray Windows) est déjà propre et fonctionnel ; le moteur Artistique produit déjà de vraies vidéos. Les reconnecter évite une réécriture coûteuse.
- **Conséquences** : Améliorations immédiates en Phase 1/2 sans bloquer sur Rust ; unification propre en Phase 4.
- **Alternatives rejetées** : Réécriture complète (trop risquée) ; abandon de Rust (perte des métriques, DB, analyzer et supervision OS).

---

## ADR-002 — Architecture de rendu économe en CPU/RAM (Adaptative à l'hôte)

- **Problème identifié** : Sur un hôte `Intel i5-7300U` (2 cœurs / 4 threads, 7,9 Go RAM), `--concurrency 3` lance 3 Chrome + 3 FFmpeg (~18 threads x264) + SVG `<feTurbulence>` par frame, provoquant une saturation CPU/RAM et un fort ralentissement du PC, plus 898 Mo de cache non purgé.
- **Options envisagées** :
  1. Laisser l'utilisateur passer `--concurrency 1` manuellement.
  2. Rendre le moteur auto-adaptatif aux ressources (`os.availableParallelism()`, `os.freemem()`), plafonner `-threads` FFmpeg, abaisser la priorité des processus enfants, supprimer `<feTurbulence>` par frame, ajouter un profil `draft` et une purge LRU du cache.
- **Solution choisie** : **Option 2**.
- **Raisonnement** : Un agent IA ou un utilisateur ne doit pas avoir à deviner les flags CPU/RAM pour ne pas figer sa machine.
- **Conséquences** : Builds fluides sur machines modestes, gains de vitesse mesurables sur la rasterisation par frame, disque maîtrisé.
- **Alternatives rejetées** : Option 1 (fragile, mauvaise UX pour les agents et humains).

---

## ADR-003 — Évolution MDE v4 → v5 additive et rétro-compatible

- **Problème identifié** : Le format `.mde.json` v4 est lisible par les LLM mais dépourvu de validation stricte (`packages/shared-schemas` = 1 ligne), de patch partiel, de Design Tokens structurés et de composition libre.
- **Options envisagées** :
  1. Casser v4 et inventer un nouveau format de zéro.
  2. Faire évoluer v4 de manière additive vers v5 avec un schéma Zod strict dans `packages/shared-schemas` et un normaliseur automatique v4→v5.
- **Solution choisie** : **Option 2**.
- **Raisonnement** : Préserve tous les projets existants (`tailwind-doc.mde.json`) tout en ouvrant la voie au Scene Graph, à la Timeline et aux validations actionnables.
- **Conséquences** : Migration sans friction ; détection des erreurs avant tout lancement de Chrome/FFmpeg.
- **Alternatives rejetées** : Refonte cassante (dette de migration immédiate).

---

## ADR-004 — Scene Graph indépendant de React & abandon de la dépendance fantôme Remotion

- **Problème identifié** : `packages/scene-library` et `docs/ARCHITECTURE.md` référencent Remotion alors qu'il n'est pas installé, tandis que `compiler.ts` couple directement les données à des chaînes HTML/GSAP figées.
- **Options envisagées** :
  1. Installer et intégrer Remotion partout.
  2. Construire un Scene Graph déclaratif indépendant de React + Timeline frame-based, compilé vers des adaptateurs légers (HTML/Tailwind/GSAP, SVG, Canvas, WebGL/Three.js).
- **Solution choisie** : **Option 2**.
- **Raisonnement** : Évite le verrouillage sur Remotion (licence, poids, complexité React) et correspond directement à la vision d'un moteur déclaratif multi-adaptateurs.
- **Conséquences** : Modèle de scène portable, testable sans navigateur, compatible avec les rendus 2D et 3D futurs.
- **Alternatives rejetées** : Remotion (dépendance lourde jamais réellement utilisée dans le dépôt).

---

## ADR-005 — Rationalisation du MCP Gateway & durcissement sécurité (SSRF)

- **Problème identifié** : `apps/mcp-server` expose 22 outils dont des doublons (`render_artistique_video` / `render_mde_project`), des chemins Windows hardcodés (`D:/CODAGE/...`), un rendu bloquant 15 min, aucun outil de patch partiel ; `capture-web.mjs` n'a aucune protection SSRF.
- **Options envisagées** :
  1. Continuer à empiler des outils MCP ad hoc.
  2. Rationaliser autour d'outils cohérents, asynchrones et composables (`validate_mde`, `patch_scene`, `preview_scene`, `render_video`), enrichir Resources/Prompts et sécuriser `capture-web.mjs` (blocage IP privées/loopback/metadata/redirections).
- **Solution choisie** : **Option 2**.
- **Raisonnement** : Réduit le contexte LLM, supprime les timeouts bloquants et ferme une faille de sécurité critique (SSRF).
- **Conséquences** : Meilleur taux de réussite des agents IA, sécurité réseau maîtrisée, portabilité multi-postes.
- **Alternatives rejetées** : Statu quo (dette MCP et risque sécurité inacceptables).

---

## ADR-006 — Direction artistique pour `tailwind-documentary` v2 (sortir du « slideware »)

- **Problème identifié** : L'inspection des previews (`scene-01.png`, `scene-04.png`, `scene-15.png`, `scene-18.png`) montre des slides répétitifs de 24s, une police `Segoe UI`, des ponctuations orphelines (`?`), un scroll web mal cadré, du code sans coloration syntaxique et zéro sous-titres.
- **Options envisagées** :
  1. Ajuster uniquement quelques couleurs dans `tailwind-doc.mde.json`.
  2. Améliorer structurellement le compilateur Artistique (polices locales, `text-wrap: balance`, coloration syntaxique, sous-titres synchronisés, waypoints de scroll web, rythme visuel) puis produire `tailwind-documentary` v2 comme vitrine de référence.
- **Solution choisie** : **Option 2**.
- **Raisonnement** : Corriger le moteur bénéficie à toutes les futures vidéos générées par les agents, pas seulement à ce documentaire.
- **Conséquences** : Saut qualitatif immédiat et mesurable dès la Phase 2.
- **Alternatives rejetées** : Retouche cosmétique locale (ne résout pas le problème structurel).

---

## ADR-007 — Synchronisation Audio / Voix / Scènes pilotée par timestamps TTS & timeline frame-exacte

- **Problème identifié** : La synchronisation son/voix/scènes est mauvaise : `minDuration: 24..26` crée 5 à 8s de silence mort par scène, `tts-local.mjs` jette les timestamps `WordBoundary`/`SentenceBoundary` de `msedge-tts` (tout s'affiche en 1,2s), les SFX à `t=0` entrent en collision avec `acrossfade` et la voix, le GSAP exit chevauche `xfade`, et les lots `xfade`/`acrossfade` accumulent une dérive AAC.
- **Options envisagées** :
  1. Ajuster manuellement `minDuration` dans chaque `.mde.json`.
  2. Construire un vrai moteur de synchronisation audio-visuelle dès la Phase 2 : capture des timestamps `WordBoundary`/`SentenceBoundary` côté `tts-local.mjs`, durée de scène pilotée par la voix réelle + respiration calibrée (`0.4–0.6s`), beats visuels & sous-titres synchronisés sur les timestamps, muxing sans dérive (`aresample=async=1:first_pts=0`, offsets alignés sur les frames exactes), suppression du double fondu GSAP/xfade, ducking musical (`sidechaincompress`) et SFX calés proprement.
- **Solution choisie** : **Option 2** (promue en **Phase 2 / `P2-03bis`**, prérequis direct de `tailwind-documentary` v2).
- **Raisonnement** : Une vidéo avec une mauvaise synchro voix/image reste amateure même avec de beaux graphismes. Les timestamps sont déjà disponibles gratuitement dans `msedge-tts`.
- **Conséquences** : Rythme narratif naturel, zéro silence mort involontaire, révélations visuelles calées sur la voix, sous-titres exacts et zéro dérive A/V.
- **Alternatives rejetées** : Option 1 (ajustement manuel fragile et sans synchro intra-scène).


---

## ADR-008 — Unification du payload métier sous `scene.content` et de l'identifiant sous `key` en `mde/v7` (`7.0.0`)

- **Problème identifié** : L'audit forensique de `entrainement/3/v4.1/storyboard.mde.json` (44 scènes) révèle 9 clés racines de payload concurrentes (`content`, `data`, `archetypeData`, `chart`, `flowDiagram`, `timelineRail`, `stats`, `quote`, `dialogue`), une divergence interne sur `video-overlay-card` (`mode`/`callout` vs `frameMode`/`callouts`), et un double identifiant (`key` vs `id`).
- **Solution choisie** : En `mde/v7` strict (`schemas/storyboard-v7.schema.json`), `key` est l'unique identifiant canonique (`id` interdit) et `content` est l'unique clé de payload métier (ou `composition` pour le Scene Graph libre). Migration automatique assurée par `scripts/mde-migrate.mjs --to v7`.
- **Alternatives rejetées** : Créer une 10e clé (`payload`) ou tolérer `data` + `content` en parallèle dans le validateur strict.

---

## ADR-009 — Introduction de `MDE IR` (`MdeIrProject`) entre validation statique et backends

- **Problème identifié** : L'hydratation mutative `hydrateV6ToRuntime` provoquait des calculs temporels dupliqués (dérive A/V de `+5.04s` sur les transitions `cut` et `+12.6s` sur le curseur lip-sync RMS) et l'invalidation à 100 % du cache MP4 via `sceneIndex`/`totalScenes`.
- **Solution choisie** : `packages/artistique/src/ir.ts` produit un `MdeIrProject` immuable avec tokens aplatis, calcul frame-exact (`overlapOutFrames === 0` sur `cut`), découpage `rmsSlice` aligné sur `timelineStartFrame`, `depGraph` et `cacheHash` pur.

---

## ADR-010 — Registre déclaratif de `targetableSlots` et machine à états (FSM) des cues

- **Problème identifié** : Sur `v4.1`, 23/44 scènes ciblaient `"subtitle"` inexistant, 6/6 scènes `character-stage` envoyaient `trigger`/`attitude` vers `title`/`subtitle`, `v4-40` ciblait `bars[0]` sur un `line` chart, et 8 scènes dupliquaient `reveal`.
- **Solution choisie** : `packages/artistique/src/component-manifest.ts` déclare pour chaque composant ses `targetableSlots`, sa matrice `SUPPORTED_ACTIONS_BY_SLOT_KIND`, ses bornes de durée (`durationBounds`) et son `costProfile`. Le validateur suit l'état `{ hidden, visible }` par slot.

---

## ADR-011 — Pipeline de validation statique unique à 6 niveaux (zéro effet de bord avant rendu)

- **Problème identifié** : `render-artistique.mjs` appelait `resolveMdeProject()` (captures Playwright) avant `validateMdeStrict()`, tandis que `validate-mde.mjs` ne chargeait ni `visionRef` ni `tokensRef`.
- **Solution choisie** : `validateMdeProjectMultilevel()` (`packages/artistique/src/validator-v7.ts`) exécute de façon pure les 6 niveaux (Syntaxe, Sémantique/Slots, Temporel/Audio, Géométrie, Ressources, Capacités/Contrats) avant toute capture web ou rendu Chrome/FFmpeg, en émettant des `MdeDiagnostic` structurés.

---

## ADR-012 — Contrats par expressions JSON typées fermées (`ContractExpr`) — Zéro JS arbitraire

- **Solution choisie** : `packages/artistique/src/contract-engine.ts` évalue un AST JSON fermé (`exists`, `eq`, `gt`, `contrastGte`, `implies`, `and`, `or`, `not`, etc.) sans `eval()` ni `new Function()`.

---

## ADR-013 — Consolidation TypeScript d'abord, Rust `ms-mde-core` ciblé sur les chemins chauds validés

- **Solution choisie** : Toutes les règles sémantiques v7, `MDE IR` et manifestes sont consolidés en TypeScript pur (~13 ms pour 44 scènes). Le traitement audio PCM RMS passe en **streaming chunké** (corrigeant le crash `64 Mo` sur 60 min). `crates/ms-mde-core` est mis à jour pour lire `chapters[]` hiérarchiques et reste prêt pour une extension NAPI-RS ultérieure.
