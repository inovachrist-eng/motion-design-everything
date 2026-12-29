//! Les calculs entre parenthèses, faits à la compilation : `($n * 0.5s)`, `("./img/" + $i + ".jpg")`.
//!
//! Une formule que le moteur calcule à chaque image (`sin(t * 3.)`) n'est pas un calcul de
//! compilation : elle s'écrit entre guillemets, comme dans film.json.

use crate::lexer::{Tok, Token};
use crate::value::{fmt_num, Value};

pub struct ExprError {
    pub at: usize,
    pub message: String,
    pub aide: Option<String>,
}

/// `lookup` donne la valeur d'un `$nom` (avec ses champs) ou une erreur déjà rédigée.
pub fn eval(
    toks: &[Token],
    lookup: &mut dyn FnMut(&str, usize) -> Result<Value, ExprError>,
) -> Result<Value, ExprError> {
    let mut p = P { toks, i: 0, lookup };
    let v = p.compare()?;
    if p.i < toks.len() {
        return Err(p.err(
            "fin du calcul attendue",
            Some("vérifiez les opérateurs et les parenthèses"),
        ));
    }
    Ok(v)
}

struct P<'a, 'b> {
    toks: &'a [Token],
    i: usize,
    lookup: &'b mut dyn FnMut(&str, usize) -> Result<Value, ExprError>,
}

const FUNCTIONS: [&str; 12] = [
    "min", "max", "abs", "sqrt", "floor", "ceil", "round", "sin", "cos", "tan", "pow", "clamp",
];

impl P<'_, '_> {
    fn peek(&self) -> Option<&Tok> {
        self.toks.get(self.i).map(|t| &t.tok)
    }

    fn err(&self, m: &str, aide: Option<&str>) -> ExprError {
        ExprError {
            at: self.i.min(self.toks.len().saturating_sub(1)),
            message: m.into(),
            aide: aide.map(str::to_string),
        }
    }

    fn compare(&mut self) -> Result<Value, ExprError> {
        let a = self.expr()?;
        let Some(Tok::Cmp(op)) = self.peek().cloned() else {
            return Ok(a);
        };
        let at = self.i;
        self.i += 1;
        let b = self.expr()?;
        let r = match (&a, &b) {
            (Value::Num(x), Value::Num(y)) => match op {
                "==" => x == y,
                "!=" => x != y,
                "<" => x < y,
                ">" => x > y,
                "<=" => x <= y,
                _ => x >= y,
            },
            _ if op == "==" => a == b,
            _ if op == "!=" => a != b,
            _ => {
                return Err(ExprError {
                    at,
                    message: format!("« {op} » compare des nombres"),
                    aide: None,
                })
            }
        };
        Ok(Value::Bool(r))
    }

    fn expr(&mut self) -> Result<Value, ExprError> {
        let mut a = self.term()?;
        while let Some(Tok::Op(c @ ('+' | '-'))) = self.peek().cloned() {
            let at = self.i;
            self.i += 1;
            let b = self.term()?;
            a = binary(c, a, b).map_err(|m| ExprError {
                at,
                message: m,
                aide: None,
            })?;
        }
        Ok(a)
    }

    fn term(&mut self) -> Result<Value, ExprError> {
        let mut a = self.unary()?;
        while let Some(Tok::Op(c @ ('*' | '/' | '%'))) = self.peek().cloned() {
            let at = self.i;
            self.i += 1;
            let b = self.unary()?;
            a = binary(c, a, b).map_err(|m| ExprError {
                at,
                message: m,
                aide: None,
            })?;
        }
        Ok(a)
    }

    fn unary(&mut self) -> Result<Value, ExprError> {
        if let Some(Tok::Op('-')) = self.peek() {
            let at = self.i;
            self.i += 1;
            let v = self.unary()?;
            return match v {
                Value::Num(n) => Ok(Value::Num(-n)),
                _ => Err(ExprError {
                    at,
                    message: "seul un nombre peut être négatif".into(),
                    aide: None,
                }),
            };
        }
        if let Some(Tok::Op('+')) = self.peek() {
            self.i += 1;
        }
        self.primary()
    }

    fn primary(&mut self) -> Result<Value, ExprError> {
        let at = self.i;
        let Some(t) = self.peek().cloned() else {
            return Err(self.err("le calcul s'arrête trop tôt", None));
        };
        self.i += 1;
        match t {
            Tok::Num(n, _) => Ok(Value::Num(n)),
            Tok::Str(s) => Ok(Value::Str(s)),
            Tok::LParen => {
                let v = self.compare()?;
                match self.peek() {
                    Some(Tok::RParen) => {
                        self.i += 1;
                        Ok(v)
                    }
                    _ => Err(self.err("parenthèse fermante attendue", None)),
                }
            }
            Tok::Word(w) if w.starts_with('$') => (self.lookup)(&w, at),
            Tok::Word(w) if w == "pi" => Ok(Value::Num(std::f64::consts::PI)),
            Tok::Word(w) if w == "vrai" || w == "true" || w == "oui" => Ok(Value::Bool(true)),
            Tok::Word(w) if w == "faux" || w == "false" || w == "non" => Ok(Value::Bool(false)),
            Tok::Word(w) if FUNCTIONS.contains(&w.as_str()) => {
                if self.peek() != Some(&Tok::LParen) {
                    return Err(ExprError {
                        at,
                        message: format!("« {w} » s'utilise avec des parenthèses : {w}(…)"),
                        aide: None,
                    });
                }
                self.i += 1;
                let mut args = vec![];
                loop {
                    if self.peek() == Some(&Tok::RParen) {
                        self.i += 1;
                        break;
                    }
                    let a = self.expr()?;
                    let Value::Num(n) = a else {
                        return Err(ExprError {
                            at,
                            message: format!("{w}(…) prend des nombres"),
                            aide: None,
                        });
                    };
                    args.push(n);
                    match self.peek() {
                        Some(Tok::Comma) => self.i += 1,
                        Some(Tok::RParen) => {}
                        _ => return Err(self.err("virgule ou parenthèse fermante attendue", None)),
                    }
                }
                call(&w, &args).map(Value::Num).map_err(|m| ExprError {
                    at,
                    message: m,
                    aide: None,
                })
            }
            Tok::Word(w) => Err(ExprError {
                at,
                message: format!("« {w} » n'est pas connu au moment de la compilation"),
                aide: Some(
                    if ["t", "i", "n", "temps", "son", "duree", "film"].contains(&w.as_str()) {
                        format!("« {w} » change à chaque image : écrivez la formule entre guillemets, \"…\", le moteur la calculera")
                    } else {
                        format!("une valeur nommée s'écrit ${w} (déclarée avec « soit {w} = … »)")
                    },
                ),
            }),
            _ => Err(ExprError {
                at,
                message: "nombre, texte, $nom ou fonction attendu".into(),
                aide: None,
            }),
        }
    }
}

fn binary(op: char, a: Value, b: Value) -> Result<Value, String> {
    match (op, &a, &b) {
        (_, Value::Num(x), Value::Num(y)) => Ok(Value::Num(match op {
            '+' => x + y,
            '-' => x - y,
            '*' => x * y,
            '/' => {
                if *y == 0.0 {
                    return Err("division par zéro".into());
                }
                x / y
            }
            _ => {
                if *y == 0.0 {
                    return Err("reste d'une division par zéro".into());
                }
                x % y
            }
        })),
        ('+', Value::Str(_), _) | ('+', _, Value::Str(_)) => {
            let text = |v: &Value| match v {
                Value::Str(s) => Ok(s.clone()),
                Value::Num(n) => Ok(fmt_num(*n)),
                Value::Bool(b) => Ok(b.to_string()),
                _ => Err("on ne colle à un texte qu'un texte, un nombre ou un booléen".to_string()),
            };
            Ok(Value::Str(text(&a)? + &text(&b)?))
        }
        _ => Err(format!(
            "« {op} » ne s'applique qu'à des nombres (ou + pour coller des textes)"
        )),
    }
}

fn call(f: &str, a: &[f64]) -> Result<f64, String> {
    let want = |n: usize| {
        if a.len() == n {
            Ok(())
        } else {
            Err(format!(
                "{f}(…) prend {n} nombre{}",
                if n > 1 { "s" } else { "" }
            ))
        }
    };
    Ok(match f {
        "min" | "max" => {
            if a.is_empty() {
                return Err(format!("{f}(…) prend au moins un nombre"));
            }
            let it = a.iter().copied();
            if f == "min" {
                it.fold(f64::INFINITY, f64::min)
            } else {
                it.fold(f64::NEG_INFINITY, f64::max)
            }
        }
        "clamp" => {
            want(3)?;
            a[0].max(a[1]).min(a[2])
        }
        "pow" => {
            want(2)?;
            a[0].powf(a[1])
        }
        _ => {
            want(1)?;
            let x = a[0];
            match f {
                "abs" => x.abs(),
                "sqrt" => {
                    if x < 0.0 {
                        return Err("racine d'un nombre négatif".into());
                    }
                    x.sqrt()
                }
                "floor" => x.floor(),
                "ceil" => x.ceil(),
                "round" => x.round(),
                // En degrés, comme les angles de film.json : sin(90) vaut 1, sin(1.57rad) aussi.
                "sin" => x.to_radians().sin(),
                "cos" => x.to_radians().cos(),
                _ => x.to_radians().tan(),
            }
        }
    })
}
