# Fonctionnalités à éviter

| Fonctionnalité | Origine | Raison du rejet |
|---|---|---|
| **Réécriture en Skia natif** | `genmotion` | Ferait perdre Tailwind CSS v4, Shiki, Three.js, Playwright et complexifierait la CI Windows/Linux. |
| **Remplacement du moteur par Rust GPU UI** | `lumina` | Lumina est un compositeur UI, pas un moteur vidéo JSON→MP4. |
| **Maintien de 3 moteurs parallèles** | `motionforge`, `motion-lab` | Double/triple la maintenance et les régressions visuelles. |
| **Copie de code depuis `motion-lab`** | `motion-lab` | Dépôt sans licence (`no license`) — risque juridique. |
| **Dépendance Python obligatoire (`numpy`/`scipy`/`matplotlib`)** | `ft-motion`, `motionforge` | Alourdit l'installation Windows locale ; FFmpeg + Node 24 suffisent pour le contact sheet. |
| **Motion blur multi-subframe actif par défaut** | `ft-motion` | Multiplierait par 4–8× le temps de rendu sur CPU modeste (i5-7300U 2C/4T). |
| **Duplication de 403 recettes non validées** | `motion-anything` | Risque de régression qualitative et d'incohérence avec `tokens.mde.json`. |
