# Synthèse de décembre 2026 : critiques, référence, audit externe

Quatre avis sur la même question (« pourquoi le showreel fait par le logiciel est-il moins bon qu'il ne devrait ? ») : 31 critiques d'usage, l'avis de la personne, une vidéo de référence faite avec le même modèle, et le plan d'un audit externe. Ce document dit ce qui a été gardé, changé ou refusé, et pourquoi.

## Le constat

Le moteur n'était pas en cause : le même modèle, dans le même navigateur, sait faire mieux. Il manquait **de la matière prête pour le mouvement pur** : l'atelier savait raconter et montrer des chiffres, pas faire jouer un mot. L'IA repartait donc de zéro, avec des lettres en traits et des facettes, faute de police et de volume lisse sous la main.

## L'audit externe, point par point

| Proposition | Décision | Raison |
| --- | --- | --- |
| Images fonction pure du temps, hasard à graine | **Gardé** | Déjà la règle du moteur : aucun `Math.random` dans les composants. `aleatoire(graine)` (Mulberry32) évite d'y revenir |
| Cinq comportements de référence | **Gardé, un de plus** | `mot-qui-agit` (sept gestes), `trame-vivante`, `nuee-en-mot`, `ruban-tisse`, `tunnel-de-formes` avec son éclat de couleurs, `finition` |
| Paquet `@mde/behaviors` avec contrat Zod | **Adapté** | L'atelier fait déjà ce travail : fiche, réglages vérifiés, recherche, copie dans le projet, avis après usage. Un second catalogue aurait divisé la mémoire. `reglages.json` est le contrat, l'essai de `scene-use.test.ts` le vérifie |
| `renderFrame({ frame, seed… })` | **Adapté** | Chaque composant expose sa fonction de dessin (`dessinerMot`, `dessinerRuban`…) en plus du calque : elle se réutilise dans un dessin à soi |
| Calque HUD permanent (minuteur, chapitre, barre) | **Adapté** | `finition` : bords, grain, bandes et un repère lisible. Ni minuteur ni barre : dans la référence, ils sont illisibles et ne disent rien |
| Index compact des comportements | **Déjà là** | `atelier_search` rend quelques lignes par élément |
| Méthode chargée par morceaux | **Déjà là, renforcé** | L'essentiel au début, la méthode en une demande, deux pages neuves (`showreel`, `film-json`) |
| `SKILL.md` à 400 mots de machine, quatre blocs partout | **Refusé** | Aurait supprimé des connaissances éprouvées pour une limite arbitraire |
| Réduire le MCP à 5 ou 7 outils | **Refusé** | Règle durable de la personne : enrichir, jamais réduire. Chaque outil dit maintenant sa famille en premier, ce qui règle le vrai problème (choisir) |
| Analyse du rythme en Rust (Symphonia, RustFFT, NAPI) | **Adapté** | `analyze_rhythm` : FFmpeg, déjà livré, et cent lignes. Trouve 128,00 sur la musique du showreel en 0,2 s, sans rien compiler |
| Volume à −14 LUFS et musique qui s'efface sous la voix | **Déjà là** | Documenté dans `film-json.md` ; `soundtrack` garde une musique intacte |
| Mesure du showreel de 15 s | **Gardé** | Ci-dessous |

## Ce que la référence apprend

Une vraie police énorme, un mot qui joue son sens, un vrai flou, un volume lisse, une scène qui naît de la précédente. Ce qu'on n'en reprend pas : l'absence de son, les repères minuscules, les images vides, les données sans objet. La leçon est dans l'atelier : `le-mot-est-l-acteur`.

## Les 31 critiques

| N° | Ce qui a changé |
| --- | --- |
| 1 | La commande de connexion retire d'abord l'ancienne |
| 2 | Le programme remarque que son dossier a changé et le portail propose de refaire la connexion |
| 3 | Une phrase sous la commande : si elle est introuvable, la coller dans une conversation |
| 4 | Chaque étape du démarrage écrit sa durée dans le journal |
| 5 | `workspace` dit la version, le dossier, l'adresse, et prévient si deux copies se mélangent |
| 6, 7 | `project_create` répond en dix lignes ; ce qui demande le dépôt n'est plus envoyé |
| 8 | Page `mde/film-json` |
| 9 | Familles d'outils |
| 10 | Page `mde/showreel` |
| 11 | Six composants, quatre outils de dessin, une leçon |
| 12, 13 | La recherche ne confond plus « reel » et « réelle », ignore les durées, et dit « rien de proche » |
| 14 | Un rendu fini nomme les éléments à noter |
| 15 | Une police variable embarquée, avec Inter et EB Garamond. **D'autres restent à choisir** |
| 16 | L'aperçu ne cherche plus d'encodeur et ne relit plus la musique |
| 17, 18 | Scène et seconde sur chaque image ; `around` rend douze images qui se suivent |
| 19 | Dit dans la description de `project_render` |
| 20 | `project_share` |
| 21, 22, 23 | `music` et `soundbeds` expliqués, `soundtrack` pour une musique gardée telle quelle |
| 24 | `impulsion-128`, avec la carte de ses temps |
| 25 | `direction.bpm` ; les composants reçoivent `film` et `temps` |
| 26 | `trame-vivante` accepte une vraie photo. Le mur a disparu du showreel |
| 27, 28, 29 | Scènes remplacées |
| 30 | Le nom et le métier sont des réglages de la dernière scène |
| 31 | Polices embarquées. **La musique n'a toujours pas été écoutée par une personne** |

## Mesures

Le 28 décembre 2026, sur un PC à 4 cœurs, 8 Go et carte Intel HD 620.

| Mesure | Avant | Après |
| --- | --- | --- |
| Huit images d'aperçu | 67 s, puis 8 à 18 s au même endroit | 9 s, chacune avec son nom |
| Première réponse de `project_create`, sans l'atelier | 11 099 caractères | 2 481 |
| Même seconde, même image | non mesuré | 10 images sur 10 identiques au pixel, dessinées dans l'ordre puis dans le désordre |
| Showreel de 15 s, 1080p à 60 images par seconde | v01 : moins de 3 min | v02 : 6 min 10 s |
| Volume, crête | −14,2 LUFS, −2,9 dBFS | −14,1 LUFS, −3,0 dBFS |
| Le même en brouillon (`draft`, 24 images par seconde) | non mesuré | 2 min 20 s, 0,9 Go de mémoire au plus fort |
| Copie à envoyer | aucune | 9,95 Mo, faite en moins de deux minutes |

Le premier aperçu lent venait surtout d'un ordinateur occupé : une fois calme, l'ancien moteur mettait 8 à 18 s. Le gain vient des noms sur les images, pas de la vitesse.

Le rendu est deux fois plus long, à cause du vrai flou : chaque image est dessinée 4 à 12 fois. Les grains et le ruban coûtent le plus. Baisser `obturateur` à 0 rend le premier jet bien plus rapide.

Non mesuré : la mémoire du rendu en qualité finale, et deux rendus menés en parallèle.
