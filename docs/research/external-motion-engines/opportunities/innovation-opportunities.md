# Opportunités d'innovation (Horizon moyen / long terme)

1. **Audit FFmpeg automatique enrichi** (inspiré conceptuellement de `motion-lab`, réimplémenté proprement) : intégrer `scdet` (détection de plans), `silencedetect` (trous audio) et `ebur128` (loudness `-14` / `-16 LUFS`) directement dans `scripts/audit-mp4.mjs`.
2. **Rendu différentiel incrémental au niveau sous-scène** (inspiré de `givemotion/src/parts.js`) : compléter le cache SHA-256 par scène existant avec une prévisualisation par chapitre en < 5 s.
3. **Bibliothèque de verbes de mouvement typés** (inspiré de `motion-anything`) : relier 10–15 verbes déclaratifs (`reveal`, `drift`, `focus`, `counter`, `trace`, `orbit`…) directement aux courbes `solveSpring` et `mixOklabHex`.
4. **Mode motion blur optionnel** (profil `cinema` dédié) : activable uniquement sur machines multi-cœurs pour les scènes 3D ou transitions rapides.
5. **Boucle d'auto-critique sur contact sheet** : un agent QA dédié inspecte `contact-sheet.png`, signale les scènes surchargées ou illisibles, patche via `patch_mde_scene` et ne relance que `--only-scenes`.
