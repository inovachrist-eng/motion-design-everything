//! The messages of the language in English.
//!
//! Each message is written once in French, where the fault is found. Here, one line per message:
//! the French text with its holes, then the English one. `{0}` keeps what fills the hole as it is;
//! `{0!}` says that the hole holds words of ours, to be said in English too.
//! The test below reads the sources: a message without its line here does not pass.

/// The language in which a message is said.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Lang {
    #[default]
    Fr,
    En,
}

impl Lang {
    /// `en`, `en_US`, `en-GB` are English; the rest is French, the language of the sources.
    pub fn from_code(code: &str) -> Lang {
        if code.to_lowercase().starts_with("en") {
            Lang::En
        } else {
            Lang::Fr
        }
    }

    pub fn say(self, french: &str) -> String {
        match self {
            Lang::Fr => french.to_string(),
            Lang::En => english(french).unwrap_or_else(|| french.to_string()),
        }
    }
}

#[rustfmt::skip]
const PAIRS: &[(&str, &str)] = &[
    // Kinds of values
    ("une durée (s, ms, min)", "a duration (s, ms, min)"),
    ("une longueur (m, cm, mm)", "a length (m, cm, mm)"),
    ("un angle (deg, rad)", "an angle (deg, rad)"),
    ("un niveau en décibels (dB)", "a level in decibels (dB)"),
    ("{0} entre {1} et {2}", "{0!} between {1} and {2}"),
    ("un texte", "a text"),
    ("un nombre", "a number"),
    ("une durée", "a duration"),
    ("une longueur", "a length"),
    ("un angle", "an angle"),
    ("une couleur (#rrggbb ou un nom)", "a color (#rrggbb or a name)"),
    ("true ou false", "true or false"),
    ("une liste [ … ]", "a list [ … ]"),
    ("un bloc { … }", "a block { … }"),
    ("un chemin ./fichier", "a path ./file"),
    ("une valeur", "a value"),
    ("l'un de : {0}", "one of: {0}"),
    ("{0} — l'un de : {1}", "{0!} — one of: {1}"),
    ("« {0} » attend un nom de genre", "\"{0}\" expects a genre name"),
    ("{0} attendu, reçu {1}", "expected {0!}, got {1!}"),
    ("« {0}… »", "\"{0}…\""),
    ("« {0} »", "\"{0}\""),
    ("une liste de {0}", "a list of {0}"),
    ("un bloc", "a block"),
    ("un type est attendu après « : » ({0})", "a type is expected after \":\" ({0})"),
    ("« {0} » : un type tient en un ou deux mots", "\"{0}\": a type is one or two words"),
    ("« {0} » ne prend pas d'intervalle", "\"{0}\" takes no range"),
    ("« {0} » : au moins deux choix, séparés par |", "\"{0}\": at least two choices, separated by |"),
    ("« {0} » n'est pas un type ; les types : {1}, ou des choix a|b|c", "\"{0}\" is not a type; the types: {1}, or choices a|b|c"),
    ("« {0} » : un intervalle s'écrit min..max, par exemple 40..200", "\"{0}\": a range is written min..max, for example 40..200"),
    ("« {0} » n'est pas un nombre", "\"{0}\" is not a number"),
    ("« {0} » : la première borne dépasse la seconde", "\"{0}\": the first bound is above the second"),
    // Blocks and lines
    ("du texte suit l'accolade qui ferme le film", "there is text after the brace that closes the film"),
    ("un film .mdsl ne s'écrit pas en JSON", "a .mdsl film is not written in JSON"),
    ("écrivez « {0} valeur », sans deux-points ni guillemets autour de la clé", "write \"{0} value\", without a colon or quotes around the key"),
    ("enlevez cette accolade et celle de la fin, puis écrivez un réglage par ligne : fps 30", "remove this brace and the one at the end, then write one setting per line: fps 30"),
    ("accolade fermante « } » en trop", "one closing brace \"}\" too many"),
    ("supprimez-la, ou ouvrez le bloc qu'elle ferme", "remove it, or open the block it closes"),
    ("ce bloc n'est jamais fermé", "this block is never closed"),
    ("ajoutez « } » à la fin du bloc", "add \"}\" at the end of the block"),
    ("ajoutez « } »", "add \"}\""),
    ("fin de ligne attendue ici", "end of line expected here"),
    ("une instruction par ligne, ou séparées par « ; »", "one statement per line, or separated by \";\""),
    ("« { »", "\"{\""),
    ("« [ »", "\"[\""),
    ("ce signe", "this sign"),
    ("une clé est attendue, pas {0}", "a key is expected, not {0!}"),
    ("écrivez « nom valeur », par exemple « fps 30 »", "write \"name value\", for example \"fps 30\""),
    ("« {0} » n'a pas de valeur", "\"{0}\" has no value"),
    ("écrivez « {0} valeur » sur la même ligne", "write \"{0} value\" on the same line"),
    ("« {0} » reçoit une liste de {1} mots, pas un texte", "\"{0}\" receives a list of {1} words, not a text"),
    ("pour un texte : {0} ; pour une liste voulue : {1}", "for a text: {0}; for a list, if wanted: {1}"),
    ("« {0} » est déjà donné dans ce bloc", "\"{0}\" is already given in this block"),
    ("gardez une seule ligne, ou utilisez un tableau [ … ]", "keep a single line, or use a list [ … ]"),
    ("« {0} » est déjà donné et n'est pas une liste", "\"{0}\" is already given and is not a list"),
    ("« {0} » attend {1}, pas {2}", "\"{0}\" expects {1!}, not {2!}"),
    ("ce tableau n'est jamais fermé", "this list is never closed"),
    ("ajoutez « ] »", "add \"]\""),
    ("parenthèse jamais fermée", "parenthesis never closed"),
    ("une valeur est attendue ici", "a value is expected here"),
    ("un nombre, un mot, un \"texte\", une liste [ … ] ou un bloc { … }", "a number, a word, a \"text\", a list [ … ] or a block { … }"),
    // Keywords
    ("les promesses s'écrivent dans film.promises.mdsl, pas dans le film", "promises are written in film.promises.mdsl, not in the film"),
    ("elles appartiennent à la personne : proposez-lui la promesse en mots", "they belong to the person: propose the promise to them in words"),
    ("« else » suit directement le bloc d'un « if »", "\"else\" comes right after the block of an \"if\""),
    ("« mde » attend le numéro du format, par exemple « mde 5 »", "\"mde\" expects the number of the format, for example \"mde 5\""),
    ("au premier niveau du film", "at the top level of the film"),
    ("dans une scene", "in a scene"),
    ("dans un layer scene-3d ou scene-hdr", "in a layer scene-3d or scene-hdr"),
    ("dans un object ou un swarm", "in an object or a swarm"),
    ("« {0} » n'est pas un mot du langage : ce bloc devient une simple clé", "\"{0}\" is not a word of the language: this block becomes a plain key"),
    ("les mots du langage sont anglais : écrivez « {0} »", "the words of the language are English: write \"{0}\""),
    ("« {0} » s'écrit {1}", "\"{0}\" is written {1!}"),
    ("pour une clé nommée {0}, écrivez {1} entre guillemets", "for a key named {0}, write {1} in quotes"),
    ("« let » attend un nom : let accent = #ff4d12", "\"let\" expects a name: let accent = #ff4d12"),
    ("« = » attendu : let {0} = …", "\"=\" expected: let {0} = …"),
    ("{0} est réservé par film.json", "{0} is reserved by film.json"),
    ("choisissez un autre nom", "choose another name"),
    ("{0} est déjà défini ici", "{0} is already defined here"),
    ("une valeur nommée ne change pas : donnez-lui un autre nom", "a named value does not change: give it another name"),
    ("« {0} » : {1}", "\"{0}\": {1!}"),
    ("par exemple : {0}, ou {1}", "for example: {0}, or {1}"),
    ("défaut de « {0} » : {1}", "default of \"{0}\": {1!}"),
    ("« template » attend un nom : template title(text: text) { … }", "\"template\" expects a name: template title(text: text) { … }"),
    ("paramètres attendus : template title(text: text, color: color = #fff)", "parameters expected: template title(text: text, color: color = #fff)"),
    ("un nom, puis « : type », puis « = défaut » s'il est facultatif", "a name, then \": type\", then \"= default\" when it is optional"),
    ("le corps du modèle « {0} » s'écrit entre { }", "the body of the template \"{0}\" is written between { }"),
    ("le modèle « {0} » existe déjà", "the template \"{0}\" already exists"),
    ("« extern » attend un composant : extern ./title.tsx { text: text }", "\"extern\" expects a component: extern ./title.tsx { text: text }"),
    ("les props de « {0} » s'écrivent entre { }", "the props of \"{0}\" are written between { }"),
    ("« {0} » n'a pas de type", "\"{0}\" has no type"),
    ("« {0} » est déjà décrite", "\"{0}\" is already described"),
    ("une prop s'écrit : nom: type, ou nom: type = défaut", "a prop is written: name: type, or name: type = default"),
    ("« {0} » est déjà décrit par un extern", "\"{0}\" is already described by an extern"),
    ("« include » attend le nom d'un template", "\"include\" expects the name of a template"),
    ("déclarez-le avant avec « template nom(…) { … } »", "declare it before with \"template name(…) { … }\""),
    ("aucun modèle « {0} »", "no template \"{0}\""),
    ("paramètres de « {0} » : {1}", "parameters of \"{0}\": {1!}"),
    ("aucun", "none"),
    ("« {0} » n'a pas de paramètre « {1} »", "\"{0}\" has no parameter \"{1}\""),
    ("include {0} : « {1} » : {2}", "include {0}: \"{1}\": {2!}"),
    ("« {0} » attend « {1} »", "\"{0}\" expects \"{1}\""),
    ("include {0} ; paramètres : {1}", "include {0}; parameters: {1!}"),
    ("« {0} » s'inclut lui-même sans fin", "\"{0}\" includes itself without end"),
    ("« for » s'écrit : for i in 0..12 { … }", "\"for\" is written: for i in 0..12 { … }"),
    ("« in » attendu : for {0} in 0..12 { … }", "\"in\" expected: for {0} in 0..12 { … }"),
    ("« {0} » n'est pas un intervalle d'entiers", "\"{0}\" is not a range of whole numbers"),
    ("0..12 va de 0 à 11 ; les bornes sont des entiers ou des $noms", "0..12 goes from 0 to 11; the bounds are whole numbers or $names"),
    ("« for » parcourt un intervalle 0..12, un nombre ou une liste [ … ]", "\"for\" goes through a range 0..12, a number or a list [ … ]"),
    ("le corps de la boucle s'écrit entre { }", "the body of the loop is written between { }"),
    ("le bloc s'écrit entre { } : if $x { … } else { … }", "the block is written between { }: if $x { … } else { … }"),
    ("« scene » attend un identifiant : scene street \"The street\" 5s { … }", "\"scene\" expects an id: scene street \"The street\" 5s { … }"),
    ("après l'identifiant : un titre \"…\" puis une durée, comme 5s", "after the id: a title \"…\" then a duration, like 5s"),
    ("« layer » attend ce qu'il utilise : layer image { src $assets.street }", "\"layer\" expects what it uses: layer image { src $assets.street }"),
    ("« {0} » ne prend rien avant { }", "\"{0}\" takes nothing before { }"),
    ("« {0} » attend un moment : {1} 1.2s", "\"{0}\" expects a moment: {1} 1.2s"),
    ("« {0} » prend une seule valeur avant { }", "\"{0}\" takes a single value before { }"),
    ("mettez les autres réglages dans le bloc { … }", "put the other settings in the block { … }"),
    ("valeur en trop après « {0} »", "one value too many after \"{0}\""),
    ("« imports » est déjà donné et n'est pas un bloc", "\"imports\" is already given and is not a block"),
    ("« imports.{0} » n'est pas un bloc", "\"imports.{0}\" is not a block"),
    ("« asset » s'écrit : asset street image ./medias/street.jpg", "\"asset\" is written: asset street image ./medias/street.jpg"),
    ("types : image, video, audio, model", "types: image, video, audio, model"),
    ("l'asset « {0} » est déjà déclaré", "the asset \"{0}\" is already declared"),
    ("« data » s'écrit : data sales ./donnees/sales.json", "\"data\" is written: data sales ./donnees/sales.json"),
    ("« data » attend un nom puis un fichier, ou un bloc { … }", "\"data\" expects a name then a file, or a block { … }"),
    ("la donnée « {0} » est déjà déclarée", "the data \"{0}\" is already declared"),
    ("« default scene » attend un bloc { … }", "\"default scene\" expects a block { … }"),
    ("« default scene » est déjà donné", "\"default scene\" is already given"),
    ("« default object » attend un bloc { … }", "\"default object\" expects a block { … }"),
    ("« default object » est déjà donné", "\"default object\" is already given"),
    ("« default layer » attend ce qu'il utilise : default layer ./title.tsx { … }", "\"default layer\" expects what it uses: default layer ./title.tsx { … }"),
    ("« default layer » attend un bloc { … }", "\"default layer\" expects a block { … }"),
    ("« default » s'écrit : default scene { … }, default object { … } ou default layer ./title.tsx { … }", "\"default\" is written: default scene { … }, default object { … } or default layer ./title.tsx { … }"),
    ("la durée en temps (b/beat) a besoin d'un « bpm »", "a duration in beats (b/beat) needs a \"bpm\""),
    ("ajoutez « bpm 120 » dans direction ou dans la scène", "add \"bpm 120\" in direction or in the scene"),
    ("« import » attend un fichier : import ./common.mdsl", "\"import\" expects a file: import ./common.mdsl"),
    ("un texte sans dossier ne peut rien importer", "a text without a folder can import nothing"),
    ("{0} est hors du dossier du film", "{0} is outside the folder of the film"),
    ("copiez le fichier dans le dossier du film", "copy the file into the folder of the film"),
    ("impossible de lire {0} : {1}", "cannot read {0}: {1}"),
    ("{0} ne doit contenir que des « let », « template », « extern » et « import »", "{0} may only hold \"let\", \"template\", \"extern\" and \"import\""),
    ("mettez les scènes dans le film lui-même", "put the scenes in the film itself"),
    ("« {0} » : après « .. » vient un $nom", "\"{0}\": after \"..\" comes a $name"),
    ("{0} n'est pas un bloc { … } : il ne se reprend pas avec « .. »", "{0} is not a block { … }: it cannot be reused with \"..\""),
    ("un cas commence par une valeur, ou _ pour tous les autres", "a case starts with a value, or _ for all the others"),
    ("aucun cas pour {0} ; les cas : {1}", "no case for {0!}; the cases: {1}"),
    ("ajoutez son cas, ou « _ { … } » pour tous les autres", "add its case, or \"_ { … }\" for all the others"),
    ("les cas s'écrivent entre { } : {0}", "the cases are written between { }: {0}"),
    ("chaque cas a son bloc : neon { … }", "each case has its block: neon { … }"),
    ("ce cas n'a pas de valeur", "this case has no value"),
    ("props de {0} : {1} ; une prop nouvelle s'ajoute d'abord à son extern", "props of {0}: {1!}; a new prop is first added to its extern"),
    ("{0} n'a pas de prop « {1} »", "{0} has no prop \"{1}\""),
    ("{0} : « {1} » : {2}", "{0}: \"{1}\": {2!}"),
    ("{0} attend « {1} »", "{0} expects \"{1}\""),
    ("supprimez-le s'il ne sert plus", "remove it if it is no longer used"),
    ("supprimez-le, ou nommez-le _{0} pour le garder sans avertissement", "remove it, or name it _{0} to keep it without a warning"),
    ("{0} « {1} » n'est jamais lu", "{0} \"{1}\" is never read"),
    ("déclarez-le avant : let {0} = …", "declare it before: let {0} = …"),
    ("{0} n'est pas défini", "{0} is not defined"),
    ("{0} : « {1} » n'existe pas dans {2}", "{0}: \"{1}\" does not exist in {2}"),
    ("vouliez-vous dire {0}", "did you mean {0!}"),
    // Artistique's checks (artistique/validate.rs)
    ("l'id de scène « {0} » est déjà pris", "the scene id \"{0}\" is already taken"),
    ("donnez à chaque scène son propre id", "give each scene its own id"),
    ("la scène « {0} » reprend le titre « {1} », déjà pris par « {2} »", "the scene \"{0}\" repeats the title \"{1}\", already used by \"{2}\""),
    ("écrivez un titre propre à chaque scène, jamais celui d'un modèle", "write a title of its own for each scene, never the one of a template"),
    ("la scène « {0} » a une voix vide", "the scene \"{0}\" has an empty voiceover"),
    ("écrivez ce qui est dit dans cette scène, ou narrationMode silent, ou narrationMode clip-audio", "write what is said in this scene, or narrationMode silent, or narrationMode clip-audio"),
    ("la scène « {0} » reprend la voix de « {1} »", "the scene \"{0}\" repeats the voiceover of \"{1}\""),
    ("chaque scène dit sa propre phrase, dans l'ordre du texte", "each scene says its own sentence, in the order of the script"),
    ("la voix de la scène « {0} » se lit comme une indication de mise en scène : « {1} »", "the voiceover of the scene \"{0}\" reads like a stage direction: \"{1}\""),
    ("mettez la mise en scène dans visualDirection : voiceover ne garde que ce qui est dit", "put the staging in visualDirection: voiceover only keeps what is said"),
    ("un point du graphique a une valeur positive ({0}) contre la note négative « {1} »", "a point of the chart has a positive value ({0}) against the negative note \"{1}\""),
    ("donnez une valeur négative, pour que le graphique montre le vrai signe", "give a negative value, so that the chart shows the true sign"),
    ("un cue de la scène « {0} » n'a ni target, ni targetKey, ni trigger, ni attitude", "a cue of the scene \"{0}\" has no target, targetKey, trigger or attitude"),
    ("liez chaque cue à un vrai élément : target \"bars[0]\", ou trigger point", "bind each cue to a real element: target \"bars[0]\", or trigger point"),
    ("la scène « {0} » ({1}s) reste immobile {2}s entre deux cues (plus de 7,5 s)", "the scene \"{0}\" ({1}s) stays still {2}s between two cues (more than 7.5 s)"),
    ("coupez les scènes de plus de 18 s, ou ajoutez des cues à moins de 6,5 s l'un de l'autre", "split the scenes of more than 18 s, or add cues less than 6.5 s apart"),
    ("la scène de personnage « {0} » dure {1}s avec une seule pose", "the character scene \"{0}\" lasts {1}s with a single pose"),
    ("coupez dialogue en morceaux de 3 à 6 s, ou ajoutez des cues attitude ou trigger", "split dialogue into pieces of 3 to 6 s, or add attitude or trigger cues"),
    ("la scène « {0} » dure {1}s : elle ne serait jamais vue", "the scene \"{0}\" lasts {1}s: it would never be seen"),
    ("donnez-lui une durée au-dessus de 0, comme scene id \"Titre\" 4s", "give it a duration above 0, like scene id \"Title\" 4s"),
    ("la scène « {0} » a narrationMode clip-audio sans clipAudio.src, sans mediaRef et sans fond vidéo", "the scene \"{0}\" has narrationMode clip-audio without clipAudio.src, mediaRef or a video background"),
    ("donnez clipAudio.src ou mediaRef, ou un fond de type video", "give clipAudio.src or mediaRef, or a background of type video"),
    ("consigne d'IA « {0} » laissée dans la scène « {1} » : « {2} »", "AI instruction \"{0}\" left in the scene \"{1}\": \"{2}\""),
    ("retirez les consignes de skill ou de prompt du texte à l'écran et de la voix", "remove the skill or prompt instructions from the text on screen and from the voice"),
    ("bleu électrique « {0} » hors des jetons dans la scène éditoriale « {1} »", "electric blue \"{0}\" outside the tokens in the editorial scene \"{1}\""),
    ("utilisez TOKENS.accent (#E85D22), TOKENS.amber (#D99B26), TOKENS.success (#229A52) ou TOKENS.danger (#DC2626)", "use TOKENS.accent (#E85D22), TOKENS.amber (#D99B26), TOKENS.success (#229A52) or TOKENS.danger (#DC2626)"),
    ("la scène « {0} » dure {1}s (plus de 6 s) avec seulement {2} cue(s) qui la font avancer", "the scene \"{0}\" lasts {1}s (more than 6 s) with only {2} cue(s) that move it on"),
    ("ajoutez au moins 2 cues datés, pour que l'image suive la voix", "add at least 2 timed cues, so that the picture follows the voice"),
    ("la voix de la scène « {0} » dit {1} mots/s ({2} mots en {3}s, plus de 4,5)", "the voice of the scene \"{0}\" says {1} words/s ({2} words in {3}s, more than 4.5)"),
    ("raccourcissez la phrase, ou allongez la scène", "shorten the sentence, or lengthen the scene"),
    ("la scène « {0} » utilise un champ qui n'existe pas : flowDiagram.target.subtitle", "the scene \"{0}\" uses a field that does not exist: flowDiagram.target.subtitle"),
    ("remplacez subtitle par sublabel ou codeLines", "replace subtitle with sublabel or codeLines"),
    ("la scène « {0} » utilise un genre de metaphor-diagram inconnu : « {1} »", "the scene \"{0}\" uses an unknown kind of metaphor-diagram: \"{1}\""),
    ("le layout « {0} » de la scène « {1} » n'a pas son champ obligatoire « {2} »", "the layout \"{0}\" of the scene \"{1}\" lacks its required field \"{2}\""),
    ("donnez ce champ, ou prenez un layout qui convient", "give this field, or take a layout that fits"),
    ("l'import « {0} » n'est utilisé dans aucune scène", "the import \"{0}\" is used in no scene"),
    ("utilisez « {0} » dans une scène, ou retirez sa déclaration", "use \"{0}\" in a scene, or remove its declaration"),
    ("{0} couleur(s) écrite(s) en hexadécimal alors que tokensRef est donné, comme « {1} »", "{0} color(s) written in hexadecimal while tokensRef is given, like \"{1}\""),
    ("nommez la couleur par son rôle de jeton : accent, ink…", "name the color by its token role: accent, ink…"),
    ("direction donne audioTrack et le film a des characters, sans voiceSource", "direction gives audioTrack and the film has characters, without voiceSource"),
    ("écrivez voiceSource audioTrack dans direction", "write voiceSource audioTrack in direction"),
    ("les {0} scènes ont toutes le même mood (« {1} »)", "all {0} scenes have the same mood (\"{1}\")"),
    ("alternez light-editorial, dark-editorial et warm-editorial", "alternate light-editorial, dark-editorial and warm-editorial"),
    ("{0}% des scènes ont la même transition (« {1} »)", "{0}% of the scenes have the same transition (\"{1}\")"),
    ("utilisez cut, fadeblack et smoothleft là où ils ont un sens", "use cut, fadeblack and smoothleft where they mean something"),
    ("les {0} scènes ont le même mood (« {1} ») et le même fond (« {2} »)", "all {0} scenes have the same mood (\"{1}\") and the same background (\"{2}\")"),
    ("changez d'univers visuel d'un acte à l'autre", "change the visual world from one act to the next"),
    ("scènes sans voix de moins de 1,5 s : {0!}", "scenes without voice under 1.5 s: {0!}"),
    ("{0} et {1} de plus", "{0} and {1} more"),
    ("bien pour un montage rapide ; sinon, donnez-leur 1,5 s ou plus, pour que l'image se lise", "right for a fast montage; otherwise, give them 1.5 s or more, so that the picture can be read"),
    // The English words of film.mdsl (words.rs)
    ("« {0} » n'est pas un mot de film.mdsl", "\"{0}\" is not a word of film.mdsl"),
    ("les mots du langage sont anglais : écrivez « {0} » ; une prop nommée {1} s'écrit dans props { … }", "the words of the language are English: write \"{0}\"; a prop named {1} is written in props { … }"),
    ("« {0} » n'est pas un réglage de scene-3d ni de scene-hdr", "\"{0}\" is not a setting of scene-3d or scene-hdr"),
    ("« {0} » n'est pas un réglage de {1}", "\"{0}\" is not a setting of {1}"),
    ("les réglages : {0}", "the settings: {0}"),
    ("scene-3d ni de scene-hdr", "scene-3d or scene-hdr"),
    ("« {0} » n'est pas une valeur de « {1} »", "\"{0}\" is not a value of \"{1}\""),
    ("« {0} » n'est pas une couleur valide pour « {1} »", "\"{0}\" is not a valid color for \"{1}\""),
    ("« {0} » attend une seule couleur, pas une liste", "\"{0}\" expects a single color, not a list"),
    ("« {0} » attend une couleur", "\"{0}\" expects a color"),
    ("utilisez #hex, rgb(...), hsl(...), var(...), un nom de couleur CSS ou $valeur", "use #hex, rgb(...), hsl(...), var(...), a CSS color name or $value"),
    // Calculations
    ("fin du calcul attendue", "end of the calculation expected"),
    ("vérifiez les opérateurs et les parenthèses", "check the operators and the parentheses"),
    ("« {0} » compare des nombres", "\"{0}\" compares numbers"),
    ("seul un nombre peut être négatif", "only a number can be negative"),
    ("le calcul s'arrête trop tôt", "the calculation stops too early"),
    ("parenthèse fermante attendue", "closing parenthesis expected"),
    ("« {0} » s'utilise avec des parenthèses : {1}", "\"{0}\" is used with parentheses: {1}"),
    ("{0}(…) prend des nombres", "{0}(…) takes numbers"),
    ("virgule ou parenthèse fermante attendue", "comma or closing parenthesis expected"),
    ("« {0} » n'est pas connu au moment de la compilation", "\"{0}\" is not known when the film is compiled"),
    ("« {0} » change à chaque image : écrivez la formule entre guillemets, \"…\", le moteur la calculera", "\"{0}\" changes at each frame: write the formula in quotes, \"…\", the engine will compute it"),
    ("une valeur nommée s'écrit {0} (déclarée avec « let {1} = … »)", "a named value is written {0} (declared with \"let {1} = …\")"),
    ("nombre, texte, $nom ou fonction attendu", "number, text, $name or function expected"),
    ("division par zéro", "division by zero"),
    ("reste d'une division par zéro", "remainder of a division by zero"),
    ("on ne colle à un texte qu'un texte, un nombre ou un booléen", "only a text, a number or a boolean can be joined to a text"),
    ("« {0} » ne s'applique qu'à des nombres (ou + pour coller des textes)", "\"{0}\" only applies to numbers (or + to join texts)"),
    ("{0}(…) prend au moins un nombre", "{0}(…) takes at least one number"),
    ("{0}(…) prend {1} nombre{2}", "{0}(…) takes {1} number{2}"),
    ("racine d'un nombre négatif", "root of a negative number"),
    // Letters and signs
    ("commentaire /* jamais fermé", "comment /* never closed"),
    ("ajoutez */ à la fin du commentaire", "add */ at the end of the comment"),
    ("\\u attend quatre chiffres hexadécimaux", "\\u expects four hexadecimal digits"),
    ("texte entre guillemets jamais fermé sur cette ligne", "text in quotes never closed on this line"),
    ("fermez le guillemet, ou écrivez un texte de plusieurs lignes entre accents graves `…`", "close the quote, or write a text of several lines between backticks `…`"),
    ("unités possibles : s, ms, min, m, cm, mm, deg, rad, dB", "possible units: s, ms, min, m, cm, mm, deg, rad, dB"),
    ("« {0} » ne peut pas figurer dans un calcul", "\"{0}\" cannot be part of a calculation"),
    ("un calcul utilise des nombres, des $noms, + - * / % et des fonctions comme min(a, b)", "a calculation uses numbers, $names, + - * / % and functions like min(a, b)"),
    ("texte entre {0} jamais fermé", "text between {0} never closed"),
    ("fermez-le avec le même nombre d'accents graves", "close it with the same number of backticks"),
    ("bloc {0} jamais fermé", "block {0} never closed"),
    ("fermez-le par une ligne qui ne contient que les accents graves", "close it with a line that holds only the backticks"),
    ("une ligne du bloc est moins en retrait que sa fermeture", "a line of the block is less indented than its closing"),
    ("alignez les accents graves de fermeture sur le début du code", "align the closing backticks with the start of the code"),
    // Promises
    ("sans titre", "untitled"),
    ("sans id", "without an id"),
    ("une promesse dit : {0}", "a promise says: {0}"),
    ("« {0} » : « {1} » n'est pas une promesse connue", "\"{0!}\": \"{1}\" is not a known promise"),
    ("la scène {0}", "the scene {0!}"),
    ("« {0} » : le film n'a pas de scène « {1} »", "\"{0!}\": the film has no scene \"{1}\""),
    ("« {0} » : in-scene attend l'id d'une scène, first ou last", "\"{0!}\": in-scene expects the id of a scene, first or last"),
    ("le film", "the film"),
    ("absent", "missing"),
    ("présents", "on"),
    ("absents", "off"),
    ("au plus", "at most"),
    ("au moins", "at least"),
    ("le format est {0}, la promesse dit {1}", "the format is {0!}, the promise says {1}"),
    ("fps vaut {0}, la promesse dit {1}", "fps is {0!}, the promise says {1}"),
    ("les sous-titres sont {0}, la promesse dit {1}", "the captions are {0!}, the promise says {1!}"),
    ("« {0} » : la durée de {1} n'est pas connue avant le rendu (scène sans durationSec)", "\"{0!}\": the length of {1!} is not known before the render (scene without durationSec)"),
    ("{0} dure {1} s, la promesse dit au plus {2} s", "{0!} lasts {1} s, the promise says at most {2} s"),
    ("{0} dure {1} s, la promesse dit au moins {2} s", "{0!} lasts {1} s, the promise says at least {2} s"),
    ("le film a {0} scènes, la promesse dit {1} {2}", "the film has {0} scenes, the promise says {1!} {2}"),
    ("{0} n'a pas de layer {1}", "{0!} has no layer {1}"),
    ("{0} a un layer {1}", "{0!} has a layer {1}"),
    ("corrigez le film, pas la promesse : elle se change seulement avec la personne", "correct the film, not the promise: it only changes with the person"),
    // The command
    ("{0} erreur{1} : film.json n'est pas écrit.", "{0} error{1}: film.json is not written."),
    ("Aucune erreur.", "No error."),
    ("Vérification d'Artistique (règles du rendu) :", "Check by Artistique (rules of the render):"),
    ("{0} problème{1} avant le rendu : le film s'écrit, mais ne se rendra pas tel quel.", "{0} problem{1} before the render: the film is written, but will not render as it is."),
    ("impossible d'écrire {0} : {1}", "cannot write {0}: {1}"),
    ("aucun code « {0} » ; « mde-lang explain » donne la liste", "no code \"{0}\"; \"mde-lang explain\" gives the list"),
    ("Faux :", "Wrong:"),
    ("Juste :", "Right:"),
];

/// The rule behind each code (explain.rs), in English.
#[rustfmt::skip]
const RULES: &[(&str, &str)] = &[
    ("brace", "Each \"{\" is closed by \"}\", and each \"}\" closes an open block."),
    ("bracket", "Each \"[\" is closed by \"]\"."),
    ("open-text", "A text in quotes is closed on the same line; a text of several lines goes between backticks ```."),
    ("open-comment", "A comment /* is closed by */."),
    ("escape", "In a text in quotes, only \\\" \\\\ \\n \\t \\uXXXX are allowed."),
    ("character", "This sign has no meaning here. A text that holds it goes in quotes."),
    ("number", "A number is written with a point, and its unit right after it: 0.5s, 20cm, 90deg."),
    ("duplicate", "A key appears once per block. For several values, a list."),
    ("key-expected", "A line starts with a key, then its value."),
    ("missing-value", "A key has its value on the same line."),
    ("value-expected", "A value is expected here: a word, a number, a text, [ … ] or { … }."),
    ("end-expected", "One statement per line, or several separated by commas in a block."),
    ("json", "A film is written in .mdsl, never in JSON: the key, a space, its value. No braces around the film, no quotes around the keys, no colons."),
    ("misplaced", "Each word of the language has its place: scene at the top level, layer and cue in a scene, object, swarm, light, waypoint in a layer scene-3d or scene-hdr, keyframe in an object or a swarm."),
    ("english-only", "film.mdsl is written in English: the words of the language, the settings and their values. The internal names of film.json are refused."),
    ("unknown-setting", "A layer scene-3d, scene-hdr, background, image or video only accepts its own settings; the error gives the list."),
    ("unknown-value", "This setting takes a word of its list; the error gives the list."),
    ("invalid-color", "A color is written as #hex (3, 4, 6 or 8 digits), rgb(...), rgba(...), hsl(...), hsla(...), var(...), a standard CSS color name, or $value."),
    ("unquoted-words", "Several words in a row make a list. A text with spaces goes in quotes."),
    ("unknown-name", "A named value is declared with let before it is read with $. In a loop, the variable is read with $ too."),
    ("reserved-name", "$assets, $data and $voice are read by the engine: they are not declared."),
    ("calculation", "What is in parentheses is computed before the render, with $names and numbers. A formula with t, which changes at each frame, stays a text."),
    ("unit", "A unit must suit the setting: seconds for a moment, meters for a distance, degrees for an angle."),
    ("not-a-list", "This key is already a plain value: no item can be added to it."),
    ("header", "The words of the language take few values before their block: scene id \"title\" duration, object shape, keyframe moment, cue moment sound."),
    ("unknown-template", "A template is declared before it is included, by its name."),
    ("unknown-parameter", "An include only gives the parameters declared by the template."),
    ("missing-parameter", "A parameter without a default value must be given."),
    ("recursion", "A template does not include itself."),
    ("type", "A typed parameter receives a value of its type: text, number (and its range), time, length, angle, color, bool, list, block, path, any, or a choice a|b."),
    ("unknown-prop", "A component described by extern only receives the props it declares. A new prop is first added to its extern."),
    ("missing-prop", "A prop of an extern without a default value must be given to each layer of the component."),
    ("extern", "extern describes what a component accepts: extern ./title.tsx { text: text, color: color = #fff }. For each prop: name, colon, type, then = default when it is optional."),
    ("unused", "A let, a template, an extern or an asset that is never read is reported: often a typo in a name. A name that starts with _ is not reported."),
    ("match", "match picks a case from a value: match $style { neon { … } paper { … } _ { … } }, or inside a value: color match $style { neon #0ff, _ #fff }."),
    ("match-without-case", "Each possible value has its case. The case _ takes all the others."),
    ("spread", "..$name reuses the settings of a named block; the keys written in the block win."),
    ("promise", "A promise: promise \"sentence\" { … } with format, fps, captions, max-duration, min-duration, min-scenes, max-scenes, uses, never-uses, and in-scene id|first|last."),
    ("promise-here", "Promises go in film.promises.mdsl, next to the film. They belong to the person."),
    ("promise-broken", "The film does not keep a promise of the person. Correct the film, never the promise: a promise only changes with the person."),
    ("let", "let name = value, once per name in a block."),
    ("template", "template name(param: type = default) { … }."),
    ("include", "include name { param value }."),
    ("for", "for i in 0..12 { … } (0 to 11), or for x in [a, b] { … }. The variable is read $i."),
    ("if", "if $condition { … } else { … }."),
    ("else", "else comes right after the block of an if."),
    ("scene", "scene id \"title\" duration { … }."),
    ("layer", "layer component { … }: a component of the catalog, or a file ./x.tsx."),
    ("asset", "asset name type ./path, with a type image, video, audio or model."),
    ("data", "data name ./path.json, or data name { … }."),
    ("default", "default scene { … } or default layer component { … }."),
    ("import", "import ./file.mdsl: a file of the folder of the film, for its let, template and extern."),
    ("imports", "imports is a block that receives the assets and the data; it is not given in another way."),
    ("mde", "mde 5 at the top of the film: the version of the format."),
    ("DUPLICATE_SCENE_ID", "Each scene has its own id."),
    ("DUPLICATE_SCENE_TITLE", "Each scene has its own title, even without counting capitals and spaces."),
    ("EMPTY_VOICEOVER", "A spoken scene has a voice. Without a voice, it says silent or clip-audio."),
    ("DUPLICATE_VOICEOVER", "Two scenes do not say the same sentence."),
    ("NARRATION_STAGE_DIRECTION", "The voice only says what is heard. A note about the shot goes in visualDirection."),
    ("SIGN_CONTRADICTION", "A positive value does not carry a negative note: the chart would show the wrong direction."),
    ("CUES_WITHOUT_TARGET", "With strictSync, each cue aims at an element (target, targetKey), a gesture (trigger, attitude) or an entrance (reveal)."),
    ("DEAD_RHYTHM_GAP", "With strictSync, a scene of more than 9.5 s does not stay more than 7.5 s without a cue."),
    ("STATIC_CHARACTER_POSE", "With strictSync, a character on screen for more than 8.5 s changes pose: several lines, or cues with trigger or attitude."),
    ("SCENE_WITHOUT_DURATION", "A scene lasts more than 0 s, or nobody sees it."),
    ("CLIP_AUDIO_SOURCE_MISSING", "A clip-audio scene says where the sound comes from: clipAudio src or mediaRef, or a video background."),
    ("META_PROMPT_LEAK", "The instructions of the AI (TODO, placeholder, \"MDE v5\", \"rythme éditorial\"…) go neither on screen nor in the voice."),
    ("OFF_TOKEN_COLOR", "In a light-editorial film, electric blues are refused, unless they are in direction.palette."),
    ("LONG_SCENE_MISSING_CUES", "A scene of more than 6 s evolves: at least 2 cues (except chapter-card, cinema-title, quote-cinema, punchline, browser-tour)."),
    ("TEXT_DENSITY_HIGH", "More than 4.5 words per second is hard to read: shorten the sentence or lengthen the scene."),
    ("HALLUCINATED_FIELD", "flowDiagram.target has no subtitle: the render reads sublabel or codeLines."),
    ("UNKNOWN_METAPHOR_KIND", "metaphor-diagram knows closed-circuit, balance-scale, age-pyramid, pressure-gauge and horizon-timeline."),
    ("MISSING_LAYOUT_PAYLOAD", "Each layout has its content: flow-diagram its sources, code its lines, before-after its before and its after…"),
    ("ORPHAN_IMPORT", "An asset or a data that is declared is read by a scene, or it is removed."),
    ("HARDCODED_HEX_IN_STORYBOARD", "With a token file (tokensRef), colors are named by their role, not in #hex."),
    ("VOICE_SOURCE_CONFLICT", "With strictSync, an audio track and characters need direction.voiceSource, so that the voice is not doubled."),
    ("MOOD_MONOTONY", "With strictSync, a film of 10 scenes or more changes mood at least once."),
    ("TRANSITION_MONOTONY", "With strictSync, no more than 75% of the scenes with the same transition."),
    ("VISUAL_MONOTONY", "From 6 scenes on, vary the mood or the background: all the same is tiring."),
    ("NON_SPOKEN_SHORT", "A scene without a voice of less than 1.5 s is hard to read, except in a fast montage made on purpose."),
];

/// The rule of `code` in English.
pub fn rule(code: &str) -> Option<&'static str> {
    RULES.iter().find(|(c, _)| *c == code).map(|(_, r)| *r)
}

/// The French message in English, or `None` when it has no line here.
pub fn english(french: &str) -> Option<String> {
    best(french).map(|(_, said)| said)
}

/// The line that explains the most of the message, its holes included; when two explain as much, the one
/// that starts first: in `./t.tsx : « taille » : un nombre attendu, reçu x`, the component comes before the type.
fn best(french: &str) -> Option<(usize, String)> {
    PAIRS
        .iter()
        .filter_map(|(fr, en)| {
            let holes = fits(fr, french)?;
            let start = holes
                .first()
                .filter(|_| fr.starts_with('{') && hole(fr).is_some())
                .map_or(0, |h| h.len());
            let (weight, said) = fill(en, &holes);
            let own: usize = pieces(fr).iter().map(|p| p.len()).sum();
            Some((own + weight, std::cmp::Reverse(start), said))
        })
        .max_by_key(|(weight, start, _)| (*weight, *start))
        .map(|(weight, _, said)| (weight, said))
}

/// `{0}` at the start of `s`: its number, whether it is said in English too, and its length.
fn hole(s: &str) -> Option<(usize, bool, usize)> {
    let end = s.strip_prefix('{')?.find('}')?;
    let inside = &s[1..1 + end];
    let ours = inside.ends_with('!');
    let n = inside.trim_end_matches('!').parse().ok()?;
    Some((n, ours, end + 2))
}

/// The pieces of text between the holes, in order.
fn pieces(template: &str) -> Vec<&str> {
    let (mut out, mut from, mut i) = (vec![], 0, 0);
    while i < template.len() {
        if let Some((_, _, len)) = hole(&template[i..]) {
            out.push(&template[from..i]);
            i += len;
            from = i;
        } else {
            i += template[i..].chars().next().map_or(1, char::len_utf8);
        }
    }
    out.push(&template[from..]);
    out
}

/// What fills the holes of the template, when `text` is said by it.
fn fits<'a>(template: &str, text: &'a str) -> Option<Vec<&'a str>> {
    let parts = pieces(template);
    let (first, rest) = parts.split_first()?;
    let mut left = text.strip_prefix(first)?;
    let Some((last, middle)) = rest.split_last() else {
        return left.is_empty().then(Vec::new);
    };
    let mut holes = vec![];
    for m in middle {
        let at = left.find(m)?;
        holes.push(&left[..at]);
        left = &left[at + m.len()..];
    }
    holes.push(left.strip_suffix(last)?);
    Some(holes)
}

/// The English template with its holes filled, and how much of them was said in English too.
fn fill(template: &str, holes: &[&str]) -> (usize, String) {
    let (mut weight, mut out, mut i) = (0, String::new(), 0);
    while i < template.len() {
        if let Some((n, ours, len)) = hole(&template[i..]) {
            let what = holes.get(n).copied().unwrap_or_default();
            // A hole as long as the message itself would turn round for ever: it is shorter by construction,
            // since each template says at least one letter of its own.
            match ours.then(|| best(what)).flatten() {
                Some((w, said)) => {
                    weight += w;
                    out.push_str(&said);
                }
                None => out.push_str(what),
            }
            i += len;
        } else {
            let c = template[i..].chars().next().unwrap_or_default();
            out.push(c);
            i += c.len_utf8();
        }
    }
    (weight, out)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The texts of a source file, without its comments, its tests and its single letters.
    fn texts(source: &str) -> Vec<String> {
        let source = source.split("#[cfg(test)]").next().unwrap();
        let c: Vec<char> = source.chars().collect();
        let (mut out, mut i) = (vec![], 0);
        while i < c.len() {
            match c[i] {
                '/' if c.get(i + 1) == Some(&'/') => {
                    while i < c.len() && c[i] != '\n' {
                        i += 1;
                    }
                }
                '\'' if c.get(i + 1) == Some(&'\\') => i += 4,
                '\'' if c.get(i + 2) == Some(&'\'') => i += 3,
                '"' => {
                    let mut s = String::new();
                    i += 1;
                    while c[i] != '"' {
                        if c[i] == '\\' {
                            i += 1;
                            match c[i] {
                                '\n' => {
                                    while c[i + 1].is_whitespace() {
                                        i += 1;
                                    }
                                }
                                'n' => s.push('\n'),
                                x => s.push(x),
                            }
                        } else {
                            s.push(c[i]);
                        }
                        i += 1;
                    }
                    i += 1;
                    out.push(s);
                }
                _ => i += 1,
            }
        }
        out
    }

    /// What the program would say: each hole filled, `{{` as `{`.
    fn said(format: &str) -> String {
        let (mut out, mut c) = (String::new(), format.chars().peekable());
        while let Some(x) = c.next() {
            match x {
                '{' if c.peek() == Some(&'{') => {
                    c.next();
                    out.push('{');
                }
                '}' if c.peek() == Some(&'}') => {
                    c.next();
                    out.push('}');
                }
                // `{name}` or `{}`: a hole. `{ … }` is a block shown to the reader.
                '{' if c.peek().is_some_and(|n| *n == '}' || n.is_alphanumeric()) => {
                    while c.next().is_some_and(|n| n != '}') {}
                    out.push_str("X7");
                }
                x => out.push(x),
            }
        }
        out
    }

    /// Texts of validate.rs that are never said: what a voice or a text is searched for, and the notes of NOT_YET.
    const NOT_SAID: &[&str] = &[
        "a besoin des jetons",
        "lit les fichiers des composants",
        "un import lu seulement par une page",
        "plan serré",
        "vue aérienne",
        "schéma animé",
        "caméra sur",
        "rythme éditorial",
        "3-6s par beat",
        "3–6s par beat",
        "schéma 2d",
    ];

    #[test]
    fn every_message_is_said_in_english() {
        let sources = [
            include_str!("compile.rs"),
            include_str!("expr.rs"),
            include_str!("lexer.rs"),
            include_str!("promises.rs"),
            include_str!("types.rs"),
            include_str!("artistique/validate.rs"),
            include_str!("words.rs"),
        ];
        let french = |s: &str| {
            s.contains(|c| "éèêàçôûù«».".contains(c) && c != '.')
                || s.split(|c: char| !c.is_alphabetic()).any(|w| {
                    [
                        "un", "une", "le", "la", "les", "de", "des", "du", "pas", "est", "attend",
                        "pour", "par", "dans", "ajoutez", "sans", "avec", "ou", "au", "ce", "fin",
                    ]
                    .contains(&w)
                })
        };
        let missing: Vec<String> = sources
            .iter()
            .flat_map(|s| texts(s))
            .filter(|s| s.contains(' ') && s.contains(char::is_alphabetic) && french(s))
            .map(|s| said(&s))
            .filter(|s| english(s).is_none())
            .filter(|s| !NOT_SAID.iter().any(|n| s.starts_with(n)))
            .collect();
        assert!(missing.is_empty(), "to add in anglais.rs: {missing:#?}");
    }

    #[test]
    fn every_rule_is_said_in_english() {
        for x in crate::explain::ALL {
            assert!(rule(x.code).is_some(), "{} has no English rule", x.code);
        }
        assert_eq!(RULES.len(), crate::explain::ALL.len());
    }

    #[test]
    fn no_french_is_left_in_the_english() {
        for (fr, en) in PAIRS {
            assert!(!en.contains(['«', '»']), "{en}");
            assert_eq!(pieces(fr).len(), pieces(en).len(), "{fr} / {en}");
        }
    }

    #[test]
    fn a_message_inside_a_message() {
        assert_eq!(
            english("« Court » : la scène fin dure 9 s, la promesse dit au plus 6 s").unwrap(),
            "\"Court\": the scene fin lasts 9 s, the promise says at most 6 s"
        );
        assert_eq!(
            english("./titre.tsx : « taille » : un nombre entre 40 et 200 attendu, reçu 20")
                .unwrap(),
            "./titre.tsx: \"taille\": expected a number between 40 and 200, got 20"
        );
        assert_eq!(
            english("vouliez-vous dire « $accent »").unwrap(),
            "did you mean \"$accent\""
        );
    }
}
