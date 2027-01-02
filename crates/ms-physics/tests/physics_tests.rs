use glam::Vec3;
use ms_physics::{
    estimate_physics_budget, ClothConfig, ClothSim, Fabric, FabricPreset, Fiber, FiberPreset,
    FluidConfig, FluidGrid, FluidSide, FluidSource, PhysicsBudgetSpec, StrandBundle, StrandConfig,
    MAX_AXIS, MAX_CELLS,
};

fn open_space(_: Vec3) -> f32 {
    f32::INFINITY
}

fn floor_sdf(p: Vec3) -> f32 {
    p.y
}

#[test]
fn cloth_drop_wind_stability_and_determinism() {
    let cfg = ClothConfig {
        cols: 12,
        rows: 12,
        width: 0.6,
        height: 0.6,
        preset: FabricPreset::Silk,
        substeps: 8,
        seed: 42,
        pin_top_row: true,
    };

    let mut a = ClothSim::new(cfg).expect("cloth A should initialize");
    let mut b = ClothSim::new(cfg).expect("cloth B should initialize");
    let wind = Vec3::new(0.0, 0.0, 2.5);

    for _ in 0..20 {
        a.step(1.0 / 30.0, wind, floor_sdf)
            .expect("cloth A step should succeed");
        b.step(1.0 / 30.0, wind, floor_sdf)
            .expect("cloth B step should succeed");
    }

    assert_eq!(
        a.state_hash(),
        b.state_hash(),
        "identical cloth simulations must be bit-exact deterministic"
    );

    // Pinned top row must stay anchored.
    for col in 0..cfg.cols {
        assert!(a.is_pinned(col, 0));
        let p = a.positions[a.index(col, 0)];
        assert!((p.y - cfg.height).abs() < 1e-6);
    }

    // Free bottom row must deflect in +Z under wind and stay finite above floor.
    let tip = a.positions[a.index(cfg.cols / 2, cfg.rows - 1)];
    assert!(tip.is_finite());
    assert!(
        tip.z > 0.02,
        "expected wind deflection along +Z, got {tip:?}"
    );
    assert!(
        tip.y >= 0.0,
        "floor SDF should prevent penetration below y=0"
    );
}

#[test]
fn cloth_wet_fabric_modifies_properties() {
    let dry = Fabric::from_preset(FabricPreset::Cotton);
    let wet = dry.wet(1.5);
    assert!(wet.area_density > dry.area_density);
    assert!(wet.bending_rigidity < dry.bending_rigidity);
    assert!(wet.damping > dry.damping);
    assert!(wet.friction > dry.friction);
}

#[test]
fn cloth_floor_contact_blocks_penetration() {
    let cfg = ClothConfig {
        cols: 6,
        rows: 6,
        width: 0.4,
        height: 0.4,
        preset: FabricPreset::Canvas,
        substeps: 8,
        seed: 7,
        pin_top_row: false,
    };
    let mut cloth = ClothSim::new(cfg).expect("cloth should initialize");
    for _ in 0..45 {
        cloth
            .step(1.0 / 30.0, Vec3::ZERO, floor_sdf)
            .expect("cloth step should succeed");
    }
    let clearance = 0.5 * cloth.fabric().thickness;
    for p in &cloth.positions {
        assert!(p.is_finite());
        assert!(
            p.y >= clearance - 1e-4,
            "cloth penetrated floor: y={} < clearance={}",
            p.y,
            clearance
        );
    }
}

#[test]
fn strand_swing_drag_and_determinism() {
    let hair_cfg = StrandConfig {
        strand_count: 4,
        segments_per_strand: 12,
        length: 0.5,
        preset: FiberPreset::Hair,
        substeps: 10,
        seed: 99,
        pin_roots: true,
    };
    let steel_cfg = StrandConfig {
        preset: FiberPreset::SteelWire,
        ..hair_cfg
    };

    let mut hair_a = StrandBundle::new(hair_cfg).expect("hair A init");
    let mut hair_b = StrandBundle::new(hair_cfg).expect("hair B init");
    let mut steel = StrandBundle::new(steel_cfg).expect("steel init");
    const { assert!(Fiber::STEEL_WIRE.bending_rigidity > Fiber::HAIR.bending_rigidity) };

    let wind = Vec3::new(3.0, 0.0, 0.0);
    for _ in 0..20 {
        hair_a
            .step(1.0 / 30.0, wind, open_space)
            .expect("hair A step");
        hair_b
            .step(1.0 / 30.0, wind, open_space)
            .expect("hair B step");
        steel
            .step(1.0 / 30.0, wind, open_space)
            .expect("steel step");
    }

    assert_eq!(hair_a.state_hash(), hair_b.state_hash());

    let hair_tip = hair_a.positions[hair_a.index(0, hair_a.nodes() - 1)];
    let steel_tip = steel.positions[steel.index(0, steel.nodes() - 1)];
    let hair_root = hair_a.positions[hair_a.index(0, 0)];
    let steel_root = steel.positions[steel.index(0, 0)];

    assert!(hair_tip.is_finite() && steel_tip.is_finite());
    let hair_dx = hair_tip.x - hair_root.x;
    let steel_dx = steel_tip.x - steel_root.x;
    assert!(
        hair_dx > 0.02,
        "expected hair to swing in +X wind, got dx={hair_dx}"
    );
    assert!(
        hair_dx > steel_dx,
        "hair ({hair_dx}) should deflect more than stiff steel wire ({steel_dx})"
    );
}

#[test]
fn fluid_source_injection_and_closed_box_conservation() {
    let cfg = FluidConfig {
        cells: [16, 16, 16],
        cell_size: 0.1,
        origin: [0.0, 0.0, 0.0],
        sides: [FluidSide::Wall; 6],
        substeps: 1,
        seed: 123,
    };
    let mut grid = FluidGrid::new(cfg).expect("fluid grid should initialize");
    let source = FluidSource {
        position: [0.8, 0.8, 0.8],
        velocity: [0.4, 0.2, 0.0],
        radius: 0.35,
        rate: 4.0,
    };

    // Inject grains and momentum for several steps.
    for _ in 0..4 {
        grid.step(0.05, &[source]).expect("fluid injection step");
    }
    let after_inject = grid.total_concentration();
    assert!(
        after_inject > 0.5,
        "source should inject positive concentration, got {after_inject}"
    );

    // Advect inside closed walls with zero sources: concentration must be conserved.
    for _ in 0..6 {
        grid.step(0.05, &[]).expect("fluid closed advection step");
    }
    let after_advect = grid.total_concentration();
    let rel_err = (after_advect - after_inject).abs() / after_inject;
    assert!(
        rel_err < 1e-4,
        "closed-box flux transport must conserve concentration: injected={after_inject}, after={after_advect}, rel_err={rel_err}"
    );
    assert!(
        grid.concentration()
            .iter()
            .all(|&c| c >= 0.0 && c.is_finite()),
        "concentration must stay finite and non-negative"
    );

    // Reproducibility check.
    let mut grid2 = FluidGrid::new(cfg).expect("fluid grid2 init");
    for _ in 0..4 {
        grid2.step(0.05, &[source]).expect("grid2 injection");
    }
    for _ in 0..6 {
        grid2.step(0.05, &[]).expect("grid2 advection");
    }
    assert_eq!(grid.state_hash(), grid2.state_hash());
}

#[test]
fn fluid_rejects_oversized_grids_gracefully() {
    let too_wide = FluidConfig {
        cells: [MAX_AXIS + 1, 8, 8],
        cell_size: 0.1,
        origin: [0.0; 3],
        sides: [FluidSide::Wall; 6],
        substeps: 1,
        seed: 0,
    };
    assert!(FluidGrid::new(too_wide).is_err());

    let too_many = FluidConfig {
        cells: [1024, 1024, 256], // 2^28 > MAX_CELLS (2^27)
        cell_size: 0.1,
        origin: [0.0; 3],
        sides: [FluidSide::Wall; 6],
        substeps: 1,
        seed: 0,
    };
    const { assert!(1024usize * 1024 * 256 > MAX_CELLS) };
    assert!(FluidGrid::new(too_many).is_err());
}

#[test]
fn budget_estimator_passes_normal_and_flags_oversized_fluid() {
    let normal = PhysicsBudgetSpec {
        cloth: Some(ClothConfig {
            cols: 24,
            rows: 24,
            width: 1.0,
            height: 1.0,
            preset: FabricPreset::Linen,
            substeps: 8,
            seed: 1,
            pin_top_row: true,
        }),
        strand: Some(StrandConfig {
            strand_count: 64,
            segments_per_strand: 16,
            length: 0.5,
            preset: FiberPreset::Cotton,
            substeps: 8,
            seed: 2,
            pin_roots: true,
        }),
        fluid: Some(FluidConfig {
            cells: [32, 32, 32],
            cell_size: 0.1,
            origin: [0.0; 3],
            sides: [FluidSide::Wall; 6],
            substeps: 1,
            seed: 3,
        }),
        frames: 60,
        fps: 30.0,
        max_memory_mb: 256.0,
        max_cpu_ms: 10_000.0,
    };
    let ok_report = estimate_physics_budget(&normal);
    assert!(
        ok_report.ok,
        "normal physics spec should pass budget: {:?}",
        ok_report.violations
    );
    assert!(ok_report.breakdown.fluid_memory_bytes == 32 * 32 * 32 * 86);

    let oversized = PhysicsBudgetSpec {
        cloth: None,
        strand: None,
        fluid: Some(FluidConfig {
            cells: [1024, 1024, 256],
            cell_size: 0.05,
            origin: [0.0; 3],
            sides: [FluidSide::Open; 6],
            substeps: 1,
            seed: 4,
        }),
        frames: 30,
        fps: 30.0,
        max_memory_mb: 512.0,
        max_cpu_ms: 5_000.0,
    };
    let fail_report = estimate_physics_budget(&oversized);
    assert!(!fail_report.ok);
    assert!(
        fail_report
            .violations
            .iter()
            .any(|v| v.code == "FLUID_CELLS_EXCEEDED"),
        "expected FLUID_CELLS_EXCEEDED violation, got {:?}",
        fail_report.violations
    );
    assert!(
        fail_report
            .violations
            .iter()
            .any(|v| v.code == "MEMORY_BUDGET_EXCEEDED"),
        "expected MEMORY_BUDGET_EXCEEDED violation, got {:?}",
        fail_report.violations
    );
}
