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
