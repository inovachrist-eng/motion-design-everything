# Performance & Contraintes matérielles

- **Machine de référence locale** : Intel Core i5-7300U (2C/4T), 7.9 Go RAM, Windows, Node v24.13.0, FFmpeg 9.1.
- **Décisions guidées par ces contraintes** :
  - Vitest toujours exécuté avec `--pool=forks --maxWorkers=1`.
  - `scripts/contact-sheet.mjs` utilise **FFmpeg pur** (zéro Python, zéro chargement de librairie graphique Node lourde).
  - `packages/artistique/src/physics.ts` est 100 % pur TypeScript, zéro dépendance, temps d'exécution O(1).
  - Motion blur multi-subframe (`ft-motion`) volontairement **non activé par défaut**.
  - `render-artistique.mjs` conserve la concurrence adaptative (`1 worker` si `<= 4 threads` ou `<= 9 GB RAM`) et la priorité `BELOW_NORMAL`.
