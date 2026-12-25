# Référence Schéma `.mde.json` v5

Champs essentiels d'un projet MDE v5 :

```json
{
  "$schema": "mde/v5",
  "schemaVersion": "5.0.0",
  "title": "Titre du projet",
  "visionRef": "./vision.mde.json",
  "tokensRef": "./tokens.mde.json",
  "direction": {
    "format": "16:9",
    "theme": "light-editorial",
    "fps": 30,
    "syncMode": "voice",
    "captions": false,
    "hideFooter": true,
    "sfx": true
  },
  "imports": {
    "assets": {},
    "web": {},
    "data": {}
  },
  "scenes": [
    {
      "id": "act1-s01",
      "layout": "cinema-title",
      "title": "Titre unique",
      "voiceover": "Narration réelle de cette scène.",
      "durationSec": 6,
      "cues": [{ "atSec": 0.4, "target": "title", "action": "reveal" }],
      "transition": { "type": "dissolve", "duration": 0.45 }
    }
  ]
}
```

## Contraintes bloquantes (`validateMdeStrict`)
- `id`, `title` et `voiceover` uniques sur toutes les scènes.
- Zéro fuite de méta-prompt (`TODO`, `placeholder`, `MDE v5`, `rythme éditorial`, etc.).
- Tout `imports.{assets,web,data}` déclaré doit être référencé dans au moins une scène (`ORPHAN_IMPORT`).
- Toute scène `> 6s` (hors layouts exemptés) exige au moins 2 `cues[]`.
- Warning non bloquant `TEXT_DENSITY_HIGH` si la narration dépasse `4.5 mots/s`.
