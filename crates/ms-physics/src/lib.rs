#![forbid(unsafe_code)]

//! Deterministic secondary physics for cloth sheets, fiber strand bundles, and staggered
//! MAC-grid fluids, plus pre-flight memory/CPU budget estimation.

pub mod budget;
pub mod cloth;
pub mod fluid;
pub mod strand;

pub use budget::{
    estimate_physics_budget, PhysicsBudgetBreakdown, PhysicsBudgetReport, PhysicsBudgetSpec,
    PhysicsViolation,
};
pub use cloth::{ClothConfig, ClothSim, Fabric, FabricPreset, MAX_CLOTH_VERTICES};
pub use fluid::{
    validate_fluid_config, FluidConfig, FluidGrid, FluidSide, FluidSource, FLUID_BYTES_PER_CELL,
    MAX_AXIS, MAX_CELLS,
};
pub use strand::{Fiber, FiberPreset, StrandBundle, StrandConfig, MAX_STRAND_VERTICES};

use serde::{Deserialize, Serialize};

/// Combined configuration for secondary physics subsystems in a single shot or scene.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct PhysicsSpec {
    pub cloth: Option<ClothConfig>,
    pub strand: Option<StrandConfig>,
    pub fluid: Option<FluidConfig>,
}
