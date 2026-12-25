# Correctifs ciblés intégrés

| Problème | Cause racine | Correction | Statut |
|---|---|---|---|
| **Dérive audio/vidéo résiduelle sur concat finale sans musique** | La branche `else` (concat finale non-beat) de `scripts/render-artistique.mjs` appliquait `aresample=async=1:first_pts=0` sans padder ni couper l'audio à la durée exacte de la piste vidéo concaténée. | Sondage `probeDurationSec` + `apad=whole_dur=${vDur},atrim=0:${vDur}` et `-t ${vDur}` dans le `else` non-beat. | ✅ Implémenté |
| **Surcharge de texte non détectée** | `validateMdeStrict` ne mesurait pas la densité mots/seconde du voiceover par scène. | Warning non bloquant `TEXT_DENSITY_HIGH` quand `> 4.5 mots/s`. | ✅ Implémenté |
| **Inspection visuelle dispersée** | Les PNG `--preview-only` devaient être ouverts un par un. | `scripts/contact-sheet.mjs` + outil MCP `build_contact_sheet`. | ✅ Implémenté & vérifié |
