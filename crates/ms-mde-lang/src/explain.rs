//! `mde-lang explain <code>` : la règle derrière chaque erreur, avec un exemple faux et un juste.
//!
//! Comme `rustc --explain`. Servi aussi par Motion Studio avec chaque erreur, pour qu'une petite
//! IA corrige sans lire tout le guide.

use crate::anglais::Lang;

/// La règle, puis ce qu'il ne faut pas écrire, puis ce qu'il faut écrire.
pub struct Explanation {
    pub code: &'static str,
    pub rule: &'static str,
    pub wrong: &'static str,
    pub right: &'static str,
}

impl Explanation {
    pub fn rule_in(&self, lang: Lang) -> &'static str {
        match lang {
            Lang::Fr => self.rule,
            Lang::En => crate::anglais::rule(self.code).unwrap_or(self.rule),
        }
    }
}

const fn e(
    code: &'static str,
    rule: &'static str,
    wrong: &'static str,
    right: &'static str,
) -> Explanation {
    Explanation {
        code,
        rule,
        wrong,
        right,
    }
}

pub const ALL: &[Explanation] = &[
    e("accolade", "Chaque « { » se ferme par « } », et chaque « } » ferme un bloc ouvert.", "scene a \"A\" 2s {\n  layer ./t.tsx { de 1s\n}", "scene a \"A\" 2s {\n  layer ./t.tsx { de 1s }\n}"),
    e("crochet", "Chaque « [ » se ferme par « ] ».", "position [0, 1, 2", "position [0, 1, 2]"),
    e("texte-ouvert", "Un texte entre guillemets se ferme sur la même ligne ; un texte sur plusieurs lignes va entre accents graves ```.", "texte \"Bonjour", "texte \"Bonjour\""),
    e("commentaire-ouvert", "Un commentaire /* se ferme par */.", "/* note", "/* note */"),
    e("echappement", "Dans un texte entre guillemets, seuls \\\" \\\\ \\n \\t \\uXXXX sont permis.", "texte \"C:\\dossier\"", "texte `C:\\dossier`"),
    e("caractere", "Ce signe n'a pas de sens ici. Un texte qui le contient va entre guillemets.", "texte Bonjour ?", "texte \"Bonjour ?\""),
    e("nombre", "Un nombre s'écrit avec un point, et une unité collée : 0.5s, 20cm, 90deg.", "de 0,5s", "de 0.5s"),
    e("doublon", "Une clé apparaît une fois par bloc. Pour plusieurs valeurs, une liste.", "couleur #fff\ncouleur #000", "couleur #000"),
    e("cle-attendue", "Une ligne commence par une clé, puis sa valeur.", "{ 30 }", "{ fps 30 }"),
    e("valeur-manquante", "Une clé a sa valeur sur la même ligne.", "fps\n30", "fps 30"),
    e("valeur-attendue", "Une valeur est attendue ici : un mot, un nombre, un texte, [ … ] ou { … }.", "position ,", "position 0 1 2"),
    e("fin-attendue", "Une instruction par ligne, ou plusieurs séparées par des virgules dans un bloc.", "layer ./t.tsx { de 1s texte Bonjour }", "layer ./t.tsx { de 1s, texte Bonjour }"),
    e("json", "Un film s'écrit en .mdsl, jamais en JSON : la clé, un espace, sa valeur. Pas d'accolades autour du film, pas de guillemets autour des clés, pas de deux-points.", "{ \"title\": \"Mon film\", \"direction\": { \"fps\": 30 } }", "title \"Mon film\"\ndirection { fps 30 }"),
    e("mal-place", "Chaque mot du langage a sa place : scene au premier niveau, layer et cue dans une scene, object, swarm, light, waypoint dans un layer scene-3d ou scene-hdr, keyframe dans un object ou un swarm.", "scene a \"A\" 2s { object sphere { } }", "scene a \"A\" 2s { layer scene-3d { object sphere { } } }"),
    e("mot-du-langage", "Les mots du langage sont anglais ; les réglages restent ceux de film.json.", "objet sphere { matiere laque }", "object sphere { matiere laque }"),
    e("mots-sans-guillemets", "Plusieurs mots à la suite font une liste. Un texte avec des espaces va entre guillemets.", "texte Bonjour à tous", "texte \"Bonjour à tous\""),
    e("nom-inconnu", "Une valeur nommée est déclarée avec let avant d'être lue avec $. Dans une boucle, la variable se lit aussi avec $.", "couleur $accent", "let accent = #ff4d12\ncouleur $accent"),
    e("nom-reserve", "$assets, $data et $voice sont lus par le moteur : on ne les déclare pas.", "let assets = 1", "asset rue image ./medias/rue.jpg"),
    e("calcul", "Les parenthèses sont calculées avant le rendu, avec des $noms et des nombres. Une formule avec t, qui change à chaque image, reste un texte.", "tourne (sin(t * 3))", "tourne \"sin(t * 3.) * 40.\""),
    e("unite", "Une unité doit aller avec le réglage : des secondes pour un moment, des mètres pour une distance, des degrés pour un angle.", "durationSec 4m", "durationSec 4s"),
    e("pas-un-tableau", "Cette clé est déjà une valeur simple : on ne peut pas y ajouter d'élément.", "cues 1\ncue 1s pop", "cue 1s pop"),
    e("en-tete", "Les mots du langage prennent peu de valeurs avant leur bloc : scene id \"titre\" durée, object forme, keyframe moment, cue moment son.", "keyframe { position 0 0 0 }", "keyframe 0s { position 0 0 0 }"),
    e("modele-inconnu", "On inclut un template déclaré avant, par son nom.", "include titr { texte A }", "template titre(texte: text) { … }\ninclude titre { texte A }"),
    e("parametre-inconnu", "Un include ne donne que les paramètres déclarés par le template.", "include titre { txte A }", "include titre { texte A }"),
    e("parametre-manquant", "Un paramètre sans valeur par défaut doit être donné.", "include titre { }", "include titre { texte A }"),
    e("recursion", "Un template ne s'inclut pas lui-même.", "template a() { include a }", "template a() { layer ./t.tsx { } }"),
    e("type", "Un paramètre typé reçoit une valeur de son type : text, number (et son intervalle), time, length, angle, color, bool, list, block, path, any, ou un choix a|b.", "include titre { taille 900 }   // taille: number 40..200", "include titre { taille 120 }"),
    e("prop-inconnue", "Un composant décrit par extern ne reçoit que les props qu'il déclare. Une prop nouvelle s'ajoute d'abord à son extern.", "layer ./titre.tsx { txte Bonjour }", "layer ./titre.tsx { texte Bonjour }"),
    e("prop-manquante", "Une prop d'extern sans valeur par défaut doit être donnée à chaque layer du composant.", "layer ./titre.tsx { de 1s }", "layer ./titre.tsx { de 1s, texte Bonjour }"),
    e("extern", "extern décrit ce qu'un composant accepte : extern ./titre.tsx { texte: text, couleur: color = #fff }. Une ligne par prop : nom, deux-points, type, puis = défaut si elle est facultative.", "extern ./titre.tsx { texte }", "extern ./titre.tsx { texte: text }"),
    e("inutilise", "Un let, un template, un extern ou un asset jamais lu est signalé : souvent une faute de nom. Un nom qui commence par _ n'est pas signalé.", "let acent = #fff\ncouleur $accent", "let accent = #fff\ncouleur $accent"),
    e("match", "match choisit un cas selon une valeur : match $style { neon { … } papier { … } _ { … } }, ou dans une valeur : couleur match $style { neon #0ff, _ #fff }.", "match $style neon { … }", "match $style { neon { … } _ { … } }"),
    e("match-sans-cas", "Chaque valeur possible a son cas. Le cas _ prend toutes les autres.", "match $style { neon { … } }   // style = papier", "match $style { neon { … } _ { … } }"),
    e("spread", "..$nom reprend les réglages d'un bloc nommé ; les clés écrites dans le bloc l'emportent.", "vue { $camera, position 0 2 8 }", "vue { ..$camera, position 0 2 8 }"),
    e("promesse", "Une promesse : promise \"phrase\" { … } avec format, fps, captions, max-duration, min-duration, min-scenes, max-scenes, uses, never-uses, et in-scene id|first|last.", "promise { max-duration 60s }", "promise \"Moins d'une minute\" { max-duration 60s }"),
    e("promesse-ici", "Les promesses vont dans film.promises.mdsl, à côté du film. Elles appartiennent à la personne.", "promise \"Vertical\" { format 9:16 }   // dans film.mdsl", "// film.promises.mdsl\npromise \"Vertical\" { format 9:16 }"),
    e("promesse-non-tenue", "Le film ne tient pas une promesse de la personne. Corrigez le film, jamais la promesse : une promesse change seulement avec la personne.", "max-duration 60s, et un film de 72 s", "Raccourcir des scènes jusqu'à 60 s"),
    e("let", "let nom = valeur, une fois par nom dans un bloc.", "let accent #fff", "let accent = #fff"),
    e("template", "template nom(param: type = défaut) { … }.", "template titre { … }", "template titre(texte: text) { … }"),
    e("include", "include nom { param valeur }.", "include { texte A }", "include titre { texte A }"),
    e("for", "for i in 0..12 { … } (0 à 11), ou for x in [a, b] { … }. La variable se lit $i.", "for i 0..3 { … }", "for i in 0..3 { … }"),
    e("if", "if $condition { … } else { … }.", "if $x layer ./t.tsx { }", "if $x { layer ./t.tsx { } }"),
    e("else", "else suit directement le bloc d'un if.", "else { … }", "if $x { … } else { … }"),
    e("scene", "scene id \"titre\" durée { … }.", "scene \"Ouverture\" { }", "scene ouverture \"Ouverture\" 4s { }"),
    e("layer", "layer composant { … } : un composant du catalogue, ou un fichier ./x.tsx.", "layer { texte A }", "layer ./titre.tsx { texte A }"),
    e("asset", "asset nom type ./chemin, avec un type image, video, audio ou modele.", "asset ./rue.jpg", "asset rue image ./medias/rue.jpg"),
    e("data", "data nom ./chemin.json, ou data nom { … }.", "data ./ventes.json", "data ventes ./donnees/ventes.json"),
    e("default", "default scene { … } ou default layer composant { … }.", "default { narrationMode silent }", "default scene { narrationMode silent }"),
    e("import", "import ./fichier.mdsl : un fichier du dossier du film, pour ses let, template et extern.", "import commun", "import ./commun.mdsl"),
    e("imports", "imports est un bloc qui reçoit les asset et les data ; il ne se donne pas autrement.", "imports 3", "asset rue image ./medias/rue.jpg"),
    e("mde", "mde 5 en tête du film : la version du format.", "mde v5", "mde 5"),
    // Les règles d'Artistique : ce que le rendu refuse ou signale (artistique/validate.rs, validate.ts).
    e("DUPLICATE_SCENE_ID", "Chaque scène a un id à elle.", "scene a \"Un\" 4s { }\nscene a \"Deux\" 4s { }", "scene a \"Un\" 4s { }\nscene b \"Deux\" 4s { }"),
    e("DUPLICATE_SCENE_TITLE", "Chaque scène a son propre titre, même sans tenir compte des majuscules et des espaces.", "scene a \"Le marché\" 4s { }\nscene b \"le MARCHÉ\" 4s { }", "scene a \"Le marché\" 4s { }\nscene b \"Le marché en 2025\" 4s { }"),
    e("EMPTY_VOICEOVER", "Une scène parlée a une voix. Sans voix, elle se déclare silent ou clip-audio.", "scene a \"A\" 4s { voiceover \"\" }", "scene a \"A\" 4s { narrationMode silent }"),
    e("DUPLICATE_VOICEOVER", "Deux scènes ne disent pas la même phrase.", "voiceover \"Le marché a doublé.\"   // dans deux scènes", "voiceover \"Le marché a doublé en un an.\"\nvoiceover \"Les prix ont suivi.\""),
    e("NARRATION_STAGE_DIRECTION", "La voix ne dit que ce qui s'entend. Une indication de plan va dans visualDirection.", "voiceover \"Zoom sur la carte du pays\"", "visualDirection \"Zoom sur la carte du pays\"\nvoiceover \"Voici le pays.\""),
    e("SIGN_CONTRADICTION", "Une valeur positive ne porte pas une note négative : le graphique montrerait le mauvais sens.", "{ label \"2024\", value 12, note \"-12 %\" }", "{ label \"2024\", value -12, note \"-12 %\" }"),
    e("CUES_WITHOUT_TARGET", "Avec strictSync, chaque cue vise un élément (target, targetKey), un geste (trigger, attitude) ou une apparition (reveal).", "cue 2s { action focus }", "cue 2s { target \"bars[0]\" }"),
    e("DEAD_RHYTHM_GAP", "Avec strictSync, une scène de plus de 9,5 s ne reste pas plus de 7,5 s sans cue.", "scene a \"A\" 12s { cue 1s { target x } }", "scene a \"A\" 12s { cue 1s { target x }, cue 6s { target y } }"),
    e("STATIC_CHARACTER_POSE", "Avec strictSync, un personnage de plus de 8,5 s change de pose : plusieurs répliques, ou des cues trigger ou attitude.", "layout character-stage   // 9 s, une réplique", "cue 4s { attitude rire }"),
    e("SCENE_WITHOUT_DURATION", "Une scène dure plus de 0 s, sinon on ne la voit pas.", "scene a \"A\" 0s { }", "scene a \"A\" 4s { }"),
    e("CLIP_AUDIO_SOURCE_MISSING", "Une scène clip-audio dit d'où vient le son : clipAudio src ou mediaRef, ou un fond vidéo.", "narrationMode clip-audio", "narrationMode clip-audio\nclipAudio { mediaRef assets.interview }"),
    e("META_PROMPT_LEAK", "Les consignes de l'IA (TODO, placeholder, « MDE v5 », « rythme éditorial »…) ne vont pas à l'écran ni dans la voix.", "title \"TODO titre\"", "title \"Le prix de l'eau\""),
    e("OFF_TOKEN_COLOR", "Dans un film light-editorial, les bleus électriques sont refusés, sauf s'ils sont dans direction.palette.", "background { type solid, color #2563EB }", "background { type solid, color #E85D22 }"),
    e("LONG_SCENE_MISSING_CUES", "Une scène de plus de 6 s évolue : au moins 2 cues (sauf chapter-card, cinema-title, quote-cinema, punchline, browser-tour).", "scene a \"A\" 8s { }", "scene a \"A\" 8s { cue 0.3s { action reveal }, cue 3s { action focus } }"),
    e("TEXT_DENSITY_HIGH", "Plus de 4,5 mots par seconde se lit mal : raccourcir la phrase ou allonger la scène.", "scene a \"A\" 2s { voiceover \"Une phrase de quinze mots…\" }", "scene a \"A\" 5s { voiceover \"Une phrase de quinze mots…\" }"),
    e("HALLUCINATED_FIELD", "flowDiagram.target n'a pas de subtitle : le rendu lit sublabel ou codeLines.", "target { label Sortie, subtitle x }", "target { label Sortie, sublabel x }"),
    e("UNKNOWN_METAPHOR_KIND", "metaphor-diagram connaît closed-circuit, balance-scale, age-pyramid, pressure-gauge et horizon-timeline.", "archetypeData { kind seesaw }", "archetypeData { kind balance-scale }"),
    e("MISSING_LAYOUT_PAYLOAD", "Chaque layout a son contenu : flow-diagram ses sources, code ses lines, before-after son avant et son après…", "layout code\ncode { lines [] }", "layout code\ncode { lines [\"export const ok = true;\"] }"),
    e("ORPHAN_IMPORT", "Un asset ou une data déclarée est lue par une scène, sinon on la retire.", "asset carte image ./carte.png   // jamais lue", "mediaRef assets.carte"),
    e("HARDCODED_HEX_IN_STORYBOARD", "Avec un fichier de jetons (tokensRef), les couleurs se nomment par leur rôle, pas en #hex.", "color #E85D22", "tone accent"),
    e("VOICE_SOURCE_CONFLICT", "Avec strictSync, une piste audio et des personnages demandent direction.voiceSource, pour ne pas doubler la voix.", "direction { strictSync true, audioTrack ./voix.mp3 }", "direction { strictSync true, audioTrack ./voix.mp3, voiceSource audioTrack }"),
    e("MOOD_MONOTONY", "Avec strictSync, un film de 10 scènes ou plus change d'ambiance au moins une fois.", "mood light-editorial   // partout", "mood dark-editorial   // pour les risques"),
    e("TRANSITION_MONOTONY", "Avec strictSync, pas plus de 75 % des scènes avec la même transition.", "transition { type fade }   // partout", "transition { type cut }   // pour les chiffres"),
    e("VISUAL_MONOTONY", "À partir de 6 scènes, varier l'ambiance ou le fond : tout pareil lasse.", "background #111111   // partout", "background { type photo, mediaRef assets.rue }"),
    e("NON_SPOKEN_SHORT", "Une scène sans voix de moins de 1,5 s se lit mal, sauf dans un montage rapide voulu.", "scene a \"A\" 1s { narrationMode silent }", "scene a \"A\" 1.5s { narrationMode silent }"),
];

/// L'explication d'un code, s'il existe.
pub fn explain(code: &str) -> Option<&'static Explanation> {
    ALL.iter().find(|x| x.code == code)
}

/// En une ligne, pour une réponse courte : « règle Juste : … ».
pub fn one_line(code: &str, lang: Lang) -> Option<String> {
    explain(code).map(|x| {
        let right = x.right.replace('\n', " ; ");
        format!("{} {} {right}", x.rule_in(lang), lang.say("Juste :"))
    })
}

#[cfg(test)]
mod tests {
    #[test]
    fn every_code_once() {
        let mut seen = std::collections::HashSet::new();
        for x in super::ALL {
            assert!(seen.insert(x.code), "{} deux fois", x.code);
        }
    }
}
