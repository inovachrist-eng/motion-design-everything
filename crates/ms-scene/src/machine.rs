//! Scene lifecycle state machine and host hardware profile detection.

use std::env::{self, consts};
use std::fmt;
use std::thread;

/// Lifecycle stages of a 3D scene from authoring through verified rendering.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SceneLifecycleState {
    Draft,
    Validated,
    ProofPassed,
    Prepared,
    Rendered,
    Failed,
}

impl fmt::Display for SceneLifecycleState {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let label = match self {
            Self::Draft => "draft",
            Self::Validated => "validated",
            Self::ProofPassed => "proof_passed",
            Self::Prepared => "prepared",
            Self::Rendered => "rendered",
            Self::Failed => "failed",
        };
        f.write_str(label)
    }
}

/// Error returned when a lifecycle transition violates the allowed state graph.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TransitionError {
    pub from: SceneLifecycleState,
    pub to: SceneLifecycleState,
    pub reason: String,
}

impl fmt::Display for TransitionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "invalid scene transition {} -> {}: {}",
            self.from, self.to, self.reason
        )
    }
}

impl std::error::Error for TransitionError {}

/// Record of a completed lifecycle transition.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StateTransition {
    pub from: SceneLifecycleState,
    pub to: SceneLifecycleState,
    pub note: String,
}

/// Deterministic state machine enforcing valid scene lifecycle transitions.
#[derive(Debug, Clone)]
pub struct SceneStateMachine {
    state: SceneLifecycleState,
    history: Vec<StateTransition>,
    failure_reason: Option<String>,
}

impl Default for SceneStateMachine {
    fn default() -> Self {
        Self::new()
    }
}

impl SceneStateMachine {
    pub fn new() -> Self {
        Self {
            state: SceneLifecycleState::Draft,
            history: Vec::new(),
            failure_reason: None,
        }
    }

    pub fn state(&self) -> SceneLifecycleState {
        self.state
    }

    pub fn history(&self) -> &[StateTransition] {
        &self.history
    }

    pub fn failure_reason(&self) -> Option<&str> {
        self.failure_reason.as_deref()
    }

    /// Returns whether moving directly from `from` to `to` is permitted.
    pub fn is_allowed(from: SceneLifecycleState, to: SceneLifecycleState) -> bool {
        matches!(
            (from, to),
            (SceneLifecycleState::Draft, SceneLifecycleState::Validated)
                | (SceneLifecycleState::Draft, SceneLifecycleState::Failed)
                | (
                    SceneLifecycleState::Validated,
                    SceneLifecycleState::ProofPassed
                )
                | (SceneLifecycleState::Validated, SceneLifecycleState::Draft)
                | (SceneLifecycleState::Validated, SceneLifecycleState::Failed)
                | (
                    SceneLifecycleState::ProofPassed,
                    SceneLifecycleState::Prepared
                )
                | (SceneLifecycleState::ProofPassed, SceneLifecycleState::Draft)
                | (
                    SceneLifecycleState::ProofPassed,
                    SceneLifecycleState::Failed
                )
                | (SceneLifecycleState::Prepared, SceneLifecycleState::Rendered)
                | (SceneLifecycleState::Prepared, SceneLifecycleState::Failed)
                | (SceneLifecycleState::Rendered, SceneLifecycleState::Draft)
                | (SceneLifecycleState::Rendered, SceneLifecycleState::Prepared)
                | (SceneLifecycleState::Failed, SceneLifecycleState::Draft)
        )
    }

    /// Attempts to advance the machine to `next`, recording the transition on success.
    pub fn transition(
        &mut self,
        next: SceneLifecycleState,
        note: impl Into<String>,
    ) -> Result<SceneLifecycleState, TransitionError> {
        let from = self.state;
        if !Self::is_allowed(from, next) {
            return Err(TransitionError {
                from,
                to: next,
                reason: format!("transition from {from} to {next} is not allowed"),
            });
        }
        let note_str = note.into();
        if next == SceneLifecycleState::Failed {
            self.failure_reason = if note_str.is_empty() {
                Some("unspecified failure".to_string())
            } else {
                Some(note_str.clone())
            };
        } else {
            self.failure_reason = None;
        }
        self.state = next;
        self.history.push(StateTransition {
            from,
            to: next,
            note: note_str,
        });
        Ok(self.state)
    }

    /// Convenience helper to transition into [`SceneLifecycleState::Failed`].
    pub fn fail(
        &mut self,
        reason: impl Into<String>,
    ) -> Result<SceneLifecycleState, TransitionError> {
        self.transition(SceneLifecycleState::Failed, reason)
    }

    /// Resets the machine back to [`SceneLifecycleState::Draft`] if allowed from the current state.
    pub fn reset(&mut self) -> Result<SceneLifecycleState, TransitionError> {
        if self.state == SceneLifecycleState::Draft {
            return Ok(SceneLifecycleState::Draft);
        }
        self.transition(SceneLifecycleState::Draft, "reset to draft")
    }
}

/// Host environment profile gathered solely from standard library APIs.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HostProfile {
    pub os: &'static str,
    pub arch: &'static str,
    pub env_abi: Option<&'static str>,
    pub debug_build: bool,
    pub available_parallelism: usize,
    pub cpu_model: Option<String>,
    pub logical_cpus: Option<usize>,
}

impl HostProfile {
    /// Detects basic host capabilities using only `std::env` and `std::thread::available_parallelism`.
    pub fn detect() -> Self {
        let available_parallelism = thread::available_parallelism()
            .map(usize::from)
            .unwrap_or(1);

        let env_abi = if cfg!(target_env = "gnu") {
            Some("gnu")
        } else if cfg!(target_env = "musl") {
            Some("musl")
        } else if cfg!(target_env = "msvc") {
            Some("msvc")
        } else {
            None
        };

        let cpu_model = env::var("PROCESSOR_IDENTIFIER")
            .ok()
            .or_else(|| env::var("HOSTTYPE").ok())
            .filter(|s| !s.trim().is_empty());

        let logical_cpus = env::var("NUMBER_OF_PROCESSORS")
            .ok()
            .and_then(|s| s.trim().parse::<usize>().ok())
            .filter(|&n| n > 0)
            .or(Some(available_parallelism));

        Self {
            os: consts::OS,
            arch: consts::ARCH,
            env_abi,
            debug_build: cfg!(debug_assertions),
            available_parallelism,
            cpu_model,
            logical_cpus,
        }
    }
}
