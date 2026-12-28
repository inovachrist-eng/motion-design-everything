# Changelog

Toutes les modifications notables de **Motion Studio** sont documentées dans ce fichier.

## [Non publié]

### Ajouté : le moteur 3D dessine plus que des lieux
- **Points, traits et voiles de lumière**, jusqu'à des centaines de milliers, qui changent de forme : `scene-hdr` et `nuees` dans `film.json`.
- **Métal, verre et reflets de lampes**, halo, flou de mouvement, arêtes fines, et une fonction WGSL à soi pour une forme.
- **L'outil de son du MCP** et la recherche de l'atelier par technique.
- **Plans très courts** : un plan sans voix sous 1,5 s donne un avertissement, plus un refus, et garde sa durée exacte.
- **« Le point sur les i »**, une vidéo d'une minute en haut du README, qui montre ce que MDE sait faire.

### Corrigé : les vidéos dans une scène
- Le rendu final s'arrêtait, faute de pouvoir lire les images de la vidéo.
- La première image était blanche.
- Une image sur trois était montrée deux fois, et la suivante sautée.
- Le MCP refusait d'écrire un fichier `.wgsl`.

### Ajouté
- **Portail** refait et inclus dans l'exécutable : Accueil, Films, Rendus, Voix, Bibliothèque, Connexion IA, Réglages, en clair et en sombre.
- **Espace de travail** : un projet = un dossier, choisi dans les Réglages ou par l'outil MCP `workspace`. Le temporaire va dans le dossier de données du système.
- **File des rendus** persistante, commune au portail et au MCP : pause, arrêt, reprise après redémarrage.
- **Paquet à télécharger** pour Windows et Linux, essayé par GitHub Actions.
- **Un seul pipeline**, du contrôle au paquet essayé, et une **release** à part, automatique ou manuelle, dont la version vient des commits.
- **Mentions de licence** des bibliothèques et des polices du programme, écrites dans le paquet et contrôlées.

### Ajouté : la 3D et le savoir-faire
- **Un moteur 3D à nous**, en Rust : `scene-3d` dans `film.json` donne un lieu, une heure, une caméra et des objets. De 387 à 40 ms par image sur le désert, de 109 à 35 ms sur le temple, sur un petit PC.
- **Skill `mde`** : sept pages nouvelles (animation, dessin, son, volume, recettes, défauts, scène 3D), et le récit, la direction et la critique complétés.
- **Guide « Comment ça marche »** refait : commencer, qui fait quoi, les skills, la 3D, les questions fréquentes.
- **Exemple** `examples/le-chemin-de-l-eau` : un film court en 3D, à ouvrir et à copier.

### Changé
- Le fondu entre deux scènes est doux, sans grains. Un ancien film refait aura ces fondus.

### Ajouté : l'atelier
- **Atelier** : une mémoire reliée, commune à tous les films. Composants, sons, styles, leçons et modèles y sont rangés avec leur mode d'emploi, leurs liens, leurs versions et leur histoire. Ce qui sert reste en avant, le reste s'efface sans être supprimé.
- **Six outils MCP** (`atelier_*`) et treize premiers éléments fournis.
- **Scènes en React** : `customHtmlRef` accepte un fichier `.tsx`.
- **Page Atelier** du portail : le réseau, les fiches, la recherche.

### Corrigé
- La barre de progression en bas de l'image s'affichait sans être demandée. Elle est cachée, sauf avec `hideFooter: false`.
- Une adresse comme `localhost.evil.com` passait le contrôle d'origine de l'API.
- Un dessin raté donnait une carte de couleur sans prévenir ; c'est maintenant une erreur.

### Retiré
- `apps/dashboard`, remplacé par le portail.

## [0.1.0] - 2026-12-25

### Ajouté
- **Runtime Windows Rust (`MotionStudio.exe`)** : daemon léger sans console en release, System Tray Windows, API locale Axum (`127.0.0.1:4789`), WebSocket temps réel, garde anti-CSRF `Origin`, `x-request-id` et erreurs JSON structurées.
- **Persistance SQLite (SQLx + WAL)** : Workspaces, Projects, BrandKits, Assets, Videos, Scenes, Versions immuables, Jobs, Renders immuables, SharedComponents, ComponentAdapters et OptimizationRecommendations.
- **Moteur Vidéo Hybride** : `ms-worker-host` (cache par hash SHA-256 de scène, concaténation FFmpeg `-c copy`, annulation propre) + `packages/video-engine` (BrandKit, bridge GSAP) + `packages/scene-library` (4 templates).
- **Intelligence Composants** : `ms-analyzer` (scan externe, empreinte SHA-256, extraction tokens CSS/Tailwind, scoring multi-critères 0–100) + `packages/component-registry`.
- **Serveur MCP & 12 Skills IA** : `apps/mcp-server` (17 outils compacts validés Zod, pagination, Resources, Prompts) et 12 Skills progressifs dans `skills/`.
- **Observabilité Avancée** : ring buffer métriques Windows, comparateur de rendus V(n-1) vs V(n), détection automatique de régressions et recommandations chiffrées.
- **Dashboard Web (Bleu / Vert / Noir)** : interface React 19 + Vite 8 + Tailwind v4 polie via `impeccable` (Studio & Projets, Composants, Monitoring, Agents IA & MCP).
- **DevOps & CI/CD** : `start-dev.ps1`, CI GitHub Actions (`verify_rust`, `verify_dashboard`, `verify_mcp`, `smoke_runtime_windows`), `Docs Drift Check` et `Release Windows`.
