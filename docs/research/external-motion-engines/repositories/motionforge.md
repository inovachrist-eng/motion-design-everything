# MotionForge — `aykutucesai/motionforge`

1. **Présentation générale** : `https://github.com/aykutucesai/motionforge` — `329★`, licence `MIT`, langage principal `HTML`, dernier push vérifié `2026-11-03`. Boîte à outils multi-moteurs orientée styles visuels et QA automatisé.
2. **Architecture technique** : Trois moteurs coexistent (`canvas/`, `hyperframes/`, `remotion/`), complétés par des utilitaires Python/Node d'inspection, de montage et de mixage.
3. **Technologies utilisées** : HTML, Canvas 2D, HyperFrames, Remotion, Three.js (3D), Node.js (`mjs`), Python (`py`), Shell (`sh`).
4. **Principales innovations** : Catalogue de **100 styles répartis en 20 catégories** et outillage pragmatique de contrôle qualité pré/post-rendu (contact sheet, densité texte, safe area, loudness).
5. **Fonctionnalités réellement implémentées** :
   - 3 moteurs (`canvas/`, `hyperframes/`, `remotion/`) + Three.js.
   - Outils vérifiés : `avatar/`, `contact_sheet.py`, `cover_safe_area.py`, `cutout.py`, `export.mjs`, `loudness.sh`, `mouth_curve.py`, `readcheck.mjs`, `review.mjs`, `textcheck.mjs`, `word_timings.py`.
6. **Forces** : QA visuel/texte très concret (`contact_sheet.py`, `textcheck.mjs`, `readcheck.mjs`), couverture stylistique large, licence `MIT` permissive.
7. **Faiblesses** : Multiplication de 3 moteurs de rendu parallèles augmentant la surface de maintenance.
8. **Limites et problèmes techniques** : Unification de la représentation intermédiaire moins stricte qu'un vrai Creative IR unique.
9. **Qualité de la documentation** : Correcte via la structure de répertoires et les outils nommés explicitement.
10. **Qualité des tests** : Orientée scripts de contrôle (`review.mjs`, `textcheck.mjs`, `readcheck.mjs`) plutôt que contrat de types unifié.
11. **Qualité de l'intégration avec les agents IA** : Bonne pour les workflows d'inspection avant livraison grâce aux planches-contact et vérifications de lecture.
12. **Fonctionnalités réutilisables dans MDE** :
    - **Planche-contact** (`contact_sheet` en Node/FFmpeg sans dépendance Python).
    - **Vérification de densité texte** (`TEXT_DENSITY_HIGH` en mots/seconde dans `validate.ts`).
13. **Difficulté d'intégration dans MDE** : **Faible** (implémenté en P0/P1 via `scripts/contact-sheet.mjs` et `validate.ts`).
14. **Risques et incompatibilités** : Ne pas introduire Python obligatoire ni dupliquer 3 moteurs de rendu.
15. **Recommandations** : Adopter le concept de **contact sheet** et le garde-fou **densité texte** ; conserver un seul pipeline MDE déclaratif.
