/** Every word of the portal. One file per language, same keys. */
export const fr = {
  app: 'Motion Studio',
  nav: { home: 'Accueil', films: 'Films', renders: 'Rendus', connection: 'Connexion IA', voice: 'Voix', atelier: 'Atelier', library: 'Bibliothèque', settings: 'Réglages', open: 'Ouvrir le menu', close: 'Fermer le menu', fold: 'Réduire le menu', unfold: 'Déplier le menu', dark: 'Passer au thème sombre', light: 'Passer au thème clair', skip: 'Aller au contenu' },
  machine: { cpu: 'Processeur', ram: 'Mémoire', online: 'Programme en marche', offline: 'Programme arrêté', waiting: 'Connexion…' },
  offline: 'Le programme ne répond plus. Relance Motion Studio : cette page reprendra toute seule.',
  home: {
    title: 'Accueil', latest: 'Derniers films', all: 'Tous les films', now: 'En ce moment', failed: 'À reprendre', idle: 'Aucun rendu en cours.', idleHelp: 'Ouvre un film et choisis « Rendre », ou demande-le à ton IA.',
    paused: 'La file est en pause.', waiting: (n: number) => (n === 1 ? '1 rendu attend son tour' : `${n} rendus attendent leur tour`), watch: 'Regarder', openFilm: 'Ouvrir le projet',
  },
  films: {
    title: 'Films', create: 'Nouveau projet', search: 'Chercher un film', none: 'Aucun projet ici pour le moment', noneHelp: 'Un projet est un dossier : son idée, ses médias, sa voix et ses vidéos finies. Crée le premier, ou demande un film à ton IA.',
    noMatch: (q: string) => `Aucun film ne correspond à « ${q} ».`, showAll: 'Tout afficher', count: (n: number) => (n === 1 ? '1 projet' : `${n} projets`), in: 'dans', noVideo: 'Pas encore de vidéo', toWrite: 'À écrire', videos: (n: number) => (n === 1 ? '1 vidéo' : `${n} vidéos`), scenes: (n: number) => (n === 1 ? '1 scène' : `${n} scènes`),
  },
  create: { title: 'Nouveau projet', name: 'Titre', namePlaceholder: 'Pourquoi le pain lève', idea: 'Ton idée', ideaPlaceholder: 'Un film calme de deux minutes, avec ma voix.', ideaHelp: 'Écrite dans le dossier : ton IA la lira avant de commencer.', go: 'Créer le dossier', cancel: 'Annuler', where: 'Le dossier sera créé dans' },
  film: {
    back: 'Tous les films', render: 'Rendre', profile: 'Qualité', openFolder: 'Ouvrir le dossier', copyPath: 'Copier le chemin', copied: 'Copié', versions: 'Vidéos finies', scenes: 'Scènes', files: 'Dossier du projet', renders: 'Rendus de ce film',
    noProject: 'Il ne reste que la vidéo : le fichier du film manque, il ne peut pas être rendu à nouveau.', notWritten: 'Le film n’est pas encore écrit. Donne ce chemin à ton IA et demande-lui de commencer.', noVideo: 'Aucune vidéo pour le moment.', filesCut: 'Le dossier contient d’autres fichiers.', from: (t: string) => `Aller à ${t}`,
    engine: { page: 'Film en scènes web', voix: 'Film mené par la voix' },
  },
  profiles: { draft: 'Brouillon', preview: 'Aperçu', production: 'Finale' } as Record<string, string>,
  renders: {
    title: 'Rendus', pause: 'Mettre en pause', resume: 'Reprendre', none: 'Aucun rendu pour le moment', noneHelp: 'Ouvre un film et choisis « Rendre ». La suite s’affichera ici, étape par étape.', chooseFilm: 'Choisir un film', cancel: 'Arrêter', again: 'Relancer', trace: 'Déroulé', result: 'Voir le film', output: 'Vidéo', took: 'Durée du rendu', error: 'Ce que dit le moteur', back: 'Tous les rendus', pausedHelp: 'En pause : le rendu en cours se termine, les suivants attendent.', waitingHelp: 'Attend son tour',
    status: { queued: 'En attente', running: 'En cours', done: 'Terminé', failed: 'Échoué', cancelled: 'Arrêté' },
    steps: { attente: 'Ajouté à la file', navigateur: 'Téléchargement du navigateur (130 Mo, une seule fois)', preparation: 'Lecture du film', images: 'Dessin des images', montage: 'Montage et son', termine: 'Vidéo prête', echec: 'Le rendu a échoué', annule: 'Rendu arrêté' } as Record<string, string>,
  },
  connection: {
    title: 'Connexion IA', intro: 'Relie Claude Code à Motion Studio. Il pourra créer un projet, écrire le film et lancer le rendu, et tu verras tout ici.',
    one: 'Dans un terminal, colle cette commande.', two: 'Ouvre Claude Code et demande une vidéo.', example: 'Fais-moi une vidéo de deux minutes sur le pain au levain.', copy: 'Copier', other: 'Un autre outil que Claude Code', otherHelp: 'Ajoute ce bloc à sa configuration MCP.', keep: 'Motion Studio doit rester ouvert pendant que l’IA travaille.',
  },
  voice: {
    title: 'Voix', online: 'En ligne', onlineHelp: 'Voix naturelles de Microsoft Edge. Ton texte est envoyé sur Internet.', local: 'Sur ce PC', localHelp: 'Voix de Windows. Rien ne sort de ton ordinateur.', lang: 'Langue', voice: 'Voix', rate: 'Rythme', text: 'Texte à lire', textPlaceholder: 'Écris ici la phrase à écouter.', go: 'Écouter cette voix', going: 'Création de la voix…', none: 'Aucune voix de ce type sur cet ordinateur.', takes: 'Essais', download: 'Télécharger',
    rates: { '-10%': 'Posé', '+0%': 'Naturel', '+6%': 'Dynamique', '+14%': 'Rapide' }, langs: { fr: 'Français', en: 'Anglais', es: 'Espagnol', de: 'Allemand', ar: 'Arabe', ja: 'Japonais', zh: 'Chinois' },
  },
  library: { title: 'Bibliothèque', intro: 'Les mises en page prêtes à l’emploi. Copie un exemple et donne-le à ton IA.', all: 'Toutes', when: 'Quand l’utiliser', avoid: 'Quand l’éviter', fields: 'Ce qu’il faut fournir', length: 'Durée conseillée', sample: 'Exemple', search: 'Chercher une mise en page', none: 'Aucune mise en page ne correspond.' },
  atelier: {
    title: 'Atelier', intro: 'Ce que chaque film laisse au suivant.', network: 'Réseau de l’atelier', search: 'Chercher une idée', filter: 'Filtrer par type', open: 'Ouvrir le dossier', openItem: 'Ouvrir', asList: 'Liste', asNetwork: 'Réseau', close: 'Fermer la fiche',
    none: 'L’atelier attend son premier film', noneHelp: 'Quand ton IA crée un composant, trouve un bon son ou apprend une leçon, elle le garde ici. Le film suivant part avec.',
    found: 'Ce que ton IA trouverait', foundHelp: 'Classé par pertinence, puis par vivacité.', nothing: 'Rien pour ces mots. Ton IA créera du neuf.', advice: 'À décider', adviceHelp: 'L’atelier ne supprime rien tout seul.',
    links: 'Relié à', note: 'Mode d’emploi', settings: 'Réglages', needed: 'à donner', byDefault: 'par défaut', files: 'Fichiers', licence: 'Licence', history: 'Son histoire', archive: 'Archiver', restore: 'Remettre en service',
    life: (n: number) => (n > 0.7 ? 'Très vivant' : n > 0.4 ? 'Vivant' : n > 0.1 ? 'S’efface' : 'Endormi'), uses: (n: number) => (n === 0 ? 'Jamais utilisé' : n === 1 ? 'Utilisé une fois' : `Utilisé ${n} fois`), version: (n: number) => `version ${n}`,
    kind: { composant: 'Composant', script: 'Script', skill: 'Savoir-faire', son: 'Son', image: 'Image', style: 'Style', lecon: 'Leçon', modele: 'Modèle' },
    kinds: { composant: 'Composants', script: 'Scripts', skill: 'Savoir-faire', son: 'Sons', image: 'Images', style: 'Styles', lecon: 'Leçons', modele: 'Modèles' },
    state: { essai: 'À l’essai', valide: 'A fait ses preuves', archive: 'Archivé' },
    act: { cree: 'Créé', version: 'Amélioré', utilise: 'Utilisé', bien: 'Bon résultat', mal: 'Résultat décevant', archive: 'Archivé', retour: 'Remis en service' } as Record<string, string>,
    problem: { lien_casse: 'Lien vers une fiche absente', decevant: 'Souvent décevant', jamais_servi: 'N’a jamais servi', proches: 'Deux fiches se ressemblent', doublon: 'Fichiers identiques' } as Record<string, string>,
  },
  settings: {
    title: 'Réglages', workspace: 'Espace de travail', workspaceHelp: 'Le dossier où naissent tes projets. Un projet, un dossier. Changer d’espace ne déplace pas les projets existants.', path: 'Chemin complet du dossier', save: 'Utiliser ce dossier', saved: 'Enregistré', others: 'Aussi affichés',
    queue: 'Rendus en même temps', auto: (n: number) => `Automatique (${n})`, queueHelp: 'Automatique suit la puissance de ton PC. Plus de rendus demande plus de mémoire.', tools: 'Outils', toolsHelp: 'Ce dont le programme a besoin pour dessiner et monter les films.', missing: 'Introuvable', fetch: 'Télécharger (130 Mo)', fetching: 'Téléchargement…', data: 'Fichiers temporaires et base', dataHelp: 'Rangés à part, jamais dans tes projets.', version: 'Version',
    toolNames: { node: 'Moteur (Node)', ffmpeg: 'Montage (FFmpeg)', navigateur: 'Dessin (navigateur)' } as Record<string, string>,
  },
  notFound: { title: 'Cette page n’existe pas', back: 'Retour à l’accueil' },
  retry: 'Réessayer',
  errors: {
    OFFLINE: 'Le programme ne répond pas. Lance Motion Studio, puis réessaie.', TIMEOUT: 'Le programme met trop de temps à répondre. Réessaie dans un instant.', NOT_FOUND: 'Introuvable. Il a peut-être été déplacé ou supprimé.', FORBIDDEN_PATH: 'Ce chemin n’est pas permis.', INTERNAL_ERROR: 'Le programme a rencontré une erreur.', UNKNOWN: 'Quelque chose a échoué.', VALIDATION_ERROR: 'Cette demande n’est pas valable.',
  } as Record<string, string>,
};
export const t = fr;
