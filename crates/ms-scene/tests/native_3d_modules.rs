use glam::Vec3;
use ms_scene::bsdf::{bsdf_from_preset, evaluate_bsdf, BsdfMaterial, BsdfPreset};
use ms_scene::bvh::{ray_triangle, Aabb, Bvh, Ray, TriangleBvh};
use ms_scene::hdr_post::{BloomConfig, ExposureSettings, HdrBuffer, ToneMapper};
use ms_scene::machine::{HostProfile, SceneLifecycleState, SceneStateMachine};
use ms_scene::mesh_gen::{sdf_plane_to_maille, TriangleMesh};
use ms_scene::motion_flow::{MotionVisibility, PinholeCamera, ScreenMotionField};
use ms_scene::sampling::{DeterministicSampler, SamplePattern};
use ms_scene::scene::{ProofDite, Scene};

#[test]
fn state_machine_enforces_lifecycle_transitions() {
    let mut sm = SceneStateMachine::new();
    assert_eq!(sm.state(), SceneLifecycleState::Draft);

    assert!(sm
        .transition(SceneLifecycleState::Rendered, "skip")
        .is_err());

    sm.transition(SceneLifecycleState::Validated, "schema ok")
        .unwrap();
    sm.transition(SceneLifecycleState::ProofPassed, "proof ok")
        .unwrap();
    sm.transition(SceneLifecycleState::Prepared, "buffers ready")
        .unwrap();
    sm.transition(SceneLifecycleState::Rendered, "frame complete")
        .unwrap();
    assert_eq!(sm.history().len(), 4);

    assert!(sm.fail("cannot fail from rendered").is_err());
    sm.reset().unwrap();
    sm.fail("invalid budget").unwrap();
    assert_eq!(sm.failure_reason(), Some("invalid budget"));
    sm.reset().unwrap();
    assert_eq!(sm.state(), SceneLifecycleState::Draft);

    let host = HostProfile::detect();
    assert!(host.available_parallelism >= 1);
    assert!(!host.os.is_empty());
}

#[test]
fn bvh_and_triangle_bvh_find_closest_and_any_hit() {
    let positions = [Vec3::ZERO, Vec3::X, Vec3::Y, Vec3::Z];
    let triangles = [[0, 1, 2], [3, 1, 2]];
    let ray = Ray::new(Vec3::new(0.25, 0.25, 5.0), Vec3::NEG_Z);

    let tri_hit = ray_triangle(&ray, 10.0, Vec3::ZERO, Vec3::X, Vec3::Y);
    assert!(tri_hit.is_some());

    let boxes = triangles.map(|[a, b, c]| {
        Aabb::from_triangle(
            positions[a as usize],
            positions[b as usize],
            positions[c as usize],
        )
    });
    let bvh = Bvh::new(&boxes).unwrap();
    let hit_box = bvh.closest_hit(&ray, 100.0, |idx, limit| {
        let [a, b, c] = triangles[idx as usize];
        ray_triangle(
            &ray,
            limit,
            positions[a as usize],
            positions[b as usize],
            positions[c as usize],
        )
        .map(|h| h.0)
    });
    assert_eq!(hit_box.map(|h| h.1), Some(1));

    let tbvh = TriangleBvh::new(&positions, &triangles).unwrap();
    let hit = tbvh.closest_hit(&ray, 100.0).unwrap();
    assert_eq!(hit.1, 1);
    assert!((hit.0 - 4.5).abs() < 1e-4);
    assert!(tbvh.any_hit(&ray, 100.0));
    assert!(!tbvh.any_hit(&ray, 1.0));
}

#[test]
fn triangle_mesh_computes_smooth_normals_shadow_lift_and_edges() {
    let positions = vec![
        Vec3::new(0.0, 0.0, 0.0),
        Vec3::new(1.0, 0.0, 0.0),
        Vec3::new(0.0, 1.0, 0.0),
        Vec3::new(1.0, 1.0, 0.0),
    ];
    let triangles = vec![[0, 1, 2], [1, 3, 2]];
    let mesh = TriangleMesh::new(positions, triangles, 7)
        .unwrap()
        .with_smooth_normals();

    let report = mesh.edges();
    assert_eq!(report.boundary, 4);
    assert_eq!(report.non_manifold, 0);
    assert_eq!(report.misoriented, 0);

    let ray = Ray::new(Vec3::new(0.25, 0.25, 2.0), Vec3::NEG_Z);
    let hit = mesh.intersect(&ray, 10.0).unwrap();
    assert_eq!(hit.surface_id, 7);
    assert!((hit.t - 2.0).abs() < 1e-5);
    assert!(mesh.shadow_origin(&hit, Vec3::Z).z > 0.0);

    let plane = sdf_plane_to_maille(2.0, 4, 0, |p| 0.1 * p.x.sin());
    assert_eq!(plane.s.len(), 25);
    assert_eq!(plane.i.len(), 4 * 4 * 6);
}

#[test]
fn deterministic_sampler_is_repeatable_and_bounded() {
    let sobol = DeterministicSampler::new(SamplePattern::Sobol, 16, 42);
    let halton = DeterministicSampler::new(SamplePattern::Halton, 16, 42);

    assert_eq!(
        sobol.sample_2d(3, 5, 2, 1, DeterministicSampler::PIXEL),
        sobol.sample_2d(3, 5, 2, 1, DeterministicSampler::PIXEL)
    );
    assert_ne!(
        sobol.sample_2d(3, 5, 2, 1, DeterministicSampler::PIXEL),
        sobol.sample_2d(4, 5, 2, 1, DeterministicSampler::PIXEL)
    );
    assert_eq!(DeterministicSampler::morton_index(1, 0), 1);
    assert_eq!(DeterministicSampler::morton_index(0, 1), 2);
    assert_eq!(DeterministicSampler::morton_index(1, 1), 3);

    for s in 0..8 {
        let (u, v) = sobol.sample_2d(1, 2, s, 0, DeterministicSampler::LIGHT);
        assert!((0.0..1.0).contains(&u) && (0.0..1.0).contains(&v));
        let (hu, hv) = halton.sample_2d(1, 2, s, 0, DeterministicSampler::LIGHT);
        assert!((0.0..1.0).contains(&hu) && (0.0..1.0).contains(&hv));
    }
}

#[test]
fn bsdf_wetting_darkens_and_smooths_dielectric() {
    let dry = bsdf_from_preset(BsdfPreset::Limestone, Some(Vec3::new(0.4, 0.3, 0.2)));
    let wet = dry.wetted(1.0);
    assert!(wet.albedo.x < dry.albedo.x);
    assert!(wet.albedo.y < dry.albedo.y);
    assert!(wet.roughness < dry.roughness);

    let metal = BsdfMaterial {
        albedo: Vec3::new(0.9, 0.7, 0.3),
        roughness: 0.4,
        metallic: 1.0,
        specular: 0.04,
        ior: 1.5,
        clearcoat: 0.0,
        wetness: 0.0,
    };
    let wet_metal = metal.wetted(1.0);
    assert_eq!(wet_metal.albedo, metal.albedo);
    assert!(wet_metal.roughness < metal.roughness);

    let val = evaluate_bsdf(
        &dry,
        Vec3::Y,
        Vec3::new(0.2, 0.9, 0.1).normalize(),
        Vec3::new(-0.3, 0.8, 0.2).normalize(),
    );
    assert!(val.is_finite() && val.min_element() > 0.0);
}

#[test]
fn hdr_buffer_exposes_blooms_and_tone_maps() {
    let mut buf = HdrBuffer::filled(4, 4, Vec3::new(0.5, 0.5, 0.5)).unwrap();
    buf.pixels[5] = Vec3::new(8.0, 4.0, 2.0);
    buf.expose(ExposureSettings::NEUTRAL).unwrap();
    buf.apply_bloom(&BloomConfig::default()).unwrap();

    for mapper in [
        ToneMapper::Aces,
        ToneMapper::Agx,
        ToneMapper::Reinhard,
        ToneMapper::Linear,
    ] {
        let bytes = buf.tone_map_u8(mapper);
        assert_eq!(bytes.len(), 4 * 4 * 3);
    }
    let exp = ExposureSettings::from_camera(4.0, 0.01, 100.0);
    assert!(exp.validate().is_ok());
    assert!(exp.multiplier() > 0.0);
}

#[test]
fn pinhole_camera_and_screen_motion_field_compute_projection() {
    let cam0 = PinholeCamera::look_at(Vec3::new(0.0, 1.0, 4.0), Vec3::Y, Vec3::Y, 45.0);
    let cam1 = PinholeCamera::look_at(Vec3::new(0.5, 1.0, 4.0), Vec3::Y, Vec3::Y, 45.0);

    let ndc = cam0.project_ndc(Vec3::Y, 64, 36).unwrap();
    assert!(ndc.x.abs() < 1e-4 && ndc.y.abs() < 1e-4 && (ndc.z - 4.0).abs() < 1e-4);
    assert!(cam0.project_ndc(Vec3::new(0.0, 1.0, 5.0), 64, 36).is_none());

    let field = ScreenMotionField::compute(
        8,
        8,
        &cam0,
        &cam1,
        |ray| {
            let t = -ray.origin.z / ray.dir.z;
            (t > 0.0).then(|| ray.at(t))
        },
        |_ray, _dist| false,
    );
    assert_eq!(field.flow.len(), 64);
    assert!(field.visibility.contains(&MotionVisibility::Visible));
}

#[test]
fn scene_verify_proof_is_deterministic_and_backwards_compatible() {
    let legacy: Scene = serde_json::from_str(r#"{"lieu":"desert","sol":"sable"}"#).unwrap();
    assert!(legacy.proof.is_none());
    let r1 = legacy.verify_proof(640, 360, 30);
    let r2 = legacy.verify_proof(640, 360, 30);
    assert!(r1.ok);
    assert_eq!(r1.digest_sha256, r2.digest_sha256);

    let strict = Scene {
        proof: Some(ProofDite {
            seed: Some(7),
            max_triangles: Some(100),
            max_samples: Some(8),
            max_frames: Some(10),
            samples: Some(16),
        }),
        ..legacy
    };
    let failed = strict.verify_proof(640, 360, 30);
    assert!(!failed.ok);
    assert!(failed.violations.len() >= 2);
}
