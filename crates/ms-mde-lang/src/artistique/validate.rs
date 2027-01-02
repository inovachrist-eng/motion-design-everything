//! La vérification d'un film avant le rendu, portée de `validateMdeStrict`
//! (`packages/artistique/src/validate.ts`), règle par règle, avec les mêmes codes.
//!
//! Ce qui n'est pas encore porté est dans [`NOT_YET`] : le TypeScript reste la référence pour ces
//! codes. Les deux sont comparés par `crates/ms-mde-lang/tests/artistique.rs` sur les mêmes films,
//! à partir des réponses du TypeScript rangées dans `tests/artistique/attendus.json`
//! (`node scripts/artistique-attendus.mjs` les refait).

use crate::diag::Severity;
use crate::value::{to_json, Value};

/// Un problème trouvé, à l'endroit de film.json qui le porte : `scenes[2]`, `imports.assets.rue`.
#[derive(Clone, Debug, PartialEq)]
pub struct Check {
    pub severity: Severity,
    pub code: &'static str,
    /// L'id de la scène, comme `sceneId` dans le TypeScript.
    pub scene: Option<String>,
    pub path: String,
    pub message: String,
    pub aide: String,
}

/// Les codes vérifiés en Rust, au même sens que le TypeScript.
pub const PORTED: [&str; 25] = [
    "DUPLICATE_SCENE_ID",
    "DUPLICATE_SCENE_TITLE",
    "EMPTY_VOICEOVER",
    "DUPLICATE_VOICEOVER",
    "NARRATION_STAGE_DIRECTION",
    "SIGN_CONTRADICTION",
    "CUES_WITHOUT_TARGET",
    "DEAD_RHYTHM_GAP",
    "STATIC_CHARACTER_POSE",
    "SCENE_WITHOUT_DURATION",
    "CLIP_AUDIO_SOURCE_MISSING",
    "META_PROMPT_LEAK",
    "OFF_TOKEN_COLOR",
    "LONG_SCENE_MISSING_CUES",
    "TEXT_DENSITY_HIGH",
    "HALLUCINATED_FIELD",
    "UNKNOWN_METAPHOR_KIND",
    "MISSING_LAYOUT_PAYLOAD",
    "ORPHAN_IMPORT",
    "HARDCODED_HEX_IN_STORYBOARD",
    "VOICE_SOURCE_CONFLICT",
    "MOOD_MONOTONY",
    "TRANSITION_MONOTONY",
    "VISUAL_MONOTONY",
    "NON_SPOKEN_SHORT",
];

/// Ce que seul le TypeScript vérifie encore, et pourquoi.
pub const NOT_YET: [(&str, &str); 3] = [
    (
        "CONTRAST_FAIL",
        "a besoin des jetons de couleur résolus : tokens-resolver.ts et contrast-guard.ts",
    ),
    (
        "COMPONENT_SETTING",
        "lit les fichiers des composants (reglages.json) : scene-use.ts",
    ),
    (
        "ORPHAN_IMPORT (pages)",
        "un import lu seulement par une page .tsx ou .html : scene-page.ts ; Rust ne signale donc pas ORPHAN_IMPORT quand une scène a une page",
    ),
];

const FORBIDDEN_ELECTRIC_BLUES: [&str; 6] = [
    "#2563EB", "#38BDF8", "#60A5FA", "#3B82F6", "#0EA5E9", "#93C5FD",
];

const EXEMPT_LONG_LAYOUTS: [&str; 5] = [
    "browser-tour",
    "chapter-card",
    "cinema-title",
    "quote-cinema",
    "punchline",
];

const METAPHOR_KINDS: [&str; 5] = [
    "closed-circuit",
    "balance-scale",
    "age-pyramid",
    "pressure-gauge",
    "horizon-timeline",
];

/// `None` : un film que seul le TypeScript sait encore lire (mde/v6, macros, `content`, `triggers`).
pub fn validate(spec: &Value) -> Option<Vec<Check>> {
    if needs_v6(spec) {
        return None;
    }
    let mut out = vec![];
    let scenes: Vec<&Value> = match spec.get("scenes") {
        Some(Value::Arr(a)) => a.iter().collect(),
        _ => vec![],
    };
    let direction = spec.get("direction");
    let dir = |k: &str| direction.and_then(|d| d.get(k));
    let theme = first_truthy(&[dir("theme"), spec.get("theme")])
        .map(js_string)
        .unwrap_or_else(|| "light-editorial".into());
    let is_editorial = theme == "light-editorial";
    let declared: Vec<String> = match dir("palette") {
        Some(Value::Obj(p)) => p
            .iter()
            .filter_map(|(_, v)| v.as_str())
            .filter(|s| s.starts_with('#'))
            .map(str::to_uppercase)
            .collect(),
        _ => vec![],
    };
    let master_audio = truthy(dir("audioTrack"));
    let strict_sync = truthy(dir("strictSync"));
    let mut seen_ids: Vec<Option<String>> = vec![];
    let mut seen_titles: Vec<(String, Option<String>)> = vec![];
    let mut seen_vo: Vec<(String, Option<String>)> = vec![];
    let mut short: Vec<String> = vec![];

    for (i, scene) in scenes.iter().enumerate() {
        let here = format!("scenes[{i}]");
        let id = scene.get("id").map(js_string);
        let sid = id.clone().unwrap_or_else(|| "undefined".into());
        let mut say = |severity: Severity, code: &'static str, message: String, aide: &str| {
            out.push(Check {
                severity,
                code,
                scene: id.clone(),
                path: here.clone(),
                message,
                aide: aide.to_string(),
            });
        };
        let dur = number(
            nullish(scene.get("durationSec"))
                .or_else(|| nullish(scene.get("minDuration")))
                .unwrap_or(&Value::Num(4.0)),
        );
        // `placeUses` : une scène faite de calques reçoit le layout « custom-tailwind ».
        let layout: String = match scene.get("layout") {
            Some(v) if !matches!(v, Value::Null) => js_string(v),
            _ if uses_of(scene) => "custom-tailwind".into(),
            _ => String::new(),
        };

        // 1. Id unique
        if seen_ids.contains(&id) {
            say(
                Severity::Error,
                "DUPLICATE_SCENE_ID",
                format!("l\'id de scène « {sid} » est déjà pris"),
                "donnez à chaque scène son propre id",
            );
        }
        seen_ids.push(id.clone());

        // 2. Titre unique
        let title = normalize(&scene.get("title").map(js_string).unwrap_or_default());
        if !title.is_empty() {
            if let Some((_, prev)) = seen_titles.iter().find(|(t, _)| *t == title) {
                say(
                    Severity::Error,
                    "DUPLICATE_SCENE_TITLE",
                    format!(
                        "la scène « {sid} » reprend le titre « {} », déjà pris par « {} »",
                        scene.get("title").map(js_string).unwrap_or_default(),
                        prev.clone().unwrap_or_default()
                    ),
                    "écrivez un titre propre à chaque scène, jamais celui d\'un modèle",
                );
            } else {
                seen_titles.push((title, id.clone()));
            }
        }

        // 3. Voix vide ou répétée
        let mode = match scene.get("narrationMode") {
            Some(v) if truthy(Some(v)) => js_string(v),
            _ => "voiceover".into(),
        };
        let spoken_mode = mode == "voiceover" && !master_audio;
        let spoken = first_truthy(&[scene.get("narration"), scene.get("voiceover")])
            .map(js_string)
            .unwrap_or_default();
        let dialogue = match scene.get("dialogue") {
            Some(Value::Arr(d)) if !d.is_empty() => d
                .iter()
                .map(|x| x.get("text").map(js_string).unwrap_or_default())
                .collect::<Vec<_>>()
                .join(" "),
            _ => String::new(),
        };
        let norm_vo = normalize(if spoken.is_empty() {
            &dialogue
        } else {
            &spoken
        });
        if spoken_mode && norm_vo.is_empty() {
            say(
                Severity::Error,
                "EMPTY_VOICEOVER",
                format!("la scène « {sid} » a une voix vide"),
                "écrivez ce qui est dit dans cette scène, ou narrationMode silent, ou narrationMode clip-audio",
            );
        } else if !norm_vo.is_empty() && !master_audio {
            if let Some((_, prev)) = seen_vo.iter().find(|(t, _)| *t == norm_vo) {
                say(
                    Severity::Error,
                    "DUPLICATE_VOICEOVER",
                    format!(
                        "la scène « {sid} » reprend la voix de « {} »",
                        prev.clone().unwrap_or_default()
                    ),
                    "chaque scène dit sa propre phrase, dans l\'ordre du texte",
                );
            } else {
                seen_vo.push((norm_vo.clone(), id.clone()));
            }
        }

        // 3b. Une indication de mise en scène lue comme voix
        if !spoken.trim().is_empty() && stage_direction(spoken.trim()) {
            say(
                Severity::Error,
                "NARRATION_STAGE_DIRECTION",
                format!(
                    "la voix de la scène « {sid} » se lit comme une indication de mise en scène : « {} »",
                    spoken.chars().take(72).collect::<String>()
                ),
                "mettez la mise en scène dans visualDirection : voiceover ne garde que ce qui est dit",
            );
        }

        // 3d. Valeur positive contredite par sa note
        let points = first_truthy(&[
            scene.get("chart").and_then(|c| c.get("points")),
            scene.get("content").and_then(|c| c.get("points")),
        ]);
        if let Some(Value::Arr(points)) = points {
            for pt in points {
                let val = number(pt.get("value").unwrap_or(&Value::Null));
                let note = pt
                    .get("note")
                    .filter(|n| truthy(Some(n)))
                    .map(js_string)
                    .unwrap_or_default();
                let note = note.trim();
                let negative = note.starts_with('-')
                    && note[1..].chars().next().is_some_and(|c| c.is_ascii_digit());
                if val.is_finite() && val > 0.0 && negative {
                    say(
                        Severity::Error,
                        "SIGN_CONTRADICTION",
                        format!("un point du graphique a une valeur positive ({val}) contre la note négative « {note} »"),
                        "donnez une valeur négative, pour que le graphique montre le vrai signe",
                    );
                }
            }
        }

        // 3e. Synchronisation stricte
        let cues: Vec<&Value> = match scene.get("cues") {
            Some(Value::Arr(c)) => c.iter().collect(),
            _ => vec![],
        };
        if strict_sync {
            if cues.iter().any(|c| {
                !truthy(c.get("target"))
                    && !truthy(c.get("targetKey"))
                    && c.get("reveal").is_none()
                    && !truthy(c.get("trigger"))
                    && !truthy(c.get("attitude"))
            }) {
                say(
                    Severity::Error,
                    "CUES_WITHOUT_TARGET",
                    format!("un cue de la scène « {sid} » n\'a ni target, ni targetKey, ni trigger, ni attitude"),
                    "liez chaque cue à un vrai élément : target \"bars[0]\", ou trigger point",
                );
            }
            if dur > 9.5 {
                let mut times = vec![0.0];
                let mut at: Vec<f64> = cues
                    .iter()
                    .map(|c| {
                        number(
                            c.get("atSec")
                                .filter(|v| truthy(Some(v)))
                                .unwrap_or(&Value::Num(0.0)),
                        )
                    })
                    .collect();
                at.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
                times.extend(at);
                times.push(dur);
                let gap = times
                    .windows(2)
                    .map(|w| w[1] - w[0])
                    .fold(0.0_f64, f64::max);
                if gap > 7.5 {
                    say(
                        Severity::Error,
                        "DEAD_RHYTHM_GAP",
                        format!("la scène « {sid} » ({dur}s) reste immobile {gap:.1}s entre deux cues (plus de 7,5 s)"),
                        "coupez les scènes de plus de 18 s, ou ajoutez des cues à moins de 6,5 s l\'un de l\'autre",
                    );
                }
            }
            if layout == "character-stage" && dur > 8.5 {
                let turns = match scene.get("dialogue") {
                    Some(Value::Arr(d)) => d.len(),
                    _ => 0,
                };
                let poses = cues
                    .iter()
                    .filter(|c| truthy(c.get("trigger")) || truthy(c.get("attitude")))
                    .count();
                if turns <= 1 && poses == 0 {
                    say(
                        Severity::Error,
                        "STATIC_CHARACTER_POSE",
                        format!(
                            "la scène de personnage « {sid} » dure {dur}s avec une seule pose"
                        ),
                        "coupez dialogue en morceaux de 3 à 6 s, ou ajoutez des cues attitude ou trigger",
                    );
                }
            }
        }

        // Une scène qu'on ne verrait pas, ou trop courte sans voix
        if dur.is_nan() || dur <= 0.0 {
            say(
                Severity::Error,
                "SCENE_WITHOUT_DURATION",
                format!("la scène « {sid} » dure {dur}s : elle ne serait jamais vue"),
                "donnez-lui une durée au-dessus de 0, comme scene id \"Titre\" 4s",
            );
        } else if !spoken_mode && dur < 1.5 {
            short.push(format!("\"{sid}\" {dur}s"));
        }

        if mode == "clip-audio" {
            let video_bg = matches!(scene.get("background"), Some(Value::Obj(_)))
                && scene
                    .get("background")
                    .and_then(|b| b.get("type"))
                    .and_then(Value::as_str)
                    == Some("video");
            let clip = scene.get("clipAudio");
            if !truthy(clip.and_then(|c| c.get("src")))
                && !truthy(clip.and_then(|c| c.get("mediaRef")))
                && !video_bg
            {
                say(
                    Severity::Warning,
                    "CLIP_AUDIO_SOURCE_MISSING",
                    format!("la scène « {sid} » a narrationMode clip-audio sans clipAudio.src, sans mediaRef et sans fond vidéo"),
                    "donnez clipAudio.src ou mediaRef, ou un fond de type video",
                );
            }
        }

        // 4. Consignes de l'IA restées à l'écran
        let mut visible: Vec<String> = vec![
            scene
                .get("title")
                .map(js_string)
                .unwrap_or_else(|| "undefined".into()),
            text_or_empty(scene.get("subtitle")),
            text_or_empty(scene.get("voiceover")),
            text_or_empty(scene.get("sourceTag")),
        ];
        for k in ["archetypeData", "content", "dialogue"] {
            collect_strings(scene.get(k), &mut visible);
        }
        if let Some((found, text)) = visible
            .iter()
            .find_map(|s| meta_prompt(s).map(|m| (m, s.clone())))
        {
            say(
                Severity::Error,
                "META_PROMPT_LEAK",
                format!(
                    "consigne d\'IA « {found} » laissée dans la scène « {sid} » : « {} »",
                    text.chars().take(80).collect::<String>()
                ),
                "retirez les consignes de skill ou de prompt du texte à l\'écran et de la voix",
            );
        }

        // 5. Bleus électriques interdits dans une scène éditoriale
        if is_editorial {
            let mut parts = vec![];
            for k in [
                "background",
                "archetypeData",
                "flowDiagram",
                "cycleLoop",
                "timelineRail",
                "comparisonArena",
            ] {
                if let Some(v) = scene.get(k) {
                    parts.push(to_json(v, false));
                }
            }
            let joined = parts.join(" ");
            if let Some(h) = hexes(&joined).into_iter().find(|h| {
                let up = h.to_uppercase();
                FORBIDDEN_ELECTRIC_BLUES.contains(&up.as_str()) && !declared.contains(&up)
            }) {
                say(
                    Severity::Error,
                    "OFF_TOKEN_COLOR",
                    format!(
                        "bleu électrique « {} » hors des jetons dans la scène éditoriale « {sid} »",
                        h.to_uppercase()
                    ),
                    "utilisez TOKENS.accent (#E85D22), TOKENS.amber (#D99B26), TOKENS.success (#229A52) ou TOKENS.danger (#DC2626)",
                );
            }
        }

        // 6. Une scène longue qui n'évolue pas
        let beats = match (scene.get("cues"), scene.get("beats")) {
            (Some(Value::Arr(c)), _) => c.len(),
            (Some(v), _) if truthy(Some(v)) => 0,
            (_, Some(Value::Arr(b))) => b.len(),
            _ => 0,
        };
        if dur > 6.0
            && !EXEMPT_LONG_LAYOUTS.contains(&layout.as_str())
            && !is_rich_world_scene(scene)
            && beats < 2
        {
            say(
                Severity::Error,
                "LONG_SCENE_MISSING_CUES",
                format!("la scène « {sid} » dure {dur}s (plus de 6 s) avec seulement {beats} cue(s) qui la font avancer"),
                "ajoutez au moins 2 cues datés, pour que l\'image suive la voix",
            );
        }

        // 6b. Trop de mots par seconde
        if !norm_vo.is_empty() && dur > 0.0 {
            let words = norm_vo.split(' ').filter(|w| !w.is_empty()).count();
            let wps = words as f64 / dur;
            if wps > 4.5 {
                say(
                    Severity::Warning,
                    "TEXT_DENSITY_HIGH",
                    format!("la voix de la scène « {sid} » dit {wps:.1} mots/s ({words} mots en {dur}s, plus de 4,5)"),
                    "raccourcissez la phrase, ou allongez la scène",
                );
            }
        }

        // 7. Champs inventés, sortes inconnues, contenu manquant
        if layout == "flow-diagram"
            && scene
                .get("flowDiagram")
                .and_then(|f| f.get("target"))
                .and_then(|t| t.get("subtitle"))
                .is_some()
        {
            say(
                Severity::Error,
                "HALLUCINATED_FIELD",
                format!("la scène « {sid} » utilise un champ qui n\'existe pas : flowDiagram.target.subtitle"),
                "remplacez subtitle par sublabel ou codeLines",
            );
        }
        let content_or_arch = first_truthy(&[scene.get("content"), scene.get("archetypeData")]);
        if layout == "metaphor-diagram" {
            let kind = content_or_arch
                .and_then(|c| c.get("kind"))
                .filter(|k| truthy(Some(k)))
                .map(js_string)
                .unwrap_or_default();
            if !METAPHOR_KINDS.contains(&kind.as_str()) {
                say(
                    Severity::Error,
                    "UNKNOWN_METAPHOR_KIND",
                    format!("la scène « {sid} » utilise un genre de metaphor-diagram inconnu : « {kind} »"),
                    "l\'un de : closed-circuit, balance-scale, age-pyramid, pressure-gauge, horizon-timeline",
                );
            }
        }
        if let Some(missing) = layout_payload(scene, &layout) {
            say(
                Severity::Error,
                "MISSING_LAYOUT_PAYLOAD",
                format!("le layout « {layout} » de la scène « {sid} » n\'a pas son champ obligatoire « {missing} »"),
                "donnez ce champ, ou prenez un layout qui convient",
            );
        }
    }

    // 8. Imports déclarés jamais lus — sauf si une page peut les lire (voir NOT_YET).
    let pages = scenes
        .iter()
        .any(|s| s.get("customHtmlRef").is_some() || uses_of(s));
    if !pages {
        let blob = to_json(spec.get("scenes").unwrap_or(&Value::Arr(vec![])), false);
        for grp in ["assets", "web", "data"] {
            if let Some(Value::Obj(o)) = spec.get("imports").and_then(|i| i.get(grp)) {
                for (key, _) in o {
                    let r = format!("{grp}.{key}");
                    if !blob.contains(&r) {
                        out.push(Check {
                            severity: Severity::Error,
                            code: "ORPHAN_IMPORT",
                            scene: None,
                            path: format!("imports.{grp}.{key}"),
                            message: format!("l\'import « {r} » n\'est utilisé dans aucune scène"),
                            aide: format!(
                                "utilisez « {r} » dans une scène, ou retirez sa déclaration"
                            ),
                        });
                    }
                }
            }
        }
    }

    // 9. Couleurs écrites en dur alors qu'un fichier de jetons est déclaré
    if truthy(spec.get("tokensRef")) {
        let mut parts = vec![];
        for k in ["scenes", "characters"] {
            if let Some(v) = spec.get(k) {
                parts.push(to_json(v, false));
            }
        }
        let found = hexes(&parts.join(" "));
        if let Some(h) = found.first() {
            out.push(film_check(
                Severity::Warning,
                "HARDCODED_HEX_IN_STORYBOARD",
                format!(
                    "{} couleur(s) écrite(s) en hexadécimal alors que tokensRef est donné, comme « {h} »",
                    found.len()
                ),
                "nommez la couleur par son rôle de jeton : accent, ink…",
            ));
        }
    }

    // 10. Monotonie et source de la voix
    let mood_of = |s: &Value| {
        s.get("mood")
            .filter(|m| truthy(Some(m)))
            .map(js_string)
            .unwrap_or_else(|| theme.clone())
    };
    if strict_sync {
        if truthy(dir("audioTrack"))
            && truthy(spec.get("characters"))
            && !truthy(dir("voiceSource"))
        {
            out.push(film_check(
                Severity::Error,
                "VOICE_SOURCE_CONFLICT",
                "direction donne audioTrack et le film a des characters, sans voiceSource".into(),
                "écrivez voiceSource audioTrack dans direction",
            ));
        }
        if scenes.len() >= 10 {
            let moods = distinct(scenes.iter().map(|s| mood_of(s)));
            if moods.len() < 2 {
                out.push(film_check(
                    Severity::Error,
                    "MOOD_MONOTONY",
                    format!(
                        "les {} scènes ont toutes le même mood (« {} »)",
                        scenes.len(),
                        moods.first().cloned().unwrap_or_default()
                    ),
                    "alternez light-editorial, dark-editorial et warm-editorial",
                ));
            }
            let kinds: Vec<String> = scenes
                .iter()
                .map(|s| {
                    s.get("transition")
                        .and_then(|t| t.get("type"))
                        .filter(|t| truthy(Some(t)))
                        .map(js_string)
                        .unwrap_or_else(|| "default".into())
                })
                .collect();
            // À égalité, la première rencontrée, comme le tri stable du TypeScript.
            let mut top: Option<(usize, String)> = None;
            for k in distinct(kinds.iter().cloned()) {
                let n = kinds.iter().filter(|x| **x == k).count();
                if top.as_ref().is_none_or(|(m, _)| n > *m) {
                    top = Some((n, k));
                }
            }
            if let Some((n, k)) = top {
                if n as f64 / scenes.len() as f64 > 0.75 {
                    out.push(film_check(
                        Severity::Error,
                        "TRANSITION_MONOTONY",
                        format!(
                            "{}% des scènes ont la même transition (« {k} »)",
                            (n as f64 * 100.0 / scenes.len() as f64).round()
                        ),
                        "utilisez cut, fadeblack et smoothleft là où ils ont un sens",
                    ));
                }
            }
        }
    }
    if scenes.len() >= 6 {
        let moods = distinct(scenes.iter().map(|s| mood_of(s)));
        let bgs = distinct(scenes.iter().map(|s| visual_world_key(s)));
        if moods.len() == 1 && bgs.len() == 1 {
            let bg_label = match scenes[0].get("background") {
                Some(Value::Str(_)) => "solid".to_string(),
                Some(b) => b
                    .get("type")
                    .filter(|t| truthy(Some(t)))
                    .map(js_string)
                    .unwrap_or_else(|| "default".into()),
                None => "default".into(),
            };
            out.push(film_check(
                Severity::Warning,
                "VISUAL_MONOTONY",
                format!(
                    "les {} scènes ont le même mood (« {} ») et le même fond (« {} »)",
                    scenes.len(),
                    moods[0],
                    bg_label
                ),
                "changez d\'univers visuel d\'un acte à l\'autre",
            ));
        }
    }
    if !short.is_empty() {
        let more = if short.len() > 8 {
            format!(" et {} de plus", short.len() - 8)
        } else {
            String::new()
        };
        out.push(film_check(
            Severity::Warning,
            "NON_SPOKEN_SHORT",
            format!(
                "scènes sans voix de moins de 1,5 s : {}{more}",
                short.iter().take(8).cloned().collect::<Vec<_>>().join(", ")
            ),
            "bien pour un montage rapide ; sinon, donnez-leur 1,5 s ou plus, pour que l\'image se lise",
        ));
    }
    Some(out)
}

fn film_check(severity: Severity, code: &'static str, message: String, aide: &str) -> Check {
    Check {
        severity,
        code,
        scene: None,
        path: String::new(),
        message,
        aide: aide.into(),
    }
}

/// Comme le TypeScript : un film v6, des macros, du `content` ou des `triggers` sont d'abord traduits.
fn needs_v6(spec: &Value) -> bool {
    spec.get("$schema").and_then(Value::as_str) == Some("mde/v6")
        || truthy(spec.get("macros"))
        || match spec.get("scenes") {
            Some(Value::Arr(s)) => s.iter().any(|x| {
                x.get("content").is_some()
                    || matches!(x.get("triggers"), Some(Value::Arr(t)) if !t.is_empty())
            }),
            _ => false,
        }
}

/// `usesOf` : une scène faite de `layers`, ou d'un seul `use`.
fn uses_of(scene: &Value) -> bool {
    matches!(scene.get("layers"), Some(Value::Arr(_)))
        || matches!(scene.get("use"), Some(Value::Str(_)))
}

/// Parité TS `isRichWorldScene`: une scène avec calques, `use`, `scene-3d`, `scene-hdr`,
/// `customHtml` ou `customHtmlRef` est exemptée du faux positif `LONG_SCENE_MISSING_CUES`.
fn is_rich_world_scene(scene: &Value) -> bool {
    uses_of(scene)
        || truthy(scene.get("scene-3d"))
        || truthy(scene.get("scene-hdr"))
        || truthy(scene.get("customHtml"))
        || truthy(scene.get("customHtmlRef"))
}

/// Parité TS `visualWorldKey`: distingue les univers visuels 3D/HDR/calques/HTML
/// pour éviter un faux positif `VISUAL_MONOTONY`.
fn visual_world_key(scene: &Value) -> String {
    let bg_key = match scene.get("background") {
        Some(Value::Str(s)) => format!("solid:{s}"),
        Some(b) => b
            .get("type")
            .filter(|t| truthy(Some(t)))
            .map(js_string)
            .unwrap_or_else(|| "default".into()),
        None => "default".into(),
    };
    let mut parts = vec![bg_key];
    if let Some(u) = scene
        .get("use")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
    {
        parts.push(format!("use:{u}"));
    }
    if truthy(scene.get("customHtml")) {
        parts.push("html".into());
    }
    if let Some(r) = scene
        .get("customHtmlRef")
        .and_then(Value::as_str)
        .filter(|s| !s.is_empty())
    {
        parts.push(format!("ref:{r}"));
    }
    if let Some(Value::Arr(layers)) = scene.get("layers") {
        for l in layers {
            if let Some(u) = l
                .get("use")
                .and_then(Value::as_str)
                .filter(|s| !s.is_empty())
            {
                parts.push(format!("layer:{u}"));
            }
            if let Some(props) = l.get("props") {
                for k in [
                    "location",
                    "time",
                    "background",
                    "color",
                    "lieu",
                    "moment",
                    "fond",
                    "couleur",
                ] {
                    if let Some(v) = props.get(k) {
                        parts.push(format!("{k}:{}", js_string(v)));
                    }
                }
            }
        }
    }
    for wk in ["scene-3d", "scene-hdr"] {
        if let Some(w @ Value::Obj(_)) = scene.get(wk) {
            parts.push(wk.into());
            for k in [
                "location",
                "time",
                "background",
                "color",
                "lieu",
                "moment",
                "fond",
                "couleur",
            ] {
                if let Some(v) = w.get(k) {
                    parts.push(format!("{k}:{}", js_string(v)));
                }
            }
        }
    }
    parts.join("|")
}

fn layout_payload(scene: &Value, layout: &str) -> Option<&'static str> {
    let has_len = |v: Option<&Value>| match v {
        Some(Value::Arr(a)) => !a.is_empty(),
        Some(Value::Str(s)) => !s.is_empty(),
        _ => false,
    };
    let at = |a: &str, b: &str| scene.get(a).and_then(|x| x.get(b));
    let arch = |k: &str| at("archetypeData", k);
    let need = |ok: bool, field: &'static str| if ok { None } else { Some(field) };
    match layout {
        "flow-diagram" => need(has_len(at("flowDiagram", "sources")), "flowDiagram.sources"),
        "cycle-loop" => need(has_len(at("cycleLoop", "steps")), "cycleLoop.steps"),
        "timeline-rail" => need(
            has_len(at("timelineRail", "milestones")),
            "timelineRail.milestones",
        ),
        "comparison-arena" => need(
            has_len(at("comparisonArena", "items")),
            "comparisonArena.items",
        ),
        "code-evolution" => need(
            has_len(at("codeDiff", "beforeLines")) && has_len(at("codeDiff", "afterLines")),
            "codeDiff.beforeLines/afterLines",
        ),
        "code" => need(has_len(at("code", "lines")), "code.lines"),
        "decomposition-tree" => need(has_len(arch("branches")), "archetypeData.branches"),
        "before-after" => need(
            truthy(arch("before")) && truthy(arch("after")),
            "archetypeData.before/after",
        ),
        "comparison-matrix" => need(has_len(arch("rows")), "archetypeData.rows"),
        "migration-grid" => need(has_len(arch("items")), "archetypeData.items"),
        "hybrid-tool-cards" => need(has_len(arch("tools")), "archetypeData.tools"),
        "donut-breakdown" => need(
            has_len(at("content", "segments")) || has_len(arch("segments")),
            "content.segments",
        ),
        "video-overlay-card" => {
            let vo = first_truthy(&[scene.get("content"), scene.get("archetypeData")]);
            let g = |k: &str| truthy(vo.and_then(|v| v.get(k)));
            need(
                g("videoSrc") || g("src") || g("mediaRef"),
                "content.mediaRef/videoSrc",
            )
        }
        "metaphor-diagram" => {
            let md = first_truthy(&[scene.get("content"), scene.get("archetypeData")]);
            need(truthy(md.and_then(|m| m.get("kind"))), "content.kind")
        }
        _ => None,
    }
}

// ------------------------------------------------------------------ JavaScript, à l'identique

/// La vérité de JavaScript : `""`, `0`, `NaN`, `null`, `false` sont faux ; un objet ou un tableau est vrai.
fn truthy(v: Option<&Value>) -> bool {
    match v {
        None | Some(Value::Null) => false,
        Some(Value::Bool(b)) => *b,
        Some(Value::Num(n)) => *n != 0.0 && !n.is_nan(),
        Some(Value::Str(s)) => !s.is_empty(),
        Some(Value::Arr(_) | Value::Obj(_)) => true,
    }
}

/// `a || b || …` : la première valeur vraie.
fn first_truthy<'a>(vs: &[Option<&'a Value>]) -> Option<&'a Value> {
    vs.iter().copied().find(|v| truthy(*v)).flatten()
}

/// `a ?? b` : la valeur si elle n'est ni absente ni `null`.
fn nullish(v: Option<&Value>) -> Option<&Value> {
    v.filter(|x| !matches!(x, Value::Null))
}

/// `Number(v)`.
fn number(v: &Value) -> f64 {
    match v {
        Value::Num(n) => *n,
        Value::Bool(b) => f64::from(u8::from(*b)),
        Value::Null => 0.0,
        Value::Str(s) => {
            let t = s.trim();
            if t.is_empty() {
                0.0
            } else {
                t.parse().unwrap_or(f64::NAN)
            }
        }
        Value::Arr(a) if a.is_empty() => 0.0,
        Value::Arr(a) if a.len() == 1 => number(&a[0]),
        _ => f64::NAN,
    }
}

/// `String(v)`.
fn js_string(v: &Value) -> String {
    match v {
        Value::Str(s) => s.clone(),
        Value::Num(n) => crate::value::fmt_num(*n),
        Value::Bool(b) => b.to_string(),
        Value::Null => "null".into(),
        Value::Arr(a) => a.iter().map(js_string).collect::<Vec<_>>().join(","),
        Value::Obj(_) => "[object Object]".into(),
    }
}

fn text_or_empty(v: Option<&Value>) -> String {
    if truthy(v) {
        v.map(js_string).unwrap_or_default()
    } else {
        String::new()
    }
}

/// `normalizeText` : sans espaces aux bords, en minuscules, une seule espace entre les mots.
fn normalize(s: &str) -> String {
    s.split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

/// `collectStrings`, qui saute `icon`, `accentHex` et `color`.
fn collect_strings(v: Option<&Value>, out: &mut Vec<String>) {
    match v {
        Some(Value::Str(s)) => out.push(s.clone()),
        Some(Value::Arr(a)) => a.iter().for_each(|x| collect_strings(Some(x), out)),
        Some(Value::Obj(o)) => {
            for (k, x) in o {
                if !matches!(k.as_str(), "icon" | "accentHex" | "color") {
                    collect_strings(Some(x), out);
                }
            }
        }
        _ => {}
    }
}

fn distinct(it: impl Iterator<Item = String>) -> Vec<String> {
    let mut out: Vec<String> = vec![];
    for x in it {
        if !out.contains(&x) {
            out.push(x);
        }
    }
    out
}

fn word_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

/// `#[0-9a-fA-F]{6}\b`, dans l'ordre du texte.
fn hexes(s: &str) -> Vec<String> {
    let cs: Vec<char> = s.chars().collect();
    let mut out = vec![];
    let mut i = 0;
    while i < cs.len() {
        if cs[i] == '#'
            && i + 7 <= cs.len()
            && cs[i + 1..i + 7].iter().all(char::is_ascii_hexdigit)
            && cs.get(i + 7).is_none_or(|c| !word_char(*c))
        {
            out.push(cs[i..i + 7].iter().collect());
            i += 7;
        } else {
            i += 1;
        }
    }
    out
}

/// `STAGE_DIRECTION_RE` : le texte commence par une indication de plan.
fn stage_direction(s: &str) -> bool {
    const STARTS: [&str; 12] = [
        "ouverture sur",
        "comparaison visuelle",
        "visualisation spatiale",
        "plan large",
        "plan serré",
        "zoom sur",
        "transition vers",
        "vue aérienne",
        "schéma animé",
        "gros plan sur",
        "fondu vers",
        "caméra sur",
    ];
    let t = s
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase();
    // Le `\b` de JavaScript ne connaît que [A-Za-z0-9_] : après « serré », il faut une lettre ASCII.
    STARTS.iter().any(|p| {
        t.strip_prefix(p).is_some_and(|rest| {
            p.chars().last().is_some_and(word_char) != rest.chars().next().is_some_and(word_char)
        })
    })
}

/// `META_PROMPT_RE` : une consigne d'IA restée dans un texte visible. Renvoie ce qui a été trouvé.
fn meta_prompt(s: &str) -> Option<String> {
    let t: String = s
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase();
    const PLAIN: [&str; 11] = [
        "rythme éditorial",
        "3-6s par beat",
        "3–6s par beat",
        "placeholder",
        "motion studio",
        "living cinema",
        "editorial tech",
        "schéma 2d",
        "diagramme 2d",
        "rendu 3d",
        "flat vector",
    ];
    if let Some(p) = PLAIN.iter().find(|p| t.contains(*p)) {
        return Some((*p).to_string());
    }
    if t.contains("b-roll") {
        return Some("b-roll".into());
    }
    // \bTODO\b
    for (i, _) in t.match_indices("todo") {
        let before = t[..i].chars().last();
        let after = t[i + 4..].chars().next();
        if before.is_none_or(|c| !word_char(c)) && after.is_none_or(|c| !word_char(c)) {
            return Some("todo".into());
        }
    }
    // MDE\s*v\d
    for (i, _) in t.match_indices("mde") {
        let rest = t[i + 3..].trim_start();
        let mut it = rest.chars();
        if it.next() == Some('v') && it.next().is_some_and(|c| c.is_ascii_digit()) {
            return Some("mde v".into());
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn javascript_rules() {
        assert!(truthy(Some(&Value::Arr(vec![]))));
        assert!(!truthy(Some(&Value::Str(String::new()))));
        assert!(number(&Value::Str("abc".into())).is_nan());
        assert_eq!(number(&Value::Str(" 4 ".into())), 4.0);
        assert_eq!(normalize("  Bonjour\n  le Monde "), "bonjour le monde");
    }

    #[test]
    fn patterns() {
        assert_eq!(hexes("a #2563eb b #2563ebx #12345"), vec!["#2563eb"]);
        assert!(stage_direction("Zoom sur la carte"));
        assert!(!stage_direction("Zoomer sur la carte"));
        assert!(!stage_direction("Plan serré sur le visage"));
        assert!(stage_direction("Plan serrés"));
        assert_eq!(meta_prompt("le TODO reste").as_deref(), Some("todo"));
        assert_eq!(meta_prompt("todos"), None);
        assert_eq!(meta_prompt("fait avec MDE v5.2"), Some("mde v".into()));
        assert_eq!(
            meta_prompt("Motion\n  Studio"),
            Some("motion studio".into())
        );
    }
}
