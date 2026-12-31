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
    let ask_path = ask.path.clone();
    let (script, made) = tokio::task::spawn_blocking(move || {
        let roots: Vec<PathBuf> = std::iter::once(workspace.path)
            .chain(workspace.others)
            .filter_map(|r| std::fs::canonicalize(r).ok())
            .collect();
        let real = std::fs::canonicalize(&file)
            .map_err(|e| CoreError::NotFound(format!("{ask_path} : {e}")))?;
        if !roots.iter().any(|r| real.starts_with(r)) {
            return Err(CoreError::PathNotAllowed(ask_path));
        }
        // The promises of a film are read by the language, and never drawn.
        let script = Script::open_for_compile(&real).map_err(CoreError::Internal)?;
        let made = match is_film(&real) && script.faults.is_empty() {
            true => Some(script.make(&real).map_err(CoreError::Internal)?),
            false => None,
        };
        Ok::<_, CoreError>((script, made))
    })
    .await
    .map_err(|e| CoreError::Internal(e.to_string()))??;
    let lang = match ask.lang {
        Some(code) => code,
        None => s.queue.preferences().await?.language,
    };
    let mut said = answer(script.output(), Lang::from_code(&lang));
    said["made"] = serde_json::json!(made);
    Ok(Json(said))
}

fn to_serde_value(v: &ms_mde_lang::Value) -> serde_json::Value {
    match v {
        ms_mde_lang::Value::Null => serde_json::Value::Null,
        ms_mde_lang::Value::Bool(b) => serde_json::Value::Bool(*b),
        ms_mde_lang::Value::Num(n) => serde_json::Number::from_f64(*n)
            .map(serde_json::Value::Number)
            .unwrap_or(serde_json::Value::Null),
        ms_mde_lang::Value::Str(s) => serde_json::Value::String(s.clone()),
        ms_mde_lang::Value::Arr(a) => {
            serde_json::Value::Array(a.iter().map(to_serde_value).collect())
        }
        ms_mde_lang::Value::Obj(o) => {
            let mut map = serde_json::Map::with_capacity(o.len());
            for (k, x) in o {
                map.insert(k.clone(), to_serde_value(x));
            }
            serde_json::Value::Object(map)
        }
    }
}

/// `{ ok, film, diagnostics, checks }` : le film compilé quand il n'y a pas d'erreur, sinon ce qui ne va pas ;
/// `checks`, ce qu'Artistique refusera au rendu, à la ligne du .mdsl.
fn answer(out: &ms_mde_lang::Output, lang: Lang) -> serde_json::Value {
    let diagnostics: Vec<serde_json::Value> = out
        .diags
        .iter()
        .map(|d| to_serde_value(&d.to_value(lang)))
        .collect();
    let film = if out.ok() {
        to_serde_value(&out.value)
    } else {
        serde_json::Value::Null
    };
    // Ce que le rendu refusera, à la ligne du .mdsl ; n'empêche pas d'écrire le film.
    let checks = to_serde_value(&out.checks_value(lang));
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
