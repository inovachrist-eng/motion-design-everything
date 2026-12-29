# Du portail web à une application Rust

Décidé par la personne le 29 décembre 2026 : l'interface passe entièrement en Rust. Elle doit d'abord égaler le portail, puis le dépasser.
Ce fichier tient l'état. La fenêtre s'ouvre par un programme d'essai (`crates/ms-app`, exemple `ouvre`) ; elle n'est pas encore dans le programme installé.

## Pourquoi

Aujourd'hui, le programme (`crates/ms-runtime`) est déjà en Rust, avec son icône dans la zone des icônes masquées. Il pèse 12 Mo (mesuré le 29 décembre, fenêtre absente). Mais il montre son interface dans le navigateur de la personne.

| Ouvert en même temps | Aujourd'hui | Avec l'application Rust | Et avec Claude lancé depuis l'application |
| --- | ---: | ---: | ---: |
| Brave | 720 Mo | 0 | 0 |
| Motion Studio | 250 Mo | 50 à 150 Mo | 50 à 150 Mo |
| Claude | 1 200 Mo | 1 200 Mo | 200 à 600 Mo |
| **Total** | **2 170 Mo** | **1 250 à 1 350 Mo** | **250 à 750 Mo** |

La première colonne vient de la personne. Les autres sont des **estimations**, à remplacer par des mesures à l'étape 1. Mesuré le même jour : la fenêtre de Claude tient 983 Mo et son moteur 595 Mo, avec sept processus de moteur ouverts.
Le rendu garde son navigateur invisible pour dessiner les films : cette mémoire-là ne change pas.

## Où ça en est, le 29 décembre 2026

L'outil est **egui** (`eframe` 0.38.1). Slint n'a pas été mesuré : la comparaison prévue à l'étape 1 n'a donc pas été faite en entier.

| Partie | État |
| --- | --- |
| Accueil, chaque film en dossier de verre | Écrit |
| Espace de travail : le film prend la place, la barre de discussion est en bas | Écrit |
| Montage à la demande : frise, déplacer, doubler, raccourcir, retirer un plan, tirer sa fin | Écrit. La voix enregistrée ne suit pas les plans |
| Discussion : réflexion, étapes, sous-agents, permission, connexion | Écrit |
| Page Modèles : 30 IA, clés, modèles, consommation | Écrit |
| Connexion en un clic : le navigateur s'ouvre, le programme manquant s'installe | Écrit pour Claude, ChatGPT, Copilot, Grok et OpenCode ; Antigravity, déjà installé, se connecte pareil. Gemini, Cursor, Kimi, Vibe et Qwen renvoient à leur page |
| Jauge de mémoire de l'IA, dans la conversation | Écrit |
| Lecture de la vraie vidéo avec le son | Pas commencé. On voit une image par plan |
| Atelier, Voix, Bibliothèque, Réglages, anglais | Pas commencé |
| Fenêtre dans `ms-runtime`, fermeture vers l'icône masquée | Pas commencé |

Les IA sont dans `crates/ms-agents`, sans fenêtre : trois portes (`acp.rs`, `claude.rs`, `service.rs`), un seul langage d'événements. Antigravity parle ACP avec `agy acp`, vérifié sur le PC jusqu'à sa demande de connexion.

**« Se connecter »** (`porte.rs`, `pose.rs`). Si le programme de la marque manque, l'application prend le paquet officiel sur npm, à la version que le paquet principal désigne, vérifie son empreinte SHA-512, puis le range dans `ia/` du dossier de données. Sans empreinte juste, rien n'est gardé. Le programme ouvre ensuite le navigateur ; seul « connecté » revient à l'application. Il s'arrête avec la fenêtre. Il n'y a pas encore de mise à jour de ces programmes.

**La jauge** (`jauge.rs`, `memoire.rs`). Le total et la taille viennent de l'IA : `modelUsage` pour Claude, `usage_update` pour ACP, la liste des modèles pour les services. La répartition est estimée d'après les mots passés par l'application, et l'écran le dit. À partir de 80 %, elle propose de repartir à neuf. Un prix n'est montré que si l'IA l'annonce.

## Règles

- L'application est une nouvelle partie du même programme : `crates/ms-app`, lancée par `ms-runtime`. Elle appelle `ms-films` directement, sans passer par le réseau.
- Le serveur local et les outils MCP restent tous. Ce que fait une IA de l'extérieur se voit dans la fenêtre au même moment.
- Fermer la fenêtre la détruit et rend sa mémoire. L'icône reste, les rendus continuent. Seul « Quitter » arrête tout.
- L'ancien portail reste utilisable jusqu'à ce que la personne accepte le dernier écran.
- Le cycle de travail de chaque écran est dans `.claude/rules/interface.md` : photo, écriture, impeccable, anti-slop, comparaison, avis.

## Étapes

| | Contenu | Fini quand |
| --- | --- | --- |
| 1 | **Essai qui choisit l'outil.** La même page Accueil, simple, avec egui et avec Slint : polices du portail, image arrondie, ombre, défilement, une surface du moteur 3D | Mémoire ouverte et fermée, démarrage, fluidité et ressemblance mesurés sur le petit PC. Un seul outil reste |
| 2 | **La fenêtre.** Navigation, thème clair et sombre, deux langues, clavier, icône masquée, une seule copie à la fois | Fermer puis rouvrir dix fois ne fait pas grossir la mémoire |
| 3 | **Accueil et Réglages** | Acceptés par la personne |
| 4 | **Création.** Vidéo avec le son, dessin en direct, remarques sur l'image, frise de montage, code du film, versions | Une remarque arrive à l'IA ; un plan change par la frise ou par le code |
| 5 | **Les IA** : chat, connexion directe, clés d'API, modèles sur ce PC, sous-agents | Un film de dix secondes fait sans sortir de l'application, avec une IA de chaque porte |
| 6 | **Voix, Bibliothèque, Atelier** et son réseau vivant | Acceptés ; le réseau reste fluide |
| 7 | **Dépasser** : voir plus bas, puis retirer l'ancien portail | Avis de la personne |

## Les parties difficiles

| Partie | Pourquoi | Première idée |
| --- | --- | --- |
| La vidéo et son son | Aucun des deux outils ne la lit seul : à vérifier | Le lecteur de Windows (Media Foundation), image envoyée à la carte graphique |
| L'accueil animé | Écrit avec GSAP et des dessins SVG | Le refaire avec `ms-scene`, en vraie 3D |
| Le réseau de l'atelier | 365 lignes de dessin | Le calcul (`living-graph.ts`) se traduit ; le dessin va à la carte graphique |
| La qualité du texte | Le navigateur y excelle | Comparée à l'étape 1, en petit et en grand |
| Les lecteurs d'écran et le clavier | Donnés par le navigateur | AccessKit, à vérifier dans les deux outils |

## Les IA dans l'application

Demandé le 29 décembre 2026 : les vingt IA les plus utilisées, reliées directement ou par API, avec une discussion claire et des sous-agents. L'application reste pilotable de l'extérieur par le MCP, comme aujourd'hui.

Trois portes, un seul chat :

| Porte | Qui paie | Pour qui | Comment |
| --- | --- | --- | --- |
| **Directe** | L'abonnement de la personne | Claude, Codex (ChatGPT), Gemini, Copilot, Cursor, Grok, Kimi, Mistral Vibe, OpenCode, Junie, Kiro, Cline | Le programme de chaque marque, déjà installé et connecté par la personne, lancé par le protocole ouvert ACP |
| **Par clé d'API** | À l'usage | OpenAI, Anthropic, Google, DeepSeek, Qwen, Kimi, Z.ai (GLM), MiniMax, Mistral, xAI, Meta, Groq, OpenRouter | Deux formes de message suffisent : celle d'OpenAI et celle d'Anthropic |
| **Sur ce PC** | Rien | LM Studio, Ollama | Même forme qu'OpenAI, adresse locale |

- Un modèle qui ne sait pas appeler d'outils ne peut pas faire de film : il est montré comme tel, pas caché.
- Une clé se tape dans l'application et va dans le coffre de Windows. Jamais dans un fichier, un journal ou un film.
- L'application ne demande, ne lit et ne garde jamais un mot de passe ou un jeton d'abonnement. Anthropic interdit à un logiciel tiers de proposer la connexion claude.ai sans accord : relire ses règles avant de distribuer la porte directe pour Claude.
- Antigravity : `agy acp` le lance dans l'application, et `agy mcp add` lui donne les outils de Motion Studio de l'extérieur.

**Le chef d'orchestre.** Pour les portes « clé » et « sur ce PC », l'application tient elle-même la boucle : méthode du skill `mde`, outils du serveur MCP, budget de tokens, arrêt à tout moment.
Les sous-agents ont un rôle, un contexte court et des outils limités : écriture, image, son, relecture. Ils écrivent chacun leur scène, jamais la même. Sur 8 Go, un seul rendu à la fois, quel que soit leur nombre.

## L'écran Création

Refait le 29 décembre à la demande de la personne : le premier essai, avec la frise et un panneau toujours ouverts, ne lui plaisait pas.

| Zone | Contenu |
| --- | --- |
| Centre | Le film, dans toute la place, avec la lumière du plan derrière lui |
| Bas | La barre de discussion, la même sur l'accueil |
| Gauche | L'icône de l'IA ouvre la conversation |
| En montage | La frise vient d'en bas, le plan et son code viennent de droite. L'application propose ce mode à l'ouverture d'un film et après un changement de l'IA |

- Le code suit le plan choisi : cliquer un plan montre ses lignes. Une faute se dit sous sa ligne, et le film garde sa dernière version juste.
- Chaque geste de l'IA est une ligne courte qui se déplie. Un changement montre avant et après, et s'annule.
- Un changement fait à la main et un changement de l'IA passent par le même chemin : mêmes contrôles, même retour en arrière.

## Idées prises à « Aqui Studio »

Vidéo montrée par la personne : une application de montage faite par un créateur, reliée à son abonnement d'IA.

| Son idée | Chez nous |
| --- | --- |
| Styles montrés par de vraies vidéos, avec une phrase et « pour quoi c'est fait » | La Bibliothèque devient des styles qu'on regarde bouger, choisis avant d'écrire |
| Coller le lien d'une vidéo pour en tirer un style | Étudier une vidéo **de la personne** ou libre, garder rythme, cadrage et textes, puis effacer la copie. Jamais recopier une œuvre |
| Trois tâches en haut de l'accueil : à monter, à publier, échouée | L'accueil dit ce qui attend la personne : retours à lire, rendu fini, rendu échoué |
| Banque de sons à écouter puis choisir | Nos bruitages et musiques libres, avec leur licence |
| « Agent connecté » toujours visible | L'IA reliée, en bas du menu |

## Dépasser le portail

- Le dessin en cours montré directement, au lieu d'une photo toutes les 1,5 seconde.
- L'avancement du rendu sur l'icône de la barre des tâches, et une annonce de Windows quand c'est fini.
- Glisser une image, un son ou un modèle 3D dans la fenêtre pour l'ajouter au film.
- Le moteur 3D dans l'interface elle-même, pas seulement dans les films.
- Une ouverture en moins d'une seconde : à mesurer.
