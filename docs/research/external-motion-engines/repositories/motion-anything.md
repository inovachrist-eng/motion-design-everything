# Motion Anything — `nexu-io/motion-anything`

> **Correction d'URL vérifiée** : `anthropics/motion-anything` renvoie **HTTP 404**. Le dépôt réel vérifié est `https://github.com/nexu-io/motion-anything`.

1. **Présentation générale** : `https://github.com/nexu-io/motion-anything` — `1220★`, licence `Apache-2.0`, dernier push vérifié `2026-12-23`. Plateforme de motion design conversationnel multi-agents.
2. **Architecture technique** : Bibliothèque de recettes de mouvement, packs de marque (`DESIGN.md`), 8 moteurs d'agents de code + BYOK, et export multi-cibles.
3. **Technologies utilisées** : JSON, CSS, React, Lottie, MP4, GIF, connecteurs multi-agents.
4. **Principales innovations** : **59 packs de marque `DESIGN.md`**, **403 recettes de mouvement**, **4 déclencheurs**, **13 verbes de mouvement**, export vers 6 formats.
5. **Fonctionnalités réellement implémentées** :
   - 59 `DESIGN.md`, 403 recettes, taxonomie 4 triggers / 13 verbes.
   - Support de 8 moteurs d'agents de code + BYOK.
   - Exports JSON/CSS/React/Lottie/MP4/GIF.
6. **Forces** : Vocabulaire sémantique de mouvement très clair (verbes + déclencheurs) facile à piloter par un LLM.
7. **Faiblesses** : Orienté snippets/animations unitaires plutôt que documentaires narratifs synchronisés à la voix sur plusieurs minutes.
8. **Limites et problèmes techniques** : Absence de pipeline audio-first complet avec `xfade` sans dérive A/V.
9. **Qualité de la documentation** : Forte grâce aux 59 packs `DESIGN.md` structurés.
10. **Qualité des tests** : Non auditée en profondeur dans cette passe (données API/métadonnées vérifiées).
11. **Qualité de l'intégration avec les agents IA** : Excellente (multi-agents natif).
12. **Fonctionnalités réutilisables dans MDE** :
    - Vocabulaire de **verbes et déclencheurs de mouvement** dans `skills/mde/animation/SKILL.md`.
    - Structure modulaire depacks de tokens (`tokens.mde.json` déjà en place dans MDE).
13. **Difficulté d'intégration dans MDE** : **Faible** pour la taxonomie dans les skills ; **Moyenne** pour une galerie de recettes dédiée.
14. **Risques et incompatibilités** : Ne pas copier en bloc 403 recettes sans validation déterministe dans le moteur MDE.
15. **Recommandations** : S'inspirer du vocabulaire compact (verbes de mouvement) pour enrichir la documentation des skills MDE.
