# Vision Stratégique à Trois Horizons — Motion Studio

> Objectif : Transformer progressivement Motion Studio d'un prototype à deux moteurs déconnectés en un **environnement déclaratif, composable, performant et contrôlable de création audiovisuelle pour agents IA**.

---

## 1. Vision Globale

Un agent IA doit pouvoir passer d'une intention en langage naturel à une vidéo professionnelle sans connaître les détails internes de Chromium, FFmpeg ou GSAP :

`Intention → Structure narrative → Scènes & Composants → Animations & Audio → Validation stricte → Preview rapide → Inspection visuelle → Patch ciblé → Rendu final`

Principes directeurs :
- **Conçu pour les LLM** : vocabulaire artistique contrôlé, schémas stricts, réponses MCP compactes, patchs partiels.
- **Économe en ressources** : fluide même sur un PC portable 2 cœurs / 8 Go RAM.
- **Extensible sans sur-ingénierie** : chaque abstraction résout un problème mesuré.

---

## 2. Stratégie à Trois Horizons

### Horizon 1 — Court terme : Solidifier, Accélérer & Livrer v2
*Objectif : disposer d'une base stable, rapide, sécurisée et visuellement crédible.*
- **Performance P0** : Concurrence adaptative (1 worker par défaut sur ≤2 cœurs / ≤8 Go RAM), `-threads` FFmpeg plafonné, priorité `BELOW_NORMAL`, suppression du `<feTurbulence>` SVG par frame, profil `draft` (720p/24fps), purge LRU du cache.
- **Validation MDE stricte** : Schémas Zod dans `packages/shared-schemas` avec messages d'erreur actionnables et rétro-compatibilité MDE v4.
- **Sécurité & Portabilité** : Protection SSRF complète dans `capture-web.mjs`, suppression de tous les chemins absolus hardcodés (`D:/CODAGE/...`).
- **Patch partiel & Preview rapide** : Modifier 1 scène sans re-rendre les 23 autres ; générer des previews PNG rapides.
- **Synchronisation Audio / Voix / Scènes (P0/P1 — promu en Horizon 1)** : Capture des timestamps `WordBoundary`/`SentenceBoundary` de `msedge-tts`, durées pilotées par la voix réelle (fin des silences morts), révélations visuelles & sous-titres calés sur la narration, muxing sans dérive AAC, ducking musical et SFX sans collision.
- **Refonte visuelle (`tailwind-documentary` v2)** : Polices éditoriales locales, coloration syntaxique, sous-titres synchronisés, rythme dynamique, web-tour cadré par waypoints.

### Horizon 2 — Moyen terme : Véritable Moteur de Composition
*Objectif : dépasser les 13 layouts figés pour permettre des compositions inédites.*
- **Scene Graph indépendant de React** : Arbre déclaratif de nœuds (`group`, `text`, `media`, `code`, `chart`, `shape`, `camera`), hiérarchie parent/enfant, contraintes, Design Tokens.
- **Timeline indépendante frame-based** : Représentation entière en frames (`fps`), pistes visuelles/audio/sous-titres, keyframes, marqueurs temporels, distinction claire durée élément / animation / scène / projet.
- **SDK artistique à 3 niveaux** :
  1. *High-Level API* (templates, titres, médias, transitions, presets artistiques).
  2. *Composition API* (groupes, contraintes, caméras, timelines, scènes imbriquées).
  3. *Primitive API* (formes, SVG, masques, effets, interpolations, keyframes).
- **MCP Gateway rationalisé & Quality Engine** : Rendu asynchrone non-bloquant, outils cohérents, Resources (schémas, presets, composants), Prompts guidés, QA automatisée (détection overflow, orphelins, médias manquants).
- **Unification Rust ↔ Node** : `ms-worker-host` pilote le moteur Artistique (fin des rectangles `lavfi`), avec Windows Job Objects, token de session et `Host` check ; unification de `apps/dashboard` et `portail`.
- **Registre de Composants Intelligents** : 4 familles (*Visual*, *Motion*, *Storytelling*, *Production*), métadonnées exploitables par IA, découverte par intention.

### Horizon 3 — Long terme : Écosystème Audiovisuel Multi-Agents
*Objectif : plateforme collaborative extensible.*
- **Audio Storytelling avancé** : Alignement temporel mot-à-mot, ducking automatique de la musique, SFX déclenchés sur marqueurs.
- **Architecture Multi-Agents** : Agents spécialisés (*Director*, *Storyboard*, *Design*, *Motion*, *Audio*, *QA*, *Render*) avec rôles, permissions, historique et rollback — tout en restant 100% utilisable par **un seul agent généraliste**.
- **Écosystème & Mesure** : Système de plugins externes, templates paramétrables, variantes data-driven, **Agent Benchmark** mesurant taux de réussite, appels MCP, tokens, temps de rendu et qualité visuelle.
- **Rendu distribué (optionnel)** : Render Farm uniquement si les volumes dépassent un poste local.

---

## 3. Architecture Cible (8 Couches) vs Réalité Actuelle

| Couche Cible | État Actuel | Adaptation Pertinente |
|---|---|---|
| **1. Agent Layer** | Skills Markdown (`skills/`) | Garder le chargement à la demande, ajouter vocabulaire artistique contrôlé (`cinematic`, `editorial`, `minimal`, `oxide`, etc.). |
| **2. MCP Gateway** | 22 outils fragmentés, 1 Resource, 1 Prompt | Fusionner les doublons, rendre le rendu async, ajouter `validate_mde` / `patch_scene` / `preview_scene`, exposer schémas & registre en Resources. |
| **3. SDK Artistique** | `packages/artistique` (1 niveau, 13 layouts) | Structurer en High-Level (layouts existants préservés), Composition et Primitives. |
| **4. Scene Graph** | Absent (concaténation HTML) | Introduire un modèle JSON/TS indépendant de React dans `@motion-studio/artistique`. |
| **5. Timeline Engine** | GSAP hardcodé en secondes | Moteur temporel en frames (`fps`), compilé vers GSAP/CSS/Canvas. |
| **6. Composition Engine** | 13 layouts fixes | Layouts = templates de haut niveau combinables avec composants & primitives. |
| **7. Rendering Engine** | Dual-Engine Split (Rust `lavfi` vs Node CDP) | Unifier sous supervision Rust ; adaptateurs HTML/GSAP/SVG/Canvas/Three.js (sans Remotion). |
| **8. Quality Engine** | Absent | Validation schéma + pré-checks DOM (overflow, texte coupé, médias) + inspection preview. |

---

## 4. Évolution MDE v4 → v5 (Additif & Rétro-compatible)

MDE v5 étend MDE v4 sans casser les fichiers existants (`$schema: "mde/v4"` reste supporté via un normaliseur automatique) :
- Métadonnées : `schemaVersion`, `sdkVersion`, `rendererVersion`.
- `tokens` : Design Tokens réutilisables (couleurs, polices locales, rayons, rythme).
- `assets` : Asset Registry typé (images, vidéos, audio, polices, captures web avec actions/waypoints).
- `scenes[].nodes` (optionnel) : composition libre par Scene Graph, coexistant avec `scenes[].layout` (templates High-Level).
- `scenes[].timeline` : marqueurs, keyframes, beats visuels synchronisés à la voix.
- `scenes[].captions` : sous-titres structurés.

---

## 5. Ce qui ne doit PAS être construit maintenant

1. **Pas de Render Farm ni de rendu distribué** : inutile tant que le rendu local n'est pas optimisé (Phase 1).
2. **Pas d'orchestration multi-agents complexe** : prématuré tant que le MCP Gateway n'est pas asynchrone, validé et fiable pour 1 seul agent.
3. **Pas de réécriture en Rust du moteur de rendu HTML/CSS** : Chromium + Skia sont irremplaçables pour le rendu typographique/Tailwind/SVG ; Rust reste le Control Plane OS/DB/Metrics.
4. **Pas d'installation de Remotion** : dépendance lourde et redondante avec le moteur Artistique/CDP déjà fonctionnel.
5. **Pas de système de plugins externes en Horizon 1** : stabiliser d'abord le contrat MDE v5 et le SDK interne.
