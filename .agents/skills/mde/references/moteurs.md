# Fabriquer un film ici

## Choisir le moteur

| Situation | Moteur | Commandes |
| --- | --- | --- |
| Récit filmé, film de marque, film muet, visuel sur mesure, tout ce qui demande une mise en scène propre | **Page sur mesure** : des composants réglés dans le JSON ([atelier.md](atelier.md)) et des dessins faits pour ce film ([page.md](page.md)) | `render-artistique.mjs` |
| Documentaire long, beaucoup de chiffres et de scènes | **Film à voix** `mde/v9` ([format.md](format.md)) : place les objets et suit les mots tout seul | `mde8.mjs` |

Limites du film à voix : il lui faut une vraie narration (pas de fausse piste muette), sa frise espace les dates régulièrement, ses graphiques n'ont pas de graduations, ses schémas restent petits et son crédit d'image est fixé à 22 px.

Exemples à lire, pas à recopier : [exemples/voix](../exemples/voix/film.json), [exemples/page](../exemples/page/film.json).

## Commandes

Tout ce qu'il faut est ici : **ne lis pas le code du moteur ni des scripts**, c'est long et cela n'apprend rien de plus. Une erreur dit quoi corriger.

Depuis la racine du dépôt. `mde8` = `node --experimental-strip-types --no-warnings scripts/mde8.mjs`, `page` = `node --experimental-strip-types --no-warnings scripts/render-artistique.mjs`.

```text
# Voix (python et modèle : voir l'en-tête du script). L'orthographe vient du texte écrit, les temps viennent de la voix
<python> scripts/align-narration.py voix.wav --model <modèle> --text voix.txt --srt film.srt --out transcription.json

# Film à voix
mde8 check film.json
mde8 preview film.json --out tmp/apercu [--scenes a,b]
mde8 render film.json --audio voix.wav --out sorties/v01.mp4

# Page sur mesure
page --spec film.json --preview-only --preview-dir tmp/apercu --preview-at 1.5,4,8 [--only-scenes a,b]
page --spec film.json --out sorties/v01.mp4 --cache-dir <chemin ABSOLU> [--profile draft]

# Toujours, sur le film fini
node scripts/audit-mp4.mjs --mp4 sorties/v01.mp4 --deep
```

L'aperçu de la page rend `planche.jpg`, une seule image légère avec tous les instants demandés, trois par ligne : **regarde-la d'abord**. N'ouvre une image entière que pour vérifier un détail. `--preview-at` compte en secondes de chaque scène.

L'aperçu est rapide, le rendu est long : corriger sur l'aperçu, rendre quand il est bon, un seul rendu à la fois. Les scènes inchangées sont gardées en cache.

## Sons de la page

- Avec une voix (`audioTrack`) : un son se pose sur une seconde, `"cues": [{ "atSec": 2.4, "sfx": "pop-card" }]`. Sons : `whoosh-pan`, `pop-card`, `tick-packet`, `strike-red`, `stamp-thud`, `chime-ok`, `type-key`. Il faut `"sfx": true` dans `direction`.
- Sans voix : `"sfx": false` pour un film vraiment muet. `"transition": { "sfx": "whoosh.mp3" }` joue un son de `packages/mde-render/sfx` au début de la scène.
- Entre deux scènes : `"transition": { "type": "cut", "duration": 0 }`, ou `dissolve`, `fadeblack`, `smoothleft`, `circleopen`, `zoomin`.

## Outils MCP

- Film à voix : `film_elements`, `film_check`, `film_preview`, `film_render`, `film_status`
- Page : `validate_mde_strict`, `preview_mde_scenes`, `render_mde_project`, `audit_mp4_output`
- Matière : `web_search`, `read_webpage`, `search_stock_media`, `download_media`, `capture_webpage`, `search_icons`

En ligne de commande, un travail lancé par `film_render` ne survit pas à l'appel : ajouter `--follow`, ou utiliser `mde8 render`.

## Rester propre

- Un film = un JSON, au besoin une page HTML et ses données. Pas de script jetable qui fabrique le JSON : la page lit elle-même les données et les mots avec `window.MDE`. Une capacité qui manque s'ajoute à l'outil, ou se dit à la livraison.
- Le MP4 ne se retouche pas après coup : corriger la source et relancer. Sinon la source ment.
- Pas de texte de travail à l'écran : « scène 3 », nom du moteur, consigne.
