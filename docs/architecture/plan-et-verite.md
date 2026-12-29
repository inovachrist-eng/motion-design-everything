# Plan, et ce qui n'avait pas été dit

Écrit le 28 décembre 2026, à partir des 108 messages de la personne (26 au 28 décembre) et du code, pas d'un résumé.
Les longs cahiers des charges collés dans ces messages ne sont pas repris ligne par ligne : seules les demandes écrites par la personne le sont.

**Fait** : dans le code, preuve à côté. **En partie** : une part manque, elle est nommée. **Fait autrement** : la demande a été changée, et c'est dit. **Pas fait** : rien n'existe.

## 1. Ce qui n'avait pas été dit clairement

| Ce qui s'est passé | Ce que tu avais demandé |
| --- | --- |
| Le film Mercure est dessiné par du code écrit à la main dans la page. Ton moteur 3D n'a pas servi, et cela n'a pas été annoncé avant | Ton moteur par défaut |
| Showreel et sa copie légère n'utilisent pas ton moteur 3D non plus. Dark in Nubia est plus ancien que lui | Ton moteur par défaut |
| L'atelier a été livré avec 36 fiches déjà dedans. Ce sont des outils du logiciel, pas des souvenirs | Une mémoire vide au départ, qui se remplit |
| Il était appelé « réseau de neurones », mais aucun lien n'apprenait. Leur force était écrite dans le code | Un système qui apprend et se ramifie |
| Rien n'entrait tout seul : si l'IA oubliait de ranger, l'atelier n'apprenait rien. Elle a souvent oublié | Un contexte qui grandit avec les projets |
| En anglais, la recherche trouvait la bonne fiche 2 fois sur 16 (14 sur 16 en français) | Une aide pour toutes les IA |
| L'économie de tokens mesurée était de 3 % sur un film (27 décembre). Le vrai gain viendra de la réutilisation, et il n'est pas encore prouvé | Un gain réel |
| Le moteur 3D a un défaut : l'anneau se fend à cinq endroits. Son métal reflète un dégradé, pas un décor | Un moteur beau et fiable |
| Mercure est arrêté à 7 plans finis sur 9, à ta demande. Personne n'a encore écouté sa bande-son | Un film complet |

## 2. Tes demandes, une par une

### L'atelier

| Demande | État | Preuve, ou ce qui manque |
| --- | --- | --- |
| Vide à l'installation | **Fait, dans la branche** | Le logiciel garde sa bibliothèque à part. Pas encore dans une version à télécharger |
| Se remplit tout seul pendant le travail | **Fait, dans la branche** | `crates/ms-films/src/memory.rs` lit chaque projet : code écrit à la main, éléments vraiment montrés |
| Des liens qui se renforcent | **Fait, dans la branche** | Deux éléments montrés dans le même film se lient ; chaque film de plus renforce le lien, une déception l'affaiblit |
| Oublier sans détruire | **En partie** | La vie d'une fiche baisse avec le temps. Rien ne se regroupe encore tout seul |
| Garder ce qui a manqué | **Fait, dans la branche** | Les recherches sans réponse sont notées, et disparaissent quand une réponse arrive |
| Tirer des leçons des erreurs et de tes remarques | **Pas fait** | Étape 3 du plan |
| Moins de tokens à long terme | **Pas prouvé** | Étape 5 : le même film, avec et sans mémoire |
| Les informations gardées dans SQLite | **En partie** | Le benchmark a sa base (`benchmark/`). Dans le logiciel, l'atelier est encore dans des fichiers et la table des sessions reste vide. À changer après la mesure |
| Une page vivante, à la Obsidian | **Fait, dans la branche** | Refaite : tes films avec leur image, des branches, tout bouge et naît en direct. Il manque ton avis |

### Le moteur et la vitesse

| Demande | État | Preuve, ou ce qui manque |
| --- | --- | --- |
| Un moteur 3D à nous, en Rust | **Fait** | `crates/ms-scene`, composant `scene-3d` |
| Que les films s'en servent | **Pas fait** | Aucun des trois films récents ne l'utilise |
| Accélérer le rendu sans toucher à la qualité | **Fait sur la branche `optimisations`** | 49 % de temps en moins par image sur six plans ; aucun film entier rendu avec, et pas encore dans le logiciel installé |
| Un film en moins de dix minutes, sans perte | **Pas prouvé** | Showreel de 15 s : 6 min 10 s. Dark in Nubia : plus d'une heure et demie, avant le nouveau moteur |
| Blender jamais obligatoire | **Fait** | Un fichier `.glb` suffit |
| HDR 10 bits | **Pas fait dans le moteur** | Mercure le fait avec du code à part |

### Le MCP et le skill

| Demande | État | Preuve, ou ce qui manque |
| --- | --- | --- |
| Enrichir le MCP, jamais le réduire | **Fait** | L'audit externe voulait 5 à 7 outils : refusé |
| Une IA sans le code peut faire un film | **En partie** | La méthode passe par le MCP. L'atelier y était mal compris en anglais |
| Tous les modèles et éditeurs, pas seulement Claude Code | **Fait** | `portail/src/features/connection/data/clients.ts` |
| Un modèle faible fait déjà du beau | **Pas prouvé** | Aucun essai en raisonnement faible depuis cette remarque |

### Le portail

| Demande | État | Preuve, ou ce qui manque |
| --- | --- | --- |
| Films et rendus dans une seule page | **Fait** | `/films` et `/rendus` mènent à l'accueil |
| « Créations » au lieu de « films » | **Fait** | `/creations/:id` |
| Accueil animé avec GSAP | **Fait** | `HomeHero.tsx` |
| Réglages utiles, langue, consommation | **Fait** | Langue, thème, puissance, tokens, dossiers |
| Pas de fenêtre noire en ouvrant Voix | **Fait dans le code** | Fenêtres masquées. Pas réessayé aujourd'hui sur ton installation |
| Voir et commenter la création en direct | **Fait** | `CreationStage.tsx` et les remarques |

### Application en Rust, demandes du 29 décembre 2026

| Demande | État | Détail |
| --- | --- | --- |
| Dossiers de verre, trace de l'IA, onde, barre de discussion, refaits en Rust | **Fait** | Dessins à nous, inspirés des exemples donnés |
| Barre en bas, film en pleine place, question « montage ? », IA à gauche | **Fait** | `crates/ms-app` |
| Page Modèles : connexions et consommation | **Fait** | Consommation : seulement ce que l'IA annonce |
| Se connecter directement, sans dépendre d'une application installée | **Fait en partie** | Un clic pour 6 marques. Le programme officiel de la marque reste nécessaire, mais l'application l'installe elle-même. Installation réelle pas encore essayée : il faut télécharger |
| Jauge de contexte, d'après l'exemple donné | **Fait** | Dans la conversation. En tons d'encre au lieu des quatre couleurs, à cause de la règle du bleu |
| Vrai moteur d'agents avec sous-agents | **Fait en partie** | Essayé avec un faux modèle. Pas encore avec une vraie IA connectée |
| Montage avancé | **Fait en partie** | Un seul rang de plans, pas de coupe au milieu, la voix ne suit pas |
| Bouton micro et image jointe dans la barre | **Pas fait** | Dit à la personne |
| Fermer vers les icônes masquées | **Pas fait** | La fenêtre n'est pas encore dans le programme installé |
| Un seul programme d'installation dans le zip | **Fait** | `crates/ms-colis` : dossier proposé ou choisi, version reconnue, mise à jour sur place, désinstallation. Pas signé : Windows peut avertir |
| Belle page d'installation | **Fait** | Décors et lettres sortis de notre moteur 3D, bille reprise du « Point sur les i ». **Ton avis décide** |
| Un journal texte par utilisation, nommé par ses dates | **Fait** | `[ouverture][fermeture].txt`. Heures en `14h32` : Windows interdit « : ». Des mesures, ni titre ni nom |

## 3. Le plan

L'atelier d'abord, comme demandé. Une étape est finie quand sa preuve existe, pas quand le code est écrit.

| Étape | Contenu | Preuve attendue |
| --- | --- | --- |
| 1 | Mémoire vide, bibliothèque à part, apprentissage tout seul, liens vivants, recherche en deux langues | **Fait.** 16 anciennes demandes : 15 en français (14 avant), 15 en anglais (2 avant). 10 demandes neuves : 7 et 7. Les anciennes étaient connues en écrivant la liste de mots ; les neuves disent le vrai niveau |
| 2 | Nouvelle page Atelier | Écrite, essayée en sombre, clair, téléphone et vide. 1,6 ms de calcul par image. **Ton avis décide** |
| 3 | Leçons : erreurs corrigées, remarques faites sur une vidéo, regroupement de ce qui se ressemble | Une remarque faite sur un film est respectée dans le suivant sans la redire |
| 4 | Fabrique : ce qui a servi deux fois devient un composant réglable, essayé avant d'être gardé | Un vrai composant né d'un projet, réutilisé dans un autre |
| 5 | Contexte préparé sous un budget de tokens | Le même film avec et sans mémoire : tokens, temps, et ton avis à l'aveugle |
| 6 | Moteur 3D : réparer l'anneau, vrai métal avec reflets de décor, sortie HDR | Banc d'essai, images côte à côte |
| 7 | `scene-3d` par défaut dès qu'il y a de la 3D | Une IA qui dessine sa 3D à la main doit dire pourquoi, avant |
| 8 | Refaire un plan de Mercure avec ton moteur, puis décider du film | Comparaison des deux images et des deux temps |

Étape 6, le 28 décembre : le moteur sait faire points, traits, voiles, halo, flou de mouvement et métal à reflets de lampes. Un produit vu de près a maintenant du métal et du verre, mais le film écrit à la main reste nettement plus beau : c'est l'avis de la personne, confirmé sur les images en pleine taille. J'avais d'abord écrit le contraire, à tort, d'après de petites vignettes. Le suivi est dans [plan-tokens-et-moteur.md](plan-tokens-et-moteur.md).

Le même jour, un duel de trois scènes contre Three.js a montré que le moteur était mal optimisé. Corrigé : particules 3,5 fois plus rapides, anneau sans couture, or qui reflète, arêtes fines. La vidéo finie sort maintenant plus vite que Three.js sur les trois scènes, avec un seul passage par mesure ; le dessin seul reste plus lent sur deux. Chiffres : [moteur-3d.md](moteur-3d.md). Les plans fil de fer et particules de NEXORA sont refaits et attendent ton avis ; bords, lumière et fond ne sont pas commencés.

Puis un vrai showreel de 10 secondes a été fait deux fois, avec le moteur et avec Three.js. Là, **Three.js gagne : 69 s contre 92 s.** Le flou de mouvement du moteur redessine tout jusqu'à dix fois. Le plan pour passer sous 35 s est écrit, pas commencé : [plan-moteur.md](plan-moteur.md).

Le plan de la prochaine version, où une scène s'écrit au lieu d'être choisie dans une liste, est dans [mde-langage.md](mde-langage.md). Il n'est pas commencé. L'entraînement 5, une vidéo d'une minute faite par le MCP, a servi à trouver ce qui manque.

Étape 8, le 28 décembre au soir : deux plans de Mercure refaits avec le moteur (projet « Mercure moteur », 14 s). Temps : 0,23 s par image contre 1,17 s pour les deux plans d'origine, qui sortent en HDR 10 bits avec un encodage plus lent ; la comparaison n'est donc pas à réglages égaux. Image : l'original reste nettement plus beau, d'après l'IA. **L'avis de la personne manque.** Il manque au moteur les couleurs de couche mince, les reflets des objets entre eux et sur le liquide, les formes qui fusionnent, les mots en volume sans fichier à côté (des lettres `.glb` marchent déjà, comme dans « Le point sur les i ») et le HDR. Un calque WebGL dans `film.json` couvre déjà le reste, sauf le HDR : c'est ainsi que le Mercure d'origine est fait. Le film d'origine est arrêté à 7 plans sur 9, à sa demande.

Avant l'étape 3, le benchmark demandé le 28 décembre passe d'abord : [benchmark/README.md](../../benchmark/README.md). Il apporte aussi la preuve de l'étape 5. Le logiciel ne change pas pendant qu'on le mesure.

### Ce que l'étape 1 ne sait pas encore faire

- La mémoire voit le code écrit à la main. Elle ne voit pas encore les images, les sons ni les réglages choisis dans `film.json`.
- Son résumé vient des commentaires du code. Sans commentaire, elle dit seulement pour quel film c'était.
- La recherche compare des mots, avec une petite liste français et anglais. Elle ne comprend pas une phrase.
- Au premier démarrage, les outils du logiciel copiés dans ton atelier sont déplacés dans `Atelier/.anciens`. Ce que toi ou l'IA avez modifié reste en place, et rien n'est supprimé. Essayé sur une copie : 35 déplacés, tes 4 fiches intactes. Le 36e, `monde-3d`, était une ancienne version qui cachait la nouvelle ; la règle est corrigée et testée, il partira aussi.

## 4. La règle à partir de maintenant

- Une demande qui n'est pas suivie est annoncée **avant**, avec la raison, et c'est la personne qui décide.
- Chaque fin de travail dit : fait, pas fait, fait autrement.
- Ce qui n'a pas été mesuré est écrit « pas mesuré ».
- Ce fichier est mis à jour à chaque étape.
