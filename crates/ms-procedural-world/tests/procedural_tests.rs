use glam::{Vec2, Vec3};
use ms_procedural_world::{
    eval_procedural_world, list_procedural_primitives, op_smooth_union, sphere_trace, HeightMap,
    ProceduralWorldSpec, SdfNode, SdfOp, SdfPrimitive, SeaSpec, SeaSurface, ShoreConfig,
    ShoreState, ShoreTracerKind, WindField,
};

#[test]
fn sdf_sphere_trace_and_smooth_union() {
    let left = SdfNode::primitive(
        SdfPrimitive::Sphere {
            center: [-0.6, 0.0, 0.0],
            radius: 0.75,
        },
        1,
    );
    let right = SdfNode::primitive(
        SdfPrimitive::Sphere {
            center: [0.6, 0.0, 0.0],
            radius: 0.75,
        },
        2,
    );
    let blended = SdfNode::combine(SdfOp::SmoothUnion { k: 0.5 }, left.clone(), right.clone());

    let p = Vec3::new(0.0, 0.25, 0.0);
    let d_hard = left.eval(p).dist.min(right.eval(p).dist);
    let d_smooth = blended.eval(p).dist;
    assert!(d_smooth <= d_hard);
    assert!((d_smooth - op_smooth_union(left.eval(p).dist, right.eval(p).dist, 0.5)).abs() < 1e-6);

    let hit = sphere_trace(
        Vec3::new(0.0, 0.0, 5.0),
        Vec3::NEG_Z,
        0.0,
        20.0,
        128,
        1e-4,
        |q| blended.eval(q),
    )
    .expect("ray should hit blended spheres");

    assert!(hit.t > 3.0 && hit.t < 5.0);
    assert!(hit.normal.z > 0.5);
    assert!(hit.surface_id == 1 || hit.surface_id == 2);
}

#[test]
fn heightmap_ray_hit_and_triangle_mesh() {
    let map = HeightMap::from_fn(Vec2::ZERO, 0.5, 21, 21, |p| 0.1 * p.x)
        .expect("heightmap creation should succeed");

    let hit = map
        .intersect(Vec3::new(4.0, 3.0, 5.0), Vec3::NEG_Y, 0.0, 50.0, 7)
        .expect("downward ray should hit slope");

    assert!((hit.t - 2.6).abs() < 1e-4);
    assert_eq!(hit.surface_id, 7);
    assert!(hit.normal.y > 0.9);

    let miss = map.intersect(Vec3::new(-5.0, 10.0, 5.0), Vec3::NEG_Y, 0.0, 50.0, 7);
    assert!(miss.is_none());

    let mesh = map.to_triangle_mesh();
    assert_eq!(mesh.positions.len(), 21 * 21);
    assert_eq!(mesh.normals.len(), 21 * 21);
    assert_eq!(mesh.indices.len(), 20 * 20 * 6);
}

#[test]
fn wind_field_and_sea_surface_are_deterministic() {
    let wind_a = WindField::default();
    let wind_b = WindField::default();
    let pt = Vec3::new(2.5, 1.2, -3.7);
    assert_eq!(wind_a.sample(pt, 4.25), wind_b.sample(pt, 4.25));
    assert_ne!(wind_a.sample(pt, 4.25), wind_a.sample(pt, 7.5));

    let spec = SeaSpec::default();
    let sea_a = SeaSurface::new(&spec);
    let sea_b = SeaSurface::new(&spec);
    let xz = Vec2::new(3.1, -2.4);
    assert_eq!(sea_a.elevation(xz, 1.5), sea_b.elevation(xz, 1.5));
    assert_eq!(sea_a.slope(xz, 1.5), sea_b.slope(xz, 1.5));
    assert_eq!(
        sea_a.chop_displacement(xz, 1.5, 0.8),
        sea_b.chop_displacement(xz, 1.5, 0.8)
    );
}

#[test]
fn shore_state_wetness_decays_deterministically() {
    let cfg = ShoreConfig {
        dry_time: 2.0,
        ..ShoreConfig::default()
    };
    let mut state = ShoreState::with_wetness(cfg, 0.9);
    state.spawn(
        ShoreTracerKind::Foam,
        Vec3::new(0.0, 0.0, 0.0),
        Vec3::new(0.2, 0.0, 0.0),
    );
    let rock_far_away = |p: Vec3| (p - Vec3::new(50.0, 0.0, 0.0)).length() - 1.0;

    let initial = state.wetness;
    for _ in 0..10 {
        state.step(0.1, 0.0, Vec3::ZERO, rock_far_away);
    }

    assert!(state.wetness < initial);
    assert!(state.wetness > 0.0);
    assert_eq!(state.tick, 10);
}

#[test]
fn catalog_and_eval_summary_are_populated() {
    let catalog = list_procedural_primitives();
    assert_eq!(catalog.schema_version, 1);
    assert!(!catalog.fields.is_empty());
    assert_eq!(catalog.sdf_primitives.len(), 7);
    assert!(!catalog.heightmap.is_empty());
    assert!(!catalog.sea.is_empty());
    assert!(!catalog.shore.is_empty());
    assert!(!catalog.bsdf_presets.is_empty());

    let summary = eval_procedural_world(&ProceduralWorldSpec {
        kind: "sea".to_string(),
        seed: 123,
        resolution: 16,
        scale: 12.0,
        amplitude: 0.4,
    })
    .expect("eval should succeed");
    assert_eq!(summary.sample_count, 256);
    assert_eq!(summary.triangle_count, 15 * 15 * 2);
    assert!(summary.max_height >= summary.min_height);
}
