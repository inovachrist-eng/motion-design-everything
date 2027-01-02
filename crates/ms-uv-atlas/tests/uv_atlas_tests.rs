use ms_uv_atlas::{generate_uv_atlas, UvAtlasConfig, UvMeshInput, UvPreset};

fn make_cube() -> UvMeshInput {
    let positions = vec![
        [-1.0, -1.0, -1.0],
        [1.0, -1.0, -1.0],
        [1.0, 1.0, -1.0],
        [-1.0, 1.0, -1.0],
        [-1.0, -1.0, 1.0],
        [1.0, -1.0, 1.0],
        [1.0, 1.0, 1.0],
        [-1.0, 1.0, 1.0],
    ];
    let faces = [
        // Front (+Z)
        [4, 5, 6],
        [4, 6, 7],
        // Back (-Z)
        [1, 0, 3],
        [1, 3, 2],
        // Right (+X)
        [5, 1, 2],
        [5, 2, 6],
        // Left (-X)
        [0, 4, 7],
        [0, 7, 3],
        // Top (+Y)
        [7, 6, 2],
        [7, 2, 3],
        // Bottom (-Y)
        [0, 1, 5],
        [0, 5, 4],
    ];
    UvMeshInput::from_faces(positions, &faces)
}

fn make_cylinder(segments: u32) -> UvMeshInput {
    let mut positions = Vec::new();
    let mut faces = Vec::new();
    let radius = 0.8_f64;
    let half_h = 1.0_f64;

    for i in 0..segments {
        let theta = std::f64::consts::TAU * i as f64 / segments as f64;
        let x = radius * theta.cos();
        let z = radius * theta.sin();
        positions.push([x, -half_h, z]);
        positions.push([x, half_h, z]);
    }
    let bot_center = positions.len() as u32;
    positions.push([0.0, -half_h, 0.0]);
    let top_center = positions.len() as u32;
    positions.push([0.0, half_h, 0.0]);

    for i in 0..segments {
        let next = (i + 1) % segments;
        let b0 = i * 2;
        let t0 = b0 + 1;
        let b1 = next * 2;
        let t1 = b1 + 1;

        faces.push([b0, b1, t1]);
        faces.push([b0, t1, t0]);
        faces.push([bot_center, b1, b0]);
        faces.push([top_center, t0, t1]);
    }

    UvMeshInput::from_faces(positions, &faces)
}

fn make_uvless_grid(nx: u32, nz: u32) -> UvMeshInput {
    let mut positions = Vec::new();
    let mut faces = Vec::new();
    for iz in 0..=nz {
        for ix in 0..=nx {
            let x = ix as f64 / nx as f64 * 2.0 - 1.0;
            let z = iz as f64 / nz as f64 * 2.0 - 1.0;
            let y = 0.25 * (x * 2.5).sin() * (z * 2.5).cos();
            positions.push([x, y, z]);
        }
    }
    let stride = nx + 1;
    for iz in 0..nz {
        for ix in 0..nx {
            let a = iz * stride + ix;
            let b = a + 1;
            let c = a + stride + 1;
            let d = a + stride;
            faces.push([a, d, c]);
            faces.push([a, c, b]);
        }
    }
    UvMeshInput::from_faces(positions, &faces)
}

fn assert_valid_atlas(output: &ms_uv_atlas::UvAtlasOutput, face_count: usize) {
    assert_eq!(output.face_uvs.len(), face_count);
    assert!(!output.uvs.is_empty());
    assert!(!output.atlas_charts.is_empty());
    assert_eq!(output.atlas_stats.chart_count, output.atlas_charts.len());
    assert_eq!(output.atlas_stats.flipped_triangles, 0);
    assert!(output.atlas_stats.fill_rate > 0.0);
    assert!(output.atlas_stats.fill_rate <= 1.0);
    assert!(output.atlas_stats.max_stretch.is_finite());
    assert!(output.atlas_stats.runtime_ms >= 0.0);

    for uv in &output.uvs {
        assert!(uv[0].is_finite() && uv[1].is_finite());
        assert!((0.0..=1.0).contains(&uv[0]), "u out of [0,1]: {}", uv[0]);
        assert!((0.0..=1.0).contains(&uv[1]), "v out of [0,1]: {}", uv[1]);
    }
    for tri in &output.face_uvs {
        for &idx in tri {
            assert!((idx as usize) < output.uvs.len());
        }
    }
    for chart in &output.atlas_charts {
        assert!(chart.uv_bounds[0] >= 0.0 && chart.uv_bounds[2] <= 1.0);
        assert!(chart.uv_bounds[1] >= 0.0 && chart.uv_bounds[3] <= 1.0);
        assert!(chart.uv_bounds[0] <= chart.uv_bounds[2]);
        assert!(chart.uv_bounds[1] <= chart.uv_bounds[3]);
    }
}

#[test]
fn cube_unwraps_cleanly() {
    let cube = make_cube();
    let output = generate_uv_atlas(&cube, &UvAtlasConfig::default()).unwrap();
    assert_valid_atlas(&output, cube.face_count());
    assert!(output.atlas_stats.chart_count >= 1);
    assert!(output.atlas_stats.seam_length > 0.0);
}

#[test]
fn cylinder_unwraps_cleanly() {
    let cyl = make_cylinder(16);
    let output = generate_uv_atlas(&cyl, &UvAtlasConfig::default()).unwrap();
    assert_valid_atlas(&output, cyl.face_count());
}

#[test]
fn uvless_procedural_mesh_unwraps_cleanly() {
    let grid = make_uvless_grid(6, 6);
    let output = generate_uv_atlas(&grid, &UvAtlasConfig::default()).unwrap();
    assert_valid_atlas(&output, grid.face_count());
}

#[test]
fn forced_seams_split_uv_edges() {
    let mut grid = make_uvless_grid(4, 4);
    let stride = 5u32;
    for iz in 0..4 {
        grid.forced_seams
            .push([iz * stride + 2, (iz + 1) * stride + 2]);
    }
    let output = generate_uv_atlas(&grid, &UvAtlasConfig::default()).unwrap();
    assert_valid_atlas(&output, grid.face_count());
    assert!(output.atlas_stats.chart_count >= 2);
    assert!(output.atlas_stats.seam_length > 0.0);
}

#[test]
fn all_four_presets_succeed_with_valid_stats() {
    let cube = make_cube();
    for preset in [
        UvPreset::Balanced,
        UvPreset::FewerIslands,
        UvPreset::LowStretch,
        UvPreset::Compact,
    ] {
        let cfg = UvAtlasConfig {
            preset,
            margin_px: 4,
            resolution: 512,
            front_axis: Some("z".to_string()),
            weld_positions: true,
            compact_output: preset == UvPreset::Compact,
        };
        let output = generate_uv_atlas(&cube, &cfg).unwrap();
        assert_valid_atlas(&output, cube.face_count());
    }
}

#[test]
fn compact_json_stats_roundtrip() {
    let cube = make_cube();
    let cfg = UvAtlasConfig {
        preset: UvPreset::Compact,
        compact_output: true,
        ..Default::default()
    };
    let output = generate_uv_atlas(&cube, &cfg).unwrap();
    let json = serde_json::to_string(&output).unwrap();
    assert!(!json.contains('\n'));
    let parsed: ms_uv_atlas::UvAtlasOutput = serde_json::from_str(&json).unwrap();
    assert_eq!(
        parsed.atlas_stats.chart_count,
        output.atlas_stats.chart_count
    );
    assert_eq!(parsed.face_uvs.len(), cube.face_count());
}
