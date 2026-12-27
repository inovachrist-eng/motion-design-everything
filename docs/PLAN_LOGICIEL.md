# Plan : MDE, un logiciel à télécharger

État : accepté le 27 décembre 2026. Un commit par lot, une preuve à la fin de chaque lot. L'avancement est dans le tableau des lots.

## Décisions prises

| Sujet | Choix |
| --- | --- |
| Plateformes | Windows x64 et Linux x64. Pas de 32 bits. |
| Navigateur de rendu | Téléchargé au premier lancement, version fixée, empreinte vérifiée |
| Voix | Edge en ligne avec avertissement ; Piper hors ligne en option, après vérification de la licence de chaque voix |
| Licence | Apache-2.0 |
| Public | Créateurs non développeurs qui ont Claude Code |
| `apps/dashboard` | Retiré : le portail le remplace, l'ancien reste dans Git |
| Espace de travail | Un dossier choisi par la personne ou par l'IA. Un projet = un dossier |
| Outils MCP | Environ 15, les anciens derrière une option |
| Projets du portail | Les dossiers de films créés par l'IA |
| Construction et essais | GitHub Actions, sur une branche poussée |
| Portail | React et React Router, compilé en HTML, CSS et JS, servi par Rust |

## Le dépôt, rangé pour une personne qui arrive

| Dossier | Rôle |
| --- | --- |
| `portail/` | L'interface, en React |
| `crates/` | Le programme, en Rust |
| `packages/` | Les moteurs vidéo |
| `apps/mcp-server/` | Les outils que l'IA utilise |
| `.agents/skills/` | Le savoir-faire |
| `scripts/` | Les commandes |
| `docs/`, `docs/archives/` | Les explications ; les anciens plans |

Aucun autre fichier ne les importe, donc à retirer si tu es d'accord : `apps/render-worker`, `packages/media-engine`, `packages/scene-library`, `packages/video-engine`.

## Où vont les fichiers

Un projet est un dossier, avec un seul chemin à donner à l'IA :

```text
<espace de travail>/le-pain-leve/
  VISION.md     l'idée, écrite à la création
  film.json     le film
  medias/  voix/
  sorties/      v01.mp4, v02.mp4 : seulement des vidéos finies
```

L'espace se choisit dans les Réglages, ou par l'outil MCP `workspace`. Au départ, c'est `Vidéos/Motion Studio` (`films/` quand on travaille dans le dépôt).

Tout le reste (base, caches, brouillons de rendu, navigateur) va dans `%LOCALAPPDATA%\MotionStudio` sous Windows et `~/.local/share/MotionStudio` sous Linux.

## Architecture

```text
Développement                          Produit livré
portail/ (React, Vite, port 4790)      MotionStudio (Rust, 127.0.0.1:4789)
   │ /api et /api/ws relayés              ├── /          le portail compilé, dans l'exécutable
   ▼                                      ├── /api/*     la couche API
MotionStudio (Rust, port 4789)            ├── /api/ws    le direct : étapes, progression, erreurs
                                          ├── /mcp       Claude Code
                                          └── file SQLite → moteurs Node, navigateur, FFmpeg
```

La logique vient du portail ESP32 de SCL Service Game : React compilé, servi par le programme natif, un seul client API, un contrat testé des deux côtés.

| Dans SCL (C++) | Dans MDE (Rust) |
| --- | --- |
| `sync-dist-to-cpp` copie le portail dans la carte | Le portail est inclus dans l'exécutable : aucun chemin à trouver |
| `services/api.ts`, un seul client HTTP | `services/api/`, un seul client, délais, erreurs avec code |
| `CONTRAT.md` et `esp32Routes.test.ts` | Types TypeScript et référence d'API générés depuis Rust ; la CI échoue s'ils diffèrent |
| File d'une requête à la fois, pour ménager la carte | Inutile ici : Rust répond en parallèle |
| `HashRouter` (`#/admin`) | Adresses normales (`/films/x`), Rust renvoie le portail pour les pages inconnues |
| Interrogation toutes les 3 s | WebSocket, avec reprise après coupure |

Le portail ne lit jamais un fichier ni SQLite : tout passe par l'API. Le MCP utilise la même API et la même file.

### Le portail

```text
portail/src/
  app/          routes, thème, langue
  pages/        une page = moins de 100 lignes
  features/     films, rendus, connexion, voix, docs, reglages
  services/     api/ (client, types générés), direct.ts (WebSocket)
  hooks/  components/  locales/  assets/ (polices embarquées)
```

| Adresse | Ce qu'on y fait |
| --- | --- |
| `/` | Voir ce qui tourne, ce qui a échoué, les dernières vidéos |
| `/films`, `/films/:id` | Ouvrir un film : scènes, fichiers, versions, vidéo |
| `/rendus`, `/rendus/:id` | La file, puis la frise d'un rendu : étapes, durées, erreurs |
| `/connexion` | Connecter Claude Code, jetons, lecture seule |
| `/voix`, `/bibliotheque` | Écouter les voix ; galerie animée des objets et transitions |
| `/docs/*`, `/reglages` | Aide hors ligne ; langue, thème, rendus simultanés |

## Lots

| Lot | Contenu | Terminé quand |
| --- | --- | --- |
| 1. Le beau portail, branché | Direction visuelle, thèmes clair et sombre, barre latérale, Accueil et Films avec de vraies données ; client API unique, types générés, erreurs à codes ; portail inclus dans l'exécutable ; contrôle d'origine corrigé | L'exécutable seul, lancé d'un autre dossier, affiche les vrais films ; captures en grand et en 390 px validées |
| 2. Paquet portable | Zip Windows et Linux avec moteurs, Node, FFmpeg, skills, polices ; premier lancement ; plus de rendu de secours caché ; port occupé expliqué ; une seule instance | Sur une machine propre de GitHub : dézipper, lancer, rendre une vidéo avec voix, images comparées au dépôt |
| 3. File de rendus | Une seule file SQLite, priorité, pause, annulation, reprise ; page Rendus en direct | 2 films demandés ensemble finissent ; temps et mémoire mesurés avec 1, 2 et 3 rendus |
| 4. MCP par le port | `/mcp`, jetons, lecture seule, environ 15 outils, page Connexion | Claude Code se connecte en une commande et rend un film ; une écriture en lecture seule est refusée |
| 5. Icône | Menu complet, états, démarrage automatique, Linux sans icône | Chaque action du menu existe aussi dans le portail et en ligne de commande |
| 6. Langues | Français, anglais, un fichier par langue | Un test échoue s'il manque une clé |
| 7. Aide `/docs` | Guides hors ligne, références générées | Une personne neuve va du zip à la première vidéo avec l'aide seule |
| 8. Outils de motion design | Liste classée, choix de l'utilisateur, puis réalisation | Chaque outil choisi fait un film |

Changement par rapport à l'ordre demandé : le portail passe du cinquième au premier lot, avec ses pages Accueil et Films. Les autres pages arrivent avec le lot qui les alimente, pour ne jamais afficher de fausses données.

## Avancement

| Lot | État |
| --- | --- |
| 1 | Fait : portail embarqué, vrais films, types générés, origine contrôlée |
| 2 | Paquet fabriqué et essayé par `.github/workflows/pipeline.yml`, publié par `release.yml`. Reste : comparer les images avec celles du dépôt |
| 3 | File commune au portail et au MCP, pause, arrêt, reprise. Reste : mesurer 2 et 3 rendus simultanés, changer la priorité depuis le portail |
| 4 | Six outils de projet ajoutés, par stdio. Reste : `/mcp` par le port, jetons, lecture seule, tri des anciens outils |
| 5 à 8 | À faire |

## Risques connus

- FFmpeg est embarqué en GPL v3, avec sa licence et l'adresse de son code source.
- GSAP : sa licence gratuite exclut certains outils visuels d'animation concurrents de Webflow. À trancher avant toute publication.
- Bruitages Pixabay : leur licence interdit de les distribuer en fichiers séparés. Le logiciel à télécharger ne les contient pas et calcule les siens (`soundFile`). Reste : les remplacer aussi dans le dépôt public, après écoute comparée.
- Segoe UI et Bahnschrift n'existent pas sous Linux : polices libres embarquées, films existants inchangés.
- Programme non signé : Windows peut afficher un avertissement.
- Aligner une voix fournie par l'utilisateur demande Python et un modèle : hors du premier paquet.
