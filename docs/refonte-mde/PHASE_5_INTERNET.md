# Refonte du skill MDE — phase 5, Internet par le MCP

Date : 2026-12-27. Code : `packages/mde-web`. Outils : `apps/mcp-server/src/web-tools.ts`.

| Outil | Rôle | Avant |
| --- | --- | --- |
| `web_search` | Trouver des pages : Wikipédia sans clé, tout le web avec une clé Brave | Rien |
| `read_webpage` | Lire une page en texte, par morceaux, avec ses liens | Rien |
| `search_stock_media` | Chercher images, vidéos et sons libres, avec vignettes | Images de Commons seulement, téléchargées sans demander, licence non contrôlée |
| `download_media` | Rapporter un fichier et sa fiche de licence | Rien |
| `capture_webpage` | Photographier une page | Existait ; les images et scripts de la page n'étaient pas contrôlés |

## Sécurité

- **Machines publiques seulement.** Le nom est résolu puis contrôlé, et la connexion part vers cette même adresse. Chaque redirection repasse le contrôle. Ports 80 et 443.
- **Chrome aussi** passe par un petit relais local qui applique la même règle à chaque image et à chaque script.
- **Taille et durée limitées**, comptées après décompression : image 40 Mo, vidéo 300 Mo, son 60 Mo.
- **Licences acceptées** : domaine public, CC0, CC BY, CC BY-SA, Pexels. Le reste est refusé, une licence inconnue aussi. Elle est relue à la source au moment du téléchargement.
- **Fichiers** : le type est lu dans le contenu, le début est décodé pour de vrai, rien n'est remplacé, et un échec ne laisse rien derrière lui.
- **Clés** dans les variables d'environnement, envoyées dans un en-tête, seulement au site concerné.

## Limites

- Sans clé Brave, la recherche ne couvre que Wikipédia. Les parties Brave et Pexels sont testées avec de fausses réponses, pas avec une vraie clé.
- Openverse transmet la licence déclarée par le site d'origine : ouvrir la page en cas de doute.
- Un site qui refuse les robots reste fermé : rien n'est contourné.
- Les PDF ne sont pas lus.
