---
name: mde-vector-design
description: Vector assets, unboxed brand icons, UI icons, anchored SVG connectors, and offline Shiki code highlighting in MDE v5.
version: 1.0.0
---

# MDE Vector Design

- **Logos de marque (`simple-icons`)** : rendre **sans boîte** ni bordure artificielle qui les rétrécit ; toujours rechercher via `search_icons`.
- **Icônes UI (`lucide`)** : utilisables dans des badges ou nœuds de diagrammes pour structurer la lecture.
- **Connecteurs SVG** : partager les mêmes ancres/coordonnées que les cartes et animer en `stroke-dashoffset` (jamais un simple fade `opacity` sur un trait flottant).
- **Blocs de code** : passer par le pipeline **Shiki** hors-ligne intégré au renderer avec un thème assorti au fond (clair ou sombre).
- **Typographie cinétique (`kinetic-text`)** : 4 modes vectoriels (`word-pop`, `char-spring`, `mask-rise`, `outline-draw`).
- **Personnages persistants (`character-stage`)** : rig SVG articulé référencé via `characters` / `characterRef`, poses (`idle|wave|point|walk|celebrate`) et lip-sync déterministe piloté par les `words[]` TTS (`generateMouthCues`).
