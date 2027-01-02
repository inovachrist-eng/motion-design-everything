//! Memory and CPU runtime budget estimation for cloth, strand, and grid fluid simulations.

use serde::{Deserialize, Serialize};

use crate::cloth::{ClothConfig, MAX_CLOTH_VERTICES};
use crate::fluid::{FluidConfig, FLUID_BYTES_PER_CELL, MAX_AXIS, MAX_CELLS};
use crate::strand::{StrandConfig, MAX_STRAND_VERTICES};

/// Bytes retained per cloth vertex across positions, velocities, inverse mass, and solver scratch.
const CLOTH_BYTES_PER_VERTEX: u64 = 64;

/// Bytes retained per strand vertex across positions, velocities, inverse mass, and solver scratch.
const STRAND_BYTES_PER_VERTEX: u64 = 56;

/// Estimated CPU cost per cloth vertex per substep (milliseconds).
const CLOTH_MS_PER_VERTEX_SUBSTEP: f64 = 0.000_055;

/// Estimated CPU cost per strand vertex per substep (milliseconds).
const STRAND_MS_PER_VERTEX_SUBSTEP: f64 = 0.000_045;

/// Estimated CPU cost per fluid cell per substep (milliseconds), calibrated for ~300 ms / 2M cells.
const FLUID_MS_PER_CELL_SUBSTEP: f64 = 0.000_150;

/// Budget evaluation input specification.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PhysicsBudgetSpec {
    pub cloth: Option<ClothConfig>,
    pub strand: Option<StrandConfig>,
    pub fluid: Option<FluidConfig>,
    pub frames: u32,
    pub fps: f32,
    pub max_memory_mb: f64,
    pub max_cpu_ms: f64,
}

/// Per-subsystem memory and per-step timing breakdown.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct PhysicsBudgetBreakdown {
    pub cloth_memory_bytes: u64,
    pub strand_memory_bytes: u64,
    pub fluid_memory_bytes: u64,
    pub cloth_step_ms: f64,
    pub strand_step_ms: f64,
    pub fluid_step_ms: f64,
}

/// Structured violation reported when a physics configuration exceeds limits or budgets.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PhysicsViolation {
    pub code: String,
    pub message: String,
}

/// Result of evaluating a [`PhysicsBudgetSpec`].
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PhysicsBudgetReport {
    pub ok: bool,
    pub estimated_memory_bytes: u64,
    pub estimated_step_ms: f64,
    pub estimated_total_ms: f64,
    pub breakdown: PhysicsBudgetBreakdown,
    pub violations: Vec<PhysicsViolation>,
    pub warnings: Vec<String>,
}

/// Estimates memory and CPU requirements for a physics specification without allocating
/// simulation buffers.
pub fn estimate_physics_budget(spec: &PhysicsBudgetSpec) -> PhysicsBudgetReport {
    let mut violations = Vec::new();
    let mut warnings = Vec::new();

    if !spec.fps.is_finite() || spec.fps <= 0.0 {
        violations.push(PhysicsViolation {
            code: "INVALID_FPS".to_string(),
            message: format!("fps must be finite and positive, got {}", spec.fps),
        });
    }
    if !spec.max_memory_mb.is_finite() || spec.max_memory_mb <= 0.0 {
        violations.push(PhysicsViolation {
            code: "INVALID_MEMORY_BUDGET".to_string(),
            message: format!(
                "max_memory_mb must be finite and positive, got {}",
                spec.max_memory_mb
            ),
        });
    }
    if !spec.max_cpu_ms.is_finite() || spec.max_cpu_ms <= 0.0 {
        violations.push(PhysicsViolation {
            code: "INVALID_CPU_BUDGET".to_string(),
            message: format!(
                "max_cpu_ms must be finite and positive, got {}",
                spec.max_cpu_ms
            ),
        });
    }

    let mut cloth_memory_bytes = 0u64;
    let mut cloth_step_ms = 0.0f64;
    if let Some(cloth) = &spec.cloth {
        if cloth.cols < 2 || cloth.rows < 2 {
            violations.push(PhysicsViolation {
                code: "CLOTH_SIZE_INVALID".to_string(),
                message: format!(
                    "cloth requires cols >= 2 and rows >= 2, got {}x{}",
                    cloth.cols, cloth.rows
                ),
            });
        }
        if cloth.substeps == 0 {
            violations.push(PhysicsViolation {
                code: "CLOTH_SUBSTEPS_INVALID".to_string(),
                message: "cloth substeps must be at least 1".to_string(),
            });
        }
        match cloth.cols.checked_mul(cloth.rows) {
            Some(verts) if verts <= MAX_CLOTH_VERTICES => {
                cloth_memory_bytes = (verts as u64).saturating_mul(CLOTH_BYTES_PER_VERTEX);
                cloth_step_ms =
                    verts as f64 * cloth.substeps.max(1) as f64 * CLOTH_MS_PER_VERTEX_SUBSTEP;
                if verts > 100_000 {
                    warnings.push(format!(
                        "cloth mesh has {verts} vertices; consider fewer substeps or coarser mesh"
                    ));
                }
            }
            _ => {
                violations.push(PhysicsViolation {
                    code: "CLOTH_VERTICES_EXCEEDED".to_string(),
                    message: format!(
                        "cloth vertex count {}x{} exceeds MAX_CLOTH_VERTICES ({MAX_CLOTH_VERTICES})",
                        cloth.cols, cloth.rows
                    ),
                });
            }
        }
    }

    let mut strand_memory_bytes = 0u64;
    let mut strand_step_ms = 0.0f64;
    if let Some(strand) = &spec.strand {
        if strand.segments_per_strand == 0 {
            violations.push(PhysicsViolation {
                code: "STRAND_SEGMENTS_INVALID".to_string(),
                message: "strand segments_per_strand must be at least 1".to_string(),
            });
        }
        if strand.substeps == 0 {
            violations.push(PhysicsViolation {
                code: "STRAND_SUBSTEPS_INVALID".to_string(),
                message: "strand substeps must be at least 1".to_string(),
            });
        }
        let nodes = strand.segments_per_strand.saturating_add(1);
        match strand.strand_count.checked_mul(nodes) {
            Some(verts) if verts <= MAX_STRAND_VERTICES => {
                strand_memory_bytes = (verts as u64).saturating_mul(STRAND_BYTES_PER_VERTEX);
                strand_step_ms =
                    verts as f64 * strand.substeps.max(1) as f64 * STRAND_MS_PER_VERTEX_SUBSTEP;
                if verts > 250_000 {
                    warnings.push(format!(
                        "strand bundle has {verts} vertices; CPU cost may dominate frame time"
                    ));
                }
            }
            _ => {
                violations.push(PhysicsViolation {
                    code: "STRAND_VERTICES_EXCEEDED".to_string(),
                    message: format!(
                        "strand bundle vertex count {}x{} exceeds MAX_STRAND_VERTICES ({MAX_STRAND_VERTICES})",
                        strand.strand_count, nodes
                    ),
                });
            }
        }
    }

    let mut fluid_memory_bytes = 0u64;
    let mut fluid_step_ms = 0.0f64;
    if let Some(fluid) = &spec.fluid {
        if fluid.cells.iter().any(|&n| !(1..=MAX_AXIS).contains(&n)) {
            violations.push(PhysicsViolation {
                code: "FLUID_AXIS_EXCEEDED".to_string(),
                message: format!(
                    "fluid cells {:?} must each be within 1..={MAX_AXIS}",
                    fluid.cells
                ),
            });
        }
        if !fluid.cell_size.is_finite() || !(1e-6..=1e6).contains(&fluid.cell_size) {
            violations.push(PhysicsViolation {
                code: "FLUID_CELL_SIZE_INVALID".to_string(),
                message: format!(
                    "fluid cell_size {} must be finite and within 1e-6..=1e6 m",
                    fluid.cell_size
                ),
            });
        }
        if fluid.substeps == 0 {
            violations.push(PhysicsViolation {
                code: "FLUID_SUBSTEPS_INVALID".to_string(),
                message: "fluid substeps must be at least 1".to_string(),
            });
        }
        let cell_product = fluid.cells[0]
            .checked_mul(fluid.cells[1])
            .and_then(|c| c.checked_mul(fluid.cells[2]));
        match cell_product {
            Some(cells) if cells <= MAX_CELLS => {
                fluid_memory_bytes = (cells as u64).saturating_mul(FLUID_BYTES_PER_CELL);
                fluid_step_ms =
                    cells as f64 * fluid.substeps.max(1) as f64 * FLUID_MS_PER_CELL_SUBSTEP;
                if cells > 4_000_000 {
                    warnings.push(format!(
                        "fluid grid has {cells} cells (~{:.1} MB); expect long bake times",
                        fluid_memory_bytes as f64 / (1024.0 * 1024.0)
                    ));
                }
            }
            Some(cells) => {
                fluid_memory_bytes = (cells as u64).saturating_mul(FLUID_BYTES_PER_CELL);
                fluid_step_ms =
                    cells as f64 * fluid.substeps.max(1) as f64 * FLUID_MS_PER_CELL_SUBSTEP;
                violations.push(PhysicsViolation {
                    code: "FLUID_CELLS_EXCEEDED".to_string(),
                    message: format!(
                        "fluid grid has {cells} cells, exceeding MAX_CELLS ({MAX_CELLS})"
                    ),
                });
            }
            None => {
                fluid_memory_bytes = u64::MAX;
                fluid_step_ms = f64::INFINITY;
                violations.push(PhysicsViolation {
                    code: "FLUID_CELLS_OVERFLOW".to_string(),
                    message: format!("fluid grid dimensions {:?} overflow usize", fluid.cells),
                });
            }
        }
    }

    let estimated_memory_bytes = cloth_memory_bytes
        .saturating_add(strand_memory_bytes)
        .saturating_add(fluid_memory_bytes);
    let estimated_step_ms = cloth_step_ms + strand_step_ms + fluid_step_ms;
    let estimated_total_ms = estimated_step_ms * spec.frames as f64;

    if spec.max_memory_mb.is_finite() && spec.max_memory_mb > 0.0 {
        let max_bytes = spec.max_memory_mb * 1024.0 * 1024.0;
        let est_bytes = estimated_memory_bytes as f64;
        if est_bytes > max_bytes {
            violations.push(PhysicsViolation {
                code: "MEMORY_BUDGET_EXCEEDED".to_string(),
                message: format!(
                    "estimated memory {:.2} MB exceeds budget {:.2} MB",
                    est_bytes / (1024.0 * 1024.0),
                    spec.max_memory_mb
                ),
            });
        } else if est_bytes > max_bytes * 0.75 {
            warnings.push(format!(
                "estimated memory {:.2} MB is above 75% of budget {:.2} MB",
                est_bytes / (1024.0 * 1024.0),
                spec.max_memory_mb
            ));
        }
    }

    if spec.max_cpu_ms.is_finite() && spec.max_cpu_ms > 0.0 {
        if estimated_total_ms > spec.max_cpu_ms {
            violations.push(PhysicsViolation {
                code: "CPU_BUDGET_EXCEEDED".to_string(),
                message: format!(
                    "estimated total CPU {:.1} ms exceeds budget {:.1} ms",
                    estimated_total_ms, spec.max_cpu_ms
                ),
            });
        } else if estimated_total_ms > spec.max_cpu_ms * 0.75 {
            warnings.push(format!(
                "estimated total CPU {:.1} ms is above 75% of budget {:.1} ms",
                estimated_total_ms, spec.max_cpu_ms
            ));
        }
    }

    PhysicsBudgetReport {
        ok: violations.is_empty(),
        estimated_memory_bytes,
        estimated_step_ms,
        estimated_total_ms,
        breakdown: PhysicsBudgetBreakdown {
            cloth_memory_bytes,
            strand_memory_bytes,
            fluid_memory_bytes,
            cloth_step_ms,
            strand_step_ms,
            fluid_step_ms,
        },
        violations,
        warnings,
    }
}
