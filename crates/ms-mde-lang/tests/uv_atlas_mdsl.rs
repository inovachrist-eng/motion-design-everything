//! MDSL compilation test for `autoUv` on `scene-3d` objects.

use ms_mde_lang::{compile_source, to_json, Value};

#[test]
fn object_auto_uv_compiles_to_engine_json() {
    let mdsl = r#"
mde 5
title "UV Atlas Test"

scene hero "Hero" 4s {
  narrationMode silent
  layer scene-3d {
    ground studio
    object box {
      autoUv true
    }
  }
}
"#;
    let out = compile_source(mdsl, "film.mdsl", None);
    assert!(
        out.ok(),
        "{}",
        out.diags
            .iter()
            .map(|d| d.render(Some(mdsl)))
            .collect::<Vec<_>>()
            .join("\n")
    );

    fn as_arr(v: &Value) -> Option<&[Value]> {
        match v {
            Value::Arr(items) => Some(items.as_slice()),
            _ => None,
        }
    }
    fn as_bool(v: &Value) -> Option<bool> {
        match v {
            Value::Bool(b) => Some(*b),
            _ => None,
        }
    }

    let obj = out
        .value
        .get("scenes")
        .and_then(as_arr)
        .and_then(|s| s.first())
        .and_then(|s| s.get("layers"))
        .and_then(as_arr)
        .and_then(|l| l.first())
        .and_then(|l| l.get("props"))
        .and_then(|p| p.get("objets"))
        .and_then(as_arr)
        .and_then(|o| o.first())
        .expect("compiled 3D object");

    assert_eq!(obj.get("forme").and_then(Value::as_str), Some("boite"));
    assert_eq!(obj.get("auto_uv").and_then(as_bool), Some(true));
    let json = to_json(&out.value, false);
    assert!(json.contains("\"auto_uv\":true"), "unexpected json: {json}");
}
