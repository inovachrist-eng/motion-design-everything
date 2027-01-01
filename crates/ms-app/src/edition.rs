//! Atomic editing state, command contract, track flags, keyframes, and undo/redo for Montage.
// Full command contract & helpers are exercised by unit tests and kept ready for UI wiring.
#![allow(dead_code)]

use std::collections::BTreeMap;

/// Maximum number of undo snapshots retained in memory.
const MAX_HISTORY: usize = 64;

/// Minimum and maximum global audio gain in decibels.
pub const MIN_GAIN_DB: f32 = -60.0;
pub const MAX_GAIN_DB: f32 = 12.0;

/// Identifier for a timeline track or an individual layer within a scene.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum TrackId {
    Scenes,
    Layers,
    Voice,
    Layer { scene: usize, layer: usize },
}

impl TrackId {
    /// True when this identifier refers to one of the three top-level timeline tracks.
    pub fn is_top_level(self) -> bool {
        matches!(self, Self::Scenes | Self::Layers | Self::Voice)
    }
}

/// Mute, solo, and lock flags for a track or layer.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TrackFlags {
    pub mute: bool,
    pub solo: bool,
    pub lock: bool,
}

impl TrackFlags {
    /// Effective audibility given whether *any* peer track has solo enabled.
    ///
    /// Precedence: `mute` always silences; otherwise, if any track is soloed,
    /// only soloed tracks remain audible.
    pub fn is_audible(self, any_solo: bool) -> bool {
        if self.mute {
            false
        } else if any_solo {
            self.solo
        } else {
            true
        }
    }
}

/// Interpolation curve used between a keyframe and the next one.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum KeyframeCurve {
    #[default]
    Linear,
    EaseInOut,
}

impl KeyframeCurve {
    /// Maps a normalized progress `u` in `[0.0, 1.0]` through this curve.
    pub fn apply(self, u: f32) -> f32 {
        let u = u.clamp(0.0, 1.0);
        match self {
            Self::Linear => u,
            Self::EaseInOut => u * u * (3.0 - 2.0 * u),
        }
    }
}

/// Property target for a keyframe sequence.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct KeyframeTarget {
    pub scene: usize,
    pub layer: usize,
    pub property: String,
}

impl KeyframeTarget {
    pub fn new(scene: usize, layer: usize, property: impl Into<String>) -> Self {
        Self {
            scene,
            layer,
            property: property.into(),
        }
    }
}

/// A single keyframe at `time` (seconds) with a scalar `value` and outgoing `curve`.
#[derive(Clone, Debug, PartialEq)]
pub struct Keyframe {
    pub time: f32,
    pub value: f32,
    pub curve: KeyframeCurve,
}

impl Keyframe {
    pub fn new(time: f32, value: f32, curve: KeyframeCurve) -> Self {
        Self { time, value, curve }
    }
}

/// Evaluates a sorted (by time) slice of keyframes at `time`.
/// Returns `None` if `keys` is empty, clamps to endpoints outside the range.
pub fn evaluate_keyframes(keys: &[Keyframe], time: f32) -> Option<f32> {
    let first = keys.first()?;
    if time <= first.time {
        return Some(first.value);
    }
    let last = keys.last()?;
    if time >= last.time {
        return Some(last.value);
    }
    for pair in keys.windows(2) {
        let (a, b) = (&pair[0], &pair[1]);
        if time >= a.time && time <= b.time {
            let span = b.time - a.time;
            if span <= f32::EPSILON {
                return Some(b.value);
            }
            let u = (time - a.time) / span;
            let eased = a.curve.apply(u);
            return Some(a.value + (b.value - a.value) * eased);
        }
    }
    Some(last.value)
}

/// Atomic editing commands supported by Montage.
#[derive(Clone, Debug, PartialEq)]
pub enum EditCommand {
    SelectLayer {
        scene: usize,
        layer: Option<usize>,
    },
    ToggleMute {
        track: TrackId,
    },
    ToggleSolo {
        track: TrackId,
    },
    ToggleLock {
        track: TrackId,
    },
    SetAudioGainDb {
        gain_db: f32,
    },
    AddKeyframe {
        target: KeyframeTarget,
        keyframe: Keyframe,
    },
    RemoveKeyframe {
        target: KeyframeTarget,
        time: f32,
    },
}

/// Error returned when an `EditCommand` cannot be applied.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum EditError {
    Locked(TrackId),
    NotFound,
}

#[derive(Clone, Debug, PartialEq)]
struct Snapshot {
    selected_layer: Option<(usize, usize)>,
    track_flags: BTreeMap<TrackId, TrackFlags>,
    audio_gain_db: f32,
    keyframes: BTreeMap<KeyframeTarget, Vec<Keyframe>>,
}

/// Testable Montage editing state with undo/redo history.
#[derive(Clone, Debug)]
pub struct EditionState {
    selected_layer: Option<(usize, usize)>,
    track_flags: BTreeMap<TrackId, TrackFlags>,
    audio_gain_db: f32,
    keyframes: BTreeMap<KeyframeTarget, Vec<Keyframe>>,
    undo_stack: Vec<Snapshot>,
    redo_stack: Vec<Snapshot>,
}

impl Default for EditionState {
    fn default() -> Self {
        Self {
            selected_layer: None,
            track_flags: BTreeMap::new(),
            audio_gain_db: 0.0,
            keyframes: BTreeMap::new(),
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
        }
    }
}

impl EditionState {
    pub fn selected_layer(&self) -> Option<(usize, usize)> {
        self.selected_layer
    }

    pub fn flags(&self, track: TrackId) -> TrackFlags {
        self.track_flags.get(&track).copied().unwrap_or_default()
    }

    pub fn audio_gain_db(&self) -> f32 {
        self.audio_gain_db
    }

    pub fn any_top_level_solo(&self) -> bool {
        [TrackId::Scenes, TrackId::Layers, TrackId::Voice]
            .into_iter()
            .any(|id| self.flags(id).solo)
    }

    /// True if the given top-level track is effectively audible under mute/solo rules.
    pub fn is_track_audible(&self, track: TrackId) -> bool {
        let any_solo = self.any_top_level_solo();
        self.flags(track).is_audible(any_solo)
    }

    /// Effective audibility of a specific layer, considering both the `Layers`
    /// track and the individual layer's flags.
    pub fn is_layer_audible(&self, scene: usize, layer: usize) -> bool {
        if !self.is_track_audible(TrackId::Layers) {
            return false;
        }
        let layer_flags = self.flags(TrackId::Layer { scene, layer });
        if layer_flags.mute {
            return false;
        }
        let any_layer_solo = self
            .track_flags
            .iter()
            .any(|(id, f)| matches!(id, TrackId::Layer { scene: s, .. } if *s == scene) && f.solo);
        layer_flags.is_audible(any_layer_solo)
    }

    /// True if a track or layer is locked (a locked `Layers` track also locks its layers).
    pub fn is_locked(&self, track: TrackId) -> bool {
        if self.flags(track).lock {
            return true;
        }
        if matches!(track, TrackId::Layer { .. }) && self.flags(TrackId::Layers).lock {
            return true;
        }
        false
    }

    /// Keyframes for a specific target, sorted by time.
    pub fn keyframes(&self, target: &KeyframeTarget) -> &[Keyframe] {
        self.keyframes.get(target).map_or(&[], Vec::as_slice)
    }

    /// Total number of keyframes attached to a specific layer across all properties.
    pub fn layer_keyframe_count(&self, scene: usize, layer: usize) -> usize {
        self.keyframes
            .iter()
            .filter(|(t, _)| t.scene == scene && t.layer == layer)
            .map(|(_, v)| v.len())
            .sum()
    }

    /// Evaluates a keyframe target at `time`.
    pub fn evaluate(&self, target: &KeyframeTarget, time: f32) -> Option<f32> {
        evaluate_keyframes(self.keyframes(target), time)
    }

    pub fn can_undo(&self) -> bool {
        !self.undo_stack.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo_stack.is_empty()
    }

    fn snapshot(&self) -> Snapshot {
        Snapshot {
            selected_layer: self.selected_layer,
            track_flags: self.track_flags.clone(),
            audio_gain_db: self.audio_gain_db,
            keyframes: self.keyframes.clone(),
        }
    }

    fn restore(&mut self, snap: Snapshot) {
        self.selected_layer = snap.selected_layer;
        self.track_flags = snap.track_flags;
        self.audio_gain_db = snap.audio_gain_db;
        self.keyframes = snap.keyframes;
    }

    fn push_undo(&mut self, snap: Snapshot) {
        if self.undo_stack.len() >= MAX_HISTORY {
            self.undo_stack.remove(0);
        }
        self.undo_stack.push(snap);
        self.redo_stack.clear();
    }

    /// Applies an atomic `EditCommand`. Locked tracks block mutating commands
    /// (except `ToggleLock`, which always remains available to unlock).
    pub fn apply(&mut self, cmd: EditCommand) -> Result<(), EditError> {
        let before = self.snapshot();
        match cmd {
            EditCommand::SelectLayer { scene, layer } => {
                self.selected_layer = layer.map(|l| (scene, l));
            }
            EditCommand::ToggleMute { track } => {
                if self.is_locked(track) {
                    return Err(EditError::Locked(track));
                }
                let entry = self.track_flags.entry(track).or_default();
                entry.mute = !entry.mute;
            }
            EditCommand::ToggleSolo { track } => {
                if self.is_locked(track) {
                    return Err(EditError::Locked(track));
                }
                let entry = self.track_flags.entry(track).or_default();
                entry.solo = !entry.solo;
            }
            EditCommand::ToggleLock { track } => {
                let entry = self.track_flags.entry(track).or_default();
                entry.lock = !entry.lock;
            }
            EditCommand::SetAudioGainDb { gain_db } => {
                if self.is_locked(TrackId::Voice) {
                    return Err(EditError::Locked(TrackId::Voice));
                }
                self.audio_gain_db = gain_db.clamp(MIN_GAIN_DB, MAX_GAIN_DB);
            }
            EditCommand::AddKeyframe { target, keyframe } => {
                let layer_id = TrackId::Layer {
                    scene: target.scene,
                    layer: target.layer,
                };
                if self.is_locked(layer_id) {
                    return Err(EditError::Locked(layer_id));
                }
                let list = self.keyframes.entry(target).or_default();
                if let Some(existing) = list
                    .iter_mut()
                    .find(|k| (k.time - keyframe.time).abs() < 1e-4)
                {
                    *existing = keyframe;
                } else {
                    list.push(keyframe);
                    list.sort_by(|a, b| a.time.total_cmp(&b.time));
                }
            }
            EditCommand::RemoveKeyframe { target, time } => {
                let layer_id = TrackId::Layer {
                    scene: target.scene,
                    layer: target.layer,
                };
                if self.is_locked(layer_id) {
                    return Err(EditError::Locked(layer_id));
                }
                let Some(list) = self.keyframes.get_mut(&target) else {
                    return Err(EditError::NotFound);
                };
                let Some(pos) = list.iter().position(|k| (k.time - time).abs() < 1e-4) else {
                    return Err(EditError::NotFound);
                };
                list.remove(pos);
                if list.is_empty() {
                    self.keyframes.remove(&target);
                }
            }
        }
        if self.snapshot() != before {
            self.push_undo(before);
        }
        Ok(())
    }

    pub fn undo(&mut self) -> bool {
        let Some(prev) = self.undo_stack.pop() else {
            return false;
        };
        let current = self.snapshot();
        self.redo_stack.push(current);
        self.restore(prev);
        true
    }

    pub fn redo(&mut self) -> bool {
        let Some(next) = self.redo_stack.pop() else {
            return false;
        };
        let current = self.snapshot();
        self.undo_stack.push(current);
        self.restore(next);
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mute_and_solo_precedence() {
        let mut ed = EditionState::default();
        assert!(ed.is_track_audible(TrackId::Scenes));
        assert!(ed.is_track_audible(TrackId::Layers));
        assert!(ed.is_track_audible(TrackId::Voice));

        // Mute silences only that track.
        ed.apply(EditCommand::ToggleMute {
            track: TrackId::Voice,
        })
        .unwrap();
        assert!(!ed.is_track_audible(TrackId::Voice));
        assert!(ed.is_track_audible(TrackId::Scenes));

        // Solo takes precedence over non-solo tracks.
        ed.apply(EditCommand::ToggleSolo {
            track: TrackId::Layers,
        })
        .unwrap();
        assert!(ed.is_track_audible(TrackId::Layers));
        assert!(!ed.is_track_audible(TrackId::Scenes));
        assert!(!ed.is_track_audible(TrackId::Voice));

        // Mute overrides solo on the same track.
        ed.apply(EditCommand::ToggleMute {
            track: TrackId::Layers,
        })
        .unwrap();
        assert!(!ed.is_track_audible(TrackId::Layers));
    }

    #[test]
    fn lock_blocks_mutating_edits_until_unlocked() {
        let mut ed = EditionState::default();
        let target = KeyframeTarget::new(0, 1, "opacity");

        ed.apply(EditCommand::ToggleLock {
            track: TrackId::Voice,
        })
        .unwrap();
        assert_eq!(
            ed.apply(EditCommand::SetAudioGainDb { gain_db: -6.0 }),
            Err(EditError::Locked(TrackId::Voice))
        );
        assert_eq!(
            ed.apply(EditCommand::ToggleMute {
                track: TrackId::Voice
            }),
            Err(EditError::Locked(TrackId::Voice))
        );
        assert_eq!(ed.audio_gain_db(), 0.0);

        // Unlocking is allowed and restores edits.
        ed.apply(EditCommand::ToggleLock {
            track: TrackId::Voice,
        })
        .unwrap();
        ed.apply(EditCommand::SetAudioGainDb { gain_db: -6.0 })
            .unwrap();
        assert_eq!(ed.audio_gain_db(), -6.0);

        // Locking the parent Layers track blocks layer keyframe edits.
        ed.apply(EditCommand::ToggleLock {
            track: TrackId::Layers,
        })
        .unwrap();
        assert_eq!(
            ed.apply(EditCommand::AddKeyframe {
                target: target.clone(),
                keyframe: Keyframe::new(1.0, 0.5, KeyframeCurve::Linear),
            }),
            Err(EditError::Locked(TrackId::Layer { scene: 0, layer: 1 }))
        );
    }

    #[test]
    fn keyframe_evaluation_linear_and_ease_in_out() {
        let linear = vec![
            Keyframe::new(0.0, 0.0, KeyframeCurve::Linear),
            Keyframe::new(2.0, 10.0, KeyframeCurve::Linear),
        ];
        assert_eq!(evaluate_keyframes(&linear, -1.0), Some(0.0));
        assert_eq!(evaluate_keyframes(&linear, 0.0), Some(0.0));
        assert!((evaluate_keyframes(&linear, 0.5).unwrap() - 2.5).abs() < 1e-4);
        assert!((evaluate_keyframes(&linear, 1.0).unwrap() - 5.0).abs() < 1e-4);
        assert_eq!(evaluate_keyframes(&linear, 3.0), Some(10.0));

        let eased = vec![
            Keyframe::new(0.0, 0.0, KeyframeCurve::EaseInOut),
            Keyframe::new(1.0, 1.0, KeyframeCurve::Linear),
        ];
        let q1 = evaluate_keyframes(&eased, 0.25).unwrap();
        let mid = evaluate_keyframes(&eased, 0.5).unwrap();
        let q3 = evaluate_keyframes(&eased, 0.75).unwrap();
        // Smoothstep at 0.25 is 0.15625 (< linear 0.25), 0.5 is 0.5, 0.75 is 0.84375 (> linear 0.75).
        assert!(q1 < 0.25 && (q1 - 0.15625).abs() < 1e-4);
        assert!((mid - 0.5).abs() < 1e-4);
        assert!(q3 > 0.75 && (q3 - 0.84375).abs() < 1e-4);
    }

    #[test]
    fn undo_and_redo_stack() {
        let mut ed = EditionState::default();
        let target = KeyframeTarget::new(0, 0, "scale");

        assert!(!ed.can_undo());
        assert!(!ed.can_redo());

        ed.apply(EditCommand::SelectLayer {
            scene: 0,
            layer: Some(0),
        })
        .unwrap();
        ed.apply(EditCommand::AddKeyframe {
            target: target.clone(),
            keyframe: Keyframe::new(0.5, 1.2, KeyframeCurve::EaseInOut),
        })
        .unwrap();
        ed.apply(EditCommand::SetAudioGainDb { gain_db: 3.0 })
            .unwrap();

        assert_eq!(ed.layer_keyframe_count(0, 0), 1);
        assert_eq!(ed.audio_gain_db(), 3.0);

        assert!(ed.undo());
        assert_eq!(ed.audio_gain_db(), 0.0);
        assert_eq!(ed.layer_keyframe_count(0, 0), 1);

        assert!(ed.undo());
        assert_eq!(ed.layer_keyframe_count(0, 0), 0);

        assert!(ed.redo());
        assert_eq!(ed.layer_keyframe_count(0, 0), 1);

        // New edit clears redo history.
        ed.apply(EditCommand::RemoveKeyframe {
            target: target.clone(),
            time: 0.5,
        })
        .unwrap();
        assert!(!ed.can_redo());
        assert_eq!(ed.layer_keyframe_count(0, 0), 0);
    }
}
