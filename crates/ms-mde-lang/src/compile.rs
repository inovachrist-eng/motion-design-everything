//! Du texte MDE à film.json.
//!
//! Un film s'écrit en `.mdsl`, jamais en JSON : film.json est la forme interne que ce fichier fabrique. Les raccourcis
//! (`scene`, `layer`, `object`, `keyframe`…), des valeurs nommées (`let`), des modèles réutilisables
//! (`template` / `include`), des boucles (`for`), des unités (`4s`, `20cm`, `90deg`)
//! et des calculs (`($i * 0.5s)`). Le résultat est toujours le film.json que les moteurs lisent.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use crate::diag::{suggest, Diag, Severity};
use crate::expr::{self, ExprError};
use crate::lexer::{lex, Dim, Tok, Token, Unit};
use crate::types::{self, Ty};
use crate::value::{join_key, Value};

pub struct Output {
    pub value: Value,
    pub diags: Vec<Diag>,
    /// Pour chaque élément de film.json, la ligne du texte qui l'a écrit : `scenes[0].layers[1]` → `film.mdsl:12:3`.
    pub map: Vec<(String, String)>,
    /// La vérification d'Artistique (`artistique::validate`), à la ligne qui a écrit chaque élément.
    /// Elle n'empêche pas d'écrire film.json : `ok()` ne regarde que `diags`.
    pub checks: Vec<Diag>,
}

impl Output {
    /// La vérification d'Artistique en JSON : chaque problème porte `"stage": "render"`,
    /// pour qu'on ne le prenne pas pour une erreur du langage.
    pub fn checks_value(&self, lang: crate::Lang) -> Value {
        Value::Arr(
            self.checks
                .iter()
                .map(|d| match d.to_value(lang) {
                    Value::Obj(mut o) => {
                        o.push(("stage".into(), Value::Str("render".into())));
                        Value::Obj(o)
                    }
                    v => v,
                })
                .collect(),
        )
    }

    pub fn ok(&self) -> bool {
        !self.diags.iter().any(Diag::is_error)
    }

    pub fn map_value(&self) -> Value {
        Value::Obj(
            self.map
                .iter()
                .map(|(p, l)| (p.clone(), Value::Str(l.clone())))
                .collect(),
        )
    }

    /// La ligne du texte qui a écrit ce chemin de film.json, ou celle de son parent le plus proche.
    pub fn locate(&self, path: &str) -> Option<&str> {
        let mut p = path.to_string();
        loop {
            if let Some((_, l)) = self.map.iter().find(|(k, _)| *k == p) {
                return Some(l);
            }
            let cut = p.rfind(['.', '['])?;
            p.truncate(cut);
        }
    }
}

/// Mots qui commencent une instruction partout.
pub const UNIVERSAL: [&str; 7] = ["let", "template", "include", "for", "if", "else", "match"];
pub const ROOT_WORDS: [&str; 8] = [
    "mde", "scene", "asset", "data", "default", "import", "extern", "promise",
];
pub const SCENE_WORDS: [&str; 2] = ["layer", "cue"];
pub const PROPS3D_WORDS: [&str; 5] = ["object", "swarm", "light", "waypoint", "shake"];
pub const KEYED_WORDS: [&str; 1] = ["keyframe"];
/// Dans un calque, ces clés vont au calque ; toutes les autres vont dans ses `props`.
pub const LAYER_KEYS: [&str; 5] = ["place", "margin", "style", "from", "to"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Root,
    Scene,
    /// Le corps d'un `layer` : les clés de calque et les props mêlées.
    Layer {
        three_d: bool,
    },
    /// Les props d'un calque `scene-3d` ou `scene-hdr`.
    Props3d,
    /// Un objet ou une nuée : accepte `keyframe`.
    Keyed,
    Generic,
}

impl Kind {
    pub fn words(self) -> Vec<&'static str> {
        let mut w: Vec<&str> = UNIVERSAL.to_vec();
        match self {
            Kind::Root => w.extend(ROOT_WORDS),
            Kind::Scene => w.extend(SCENE_WORDS),
            Kind::Layer { three_d: true } | Kind::Props3d => w.extend(PROPS3D_WORDS),
            Kind::Keyed => w.extend(KEYED_WORDS),
            _ => {}
        }
        w
    }
}

pub fn is_3d(use_: &str) -> bool {
    use_ == "scene-3d" || use_ == "scene-hdr"
}

pub fn expected_dim(key: &str) -> Option<Dim> {
    match key {
        "durationSec" | "atSec" | "duration" | "duree" | "from" | "to" | "at" | "start" | "end"
        | "fadeIn" | "fadeOut" | "fadeSec" | "minDuration" | "maxDuration" => Some(Dim::Time),
        "size" | "position" | "lookAt" | "water" => Some(Dim::Length),
        "rotate" => Some(Dim::Angle),
        _ => None,
    }
}

fn dim_name(d: Dim) -> &'static str {
    match d {
        Dim::Time => "une durée (s, ms, min)",
        Dim::Length => "une longueur (m, cm, mm)",
        Dim::Angle => "un angle (deg, rad)",
        Dim::Level => "un niveau en décibels (dB)",
    }
}

type Obj = Vec<(String, Value)>;

struct File {
    name: String,
    dir: Option<PathBuf>,
    toks: Vec<Token>,
}

/// Un paramètre de `template` ou une prop d'`extern` : son nom, sa valeur par défaut, son type.
#[derive(Clone)]
struct Param {
    name: String,
    default: Option<Value>,
    ty: Option<Ty>,
    /// Tel qu'écrit, pour l'aide : `taille: number 40..200 = 120`.
    spec: String,
}

/// Les paramètres, comme on les écrit : `texte: text, taille: number 40..200 = 120`.
fn signature(params: &[Param]) -> String {
    if params.is_empty() {
        return "aucun".into();
    }
    params
        .iter()
        .map(|p| p.spec.clone())
        .collect::<Vec<_>>()
        .join(", ")
}

struct Macro {
    params: Vec<Param>,
    file: usize,
    start: usize,
    end: usize,
}

/// Ce qu'un composant accepte : `extern ./titre.tsx { texte: text, couleur: color = #fff }`.
struct Extern {
    params: Vec<Param>,
}

/// Un nom déclaré dans le film, pour signaler ceux qu'on ne lit jamais.
struct Declared {
    what: &'static str,
    name: String,
    file: usize,
    line: u32,
    col: u32,
}

#[derive(Clone, Copy)]
struct Cur {
    f: usize,
    pos: usize,
    end: usize,
}

/// Où va une clé écrite dans un bloc.
enum Sink<'a> {
    Obj(&'a mut Obj),
    Layer {
        layer: &'a mut Obj,
        props: &'a mut Obj,
        props_given: &'a mut bool,
    },
}

impl Sink<'_> {
    /// L'objet qui reçoit `key`, et son chemin relatif.
    fn route(&mut self, key: &str, path: &str) -> (&mut Obj, String) {
        match self {
            Sink::Obj(o) => (o, path.to_string()),
            Sink::Layer { layer, props, .. } => {
                if LAYER_KEYS.contains(&key) {
                    (layer, path.to_string())
                } else {
                    (props, join_key(path, "props"))
                }
            }
        }
    }
}

struct Parsed {
    v: Value,
    unit: Option<Unit>,
    line: u32,
    col: u32,
    /// Un mot écrit sans guillemets, qui reste du texte : `studio`, `Bonjour`.
    bare: bool,
}

pub struct Compiler {
    files: Vec<File>,
    diags: Vec<Diag>,
    map: Vec<(String, String)>,
    macros: HashMap<String, Macro>,
    scopes: Vec<HashMap<String, Value>>,
    imported: HashSet<PathBuf>,
    default_scene: Option<(Obj, Cur)>,
    default_layers: Vec<(String, Obj)>,
    default_object: Option<(Obj, Cur)>,
    beats: Vec<(String, f64)>,
    depth: usize,
    externs: HashMap<String, Extern>,
    /// Les noms lus avec `$`, les modèles inclus, les composants utilisés.
    used: RefCell<HashSet<String>>,
    declared: Vec<Declared>,
    /// Les clés venues d'un `..$base` : une clé écrite ensuite les remplace sans doublon.
    soft: HashSet<(usize, String)>,
    /// `film.promises.mdsl` : seul fichier où `promise` s'écrit.
    promises_mode: bool,
    /// Un `.mdsl` ne s'écrit pas en JSON. Faux seulement pour relire un film.json fabriqué.
    no_json: bool,
    /// Les fichiers dont on a déjà dit qu'ils sont en JSON : une fois suffit.
    json_said: HashSet<usize>,
}

pub fn compile_source(text: &str, file_name: &str, dir: Option<&Path>) -> Output {
    let mut c = Compiler {
        files: vec![],
        diags: vec![],
        map: vec![],
        macros: HashMap::new(),
        scopes: vec![HashMap::new()],
        imported: HashSet::new(),
        default_scene: None,
        default_layers: vec![],
        default_object: None,
        beats: vec![],
        depth: 0,
        externs: HashMap::new(),
        used: RefCell::new(HashSet::new()),
        declared: vec![],
        soft: HashSet::new(),
        promises_mode: file_name.ends_with(".promises.mdsl"),
        no_json: file_name.ends_with(".mdsl"),
        json_said: HashSet::new(),
    };
    let f = c.add_file(text, file_name, dir);
    let end = c.files[f].toks.len() - 1;
    let mut cur = Cur { f, pos: 0, end };
    let mut root: Obj = vec![];
    c.skip_newlines(&mut cur);
    if c.tok(&cur) == &Tok::LBrace {
        // Un film.json fabriqué, relu tel quel. Dans un .mdsl, c'est une erreur.
        c.refuse_json(&cur, None);
        cur.pos += 1;
        c.block(&mut cur, &mut Sink::Obj(&mut root), Kind::Root, "", true);
        c.skip_separators(&mut cur);
        if c.tok(&cur) != &Tok::Eof {
            c.error_at(
                &cur,
                "end-expected",
                "du texte suit l'accolade qui ferme le film".into(),
                None,
            );
        }
    } else {
        c.block(&mut cur, &mut Sink::Obj(&mut root), Kind::Root, "", false);
    }
    c.apply_defaults(&mut root);
    c.resolve_beats(&mut root);
    c.check_externs(&root);
    c.fill_externs(&mut root);
    if c.no_json && !c.promises_mode {
        let mut film = Value::Obj(root);
        let done = crate::words::to_engine(&mut film);
        for f in done.faults {
            c.diag_at(&f.path, Severity::Error, f.code, f.message, f.aide);
        }
        c.rename_map(&done.renamed);
        root = match film {
            Value::Obj(o) => o,
            _ => vec![],
        };
    }
    c.report_unused(&root);
    let mut seen = HashSet::new();
    c.diags
        .retain(|d| seen.insert((d.file.clone(), d.line, d.col, d.code, d.message.clone())));
    Output {
        value: Value::Obj(root),
        diags: c.diags,
        map: c.map,
        checks: vec![],
    }
}

/// Les problèmes qu'Artistique trouve dans le film, placés à la ligne qui les a écrits.
fn artistique_checks(out: &Output, file_name: &str) -> Vec<Diag> {
    let is_film = matches!(out.value.get("scenes"), Some(Value::Arr(_)))
        && out
            .value
            .get("$schema")
            .and_then(Value::as_str)
            .is_none_or(|s| s == "mde/v5");
    if !is_film {
        return vec![];
    }
    let Some(found) = crate::artistique::validate(&out.value) else {
        return vec![];
    };
    found
        .into_iter()
        .map(|c| {
            let at = out.locate(&c.path).unwrap_or("");
            let mut parts = at.rsplitn(3, ':');
            let col = parts.next().and_then(|x| x.parse().ok()).unwrap_or(1);
            let line = parts.next().and_then(|x| x.parse().ok()).unwrap_or(1);
            let file = parts
                .next()
                .filter(|f| !f.is_empty())
                .unwrap_or(file_name)
                .to_string();
            Diag {
                severity: c.severity,
                code: c.code,
                message: c.message,
                aide: Some(c.aide),
                file,
                line,
                col,
            }
        })
        .collect()
}

/// Compile un fichier `.mdsl` : ses `import` sont lus à partir de son dossier, et les promesses
/// de `<nom>.promises.mdsl`, à côté, sont vérifiées sur le film.
pub fn compile_file(path: &Path) -> std::io::Result<Output> {
    Ok(compile_text(&std::fs::read_to_string(path)?, path))
}

/// La même chose pour un texte qui n'est pas encore écrit dans ce fichier.
pub fn compile_text(text: &str, path: &Path) -> Output {
    let name = path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default();
    let mut out = compile_source(text, &name, path.parent());
    if let Some(stem) = name
        .strip_suffix(".mdsl")
        .filter(|s| !s.ends_with(".promises"))
    {
        let promised = path.with_file_name(format!("{stem}.promises.mdsl"));
        if let Ok(ptext) = std::fs::read_to_string(&promised) {
            let pname = format!("{stem}.promises.mdsl");
            let p = compile_source(&ptext, &pname, path.parent());
            let broken = crate::promises::check(&out.value, &p);
            out.diags.extend(p.diags);
            out.diags.extend(broken);
        }
    }
    if out.ok() && !name.ends_with(".promises.mdsl") {
        out.checks = artistique_checks(&out, &name);
    }
    out
}

impl Compiler {
    fn add_file(&mut self, text: &str, name: &str, dir: Option<&Path>) -> usize {
        let toks = lex(text, name, &mut self.diags);
        self.files.push(File {
            name: name.into(),
            dir: dir.map(Path::to_path_buf),
            toks,
        });
        self.files.len() - 1
    }

    fn tok(&self, c: &Cur) -> &Tok {
        if c.pos >= c.end {
            return &Tok::Eof;
        }
        &self.files[c.f].toks[c.pos].tok
    }

    fn token(&self, c: &Cur) -> &Token {
        let toks = &self.files[c.f].toks;
        &toks[c.pos.min(c.end).min(toks.len() - 1)]
    }

    fn peek(&self, c: &Cur, n: usize) -> &Tok {
        let p = Cur {
            pos: c.pos + n,
            ..*c
        };
        self.tok(&p)
    }

    /// Cette instruction ouvre-t-elle un bloc `{` avant la fin de la ligne ?
    fn line_opens_block(&self, c: &Cur) -> bool {
        let mut p = *c;
        p.pos += 1;
        loop {
            match self.tok(&p) {
                Tok::LBrace => return true,
                Tok::Newline | Tok::Semi | Tok::Comma | Tok::RBrace | Tok::Eof => return false,
                _ => p.pos += 1,
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn diag(
        &mut self,
        sev: Severity,
        f: usize,
        line: u32,
        col: u32,
        code: &'static str,
        message: String,
        aide: Option<String>,
    ) {
        let file = self.files[f].name.clone();
        self.diags.push(Diag {
            severity: sev,
            code,
            message,
            aide,
            file,
            line,
            col,
        });
    }

    fn error_at(&mut self, c: &Cur, code: &'static str, message: String, aide: Option<String>) {
        let (l, co) = {
            let t = self.token(c);
            (t.line, t.col)
        };
        self.diag(Severity::Error, c.f, l, co, code, message, aide);
    }

    fn skip_newlines(&self, c: &mut Cur) {
        while self.tok(c) == &Tok::Newline {
            c.pos += 1;
        }
    }

    fn skip_separators(&self, c: &mut Cur) {
        while matches!(self.tok(c), Tok::Newline | Tok::Semi | Tok::Comma) {
            c.pos += 1;
        }
    }

    fn at_statement_end(&self, c: &Cur) -> bool {
        matches!(
            self.tok(c),
            Tok::Newline | Tok::Semi | Tok::Comma | Tok::RBrace | Tok::Eof
        )
    }

    /// Saute jusqu'à la fin de l'instruction, en respectant les blocs ouverts.
    fn skip_statement(&self, c: &mut Cur) {
        let mut depth = 0i32;
        loop {
            match self.tok(c) {
                Tok::Eof => return,
                Tok::LBrace | Tok::LBrack | Tok::LParen => depth += 1,
                Tok::RBrace | Tok::RBrack | Tok::RParen => {
                    if depth == 0 {
                        return;
                    }
                    depth -= 1;
                }
                Tok::Newline | Tok::Semi | Tok::Comma if depth == 0 => return,
                _ => {}
            }
            c.pos += 1;
        }
    }

    /// L'indice du `}` qui ferme le `{` situé en `open`.
    fn matching(&self, c: &Cur, open: usize) -> Option<usize> {
        let toks = &self.files[c.f].toks;
        let mut depth = 0i32;
        for (i, t) in toks.iter().enumerate().take(c.end).skip(open) {
            match t.tok {
                Tok::LBrace => depth += 1,
                Tok::RBrace => {
                    depth -= 1;
                    if depth == 0 {
                        return Some(i);
                    }
                }
                _ => {}
            }
        }
        None
    }

    fn record(&mut self, path: &str, line: u32, col: u32, f: usize) {
        if !path.is_empty() {
            self.map.push((
                path.to_string(),
                format!("{}:{line}:{col}", self.files[f].name),
            ));
        }
    }

    /// Un film écrit en JSON est refusé, une fois par fichier : la suite se lit quand même, pour dire les autres erreurs.
    fn refuse_json(&mut self, at: &Cur, key: Option<&str>) {
        if !self.no_json || !self.json_said.insert(at.f) {
            return;
        }
        let aide = match key {
            Some(k) => format!("écrivez « {k} valeur », sans deux-points ni guillemets autour de la clé"),
            None => "enlevez cette accolade et celle de la fin, puis écrivez un réglage par ligne : fps 30".into(),
        };
        self.error_at(
            at,
            "json",
            "un film .mdsl ne s'écrit pas en JSON".into(),
            Some(aide),
        );
    }

    // ---------------------------------------------------------------- blocs

    /// Lit des instructions jusqu'à `}` (si `closing`) ou jusqu'à la fin de `c`.
    fn block(&mut self, c: &mut Cur, sink: &mut Sink, kind: Kind, path: &str, closing: bool) {
        let open = (c.pos.saturating_sub(1), *c);
        if kind != Kind::Root {
            self.scopes.push(HashMap::new());
        }
        loop {
            self.skip_separators(c);
            match self.tok(c) {
                Tok::RBrace => {
                    if closing {
                        c.pos += 1;
                        break;
                    }
                    self.error_at(
                        c,
                        "brace",
                        "accolade fermante « } » en trop".into(),
                        Some("supprimez-la, ou ouvrez le bloc qu'elle ferme".into()),
                    );
                    c.pos += 1;
                }
                Tok::Eof => {
                    if closing {
                        let oc = Cur {
                            pos: open.0,
                            ..open.1
                        };
                        self.error_at(
                            &oc,
                            "brace",
                            "ce bloc n'est jamais fermé".into(),
                            Some("ajoutez « } » à la fin du bloc".into()),
                        );
                    }
                    break;
                }
                _ => {
                    let before = c.pos;
                    self.statement(c, sink, kind, path);
                    if !self.at_statement_end(c) {
                        self.error_at(
                            c,
                            "end-expected",
                            "fin de ligne attendue ici".into(),
                            Some("une instruction par ligne, ou séparées par « ; »".into()),
                        );
                        self.skip_statement(c);
                    }
                    if c.pos == before {
                        c.pos += 1;
                    }
                }
            }
        }
        if kind != Kind::Root {
            self.scopes.pop();
        }
    }

    fn statement(&mut self, c: &mut Cur, sink: &mut Sink, kind: Kind, path: &str) {
        let start = *c;
        let (line, col) = {
            let t = self.token(c);
            (t.line, t.col)
        };
        let key = match self.tok(c).clone() {
            Tok::Word(w) if w.starts_with("..") && w.len() > 2 => {
                self.spread(c, sink, path, &w);
                return;
            }
            Tok::Word(w) => {
                // Une clé nommée comme un mot du langage s'écrit entre guillemets.
                if self.peek(c, 1) != &Tok::Colon && self.keyword(c, sink, kind, path, &w) {
                    return;
                }
                w
            }
            Tok::Str(s) => s,
            other => {
                let what = match other {
                    Tok::Num(..) => "un nombre",
                    Tok::LBrace => "« { »",
                    Tok::LBrack => "« [ »",
                    _ => "ce signe",
                };
                self.error_at(
                    c,
                    "key-expected",
                    format!("une clé est attendue, pas {what}"),
                    Some("écrivez « nom valeur », par exemple « fps 30 »".into()),
                );
                self.skip_statement(c);
                return;
            }
        };
        c.pos += 1;
        if self.tok(c) == &Tok::Colon {
            self.refuse_json(&start, Some(&key));
            c.pos += 1;
            self.skip_newlines(c);
        }
        // Les mots d'un calque sont anglais : `de 2s` deviendrait en silence une prop du composant.
        if let Sink::Layer { .. } = sink {
            let english = match key.as_str() {
                "marge" => Some("margin"),
                "de" => Some("from"),
                "a" => Some("to"),
                _ => None,
            };
            if let Some(en) = english {
                self.error_at(
                    &start,
                    "english-only",
                    format!("« {key} » n'est pas un mot de film.mdsl"),
                    Some(format!(
                        "les mots du langage sont anglais : écrivez « {en} » ; une prop nommée {key} s'écrit dans props {{ … }}"
                    )),
                );
            }
        }
        // `props { … }` dans un calque : les props écrites à part.
        if let Sink::Layer {
            props, props_given, ..
        } = sink
        {
            if key == "props" && self.tok(c) == &Tok::LBrace {
                c.pos += 1;
                **props_given = true;
                let three_d = matches!(kind, Kind::Layer { three_d: true });
                let p = join_key(path, "props");
                self.block(
                    c,
                    &mut Sink::Obj(props),
                    if three_d {
                        Kind::Props3d
                    } else {
                        Kind::Generic
                    },
                    &p,
                    true,
                );
                return;
            }
        }
        let child = {
            let (_, base) = sink.route(&key, path);
            join_key(&base, &key)
        };
        let values = self.values(c, &child);
        if values.is_empty() {
            self.error_at(
                c,
                "missing-value",
                format!("« {key} » n'a pas de valeur"),
                Some(format!("écrivez « {key} valeur » sur la même ligne")),
            );
            return;
        }
        for p in &values {
            self.check_dim(&key, p, start.f);
            if p.unit == Some(Unit::Beat) {
                if let Value::Num(n) = p.v {
                    self.beats.push((child.clone(), n));
                }
            }
        }
        let list_of_uses = self.promises_mode && (key == "uses" || key == "never-uses");
        if values.len() >= 2 && values.iter().all(|p| p.bare) && !list_of_uses {
            let words: Vec<String> = values
                .iter()
                .filter_map(|p| match &p.v {
                    Value::Str(s) => Some(s.clone()),
                    _ => None,
                })
                .collect();
            let (l, co) = (values[0].line, values[0].col);
            self.diag(
                Severity::Warning,
                start.f,
                l,
                co,
                "unquoted-words",
                format!(
                    "« {key} » reçoit une liste de {} mots, pas un texte",
                    words.len()
                ),
                Some(format!(
                    "pour un texte : {key} \"{}\" ; pour une liste voulue : {key} [{}]",
                    words.join(" "),
                    words.join(", ")
                )),
            );
        }
        let value = if values.len() == 1 {
            values
                .into_iter()
                .next()
                .map(|p| p.v)
                .unwrap_or(Value::Null)
        } else {
            Value::Arr(values.into_iter().map(|p| p.v).collect())
        };
        self.record(&child, line, col, start.f);
        let (obj, _) = sink.route(&key, path);
        self.insert(obj, key, value, &start, line, col);
    }

    /// Les valeurs qui suivent une clé, jusqu'à la fin de la ligne.
    fn values(&mut self, c: &mut Cur, path: &str) -> Vec<Parsed> {
        let mut out = vec![];
        while !self.at_statement_end(c) {
            let p = if out.is_empty() {
                path.to_string()
            } else {
                format!("{path}[{}]", out.len())
            };
            match self.value(c, &p) {
                Some(v) => out.push(v),
                None => {
                    self.skip_statement(c);
                    break;
                }
            }
        }
        out
    }

    fn insert(&mut self, obj: &mut Obj, key: String, value: Value, c: &Cur, line: u32, col: u32) {
        let addr = obj as *const Obj as usize;
        if self.soft.remove(&(addr, key.clone())) {
            // Venue d'un `..$base` : la clé écrite l'emporte.
            if let Some(slot) = obj.iter_mut().find(|(k, _)| *k == key) {
                slot.1 = value;
            }
            return;
        }
        if obj.iter().any(|(k, _)| *k == key) {
            self.diag(
                Severity::Error,
                c.f,
                line,
                col,
                "duplicate",
                format!("« {key} » est déjà donné dans ce bloc"),
                Some("gardez une seule ligne, ou utilisez un tableau [ … ]".into()),
            );
            return;
        }
        obj.push((key, value));
    }

    /// Ajoute `value` au tableau `key` (créé au besoin). Renvoie l'indice.
    fn push(&mut self, obj: &mut Obj, key: &str, value: Value, c: &Cur) -> usize {
        match obj.iter_mut().find(|(k, _)| k == key) {
            Some((_, Value::Arr(a))) => {
                a.push(value);
                a.len() - 1
            }
            Some(_) => {
                self.error_at(
                    c,
                    "not-a-list",
                    format!("« {key} » est déjà donné et n'est pas une liste"),
                    None,
                );
                0
            }
            None => {
                obj.push((key.to_string(), Value::Arr(vec![value])));
                0
            }
        }
    }

    fn check_dim(&mut self, key: &str, p: &Parsed, f: usize) {
        if let (Some(want), Some(u)) = (expected_dim(key), p.unit) {
            if u.dim() != want {
                self.diag(
                    Severity::Warning,
                    f,
                    p.line,
                    p.col,
                    "unit",
                    format!(
                        "« {key} » attend {}, pas {}",
                        dim_name(want),
                        dim_name(u.dim())
                    ),
                    None,
                );
            }
        }
    }

    // --------------------------------------------------------------- valeurs

    fn value(&mut self, c: &mut Cur, path: &str) -> Option<Parsed> {
        if self.tok(c) == &Tok::Word("match".into())
            && !matches!(
                self.peek(c, 1),
                Tok::LBrace | Tok::Newline | Tok::Eof | Tok::Comma | Tok::Semi | Tok::RBrace
            )
        {
            return self.match_value(c, path);
        }
        let t = self.token(c).clone();
        let (line, col) = (t.line, t.col);
        let mk = |v, unit| {
            Some(Parsed {
                v,
                unit,
                line,
                col,
                bare: false,
            })
        };
        match t.tok {
            Tok::Str(s) => {
                c.pos += 1;
                mk(Value::Str(s), None)
            }
            Tok::Num(n, u) => {
                c.pos += 1;
                mk(Value::Num(n), u)
            }
            Tok::Word(w) => {
                c.pos += 1;
                let v = match w.as_str() {
                    "true" => Value::Bool(true),
                    "false" => Value::Bool(false),
                    "null" => Value::Null,
                    _ if w.starts_with('$') => {
                        let at = Cur {
                            pos: c.pos - 1,
                            ..*c
                        };
                        match self.variable(&w) {
                            Ok(v) => v,
                            Err((m, a)) => {
                                self.error_at(&at, "unknown-name", m, a);
                                Value::Null
                            }
                        }
                    }
                    _ => Value::Str(w.clone()),
                };
                let bare =
                    matches!(v, Value::Str(_)) && w.chars().next().is_some_and(char::is_alphabetic);
                Some(Parsed {
                    v,
                    unit: None,
                    line,
                    col,
                    bare,
                })
            }
            Tok::LBrace => {
                c.pos += 1;
                let mut o = vec![];
                self.block(c, &mut Sink::Obj(&mut o), Kind::Generic, path, true);
                mk(Value::Obj(o), None)
            }
            Tok::LBrack => {
                c.pos += 1;
                let mut a = vec![];
                loop {
                    while matches!(self.tok(c), Tok::Newline | Tok::Comma) {
                        c.pos += 1;
                    }
                    match self.tok(c) {
                        Tok::RBrack => {
                            c.pos += 1;
                            break;
                        }
                        Tok::Eof | Tok::RBrace => {
                            self.error_at(
                                c,
                                "bracket",
                                "ce tableau n'est jamais fermé".into(),
                                Some("ajoutez « ] »".into()),
                            );
                            break;
                        }
                        _ => {
                            let p = format!("{path}[{}]", a.len());
                            match self.value(c, &p) {
                                Some(v) => a.push(v.v),
                                None => {
                                    c.pos += 1;
                                }
                            }
                        }
                    }
                }
                mk(Value::Arr(a), None)
            }
            Tok::LParen => {
                let open = c.pos;
                let toks = &self.files[c.f].toks;
                let mut depth = 0;
                let mut close = None;
                for (i, t) in toks.iter().enumerate().take(c.end).skip(open) {
                    match t.tok {
                        Tok::LParen => depth += 1,
                        Tok::RParen => {
                            depth -= 1;
                            if depth == 0 {
                                close = Some(i);
                                break;
                            }
                        }
                        _ => {}
                    }
                }
                let Some(close) = close else {
                    self.error_at(c, "parenthese", "parenthèse jamais fermée".into(), None);
                    c.pos = c.end;
                    return None;
                };
                let inner: Vec<Token> = toks[open + 1..close].to_vec();
                c.pos = close + 1;
                let unit = match inner.as_slice() {
                    [Token {
                        tok: Tok::Num(_, u),
                        ..
                    }] => *u,
                    _ => None,
                };
                let (scopes, used) = (&self.scopes, &self.used);
                let mut lookup = |name: &str, at: usize| -> Result<Value, ExprError> {
                    lookup_var(scopes, used, name).map_err(|(m, a)| ExprError {
                        at,
                        message: m,
                        aide: a,
                    })
                };
                match expr::eval(&inner, &mut lookup) {
                    Ok(v) => mk(v, unit),
                    Err(e) => {
                        let t = inner.get(e.at).cloned().unwrap_or(t);
                        self.diag(
                            Severity::Error,
                            c.f,
                            t.line,
                            t.col,
                            "calculation",
                            e.message,
                            e.aide,
                        );
                        mk(Value::Null, None)
                    }
                }
            }
            _ => {
                self.error_at(
                    c,
                    "value-expected",
                    "une valeur est attendue ici".into(),
                    Some(
                        "un nombre, un mot, un \"texte\", une liste [ … ] ou un bloc { … }".into(),
                    ),
                );
                None
            }
        }
    }

    fn variable(&self, name: &str) -> Result<Value, (String, Option<String>)> {
        lookup_var(&self.scopes, &self.used, name)
    }

    fn header(&mut self, c: &mut Cur, path: &str) -> Vec<Parsed> {
        let mut out = vec![];
        while !self.at_statement_end(c) && self.tok(c) != &Tok::LBrace {
            match self.value(c, path) {
                Some(v) => out.push(v),
                None => {
                    c.pos += 1;
                    break;
                }
            }
        }
        out
    }

    // ------------------------------------------------------------ mots-clés

    /// Traite un mot-clé ; renvoie `false` si `w` n'en est pas un ici.
    fn keyword(&mut self, c: &mut Cur, sink: &mut Sink, kind: Kind, path: &str, w: &str) -> bool {
        let at = *c;
        match (w, kind) {
            ("let", _) => self.kw_let(c),
            ("template", _) => self.kw_macro(c),
            ("extern", Kind::Root) => self.kw_extern(c),
            ("match", _)
                if !matches!(
                    self.peek(c, 1),
                    Tok::LBrace | Tok::Newline | Tok::Eof | Tok::Comma | Tok::Semi
                ) =>
            {
                self.kw_match(c, sink, kind, path)
            }
            ("promise", Kind::Root) => {
                if self.promises_mode {
                    self.kw_item(
                        c,
                        sink,
                        path,
                        "promises",
                        "title",
                        None,
                        Kind::Generic,
                        false,
                    );
                } else {
                    self.error_at(
                        c,
                        "promise-here",
                        "les promesses s'écrivent dans film.promises.mdsl, pas dans le film".into(),
                        Some(
                            "elles appartiennent à la personne : proposez-lui la promesse en mots"
                                .into(),
                        ),
                    );
                    self.skip_statement(c);
                }
            }
            ("include", _) => self.kw_include(c, sink, kind, path),
            ("for", _) => self.kw_for(c, sink, kind, path),
            ("if", _) => self.kw_if(c, sink, kind, path),
            ("else", _) => {
                self.error_at(
                    c,
                    "else",
                    "« else » suit directement le bloc d'un « if »".into(),
                    None,
                );
                self.skip_statement(c);
            }
            ("mde", Kind::Root) => {
                c.pos += 1;
                let h = self.header(c, path);
                match h.as_slice() {
                    [Parsed {
                        v: Value::Num(n),
                        line,
                        col,
                        ..
                    }] => {
                        let (line, col) = (*line, *col);
                        let n = *n;
                        let Sink::Obj(o) = sink else { return true };
                        self.insert(
                            o,
                            "$schema".into(),
                            Value::Str(format!("mde/v{}", crate::value::fmt_num(n))),
                            &at,
                            line,
                            col,
                        );
                        self.insert(
                            o,
                            "schemaVersion".into(),
                            Value::Str(format!("{}.0.0", crate::value::fmt_num(n))),
                            &at,
                            line,
                            col,
                        );
                    }
                    _ => self.error_at(
                        &at,
                        "mde",
                        "« mde » attend le numéro du format, par exemple « mde 5 »".into(),
                        None,
                    ),
                }
            }
            ("scene", Kind::Root) => self.kw_scene(c, sink, path),
            ("asset", Kind::Root) => self.kw_asset(c, sink),
            ("data", Kind::Root) => self.kw_data(c, sink),
            ("default", Kind::Root) => self.kw_default(c),
            ("import", Kind::Root) => self.kw_import(c),
            ("layer", Kind::Scene) => self.kw_layer(c, sink, path),
            ("cue", Kind::Scene) => {
                self.kw_item(
                    c,
                    sink,
                    path,
                    "cues",
                    "atSec",
                    Some("sfx"),
                    Kind::Generic,
                    true,
                );
            }
            ("object", Kind::Props3d | Kind::Layer { three_d: true }) => {
                self.kw_item(c, sink, path, "objects", "shape", None, Kind::Keyed, false);
            }
            ("swarm", Kind::Props3d | Kind::Layer { three_d: true }) => {
                self.kw_item(c, sink, path, "swarms", "kind", None, Kind::Keyed, false);
            }
            ("light", Kind::Props3d | Kind::Layer { three_d: true }) => {
                self.kw_item(c, sink, path, "lights", "", None, Kind::Generic, false);
            }
            ("waypoint", Kind::Props3d | Kind::Layer { three_d: true }) => {
                self.kw_item(c, sink, path, "route", "at", None, Kind::Generic, true);
            }
            ("shake", Kind::Props3d | Kind::Layer { three_d: true }) => {
                self.kw_item(c, sink, path, "shakes", "at", None, Kind::Generic, true);
            }
            ("keyframe", Kind::Keyed) => {
                self.kw_item(c, sink, path, "keyframes", "at", None, Kind::Generic, true);
            }
            _ => {
                // Un mot-clé d'un autre bloc suivi d'un bloc { … } : le dire, plutôt que d'en faire une clé muette.
                let elsewhere: &[(&str, &str)] = &[
                    ("scene", "au premier niveau du film"),
                    ("layer", "dans une scene"),
                    ("cue", "dans une scene"),
                    ("object", "dans un layer scene-3d ou scene-hdr"),
                    ("swarm", "dans un layer scene-3d ou scene-hdr"),
                    ("light", "dans un layer scene-3d ou scene-hdr"),
                    ("waypoint", "dans un layer scene-3d ou scene-hdr"),
                    ("shake", "dans un layer scene-3d ou scene-hdr"),
                    ("keyframe", "dans un object ou un swarm"),
                ];
                // Les mots du langage sont anglais ; les réglages, eux, restent français.
                let english: &[(&str, &str)] = &[
                    ("calque", "layer"),
                    ("objet", "object"),
                    ("nuee", "swarm"),
                    ("lumiere", "light"),
                    ("cle", "keyframe"),
                    ("passage", "waypoint"),
                ];
                if let Some((_, en)) = english.iter().find(|(k, _)| *k == w) {
                    if kind != Kind::Generic && self.line_opens_block(c) {
                        self.diag(
                            Severity::Error,
                            c.f,
                            self.token(c).line,
                            self.token(c).col,
                            "english-only",
                            format!("« {w} » n'est pas un mot du langage : ce bloc devient une simple clé"),
                            Some(format!("les mots du langage sont anglais : écrivez « {en} »")),
                        );
                    }
                    return false;
                }
                let Some((_, place)) = elsewhere.iter().find(|(k, _)| *k == w) else {
                    return false;
                };
                if kind == Kind::Generic || !self.line_opens_block(c) {
                    return false;
                }
                self.error_at(
                    c,
                    "misplaced",
                    format!("« {w} » s'écrit {place}"),
                    Some(format!(
                        "pour une clé nommée {w}, écrivez \"{w}\" entre guillemets"
                    )),
                );
                self.skip_statement(c);
            }
        }
        true
    }

    fn kw_let(&mut self, c: &mut Cur) {
        let at = *c;
        c.pos += 1;
        let name = match self.tok(c).clone() {
            Tok::Word(n) => n.trim_start_matches('$').to_string(),
            _ => {
                self.error_at(
                    c,
                    "let",
                    "« let » attend un nom : let accent = #ff4d12".into(),
                    None,
                );
                self.skip_statement(c);
                return;
            }
        };
        c.pos += 1;
        if self.tok(c) != &Tok::Eq {
            self.error_at(c, "let", format!("« = » attendu : let {name} = …"), None);
            self.skip_statement(c);
            return;
        }
        c.pos += 1;
        let values = self.values(c, "");
        let v = match values.len() {
            0 => {
                self.error_at(
                    c,
                    "missing-value",
                    format!("« {name} » n'a pas de valeur"),
                    None,
                );
                return;
            }
            1 => values
                .into_iter()
                .next()
                .map(|p| p.v)
                .unwrap_or(Value::Null),
            _ => Value::Arr(values.into_iter().map(|p| p.v).collect()),
        };
        if ["assets", "data", "voice"].contains(&name.as_str()) {
            self.error_at(
                &at,
                "reserved-name",
                format!("${name} est réservé par film.json"),
                Some("choisissez un autre nom".into()),
            );
            return;
        }
        let scope = self.scopes.last_mut().expect("a scope");
        if scope.contains_key(&name) {
            self.error_at(
                &at,
                "duplicate",
                format!("${name} est déjà défini ici"),
                Some("une valeur nommée ne change pas : donnez-lui un autre nom".into()),
            );
            return;
        }
        scope.insert(name.clone(), v);
        let t = self.token(&at).clone();
        if self.depth == 0 {
            self.declare("let", &name, at.f, t.line, t.col);
        }
    }

    /// Lit `nom: type = défaut` jusqu'à `,` ou `stop` : un paramètre de template ou une prop d'extern.
    fn param(&mut self, c: &mut Cur, stop: &Tok) -> Option<Param> {
        let Tok::Word(p) = self.tok(c).clone() else {
            return None;
        };
        let at = *c;
        c.pos += 1;
        let name = p.trim_start_matches('$').to_string();
        let mut ty = None;
        let mut spec = name.clone();
        if self.tok(c) == &Tok::Colon {
            c.pos += 1;
            let mut words = vec![];
            while let Tok::Word(w) = self.tok(c).clone() {
                words.push(w);
                c.pos += 1;
            }
            spec = format!("{name}: {}", words.join(" "));
            match types::parse(&words) {
                Ok(t) => ty = Some(t),
                Err(m) => self.error_at(
                    &at,
                    "type",
                    format!("« {name} » : {m}"),
                    Some(format!(
                        "par exemple : {name}: text, ou {name}: number 0..10"
                    )),
                ),
            }
        }
        let mut default = None;
        if self.tok(c) == &Tok::Eq {
            c.pos += 1;
            let s = c.pos;
            let mut depth = 0i32;
            loop {
                let t = self.tok(c);
                if depth == 0 && (t == &Tok::Comma || t == stop || t == &Tok::Newline) {
                    break;
                }
                match t {
                    Tok::Eof => break,
                    Tok::LParen | Tok::LBrack | Tok::LBrace => depth += 1,
                    Tok::RParen | Tok::RBrack | Tok::RBrace => depth -= 1,
                    _ => {}
                }
                c.pos += 1;
            }
            let simple = c.pos == s + 1
                || matches!(
                    self.files[c.f].toks[s].tok,
                    Tok::LBrack | Tok::LBrace | Tok::LParen
                );
            if simple {
                let mut inner = Cur {
                    f: c.f,
                    pos: s,
                    end: c.pos,
                };
                if let Some(v) = self.value(&mut inner, "") {
                    default = Some(v.v);
                }
            } else {
                // Plusieurs mots sans parenthèses : un calcul, comme avant les types.
                let inner: Vec<Token> = self.files[c.f].toks[s..c.pos].to_vec();
                let (scopes, used) = (&self.scopes, &self.used);
                let mut lookup = |n: &str, a: usize| {
                    lookup_var(scopes, used, n).map_err(|(m, x)| ExprError {
                        at: a,
                        message: m,
                        aide: x,
                    })
                };
                match expr::eval(&inner, &mut lookup) {
                    Ok(v) => default = Some(v),
                    Err(e) => {
                        self.error_at(
                            &Cur {
                                pos: s + e.at,
                                ..*c
                            },
                            "calculation",
                            e.message,
                            e.aide,
                        );
                    }
                }
            }
            if let Some(d) = &default {
                spec = format!("{spec} = {}", crate::value::short_text(d));
            }
        }
        if let (Some(t), Some(d)) = (&ty, &default) {
            if let Err(m) = t.check(d) {
                self.error_at(&at, "type", format!("défaut de « {name} » : {m}"), None);
            }
        }
        Some(Param {
            name,
            default,
            ty,
            spec,
        })
    }

    fn kw_macro(&mut self, c: &mut Cur) {
        let at = *c;
        c.pos += 1;
        let Tok::Word(name) = self.tok(c).clone() else {
            self.error_at(
                c,
                "template",
                "« template » attend un nom : template title(text: text) { … }".into(),
                None,
            );
            self.skip_statement(c);
            return;
        };
        c.pos += 1;
        let mut params: Vec<Param> = vec![];
        if self.tok(c) == &Tok::LParen {
            c.pos += 1;
            loop {
                while matches!(self.tok(c), Tok::Comma | Tok::Newline) {
                    c.pos += 1;
                }
                if self.tok(c) == &Tok::RParen {
                    c.pos += 1;
                    break;
                }
                match self.param(c, &Tok::RParen) {
                    Some(p) => params.push(p),
                    None => {
                        self.error_at(
                            c,
                            "template",
                            "paramètres attendus : template title(text: text, color: color = #fff)"
                                .into(),
                            Some(
                                "un nom, puis « : type », puis « = défaut » s'il est facultatif"
                                    .into(),
                            ),
                        );
                        self.skip_statement(c);
                        return;
                    }
                }
            }
        }
        if self.tok(c) != &Tok::LBrace {
            self.error_at(
                c,
                "template",
                format!("le corps du modèle « {name} » s'écrit entre {{ }}"),
                None,
            );
            self.skip_statement(c);
            return;
        }
        let Some(close) = self.matching(c, c.pos) else {
            self.error_at(
                c,
                "brace",
                "ce bloc n'est jamais fermé".into(),
                Some("ajoutez « } »".into()),
            );
            c.pos = c.end;
            return;
        };
        if let std::collections::hash_map::Entry::Vacant(e) = self.macros.entry(name.clone()) {
            e.insert(Macro {
                params,
                file: c.f,
                start: c.pos + 1,
                end: close,
            });
            let t = self.token(&at).clone();
            self.declare("template", &name, at.f, t.line, t.col);
        } else {
            self.error_at(
                &at,
                "duplicate",
                format!("le modèle « {name} » existe déjà"),
                None,
            );
        }
        c.pos = close + 1;
    }

    /// `extern ./titre.tsx { texte: text, couleur: color = #ffffff }` : ce qu'un composant accepte.
    fn kw_extern(&mut self, c: &mut Cur) {
        let at = *c;
        let (line, col) = {
            let t = self.token(c);
            (t.line, t.col)
        };
        c.pos += 1;
        let use_ = match self.tok(c).clone() {
            Tok::Word(w) | Tok::Str(w) => w,
            _ => {
                self.error_at(
                    &at,
                    "extern",
                    "« extern » attend un composant : extern ./title.tsx { text: text }".into(),
                    None,
                );
                self.skip_statement(c);
                return;
            }
        };
        c.pos += 1;
        if self.tok(c) != &Tok::LBrace {
            self.error_at(
                c,
                "extern",
                format!("les props de « {use_} » s'écrivent entre {{ }}"),
                None,
            );
            self.skip_statement(c);
            return;
        }
        c.pos += 1;
        let mut params: Vec<Param> = vec![];
        loop {
            while matches!(self.tok(c), Tok::Comma | Tok::Newline | Tok::Semi) {
                c.pos += 1;
            }
            match self.tok(c) {
                Tok::RBrace => {
                    c.pos += 1;
                    break;
                }
                Tok::Eof => {
                    self.error_at(
                        &at,
                        "brace",
                        "ce bloc n'est jamais fermé".into(),
                        Some("ajoutez « } »".into()),
                    );
                    break;
                }
                _ => {}
            }
            let here = *c;
            match self.param(c, &Tok::RBrace) {
                Some(p) if p.ty.is_none() => {
                    self.error_at(
                        &here,
                        "extern",
                        format!("« {} » n'a pas de type", p.name),
                        Some(format!(
                            "{}: text, {}: number, {}: color…",
                            p.name, p.name, p.name
                        )),
                    );
                }
                Some(p) => {
                    if params.iter().any(|q| q.name == p.name) {
                        self.error_at(
                            &here,
                            "duplicate",
                            format!("« {} » est déjà décrite", p.name),
                            None,
                        );
                    } else {
                        params.push(p);
                    }
                }
                None => {
                    self.error_at(
                        c,
                        "extern",
                        "une prop s'écrit : nom: type, ou nom: type = défaut".into(),
                        None,
                    );
                    self.skip_statement(c);
                }
            }
        }
        if self.externs.contains_key(&use_) {
            self.error_at(
                &at,
                "duplicate",
                format!("« {use_} » est déjà décrit par un extern"),
                None,
            );
            return;
        }
        self.declare("extern", &use_, at.f, line, col);
        self.externs.insert(use_, Extern { params });
    }

    fn declare(&mut self, what: &'static str, name: &str, file: usize, line: u32, col: u32) {
        if file == 0
            && self.depth == 0
            && !name.starts_with('_')
            && !self
                .declared
                .iter()
                .any(|d| d.what == what && d.name == name && d.line == line && d.col == col)
        {
            self.declared.push(Declared {
                what,
                name: name.to_string(),
                file,
                line,
                col,
            });
        }
    }

    fn kw_include(&mut self, c: &mut Cur, sink: &mut Sink, kind: Kind, path: &str) {
        let at = *c;
        c.pos += 1;
        let Tok::Word(name) = self.tok(c).clone() else {
            self.error_at(
                c,
                "include",
                "« include » attend le nom d'un template".into(),
                None,
            );
            self.skip_statement(c);
            return;
        };
        c.pos += 1;
        let mut args: Obj = vec![];
        if self.tok(c) == &Tok::LBrace {
            c.pos += 1;
            self.block(c, &mut Sink::Obj(&mut args), Kind::Generic, "", true);
        }
        self.used.borrow_mut().insert(format!("template:{name}"));
        let Some(m) = self.macros.get(&name) else {
            let known: Vec<&str> = self.macros.keys().map(String::as_str).collect();
            let aide = suggest(&name, known.iter().copied())
                .or_else(|| Some("déclarez-le avant avec « template nom(…) { … } »".into()));
            self.error_at(
                &at,
                "unknown-template",
                format!("aucun modèle « {name} »"),
                aide,
            );
            return;
        };
        let (mf, ms, me) = (m.file, m.start, m.end);
        let params = m.params.clone();
        let mut scope = HashMap::new();
        // Après une faute dans les arguments, le corps n'est pas lu : une seule erreur, à l'include.
        let errors_before = self.diags.iter().filter(|d| d.is_error()).count();
        for (k, v) in &args {
            match params.iter().find(|p| p.name == *k) {
                None => {
                    let names: Vec<&str> = params.iter().map(|p| p.name.as_str()).collect();
                    let aide = suggest(k, names.iter().copied()).or_else(|| {
                        Some(format!("paramètres de « {name} » : {}", signature(&params)))
                    });
                    self.error_at(
                        &at,
                        "unknown-parameter",
                        format!("« {name} » n'a pas de paramètre « {k} »"),
                        aide,
                    );
                }
                Some(Param { ty: Some(t), .. }) => {
                    if let Err(m) = t.check(v) {
                        self.error_at(
                            &at,
                            "type",
                            format!("include {name} : « {k} » : {m}"),
                            Some(format!("paramètres de « {name} » : {}", signature(&params))),
                        );
                    }
                }
                Some(_) => {}
            }
            scope.insert(k.clone(), v.clone());
        }
        for p in &params {
            if !scope.contains_key(&p.name) {
                match &p.default {
                    Some(v) => {
                        scope.insert(p.name.clone(), v.clone());
                    }
                    None => self.error_at(
                        &at,
                        "missing-parameter",
                        format!("« {name} » attend « {} »", p.name),
                        Some(format!(
                            "include {name} {{ {} … }} ; paramètres : {}",
                            p.name,
                            signature(&params)
                        )),
                    ),
                }
            }
        }
        if self.depth > 32 {
            self.error_at(
                &at,
                "recursion",
                format!("« {name} » s'inclut lui-même sans fin"),
                None,
            );
            return;
        }
        if self.diags.iter().filter(|d| d.is_error()).count() > errors_before {
            return;
        }
        // Les paramètres d'un modèle sont lus par son corps : ils ne comptent pas comme inutilisés.
        for p in &params {
            self.used.borrow_mut().insert(format!("let:{}", p.name));
        }
        self.depth += 1;
        self.scopes.push(scope);
        let mut inner = Cur {
            f: mf,
            pos: ms,
            end: me,
        };
        self.block_in_place(&mut inner, sink, kind, path);
        self.scopes.pop();
        self.depth -= 1;
    }

    /// Lit un corps de modèle ou de boucle comme s'il était écrit à cet endroit.
    fn block_in_place(&mut self, c: &mut Cur, sink: &mut Sink, kind: Kind, path: &str) {
        self.scopes.push(HashMap::new());
        loop {
            self.skip_separators(c);
            if self.tok(c) == &Tok::Eof {
                break;
            }
            let before = c.pos;
            self.statement(c, sink, kind, path);
            if !self.at_statement_end(c) {
                self.error_at(
                    c,
                    "end-expected",
                    "fin de ligne attendue ici".into(),
                    Some("une instruction par ligne, ou séparées par « ; »".into()),
                );
                self.skip_statement(c);
            }
            if c.pos == before {
                c.pos += 1;
            }
        }
        self.scopes.pop();
    }

    fn kw_for(&mut self, c: &mut Cur, sink: &mut Sink, kind: Kind, path: &str) {
        let at = *c;
        c.pos += 1;
        let Tok::Word(var) = self.tok(c).clone() else {
            self.error_at(
                c,
                "for",
                "« for » s'écrit : for i in 0..12 { … }".into(),
                None,
            );
            self.skip_statement(c);
            return;
        };
        let var = var.trim_start_matches('$').to_string();
        c.pos += 1;
        if self.tok(c) != &Tok::Word("in".into()) {
            self.error_at(
                c,
                "for",
                format!("« in » attendu : for {var} in 0..12 {{ … }}"),
                None,
            );
            self.skip_statement(c);
            return;
        }
        c.pos += 1;
        let items: Vec<Value> = match self.tok(c).clone() {
            Tok::Word(w) if w.contains("..") => {
                c.pos += 1;
                let (a, b) = w.split_once("..").unwrap_or(("", ""));
                let bound = |s: &str, me: &Self| -> Option<i64> {
                    if let Ok(n) = s.parse::<i64>() {
                        return Some(n);
                    }
                    match me.variable(s) {
                        Ok(Value::Num(n)) if n.fract() == 0.0 => Some(n as i64),
                        _ => None,
                    }
                };
                match (bound(a, self), bound(b, self)) {
                    (Some(a), Some(b)) if b >= a && b - a <= 100_000 => {
                        (a..b).map(|i| Value::Num(i as f64)).collect()
                    }
                    _ => {
                        self.error_at(
                            &at,
                            "for",
                            format!("« {w} » n'est pas un intervalle d'entiers"),
                            Some(
                                "0..12 va de 0 à 11 ; les bornes sont des entiers ou des $noms"
                                    .into(),
                            ),
                        );
                        vec![]
                    }
                }
            }
            _ => match self.value(c, "").map(|p| p.v) {
                Some(Value::Arr(a)) => a,
                Some(Value::Num(n)) if n >= 0.0 && n.fract() == 0.0 => {
                    (0..n as i64).map(|i| Value::Num(i as f64)).collect()
                }
                _ => {
                    self.error_at(
                        &at,
                        "for",
                        "« for » parcourt un intervalle 0..12, un nombre ou une liste [ … ]".into(),
                        None,
                    );
                    vec![]
                }
            },
        };
        if self.tok(c) != &Tok::LBrace {
            self.error_at(
                c,
                "for",
                "le corps de la boucle s'écrit entre { }".into(),
                None,
            );
            self.skip_statement(c);
            return;
        }
        let Some(close) = self.matching(c, c.pos) else {
            self.error_at(
                c,
                "brace",
                "ce bloc n'est jamais fermé".into(),
                Some("ajoutez « } »".into()),
            );
            c.pos = c.end;
            return;
        };
        for item in items {
            let mut scope = HashMap::new();
            scope.insert(var.clone(), item);
            self.scopes.push(scope);
            let mut inner = Cur {
                f: c.f,
                pos: c.pos + 1,
                end: close,
            };
            self.block_in_place(&mut inner, sink, kind, path);
            self.scopes.pop();
        }
        c.pos = close + 1;
    }

    /// `if $eclate { … } else { … }` : une partie du texte, selon une valeur connue à la compilation.
    fn kw_if(&mut self, c: &mut Cur, sink: &mut Sink, kind: Kind, path: &str) {
        let at = *c;
        c.pos += 1;
        let Some(cond) = self.value(c, "") else {
            self.skip_statement(c);
            return;
        };
        let yes = match cond.v {
            Value::Bool(b) => b,
            Value::Null => false,
            Value::Num(n) => n != 0.0,
            Value::Str(s) => !s.is_empty(),
            Value::Arr(a) => !a.is_empty(),
            Value::Obj(o) => !o.is_empty(),
        };
        let mut branches = vec![];
        for first in [true, false] {
            if !first {
                let mut look = *c;
                self.skip_newlines(&mut look);
                if self.tok(&look) != &Tok::Word("else".into()) {
                    break;
                }
                look.pos += 1;
                *c = look;
            }
            if self.tok(c) != &Tok::LBrace {
                self.error_at(
                    c,
                    "if",
                    "le bloc s'écrit entre { } : if $x { … } else { … }".into(),
                    None,
                );
                self.skip_statement(c);
                return;
            }
            let Some(close) = self.matching(c, c.pos) else {
                self.error_at(
                    &at,
                    "brace",
                    "ce bloc n'est jamais fermé".into(),
                    Some("ajoutez « } »".into()),
                );
                c.pos = c.end;
                return;
            };
            branches.push((c.pos + 1, close));
            c.pos = close + 1;
        }
        let chosen = if yes {
            branches.first()
        } else {
            branches.get(1)
        };
        if let Some(&(start, end)) = chosen {
            let mut inner = Cur {
                f: c.f,
                pos: start,
                end,
            };
            self.block_in_place(&mut inner, sink, kind, path);
        }
    }

    fn kw_scene(&mut self, c: &mut Cur, sink: &mut Sink, path: &str) {
        let at = *c;
        let (line, col) = {
            let t = self.token(c);
            (t.line, t.col)
        };
        c.pos += 1;
        let h = self.header(c, path);
        let mut scene: Obj = vec![];
        let mut it = h.into_iter();
        match it.next() {
            Some(Parsed {
                v: v @ (Value::Str(_) | Value::Num(_)),
                ..
            }) => scene.push((
                "id".into(),
                match v {
                    Value::Num(n) => Value::Str(crate::value::fmt_num(n)),
                    v => v,
                },
            )),
            _ => {
                self.error_at(
                    &at,
                    "scene",
                    "« scene » attend un identifiant : scene street \"The street\" 5s { … }".into(),
                    None,
                );
                self.skip_statement(c);
                return;
            }
        }
        let mut scene_beat_dur: Option<f64> = None;
        for p in it {
            match &p.v {
                Value::Str(_) if !scene.iter().any(|(k, _)| k == "title") => {
                    scene.push(("title".into(), p.v.clone()))
                }
                Value::Num(n) if !scene.iter().any(|(k, _)| k == "durationSec") => {
                    self.check_dim("durationSec", &p, c.f);
                    if p.unit == Some(Unit::Beat) {
                        scene_beat_dur = Some(*n);
                    }
                    scene.push(("durationSec".into(), p.v.clone()));
                }
                _ => self.diag(
                    Severity::Error,
                    c.f,
                    p.line,
                    p.col,
                    "scene",
                    "après l'identifiant : un titre \"…\" puis une durée, comme 5s".into(),
                    None,
                ),
            }
        }
        let Sink::Obj(root) = sink else { return };
        let i = match root.iter().find(|(k, _)| k == "scenes") {
            Some((_, Value::Arr(a))) => a.len(),
            _ => 0,
        };
        let p = format!("{}[{i}]", join_key(path, "scenes"));
        if let Some(n) = scene_beat_dur {
            self.beats.push((join_key(&p, "durationSec"), n));
        }
        self.record(&p, line, col, c.f);
        if self.tok(c) == &Tok::LBrace {
            c.pos += 1;
            self.block(c, &mut Sink::Obj(&mut scene), Kind::Scene, &p, true);
        }
        self.push(root, "scenes", Value::Obj(scene), &at);
    }

    fn kw_layer(&mut self, c: &mut Cur, sink: &mut Sink, path: &str) {
        let at = *c;
        let (line, col) = {
            let t = self.token(c);
            (t.line, t.col)
        };
        c.pos += 1;
        let h = self.header(c, path);
        let use_ = match h.as_slice() {
            [Parsed {
                v: Value::Str(u), ..
            }] => u.clone(),
            _ => {
                self.error_at(
                    &at,
                    "layer",
                    "« layer » attend ce qu'il utilise : layer image { src $assets.street }".into(),
                    None,
                );
                self.skip_statement(c);
                return;
            }
        };
        let Sink::Obj(scene) = sink else { return };
        let i = match scene.iter().find(|(k, _)| k == "layers") {
            Some((_, Value::Arr(a))) => a.len(),
            _ => 0,
        };
        let p = format!("{}[{i}]", join_key(path, "layers"));
        self.record(&p, line, col, c.f);
        let mut layer: Obj = vec![("use".into(), Value::Str(use_.clone()))];
        let mut props: Obj = vec![];
        let mut given = false;
        if self.tok(c) == &Tok::LBrace {
            c.pos += 1;
            let three_d = is_3d(&use_);
            self.block(
                c,
                &mut Sink::Layer {
                    layer: &mut layer,
                    props: &mut props,
                    props_given: &mut given,
                },
                Kind::Layer { three_d },
                &p,
                true,
            );
        }
        if given || !props.is_empty() {
            layer.push(("props".into(), Value::Obj(props)));
        }
        self.push(scene, "layers", Value::Obj(layer), &at);
    }

    /// `object sphere { … }`, `keyframe 0.6s { … }`, `cue 1.2s pop-card` : un élément ajouté à une liste,
    /// dont les premières valeurs remplissent `first` puis `second`.
    #[allow(clippy::too_many_arguments)]
    fn kw_item(
        &mut self,
        c: &mut Cur,
        sink: &mut Sink,
        path: &str,
        list: &str,
        first: &str,
        second: Option<&str>,
        inner: Kind,
        first_is_time: bool,
    ) {
        let at = *c;
        let word = match self.tok(c) {
            Tok::Word(w) => w.clone(),
            _ => String::new(),
        };
        let (line, col) = {
            let t = self.token(c);
            (t.line, t.col)
        };
        c.pos += 1;
        let h = self.header(c, path);
        let mut item: Obj = vec![];
        let mut it = h.into_iter();
        if let Some(p) = it.next() {
            if first.is_empty() {
                self.diag(
                    Severity::Error,
                    c.f,
                    p.line,
                    p.col,
                    "header",
                    format!("« {word} » ne prend rien avant {{ }}"),
                    None,
                );
            } else {
                if first_is_time {
                    self.check_dim("at", &p, c.f);
                    if p.unit == Some(Unit::Beat) {
                        if let Value::Num(n) = p.v {
                            let (obj, base) = sink.route(list, path);
                            let idx = match obj.iter().find(|(k, _)| k == list) {
                                Some((_, Value::Arr(a))) => a.len(),
                                _ => 0,
                            };
                            self.beats
                                .push((format!("{}[{idx}].{first}", join_key(&base, list)), n));
                        }
                    }
                }
                item.push((first.to_string(), p.v));
            }
        } else if first_is_time {
            self.error_at(
                &at,
                "header",
                format!("« {word} » attend un moment : {word} 1.2s"),
                None,
            );
        }
        if let Some(p) = it.next() {
            match second {
                Some(s) => item.push((s.to_string(), p.v)),
                None => self.diag(
                    Severity::Error,
                    c.f,
                    p.line,
                    p.col,
                    "header",
                    format!("« {word} » prend une seule valeur avant {{ }}"),
                    Some("mettez les autres réglages dans le bloc { … }".into()),
                ),
            }
        }
        for p in it {
            self.diag(
                Severity::Error,
                c.f,
                p.line,
                p.col,
                "header",
                format!("valeur en trop après « {word} »"),
                None,
            );
        }
        let (obj, base) = sink.route(list, path);
        let i = match obj.iter().find(|(k, _)| k == list) {
            Some((_, Value::Arr(a))) => a.len(),
            _ => 0,
        };
        let p = format!("{}[{i}]", join_key(&base, list));
        self.record(&p, line, col, c.f);
        if self.tok(c) == &Tok::LBrace {
            c.pos += 1;
            self.block(c, &mut Sink::Obj(&mut item), inner, &p, true);
        }
        // Desugar `swarm { shape ./path.wgsl }` into `shape: "code"` + `code: "./path.wgsl"`.
        if list == "swarms" && !item.iter().any(|(k, _)| k == "code") {
            let wgsl_path = item
                .iter()
                .find(|(k, _)| k == "shape")
                .and_then(|(_, v)| v.as_str())
                .filter(|s| s.ends_with(".wgsl") || (s.starts_with("./") && s.contains('.')))
                .map(str::to_string);
            if let Some(wgsl) = wgsl_path {
                if let Some((_, v)) = item.iter_mut().find(|(k, _)| k == "shape") {
                    *v = Value::Str("code".into());
                }
                item.push(("code".into(), Value::Str(wgsl)));
            }
        }
        let (obj, _) = sink.route(list, path);
        self.push(obj, list, Value::Obj(item), &at);
    }

    fn imports<'o>(&mut self, root: &'o mut Obj, section: &str, at: &Cur) -> Option<&'o mut Obj> {
        if !root.iter().any(|(k, _)| k == "imports") {
            root.push(("imports".into(), Value::Obj(vec![])));
        }
        let Some((_, Value::Obj(imports))) = root.iter_mut().find(|(k, _)| k == "imports") else {
            self.error_at(
                at,
                "imports",
                "« imports » est déjà donné et n'est pas un bloc".into(),
                None,
            );
            return None;
        };
        if !imports.iter().any(|(k, _)| k == section) {
            imports.push((section.to_string(), Value::Obj(vec![])));
        }
        match imports.iter_mut().find(|(k, _)| k == section) {
            Some((_, Value::Obj(o))) => Some(o),
            _ => {
                self.error_at(
                    at,
                    "imports",
                    format!("« imports.{section} » n'est pas un bloc"),
                    None,
                );
                None
            }
        }
    }

    fn kw_asset(&mut self, c: &mut Cur, sink: &mut Sink) {
        let at = *c;
        let (line, col) = {
            let t = self.token(c);
            (t.line, t.col)
        };
        c.pos += 1;
        let h = self.header(c, "");
        let mut asset: Obj = vec![];
        let name = match h.as_slice() {
            [Parsed {
                v: Value::Str(n), ..
            }, Parsed { v: t, .. }, Parsed { v: s, .. }] => {
                asset.push(("type".into(), t.clone()));
                asset.push(("src".into(), s.clone()));
                n.clone()
            }
            [Parsed {
                v: Value::Str(n), ..
            }] if self.tok(c) == &Tok::LBrace => n.clone(),
            _ => {
                self.error_at(
                    &at,
                    "asset",
                    "« asset » s'écrit : asset street image ./medias/street.jpg".into(),
                    Some("types : image, video, audio, model".into()),
                );
                self.skip_statement(c);
                return;
            }
        };
        let p = format!("imports.assets.{name}");
        self.record(&p, line, col, c.f);
        self.declare("asset", &name, at.f, line, col);
        if self.tok(c) == &Tok::LBrace {
            c.pos += 1;
            self.block(c, &mut Sink::Obj(&mut asset), Kind::Generic, &p, true);
        }
        let Sink::Obj(root) = sink else { return };
        if let Some(assets) = self.imports(root, "assets", &at) {
            if assets.iter().any(|(k, _)| *k == name) {
                self.diag(
                    Severity::Error,
                    at.f,
                    line,
                    col,
                    "duplicate",
                    format!("l'asset « {name} » est déjà déclaré"),
                    None,
                );
            } else {
                assets.push((name, Value::Obj(asset)));
            }
        }
    }

    fn kw_data(&mut self, c: &mut Cur, sink: &mut Sink) {
        let at = *c;
        let (line, col) = {
            let t = self.token(c);
            (t.line, t.col)
        };
        c.pos += 1;
        let Tok::Word(name) = self.tok(c).clone() else {
            self.error_at(
                c,
                "data",
                "« data » s'écrit : data sales ./donnees/sales.json".into(),
                None,
            );
            self.skip_statement(c);
            return;
        };
        c.pos += 1;
        let p = format!("imports.data.{name}");
        let values = self.values(c, &p);
        let v = match values.len() {
            1 => values
                .into_iter()
                .next()
                .map(|p| p.v)
                .unwrap_or(Value::Null),
            _ => {
                self.error_at(
                    &at,
                    "data",
                    "« data » attend un nom puis un fichier, ou un bloc { … }".into(),
                    None,
                );
                return;
            }
        };
        self.record(&p, line, col, c.f);
        self.declare("data", &name, at.f, line, col);
        let Sink::Obj(root) = sink else { return };
        if let Some(data) = self.imports(root, "data", &at) {
            if data.iter().any(|(k, _)| *k == name) {
                self.diag(
                    Severity::Error,
                    at.f,
                    line,
                    col,
                    "duplicate",
                    format!("la donnée « {name} » est déjà déclarée"),
                    None,
                );
            } else {
                data.push((name, v));
            }
        }
    }

    fn kw_default(&mut self, c: &mut Cur) {
        let at = *c;
        c.pos += 1;
        match self.tok(c).clone() {
            Tok::Word(w) if w == "scene" => {
                c.pos += 1;
                if self.tok(c) != &Tok::LBrace {
                    self.error_at(
                        c,
                        "default",
                        "« default scene » attend un bloc { … }".into(),
                        None,
                    );
                    self.skip_statement(c);
                    return;
                }
                c.pos += 1;
                let mut o = vec![];
                self.block(c, &mut Sink::Obj(&mut o), Kind::Scene, "", true);
                if self.default_scene.is_some() {
                    self.error_at(
                        &at,
                        "duplicate",
                        "« default scene » est déjà donné".into(),
                        None,
                    );
                } else {
                    self.default_scene = Some((o, at));
                }
            }
            Tok::Word(w) if w == "layer" => {
                c.pos += 1;
                let h = self.header(c, "");
                let [Parsed {
                    v: Value::Str(use_),
                    ..
                }] = h.as_slice()
                else {
                    self.error_at(&at, "default", "« default layer » attend ce qu'il utilise : default layer ./title.tsx { … }".into(), None);
                    self.skip_statement(c);
                    return;
                };
                let use_ = use_.clone();
                if self.tok(c) != &Tok::LBrace {
                    self.error_at(
                        c,
                        "default",
                        "« default layer » attend un bloc { … }".into(),
                        None,
                    );
                    self.skip_statement(c);
                    return;
                }
                c.pos += 1;
                let mut props = vec![];
                self.block(
                    c,
                    &mut Sink::Obj(&mut props),
                    if is_3d(&use_) {
                        Kind::Props3d
                    } else {
                        Kind::Generic
                    },
                    "",
                    true,
                );
                self.default_layers.push((use_, props));
            }
            Tok::Word(w) if w == "object" => {
                c.pos += 1;
                if self.tok(c) != &Tok::LBrace {
                    self.error_at(
                        c,
                        "default",
                        "« default object » attend un bloc { … }".into(),
                        None,
                    );
                    self.skip_statement(c);
                    return;
                }
                c.pos += 1;
                let mut o = vec![];
                self.block(c, &mut Sink::Obj(&mut o), Kind::Keyed, "", true);
                if self.default_object.is_some() {
                    self.error_at(
                        &at,
                        "duplicate",
                        "« default object » est déjà donné".into(),
                        None,
                    );
                } else {
                    self.default_object = Some((o, at));
                }
            }
            _ => {
                self.error_at(
                    c,
                    "default",
                    "« default » s'écrit : default scene { … }, default object { … } ou default layer ./title.tsx { … }"
                        .into(),
                    None,
                );
                self.skip_statement(c);
            }
        }
    }

    fn kw_import(&mut self, c: &mut Cur) {
        let at = *c;
        c.pos += 1;
        let h = self.header(c, "");
        let [Parsed {
            v: Value::Str(rel), ..
        }] = h.as_slice()
        else {
            self.error_at(
                &at,
                "import",
                "« import » attend un fichier : import ./common.mdsl".into(),
                None,
            );
            return;
        };
        let Some(dir) = self.files[c.f].dir.clone() else {
            self.error_at(
                &at,
                "import",
                "un texte sans dossier ne peut rien importer".into(),
                None,
            );
            return;
        };
        let file = dir.join(rel);
        let key = file.canonicalize().unwrap_or(file.clone());
        // Un film n'importe que ce qui est dans son propre dossier.
        let root = self.files[0]
            .dir
            .clone()
            .and_then(|d| d.canonicalize().ok());
        if root.is_some_and(|r| !key.starts_with(r)) {
            self.error_at(
                &at,
                "import",
                format!("{rel} est hors du dossier du film"),
                Some("copiez le fichier dans le dossier du film".into()),
            );
            return;
        }
        if !self.imported.insert(key) {
            return;
        }
        let text = match std::fs::read_to_string(&file) {
            Ok(t) => t,
            Err(e) => {
                self.error_at(
                    &at,
                    "import",
                    format!("impossible de lire {rel} : {e}"),
                    None,
                );
                return;
            }
        };
        let name = rel.trim_start_matches("./").to_string();
        let f = self.add_file(&text, &name, file.parent());
        let end = self.files[f].toks.len() - 1;
        let mut cur = Cur { f, pos: 0, end };
        let mut junk: Obj = vec![];
        self.block(&mut cur, &mut Sink::Obj(&mut junk), Kind::Root, "", false);
        if !junk.is_empty() || self.default_scene.as_ref().is_some_and(|(_, d)| d.f == f) {
            self.error_at(
                &at,
                "import",
                format!(
                    "{rel} ne doit contenir que des « let », « template », « extern » et « import »"
                ),
                Some("mettez les scènes dans le film lui-même".into()),
            );
        }
    }

    /// `..$camera` : les réglages d'un bloc nommé, que les clés écrites dans le bloc remplacent.
    fn spread(&mut self, c: &mut Cur, sink: &mut Sink, path: &str, w: &str) {
        let at = *c;
        c.pos += 1;
        let name = &w[2..];
        if !name.starts_with('$') {
            self.error_at(
                &at,
                "spread",
                format!("« {w} » : après « .. » vient un $nom"),
                Some(format!("..${}", name.trim_start_matches('.'))),
            );
            return;
        }
        let v = match self.variable(name) {
            Ok(v) => v,
            Err((m, a)) => {
                self.error_at(&at, "unknown-name", m, a);
                return;
            }
        };
        let Value::Obj(o) = v else {
            self.error_at(
                &at,
                "spread",
                format!("{name} n'est pas un bloc {{ … }} : il ne se reprend pas avec « .. »"),
                None,
            );
            return;
        };
        let t = self.token(&at).clone();
        for (k, v) in o {
            let (obj, base) = sink.route(&k, path);
            if obj.iter().any(|(k2, _)| *k2 == k) {
                continue;
            }
            let addr = &*obj as *const Obj as usize;
            obj.push((k.clone(), v));
            self.soft.insert((addr, k.clone()));
            let child = join_key(&base, &k);
            self.record(&child, t.line, t.col, at.f);
        }
    }

    /// Lit un motif de `match` : `neon`, `neon|papier`, `3`, `true`, ou `_` (tous les autres).
    fn pattern(&mut self, c: &mut Cur) -> Option<Vec<Value>> {
        let p = match self.tok(c).clone() {
            Tok::Word(w) if w == "_" => vec![],
            Tok::Word(w) => w
                .split('|')
                .map(|x| match x {
                    "true" => Value::Bool(true),
                    "false" => Value::Bool(false),
                    _ => x
                        .parse::<f64>()
                        .map_or_else(|_| Value::Str(x.to_string()), Value::Num),
                })
                .collect(),
            Tok::Str(s) => vec![Value::Str(s)],
            Tok::Num(n, _) => vec![Value::Num(n)],
            _ => {
                self.error_at(
                    c,
                    "match",
                    "un cas commence par une valeur, ou _ pour tous les autres".into(),
                    Some("match $style { neon { … } _ { … } }".into()),
                );
                return None;
            }
        };
        c.pos += 1;
        Some(p)
    }

    /// Le cas choisi parmi `arms`, ou l'erreur qui liste les cas.
    fn choose(
        &mut self,
        at: &Cur,
        subject: &Value,
        arms: &[(Vec<Value>, usize, usize)],
    ) -> Option<(usize, usize)> {
        if let Some((_, s, e)) = arms
            .iter()
            .find(|(p, _, _)| p.is_empty() || p.iter().any(|x| x.same(subject)))
        {
            return Some((*s, *e));
        }
        let cases: Vec<String> = arms
            .iter()
            .flat_map(|(p, _, _)| p.iter().map(types::show))
            .collect();
        self.error_at(
            at,
            "match-without-case",
            format!(
                "aucun cas pour {} ; les cas : {}",
                types::show(subject),
                cases.join(", ")
            ),
            Some("ajoutez son cas, ou « _ { … } » pour tous les autres".into()),
        );
        None
    }

    /// `match $style { neon { … } papier { … } _ { … } }` : un seul cas est lu, comme un `if`.
    fn kw_match(&mut self, c: &mut Cur, sink: &mut Sink, kind: Kind, path: &str) {
        let at = *c;
        c.pos += 1;
        let Some(subject) = self.value(c, "") else {
            self.skip_statement(c);
            return;
        };
        if self.tok(c) != &Tok::LBrace {
            self.error_at(
                c,
                "match",
                "les cas s'écrivent entre { } : match $style { neon { … } _ { … } }".into(),
                Some("pour une clé nommée match, écrivez \"match\" entre guillemets".into()),
            );
            self.skip_statement(c);
            return;
        }
        let Some(close) = self.matching(c, c.pos) else {
            self.error_at(
                &at,
                "brace",
                "ce bloc n'est jamais fermé".into(),
                Some("ajoutez « } »".into()),
            );
            c.pos = c.end;
            return;
        };
        c.pos += 1;
        let mut arms = vec![];
        loop {
            while matches!(self.tok(c), Tok::Newline | Tok::Comma | Tok::Semi) {
                c.pos += 1;
            }
            if c.pos >= close {
                break;
            }
            let Some(p) = self.pattern(c) else {
                c.pos = close;
                break;
            };
            if self.tok(c) != &Tok::LBrace {
                self.error_at(
                    c,
                    "match",
                    "chaque cas a son bloc : neon { … }".into(),
                    None,
                );
                c.pos = close;
                break;
            }
            let Some(end) = self.matching(c, c.pos) else {
                c.pos = close;
                break;
            };
            arms.push((p, c.pos + 1, end));
            c.pos = end + 1;
        }
        c.pos = close + 1;
        if let Some((start, end)) = self.choose(&at, &subject.v, &arms) {
            let mut inner = Cur {
                f: c.f,
                pos: start,
                end,
            };
            self.block_in_place(&mut inner, sink, kind, path);
        }
    }

    /// `couleur match $style { neon #0ff, papier #333, _ #fff }` : la valeur du cas choisi.
    fn match_value(&mut self, c: &mut Cur, path: &str) -> Option<Parsed> {
        let at = *c;
        c.pos += 1;
        let subject = self.value(c, "")?;
        if self.tok(c) != &Tok::LBrace {
            self.error_at(
                c,
                "match",
                "les cas s'écrivent entre { } : color match $style { neon #0ff, _ #fff }".into(),
                None,
            );
            return None;
        }
        let close = self.matching(c, c.pos)?;
        c.pos += 1;
        let mut arms = vec![];
        loop {
            while matches!(self.tok(c), Tok::Newline | Tok::Comma | Tok::Semi) {
                c.pos += 1;
            }
            if c.pos >= close {
                break;
            }
            let p = self.pattern(c)?;
            let start = c.pos;
            let mut depth = 0i32;
            while c.pos < close {
                match self.tok(c) {
                    Tok::LBrace | Tok::LBrack | Tok::LParen => depth += 1,
                    Tok::RBrace | Tok::RBrack | Tok::RParen => depth -= 1,
                    Tok::Comma | Tok::Newline | Tok::Semi if depth == 0 => break,
                    _ => {}
                }
                c.pos += 1;
            }
            if c.pos == start {
                self.error_at(
                    c,
                    "match",
                    "ce cas n'a pas de valeur".into(),
                    Some("neon #0ff".into()),
                );
            }
            arms.push((p, start, c.pos));
        }
        c.pos = close + 1;
        let (start, end) = self.choose(&at, &subject.v, &arms)?;
        let mut inner = Cur {
            f: c.f,
            pos: start,
            end,
        };
        let mut vals = self.values(&mut inner, path);
        let t = self.token(&at).clone();
        match vals.len() {
            0 => None,
            1 => vals.pop(),
            _ => Some(Parsed {
                v: Value::Arr(vals.into_iter().map(|p| p.v).collect()),
                unit: None,
                line: t.line,
                col: t.col,
                bare: false,
            }),
        }
    }

    /// La ligne qui a écrit ce chemin de film.json, ou celle de son parent le plus proche.
    fn locate(&self, path: &str) -> (String, u32, u32) {
        let mut p = path.to_string();
        loop {
            if let Some((_, l)) = self.map.iter().find(|(k, _)| *k == p) {
                let mut parts = l.rsplitn(3, ':');
                let col = parts.next().and_then(|s| s.parse().ok()).unwrap_or(1);
                let line = parts.next().and_then(|s| s.parse().ok()).unwrap_or(1);
                let file = parts.next().unwrap_or_default().to_string();
                return (file, line, col);
            }
            match p.rfind(['.', '[']) {
                Some(cut) => p.truncate(cut),
                None => return (self.files[0].name.clone(), 1, 1),
            }
        }
    }

    /// The map follows the names of the engine: `…objects[0].color` becomes `…objets[0].couleur`.
    fn rename_map(&mut self, renamed: &[(String, String)]) {
        if renamed.is_empty() {
            return;
        }
        for (k, _) in self.map.iter_mut() {
            let best = renamed
                .iter()
                .filter(|(old, _)| {
                    k.starts_with(old.as_str())
                        && matches!(k.as_bytes().get(old.len()), None | Some(b'.') | Some(b'['))
                })
                .max_by_key(|(old, _)| old.len());
            if let Some((old, new)) = best {
                *k = format!("{new}{}", &k[old.len()..]);
            }
        }
    }

    fn diag_at(
        &mut self,
        path: &str,
        sev: Severity,
        code: &'static str,
        message: String,
        aide: Option<String>,
    ) {
        let (file, line, col) = self.locate(path);
        self.diags.push(Diag {
            severity: sev,
            code,
            message,
            aide,
            file,
            line,
            col,
        });
    }

    /// Chaque layer d'un composant décrit par `extern` reçoit les props déclarées, du bon type.
    fn check_externs(&mut self, root: &Obj) {
        if self.externs.is_empty() {
            return;
        }
        let Some((_, Value::Arr(scenes))) = root.iter().find(|(k, _)| k == "scenes") else {
            return;
        };
        for (i, scene) in scenes.iter().enumerate() {
            let Some(Value::Arr(layers)) = scene.get("layers") else {
                continue;
            };
            for (j, layer) in layers.iter().enumerate() {
                let Some(use_) = layer.get("use").and_then(Value::as_str) else {
                    continue;
                };
                let Some(ext) = self.externs.get(use_) else {
                    continue;
                };
                let params = ext.params.clone();
                self.used.borrow_mut().insert(format!("extern:{use_}"));
                let here = format!("scenes[{i}].layers[{j}]");
                let empty = vec![];
                let props = match layer.get("props") {
                    Some(Value::Obj(p)) => p,
                    _ => &empty,
                };
                for (k, v) in props {
                    let at = format!("{here}.props.{k}");
                    match params.iter().find(|p| p.name == *k) {
                        None => {
                            let names: Vec<&str> = params.iter().map(|p| p.name.as_str()).collect();
                            let aide = suggest(k, names.iter().copied()).or_else(|| {
                                Some(format!(
                                    "props de {use_} : {} ; une prop nouvelle s'ajoute d'abord à son extern",
                                    signature(&params)
                                ))
                            });
                            self.diag_at(
                                &at,
                                Severity::Error,
                                "unknown-prop",
                                format!("{use_} n'a pas de prop « {k} »"),
                                aide,
                            );
                        }
                        Some(Param { ty: Some(t), .. }) => {
                            if let Err(m) = t.check(v) {
                                self.diag_at(
                                    &at,
                                    Severity::Error,
                                    "type",
                                    format!("{use_} : « {k} » : {m}"),
                                    None,
                                );
                            }
                        }
                        Some(_) => {}
                    }
                }
                for p in &params {
                    if p.default.is_none() && !props.iter().any(|(k, _)| *k == p.name) {
                        self.diag_at(
                            &here,
                            Severity::Error,
                            "missing-prop",
                            format!("{use_} attend « {} »", p.spec),
                            Some(format!("layer {use_} {{ {} … }}", p.name)),
                        );
                    }
                }
            }
        }
    }

    /// Une prop d'`extern` que le film ne dit pas reçoit la valeur écrite après « = » : le composant, lui, ne la connaît pas.
    fn fill_externs(&self, root: &mut Obj) {
        let Some((_, Value::Arr(scenes))) = root.iter_mut().find(|(k, _)| k == "scenes") else {
            return;
        };
        for scene in scenes {
            let Some(Value::Arr(layers)) = scene.get_mut("layers") else {
                continue;
            };
            for layer in layers {
                let Some(ext) = layer
                    .get("use")
                    .and_then(Value::as_str)
                    .and_then(|u| self.externs.get(u))
                else {
                    continue;
                };
                let Value::Obj(layer) = layer else { continue };
                if !layer.iter().any(|(k, _)| k == "props") {
                    layer.push(("props".into(), Value::Obj(vec![])));
                }
                let Some((_, Value::Obj(props))) = layer.iter_mut().find(|(k, _)| k == "props")
                else {
                    continue;
                };
                for p in &ext.params {
                    if let Some(v) = &p.default {
                        if !props.iter().any(|(k, _)| *k == p.name) {
                            props.push((p.name.clone(), v.clone()));
                        }
                    }
                }
            }
        }
    }

    /// Un `let`, un `template`, un `extern`, un `asset` ou une `data` du film jamais lu : souvent une faute de nom.
    fn report_unused(&mut self, root: &Obj) {
        let mut texts = vec![];
        collect_texts(&Value::Obj(root.clone()), &mut texts);
        let reads = |prefix: &str, name: &str| {
            let needle = format!("${prefix}.{name}");
            texts.iter().any(|t| {
                t.match_indices(&needle).any(|(i, _)| {
                    t[i + needle.len()..]
                        .chars()
                        .next()
                        .is_none_or(|ch| !(ch.is_alphanumeric() || ch == '_' || ch == '-'))
                })
            })
        };
        let declared = std::mem::take(&mut self.declared);
        for d in &declared {
            let used = match d.what {
                "asset" => reads("assets", &d.name),
                "data" => reads("data", &d.name),
                w => self.used.borrow().contains(&format!("{w}:{}", d.name)),
            };
            if used {
                continue;
            }
            let shown = match d.what {
                "let" => format!("${}", d.name),
                _ => d.name.clone(),
            };
            let hidden = match d.what {
                "extern" => "supprimez-le s'il ne sert plus".to_string(),
                _ => format!(
                    "supprimez-le, ou nommez-le _{} pour le garder sans avertissement",
                    d.name
                ),
            };
            self.diag(
                Severity::Warning,
                d.file,
                d.line,
                d.col,
                "unused",
                format!("{} « {shown} » n'est jamais lu", d.what),
                Some(hidden),
            );
        }
    }

    fn apply_defaults(&mut self, root: &mut Obj) {
        let default_scene = self.default_scene.take();
        let default_object = self.default_object.take();
        let layers = std::mem::take(&mut self.default_layers);
        let Some((_, Value::Arr(scenes))) = root.iter_mut().find(|(k, _)| k == "scenes") else {
            return;
        };
        for scene in scenes.iter_mut() {
            let Value::Obj(s) = scene else { continue };
            if let Some((d, _)) = &default_scene {
                for (k, v) in d {
                    match (s.iter_mut().find(|(k2, _)| k2 == k), v) {
                        // Les calques et les sons par défaut s'ajoutent après ceux de la scène.
                        (Some((_, Value::Arr(mine))), Value::Arr(extra))
                            if k == "layers" || k == "cues" =>
                        {
                            mine.extend(extra.iter().cloned());
                        }
                        (Some(_), _) => {}
                        (None, v) => s.push((k.clone(), v.clone())),
                    }
                }
            }
            let Some((_, Value::Arr(ls))) = s.iter_mut().find(|(k, _)| k == "layers") else {
                continue;
            };
            for layer in ls.iter_mut() {
                let Value::Obj(l) = layer else { continue };
                let Some(use_) = l
                    .iter()
                    .find(|(k, _)| k == "use")
                    .and_then(|(_, v)| v.as_str())
                    .map(str::to_string)
                else {
                    continue;
                };
                for (u, props) in &layers {
                    if *u != use_ {
                        continue;
                    }
                    if !l.iter().any(|(k, _)| k == "props") {
                        l.push(("props".into(), Value::Obj(vec![])));
                    }
                    if let Some((_, Value::Obj(p))) = l.iter_mut().find(|(k, _)| k == "props") {
                        for (k, v) in props {
                            if !p.iter().any(|(k2, _)| k2 == k) {
                                p.push((k.clone(), v.clone()));
                            }
                        }
                    }
                }
                if is_3d(&use_) {
                    if let Some((obj_defaults, _)) = &default_object {
                        if let Some((_, Value::Obj(p))) = l.iter_mut().find(|(k, _)| k == "props") {
                            if let Some((_, Value::Arr(objs))) =
                                p.iter_mut().find(|(k, _)| k == "objects")
                            {
                                for obj in objs.iter_mut() {
                                    let Value::Obj(o) = obj else { continue };
                                    for (k, v) in obj_defaults {
                                        if !o.iter().any(|(k2, _)| k2 == k) {
                                            o.push((k.clone(), v.clone()));
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    fn resolve_beats(&mut self, root: &mut Obj) {
        let beats = std::mem::take(&mut self.beats);
        if beats.is_empty() {
            return;
        }
        let dir_bpm = root
            .iter()
            .find(|(k, _)| k == "direction")
            .and_then(|(_, v)| v.get("bpm"))
            .and_then(Value::as_num)
            .or_else(|| {
                root.iter()
                    .find(|(k, _)| k == "bpm")
                    .and_then(|(_, v)| v.as_num())
            });
        for (path, n) in beats {
            let scene_bpm = path
                .strip_prefix("scenes[")
                .and_then(|rest| rest.split_once(']'))
                .and_then(|(idx, _)| idx.parse::<usize>().ok())
                .and_then(|idx| {
                    root.iter()
                        .find(|(k, _)| k == "scenes")
                        .and_then(|(_, v)| match v {
                            Value::Arr(a) => a.get(idx),
                            _ => None,
                        })
                        .and_then(|s| s.get("bpm"))
                        .and_then(Value::as_num)
                });
            let Some(bpm) = scene_bpm.or(dir_bpm).filter(|b| *b > 0.0) else {
                self.diag_at(
                    &path,
                    Severity::Error,
                    "unit",
                    "la durée en temps (b/beat) a besoin d'un « bpm »".into(),
                    Some("ajoutez « bpm 120 » dans direction ou dans la scène".into()),
                );
                continue;
            };
            let secs = n * 60.0 / bpm;
            if let Some(slot) = get_mut_by_path(root, &path) {
                *slot = Value::Num(secs);
            }
        }
    }
}

fn get_mut_by_path<'a>(root: &'a mut Obj, path: &str) -> Option<&'a mut Value> {
    let mut parts = path.split('.').peekable();
    let first = parts.next()?;
    let (name, idx) = split_index(first);
    let mut cur = &mut root.iter_mut().find(|(k, _)| k == name)?.1;
    for i in idx {
        cur = match cur {
            Value::Arr(a) => a.get_mut(i)?,
            _ => return None,
        };
    }
    for part in parts {
        let (name, idx) = split_index(part);
        cur = match cur {
            Value::Obj(o) => &mut o.iter_mut().find(|(k, _)| k == name)?.1,
            _ => return None,
        };
        for i in idx {
            cur = match cur {
                Value::Arr(a) => a.get_mut(i)?,
                _ => return None,
            };
        }
    }
    Some(cur)
}

fn split_index(segment: &str) -> (&str, Vec<usize>) {
    let Some(first) = segment.find('[') else {
        return (segment, vec![]);
    };
    let name = &segment[..first];
    let mut indices = vec![];
    let mut rest = &segment[first..];
    while let Some(start) = rest.strip_prefix('[') {
        let Some((num, tail)) = start.split_once(']') else {
            break;
        };
        if let Ok(i) = num.parse::<usize>() {
            indices.push(i);
        }
        rest = tail;
    }
    (name, indices)
}

fn collect_texts(v: &Value, out: &mut Vec<String>) {
    match v {
        Value::Str(s) => out.push(s.clone()),
        Value::Arr(a) => a.iter().for_each(|x| collect_texts(x, out)),
        Value::Obj(o) => o.iter().for_each(|(_, x)| collect_texts(x, out)),
        _ => {}
    }
}

fn lookup_var(
    scopes: &[HashMap<String, Value>],
    used: &RefCell<HashSet<String>>,
    name: &str,
) -> Result<Value, (String, Option<String>)> {
    let bare = name.trim_start_matches('$');
    let (head, rest) = match bare.split_once('.') {
        Some((h, r)) => (h, Some(r)),
        None => (bare, None),
    };
    used.borrow_mut().insert(format!("let:{head}"));
    if ["assets", "data", "voice"].contains(&head) {
        return Ok(Value::Str(format!("${bare}")));
    }
    let Some(mut v) = scopes.iter().rev().find_map(|s| s.get(head)).cloned() else {
        let mut known: Vec<&str> = scopes
            .iter()
            .flat_map(|s| s.keys().map(String::as_str))
            .collect();
        known.extend(["assets", "data", "voice"]);
        let aide = suggest(head, known.iter().copied())
            .map(|s| s.replace("« ", "« $"))
            .or_else(|| Some(format!("déclarez-le avant : let {head} = …")));
        return Err((format!("${head} n'est pas défini"), aide));
    };
    if let Some(rest) = rest {
        for part in rest.split('.') {
            let next = match &v {
                Value::Obj(_) => v.get(part).cloned(),
                Value::Arr(a) => part.parse::<usize>().ok().and_then(|i| a.get(i).cloned()),
                _ => None,
            };
            match next {
                Some(n) => v = n,
                None => {
                    return Err((
                        format!("${bare} : « {part} » n'existe pas dans ${head}"),
                        None,
                    ))
                }
            }
        }
    }
    Ok(v)
}
