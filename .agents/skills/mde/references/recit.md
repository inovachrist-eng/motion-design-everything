# Récit et rythme

## Trouver l'histoire

Un sujet n'est pas une histoire. « Le café » est un sujet ; « une cerise que tout le monde jette devient ce que tout le monde attend le matin » est une histoire. Il faut quelqu'un ou quelque chose, qui veut ou subit, un obstacle, et un changement.

1. **Chercher le vrai.** Lire la source première : le récit du créateur, le mode d'emploi, l'archive. Le détail qui surprend y est presque toujours, et il est meilleur que ce qu'on inventerait.
2. **Écrire l'histoire en une phrase**, avec un « mais » ou un « pourtant ». Sans ce mot, il n'y a pas de tension.
3. **Ouvrir sur une question ou une contradiction**, pas sur une définition. La réponse arrive tard.
4. **Donner une raison à chaque scène :** elle répond à la précédente et en appelle une autre (« donc », « mais »). Si le lien est « et puis », couper ou déplacer.
5. **Finir sur un retournement ou un écho du début**, pas sur un résumé.

Un film sans voix raconte aussi : par l'ordre des images, un objet qui change, trois ou quatre mots à l'écran.

## La voix

1. Le texte écrit, s'il existe, fait foi pour l'orthographe ; l'audio fait foi pour le temps.
2. Lancer `align-narration.py` avec `--text`. Il liste dans `differsFromScript` ce qui ne correspond pas : réécouter ces passages, puis corriger avec `--corrections`. Ne rien deviner.
3. Voix de synthèse : `node scripts/tts-local.mjs --text … --out …`. Écrire comme on parle, 4,5 mots par seconde au plus, sans indication de mise en scène. Convertir en WAV 48 kHz avant l'alignement.
4. Dans un film à voix, `say` recopie la voix mot pour mot, dans l'ordre, sans trou.

## Découper

- **Lire tout** avant d'écrire une scène. Trouver les retournements : ce sont les actes.
- Une séquence = une question. Une scène = une idée, écrite dans `idea`. Un temps (`beat`) = 1,5 à 8 s.
- Un documentaire long tient en 5 ou 6 actes ; un film de moins de 30 s n'en a qu'un.
- **Première image :** le sujet se comprend en 2 s. Le titre, s'il y en a un, arrive grand et tôt.
- **Dernière image :** elle conclut et reste au moins 2 s. Un générique seulement s'il doit créditer.

## La fiche d'une scène

Une ligne par scène, avant de fabriquer. Si une case reste vide, la scène n'est pas prête :

`ce qu'on comprend (une seule chose) · l'image · ce qui change · ce qui mène à la suivante · durée`

La durée laisse le temps de lire **et** de regarder. Relire la colonne « ce qu'on comprend » de haut en bas : c'est le film. Marquer un seul moment fort, et ce qui le précède de calme.

## Du sens à l'image

| `function` | Le spectateur doit… | Premier choix |
| --- | --- | --- |
| `figure` | retenir un chiffre | Le nombre seul, très grand, avec son unité lisible |
| `comparison` | voir un écart | Barres à la même échelle |
| `trend` | suivre une évolution | Courbe, avec le point important annoté |
| `context` | se situer | Vraie photo ou vidéo |
| `testimony` | entendre quelqu'un | Citation et source |
| `mechanism` | comprendre un enchaînement | Schéma construit étape par étape |
| `question` | se demander | Texte court, image calme |
| `statement` | retenir une idée | Une phrase, une image tenue |
| `rupture` | être surpris | Changement net d'échelle ou de lumière |

## Rythme

- L'objet apparaît **quand son mot est prononcé**, jamais plus de 0,2 s après.
- Alterner dense et calme : pas plus de trois scènes denses de suite, un temps calme par minute.
- Pas trois fois de suite la même composition ni la même transition.
- Temps de lecture sans voix : 0,5 s + 0,3 s par mot.
- Ne pas remplir un silence : laisser l'image vivre.
- Ne pas écrire à l'écran la phrase entendue : écrire le mot, le chiffre ou le nom à retenir. Sous-titres seulement s'ils sont demandés, dans un `.srt` à côté.
