//! Le langage MDE : compile un `film.mdsl` du dossier des films, et écrit ce que le moteur lit.

use crate::{ApiError, AppState};
use axum::extract::State;
use axum::routing::post;
use axum::{Json, Router};
use ms_core::CoreError;
use ms_films::source::{is_film, Script};
use ms_mde_lang::Lang;
use serde::Deserialize;
use std::path::PathBuf;

pub fn routes() -> Router<AppState> {
    Router::new().route("/langage/compile", post(compile))
}

#[derive(Deserialize)]
struct Ask {
    /// Le chemin complet d'un fichier `.mdsl`, dans le dossier des films.
    path: String,
    /// La langue des messages : `en` ou `fr`. Sans elle, celle que la personne a choisie.
    lang: Option<String>,
}

async fn compile(
    State(s): State<AppState>,
    Json(ask): Json<Ask>,
) -> Result<Json<serde_json::Value>, ApiError> {
    let file = PathBuf::from(&ask.path);
    if file.extension().and_then(|e| e.to_str()) != Some("mdsl") {
        return Err(
            CoreError::Validation(format!("{} n'est pas un fichier .mdsl", ask.path)).into(),
        );
    }
    let workspace = s.queue.library().workspace();
    let roots: Vec<PathBuf> = std::iter::once(workspace.path)
        .chain(workspace.others)
        .filter_map(|r| std::fs::canonicalize(r).ok())
        .collect();
    let real = std::fs::canonicalize(&file)
        .map_err(|e| CoreError::NotFound(format!("{} : {e}", ask.path)))?;
    if !roots.iter().any(|r| real.starts_with(r)) {
        return Err(CoreError::PathNotAllowed(ask.path).into());
    }
    let (script, made) = tokio::task::spawn_blocking(move || {
        // The promises of a film are read by the language, and never drawn.
        let script = Script::open(&real)?;
        let made = match is_film(&real) && script.faults.is_empty() {
            true => Some(script.make(&real)?),
            false => None,
        };
        Ok::<_, String>((script, made))
    })
    .await
    .map_err(|e| CoreError::Internal(e.to_string()))?
    .map_err(CoreError::Internal)?;
    let lang = match ask.lang {
        Some(code) => code,
        None => s.queue.preferences().await?.language,
    };
    let mut said = answer(script.output(), Lang::from_code(&lang));
    said["made"] = serde_json::json!(made);
    Ok(Json(said))
}

/// `{ ok, film, diagnostics, checks }` : le film compilé quand il n'y a pas d'erreur, sinon ce qui ne va pas ;
/// `checks`, ce qu'Artistique refusera au rendu, à la ligne du .mdsl.
fn answer(out: &ms_mde_lang::Output, lang: Lang) -> serde_json::Value {
    let diagnostics: Vec<serde_json::Value> = out
        .diags
        .iter()
        .map(|d| {
            serde_json::from_str(&ms_mde_lang::to_json(&d.to_value(lang), false))
                .unwrap_or_default()
        })
        .collect();
    let film = if out.ok() {
        serde_json::from_str(&ms_mde_lang::to_json(&out.value, false)).unwrap_or_default()
    } else {
        serde_json::Value::Null
    };
    // Ce que le rendu refusera, à la ligne du .mdsl ; n'empêche pas d'écrire le film.
    let checks: serde_json::Value =
        serde_json::from_str(&ms_mde_lang::to_json(&out.checks_value(lang), false))
            .unwrap_or_default();
    serde_json::json!({ "ok": out.ok(), "film": film, "diagnostics": diagnostics, "checks": checks })
}

#[cfg(test)]
mod tests {
    use super::{answer, Lang};

    #[test]
    fn answers_with_the_film_or_the_errors() {
        let good = ms_mde_lang::compile_source("mde 5\nscene a 2s", "film.mdsl", None);
        let a = answer(&good, Lang::Fr);
        assert_eq!(a["ok"], true);
        assert_eq!(a["film"]["scenes"][0]["durationSec"], 2.0);
        let bad = ms_mde_lang::compile_source("fps 30\nfps 24", "film.mdsl", None);
        let b = answer(&bad, Lang::Fr);
        assert_eq!(b["ok"], false);
        assert_eq!(b["diagnostics"][0]["line"], 2.0);
        assert_eq!(b["diagnostics"][0]["code"], "duplicate");
        assert_eq!(
            answer(&bad, Lang::En)["diagnostics"][0]["message"],
            "\"fps\" is already given in this block"
        );
        assert_eq!(b["checks"], serde_json::json!([]));
    }

    #[test]
    fn says_what_the_render_will_refuse_at_its_line() {
        let dir = std::env::temp_dir().join("ms-api-langage-checks");
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("film.mdsl");
        std::fs::write(
            &path,
            "mde 5\nscene a \"Un\" 4s { voiceover \"Bonjour.\" }\nscene a \"Deux\" 4s { voiceover \"Salut.\" }\n",
        )
        .unwrap();
        let a = answer(&ms_mde_lang::compile_file(&path).unwrap(), Lang::Fr);
        assert_eq!(a["ok"], true);
        let dup = a["checks"]
            .as_array()
            .unwrap()
            .iter()
            .find(|c| c["code"] == "DUPLICATE_SCENE_ID")
            .expect("l'id répété est signalé");
        assert_eq!(dup["line"], 3.0);
        assert_eq!(dup["stage"], "render");
    }
}
