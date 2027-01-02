//! Incremental O(1) Live Prop Patching Engine indexed by stable `key`.
use crate::timeline::evaluate_element_state;
use crate::validator::MdeError;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;
use std::time::Instant;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PropPatch {
    pub key: String,
    pub prop: String,
    pub value: Value,
    #[serde(default)]
    pub t_sec: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PatchDelta {
    pub key: String,
    pub prop: String,
    pub dirty_count: usize,
    pub frame_state: Vec<f32>, // [opacity, offset_y, scale]
    pub latency_us: u128,
}

pub struct LiveSession {
    root: Value,
    index: HashMap<String, String>, // key -> JSON pointer
    dirty: Vec<String>,
}

impl LiveSession {
    pub fn new(root: Value) -> Self {
        let mut index = HashMap::new();
        Self::build_index(&root, "", &mut index);
        Self {
            root,
            index,
            dirty: Vec::new(),
        }
    }

    fn build_index(val: &Value, ptr: &str, out: &mut HashMap<String, String>) {
        match val {
            Value::Object(map) => {
                if let Some(Value::String(k)) = map.get("key") {
                    if !k.is_empty() {
                        out.insert(k.clone(), ptr.to_string());
                    }
                }
                for (field, v) in map {
                    let next = format!("{ptr}/{}", field.replace('~', "~0").replace('/', "~1"));
                    Self::build_index(v, &next, out);
                }
            }
            Value::Array(arr) => {
                for (i, v) in arr.iter().enumerate() {
                    let next = format!("{ptr}/{i}");
                    Self::build_index(v, &next, out);
                }
            }
            _ => {}
        }
    }

    pub fn key_count(&self) -> usize {
        self.index.len()
    }

    pub fn apply_patch(&mut self, patch: PropPatch) -> Result<PatchDelta, MdeError> {
        let t0 = Instant::now();
        let ptr = self
            .index
            .get(&patch.key)
            .cloned()
            .ok_or_else(|| MdeError::KeyNotFound(patch.key.clone()))?;

        let target = self
            .root
            .pointer_mut(&ptr)
            .and_then(Value::as_object_mut)
            .ok_or_else(|| {
                MdeError::InvalidPatch(format!("Node {} is not an object", patch.key))
            })?;

        target.insert(patch.prop.clone(), patch.value);
        self.dirty.push(patch.key.clone());

        let dur = target
            .get("durationSec")
            .and_then(Value::as_f64)
            .unwrap_or(10.0);
        let st = evaluate_element_state(patch.t_sec, 0.2, 0.42, dur);
        let latency_us = t0.elapsed().as_micros();

        Ok(PatchDelta {
            key: patch.key,
            prop: patch.prop,
            dirty_count: self.dirty.len(),
            frame_state: vec![st.opacity, st.offset_y, st.scale],
            latency_us,
        })
    }
}
