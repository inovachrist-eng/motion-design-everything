//! `mde-lang` : compiler un film.mdsl, le vérifier, ou relire un film.json en texte MDE.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use ms_mde_lang::{compile_file, decompile, parse_json, to_json, Diag, Lang, Value};

const USAGE: &str = "Utilisation :
  mde-lang compile <film.mdsl> [-o film.json] [--map film.map.json] [--json]
      Écrit film.json (sur la sortie standard sans -o). --json : les erreurs en JSON.
  mde-lang check <film.mdsl> [--json]
      Dit seulement ce qui ne va pas. --json : sur la sortie standard.
  mde-lang decompile <film.json> [-o film.mdsl]
      Écrit le même film en texte MDE, et vérifie qu'il redonne exactement film.json.
  mde-lang mesure <film.json>...
      Compare la taille du JSON et du texte MDE, film par film.
  mde-lang explain <code>
      La règle derrière une erreur (doublon, type, prop-inconnue…), avec un exemple faux et un juste.
      Sans code : la liste des codes.
  --lang fr|en, ou la variable MDE_LANG : la langue des messages.";

const USAGE_EN: &str = "Usage:
  mde-lang compile <film.mdsl> [-o film.json] [--map film.map.json] [--json]
      Writes film.json (on the standard output without -o). --json: the errors in JSON.
  mde-lang check <film.mdsl> [--json]
      Only says what is wrong. --json: on the standard output.
  mde-lang decompile <film.json> [-o film.mdsl]
      Writes the same film as MDE text, and checks that it gives exactly film.json back.
  mde-lang mesure <film.json>...
      Compares the size of the JSON and of the MDE text, film by film.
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
        (Some("decompile"), Some(file)) => run_decompile(Path::new(file), opt("-o"), lang),
        (Some("mesure"), Some(_)) => run_measure(&files, lang),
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

fn run_decompile(file: &Path, out: Option<String>, lang: Lang) -> ExitCode {
    let text = match std::fs::read_to_string(file) {
        Ok(t) => t,
        Err(e) => {
            eprintln!(
                "{}",
                lang.say(&format!("impossible de lire {} : {e}", file.display()))
            );
            return ExitCode::from(1);
        }
    };
    let value = match parse_json(&text) {
        Ok(v) => v,
        Err(d) => {
            report(&d, &|_| Some(text.clone()), lang);
            return ExitCode::from(1);
        }
    };
    let mde = decompile(&value);
    // La garantie de la migration : le texte redonne exactement le même film.
    match parse_json(&mde) {
        Ok(back) if back.same(&value) => {}
        Ok(back) => {
            let where_ = value.first_difference(&back, "").unwrap_or_default();
            eprintln!(
                "{}",
                lang.say(&format!(
                    "le texte produit ne redonne pas le même film : {where_}"
                ))
            );
            return ExitCode::from(1);
        }
        Err(d) => {
            report(&d, &|_| Some(mde.clone()), lang);
            eprintln!(
                "{}",
                lang.say(
                    "le texte produit ne se relit pas : c'est un défaut de mde-lang, à signaler."
                )
            );
            return ExitCode::from(1);
        }
    }
    match out {
        Some(o) => {
            if let Err(e) = std::fs::write(&o, mde) {
                eprintln!("{}", lang.say(&format!("impossible d'écrire {o} : {e}")));
                return ExitCode::from(1);
            }
        }
        None => print!("{mde}"),
    }
    ExitCode::SUCCESS
}

fn run_measure(files: &[&String], lang: Lang) -> ExitCode {
    let (mut tj, mut tm, mut tc, mut tf) = (0usize, 0usize, 0usize, 0usize);
    // Les espaces en début de ligne coûtent peu de jetons : on compare aussi sans eux.
    let flat = |s: &str| s.lines().map(|l| l.trim_start().len() + 1).sum::<usize>();
    println!(
        "{:<52} {:>8} {:>8} {:>8} {:>9} {:>6}",
        "film", "json", "compact", "mde", "mde-plat", "gain"
    );
    for f in files {
        let Ok(text) = std::fs::read_to_string(f) else {
            eprintln!("{}", lang.say(&format!("impossible de lire {f} : ?")));
            continue;
        };
        let Ok(value) = parse_json(&text) else {
            eprintln!("{}", lang.say(&format!("{f} : pas un JSON valide")));
            continue;
        };
        let mde = decompile(&value);
        let compact = to_json(&value, false).len();
        let fl = flat(&mde);
        let gain = 100.0 * (1.0 - fl as f64 / compact as f64);
        let name: String = f
            .chars()
            .rev()
            .take(52)
            .collect::<Vec<_>>()
            .into_iter()
            .rev()
            .collect();
        println!(
            "{:<52} {:>8} {:>8} {:>8} {:>9} {:>5.0}%",
            name,
            text.len(),
            compact,
            mde.len(),
            fl,
            gain
        );
        tj += text.len();
        tc += compact;
        tm += mde.len();
        tf += fl;
    }
    println!(
        "{:<52} {:>8} {:>8} {:>8} {:>9} {:>5.0}%",
        "total",
        tj,
        tc,
        tm,
        tf,
        100.0 * (1.0 - tf as f64 / tc.max(1) as f64)
    );
    println!("En caractères. json : le fichier tel qu'il est écrit ; compact : sans aucun espace ; mde-plat : le texte MDE sans l'indentation.");
    println!("gain : mde-plat contre le JSON compact. En jetons, c'est une estimation : à mesurer avec chaque modèle visé.");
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
