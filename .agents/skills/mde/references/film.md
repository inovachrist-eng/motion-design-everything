# Faire un film court : la page qui suffit

Pour un film de moins d'une minute environ, ce guide, `VISION.md` et cette page suffisent. **N'ouvre un autre guide que pour un besoin précis** (le tableau « Où trouver le détail » du guide). Ne lis ni le code du moteur, ni celui des composants : `atelier_use` rend le mode d'emploi, et les messages d'erreur disent le reste.

**La personne donne une vidéo d'elle ?** Commence par `project_prepare_video`, puis lis [video-filmee.md](video-filmee.md).

## 1. Prendre ce qui existe

`project_create` montre déjà ce que l'atelier a de proche ; `atelier_search` cherche avec les mots d'une scène. Puis `atelier_use` avec tous les `ids` voulus, en un appel : il rend `scene`, à coller dans film.json, et `settings`. Prends un composant quand il montre ce qu'il faut ; dessine toi-même l'image dont on se souviendra. Un objet dessiné une fois en tracés sert dans toutes les scènes.

## 2. Écrire film.json

```json
{ "$schema": "mde/v5", "schemaVersion": "5.0.0", "title": "Ventes 2026",
  "direction": { "format": "16:9", "theme": "light-editorial", "fps": 30, "syncMode": "fixed", "voiceSource": "silent", "captions": false, "sfx": false },
  "imports": { "data": { "ventes": "./donnees/ventes.json" }, "assets": { "rue": { "type": "image", "src": "./medias/rue.jpg" } } },
  "scenes": [
    { "id": "rue", "title": "La rue", "narrationMode": "silent", "durationSec": 5, "cues": [{ "atSec": 1.2 }, { "atSec": 3 }],
      "transition": { "type": "cut", "duration": 0 },
      "layers": [
        { "use": "image", "props": { "src": "$assets.rue", "zoom": 0.08 } },
        { "use": "grand-chiffre", "place": "bas-gauche", "props": { "valeur": "$data.ventes.total", "unite": "ventes" } },
        { "use": "./enseigne.tsx", "de": 1.2, "props": { "couleur": "#e8b04a" } } ] } ] }
```

- `use` : un élément de l'atelier, un composant à toi (`"./enseigne.tsx"`), ou `image` (`src`, `centre`, `zoom`), `video` (`src`, `debut`), `fond` (`couleur`, `vers`, `angle`), ou `scene-3d` : un lieu en vraie 3D (`lieu`, `moment`, `camera`…, voir [scene-3d.md](scene-3d.md)), ou `scene-hdr` : lumière, milliers de points, traits qui se tracent, sur fond sombre ([scene-hdr.md](scene-hdr.md)). Le premier calque est au fond.
- `place` : `centre`, `haut`, `bas`, `gauche`, `droite`, `haut-gauche`… avec `marge`. Sans `place`, plein cadre. `style` : du CSS. `de`, `a` : secondes où il est visible.
- `"$data.ventes.paris.0"`, `"$assets.rue"`, `"$voice.budget"` (seconde où la voix dit ce mot). Ne recopie jamais un chiffre à la main.
- Avec une voix : `"syncMode": "audioTrack", "voiceSource": "audioTrack", "audioTrack": "./voix/voix.wav"`, la transcription dans `imports.data`, la durée des scènes égale à celle de la voix. Sans voix, une musique gardée telle quelle : `"soundtrack": "./voix/musique.wav"`, et `"bpm": 128` pour que chaque composant reçoive `temps`. Un bruitage : `"cues": [{ "atSec": 2.4, "sfx": "pop-card" }]` avec `"sfx": true` (`whoosh-pan`, `pop-card`, `stamp-thud`, `chime-ok`, `type-key`).
- 20 s par scène au plus. Entre deux scènes : `cut`, `dissolve`, `fadeblack`, `circleopen`, `zoomin`. Un texte présent pendant tout le film est un calque de chaque scène.
- Tous les autres réglages : [film-json.md](film-json.md). Un showreel ou un film sans message : [showreel.md](showreel.md).

## 3. Dessiner sur mesure

```tsx
import { arrive, voyage } from './atelier/rythme/rythme.ts';
export default function Enseigne({ t, duree, couleur }: { t: number; duree: number; couleur: string }) {
  return <svg viewBox="0 0 1920 1080" style={{ position: 'absolute', inset: 0 }}>…</svg>;
}
```

Toute l'image se calcule depuis `t`, la seconde de la scène : ni minuterie, ni hasard, ni transition CSS. `arrive(t, début, durée)` pour ce qui entre, `voyage` pour ce qui se déplace. `film` est la seconde du film entier, `temps` son battement. Imports : le projet, `react`, `lucide-react`. Rien ne vient d'Internet.

## 4. Lisible et vivant

- Chiffre ou mot principal 160 à 320 px et plus, texte 40 px au moins, crédit 30 px au moins. Marges de 96 px.
- Une foule d'objets garde au premier plan quelques-uns qu'on reconnaît : trop petits, ils deviennent une texture.
- Avant le code, une ligne par scène : ce qu'on comprend, l'image, ce qui change, ce qui mène à la suite. Un objet du début revient à la fin, changé. Le plus grand mouvement montre un vrai fait du sujet.
- Entrer en 0,4 à 0,8 s, sortir plus vite, décaler de 0,08 s, s'arrêter 0,3 s avant le moment fort. Un objet posé a une ombre qui le touche. Plus loin : [animation.md](animation.md).
- Un seul sujet, qui occupe les deux tiers du cadre. Une couleur vive, réservée à ce qu'il faut regarder. De l'air entre un chiffre et ses mots.
- Quelque chose change toutes les 3 secondes, pour une raison. Un objet passe d'une scène à la suivante. Pas de rangées ni de traits décoratifs.

## 5. Écrire, regarder, rendre

Tout passe par le MCP : la personne suit le travail dans le portail.

**Vise dix tours.** Chaque tour relit toute la conversation : c'est ce qui coûte le plus. Mets dans un même envoi tout ce qui ne dépend pas de la réponse d'avant.

1. `project_write` : film.json, composants, données, en un seul appel ; il répond ce qui ne va pas. **D'abord une version simple de toutes les scènes**, pour voir une image au bout de quelques minutes ; le détail vient après l'avoir vue. Ensuite, `edits` : seulement les mots qui changent, toutes les corrections d'un coup, jamais un script pour ça.
2. `project_preview` avec `at` (`[0.4, 1.5, 3]`) : tous les instants dans **une seule image légère**. Chaque image porte sa scène et sa seconde. Corrige tout d'un coup, regarde encore. Pour juger un geste, `around: { scene, sec }` : douze images qui se suivent. `project_read` ouvre un instant seul, pour un doute seulement. La musique se contrôle avec `check_sound`.
3. `project_render` en `production` quand l'image est bonne, puis `project_render_status` avec `wait_sec: 50` : il rend le film fini en douze images. `check_sound` sur la vidéo pour le son, `audit_mp4_output` avec `deep` pour les images figées. `project_share` fait une copie de 10 Mo à envoyer.
4. `atelier_save` pour ce qui resservira, `atelier_feedback` sur ce que tu as pris.

Range : `donnees/`, `medias/` avec leurs fiches, `voix/`, et `VISION.md` en dix lignes.

Sans MCP, depuis le dépôt : `node --experimental-strip-types --no-warnings scripts/render-artistique.mjs --spec film.json --preview-only --preview-dir <projet>/tmp --preview-at 0.4,1.5,3`, puis `--out <projet>/sorties/v01.mp4 --cache-dir <chemin ABSOLU>`.
