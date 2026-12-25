# ft-motion — `imserhatdemir/ft-motion`

1. **Présentation générale** : `https://github.com/imserhatdemir/ft-motion` — `49★`, licence `MIT`, langage `JavaScript`, dernier push vérifié `2026-10-30`. Moteur Canvas 2D pur axé rendu déterministe et son synthétisé.
2. **Architecture technique** : Rendu **Canvas 2D en fonction pure du temps** `f(t)`, suréchantillonnage multi-subframe pour motion blur, planche-contact `sheet.png`, synthèse audio `-14 LUFS` (numpy/scipy), brief structuré `prompts/VIDEO_BRIEF.md`.
3. **Technologies utilisées** : JavaScript, Canvas 2D, FFmpeg, Python (`numpy`/`scipy`).
4. **Principales innovations** : Pureté temporelle stricte (aucun état dépendant de la frame précédente), motion blur multi-subframe, et normalisation audio `-14 LUFS`.
5. **Fonctionnalités réellement implémentées** :
   - Canvas 2D `f(t)`.
   - Multi-subframe motion blur.
   - `sheet.png` (contact sheet).
   - Synthèse sonore `-14 LUFS`.
   - `prompts/VIDEO_BRIEF.md`.
6. **Forces** : Zéro dérive temporelle, esthétique fluide grâce au motion blur, excellente discipline audio.
7. **Faiblesses** : Coût CPU important du multi-subframe (peu adapté en défaut sur CPU 2C/4T comme i5-7300U).
8. **Limites et problèmes techniques** : Moins adapté aux compositions éditoriales riches en HTML/Tailwind/Shiki.
9. **Qualité de la documentation** : Bonne via `prompts/VIDEO_BRIEF.md`.
10. **Qualité des tests** : Centrée inspection visuelle par `sheet.png`.
11. **Qualité de l'intégration avec les agents IA** : Très claire grâce au brief structuré et à la planche-contact.
12. **Fonctionnalités réutilisables dans MDE** :
    - **Planche-contact** (`scripts/contact-sheet.mjs`).
    - Discipline **fonction pure du temps** (`window.seekTo(t)` + `seededNoise` dans `physics.ts`).
13. **Difficulté d'intégration dans MDE** : **Faible** (contact sheet et bruit seedé intégrés).
14. **Risques et incompatibilités** : Le motion blur multi-subframe doit rester **optionnel** pour préserver la vitesse sur matériel modeste.
15. **Recommandations** : Adopter le principe de **contact sheet** et renforcer le déterminisme temporel (`seededNoise`).
