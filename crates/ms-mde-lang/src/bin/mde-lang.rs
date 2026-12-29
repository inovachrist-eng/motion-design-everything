//! `mde-lang` : compiler un film.mdsl, ou le vérifier.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use ms_mde_lang::{compile_file, to_json, Diag, Lang, Value};

const USAGE: &str = "Utilisation :
  mde-lang compile <film.mdsl> [-o film.json] [--map film.map.json] [--json]
      Écrit film.json (sur la sortie standard sans -o). --json : les erreurs en JSON.
  mde-lang check <film.mdsl> [--json]
      Dit seulement ce qui ne va pas. --json : sur la sortie standard.
  mde-lang explain <code>
      La règle derrière une erreur (doublon, type, prop-inconnue…), avec un exemple faux et un juste.
      Sans code : la liste des codes.
  --lang fr|en, ou la variable MDE_LANG : la langue des messages.";

const USAGE_EN: &str = "Usage:
  mde-lang compile <film.mdsl> [-o film.json] [--map film.map.json] [--json]
      Writes film.json (on the standard output without -o). --json: the errors in JSON.
  mde-lang check <film.mdsl> [--json]
      Only says what is wrong. --json: on the standard output.
  mde-lang explain <code>
      The rule behind an error (doublon, type, prop-inconnue…), with a wrong and a right example.
      Without a code: the list of codes.
  --lang fr|en, or the variable MDE_LANG: the language of the messages.";

/// `--lang`, puis MDE_LANG, puis la langue du système quand le terminal la donne.
fn language(asked: Option<String>) -> Lang {
    let code = asked
        .or_else(|| std::env::var("MDE_LANG").ok())
        .or_else(|| std::env::var("LC_ALL").ok())
        .or_else(|| std::env::var("LANG").ok());
    Lang::from_code(&code.unwrap_or_default())
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let flag = |name: &str| args.iter().any(|a| a == name);
    let opt = |name: &str| {
        args.iter()
            .position(|a| a == name)
            .and_then(|i| args.get(i + 1))
            .cloned()
    };
    let files: Vec<&String> = {
        let mut skip = false;
        args.iter()
            .skip(1)
            .filter(|a| {
                if skip {
                    skip = false;
                    return false;
                }
                if *a == "-o" || *a == "--map" || *a == "--lang" {
                    skip = true;
                    return false;
                }
                !a.starts_with("--")
            })
            .collect()
    };
    let lang = language(opt("--lang"));
    match (args.first().map(String::as_str), files.first()) {
        (Some("compile" | "check"), Some(file)) => {
            let check_only = args[0] == "check";
            run_compile(
                Path::new(file),
                check_only,
                opt("-o"),
                opt("--map"),
                flag("--json"),
                lang,
            )
        }
        (Some("explain"), code) => run_explain(code.map(|s| s.as_str()), lang),
        _ => {
            eprintln!("{}", if lang == Lang::En { USAGE_EN } else { USAGE });
            ExitCode::from(2)
        }
    }
}

fn report(diags: &[Diag], sources: &dyn Fn(&str) -> Option<String>, lang: Lang) {
    for d in diags {
        eprintln!("{}\n", d.render_in(sources(&d.file).as_deref(), lang));
    }
}

fn run_compile(
    file: &Path,
    check_only: bool,
    out: Option<String>,
    map: Option<String>,
    json: bool,
    lang: Lang,
) -> ExitCode {
    let output = match compile_file(file) {
        Ok(o) => o,
        Err(e) => {
            eprintln!(
                "{}",
                lang.say(&format!("impossible de lire {} : {e}", file.display()))
            );
            return ExitCode::from(1);
        }
    };
    let dir = file.parent().map(Path::to_path_buf).unwrap_or_default();
    let main_name = file
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let sources = |name: &str| -> Option<String> {
        let p: PathBuf = if name == main_name {
            file.to_path_buf()
        } else {
            dir.join(name)
        };
        std::fs::read_to_string(p).ok()
    };
    if json {
        let mut all = vec![];
        all.extend(output.diags.iter().map(|d| d.to_value(lang)));
        if let Value::Arr(checks) = output.checks_value(lang) {
            all.extend(checks);
        }
        // Avec check, rien d'autre ne sort : la réponse va là où un script la lit.
        let all = to_json(&Value::Arr(all), false);
        if check_only {
            println!("{all}");
        } else {
            eprintln!("{all}");
        }
    } else {
        report(&output.diags, &sources, lang);
        if !output.checks.is_empty() {
            eprintln!(
                "{}\n",
                lang.say("Vérification d'Artistique (règles du rendu) :")
            );
            report(&output.checks, &sources, lang);
        }
    }
    if !output.ok() {
        let n = output.diags.iter().filter(|d| d.is_error()).count();
        if !json {
            let s = if n > 1 { "s" } else { "" };
            eprintln!(
                "{}",
                lang.say(&format!("{n} erreur{s} : film.json n'est pas écrit."))
            );
        }
        return ExitCode::from(1);
    }
    let blocking = output.checks.iter().filter(|d| d.is_error()).count();
    if check_only {
        if blocking > 0 {
            if !json {
                let s = if blocking > 1 { "s" } else { "" };
                eprintln!("{}", lang.say(&format!("{blocking} problème{s} avant le rendu : le film s'écrit, mais ne se rendra pas tel quel.")));
            }
            return ExitCode::from(1);
        }
        if !json {
            eprintln!("{}", lang.say("Aucune erreur."));
        }
        return ExitCode::SUCCESS;
    }
    let text = to_json(&output.value, true) + "\n";
    if let Some(m) = map {
        if let Err(e) = std::fs::write(&m, to_json(&output.map_value(), true) + "\n") {
            eprintln!("{}", lang.say(&format!("impossible d'écrire {m} : {e}")));
            return ExitCode::from(1);
        }
    }
    match out {
        Some(o) => {
            if let Err(e) = std::fs::write(&o, text) {
                eprintln!("{}", lang.say(&format!("impossible d'écrire {o} : {e}")));
                return ExitCode::from(1);
            }
        }
        None => print!("{text}"),
    }
    ExitCode::SUCCESS
}

fn run_explain(code: Option<&str>, lang: Lang) -> ExitCode {
    let Some(code) = code else {
        for x in ms_mde_lang::explain::ALL {
            println!("{:<20} {}", x.code, x.rule_in(lang));
        }
        return ExitCode::SUCCESS;
    };
    match ms_mde_lang::explain::explain(code) {
        Some(x) => {
            println!(
                "[{}] {}\n\n{}\n{}\n\n{}\n{}",
                x.code,
                x.rule_in(lang),
                lang.say("Faux :"),
                indent(x.wrong),
                lang.say("Juste :"),
                indent(x.right)
            );
            ExitCode::SUCCESS
        }
        None => {
            eprintln!(
                "{}",
                lang.say(&format!(
                    "aucun code « {code} » ; « mde-lang explain » donne la liste"
                ))
            );
            ExitCode::FAILURE
        }
    }
}

fn indent(s: &str) -> String {
    s.lines()
        .map(|l| format!("  {l}"))
        .collect::<Vec<_>>()
        .join("\n")
}
