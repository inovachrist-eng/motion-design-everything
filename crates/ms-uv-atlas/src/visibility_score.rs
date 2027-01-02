use crate::mesh_data::{add3, cross3, normalize3, scale3, PreparedUvMesh, TriangleBvh};

/// Generate evenly distributed unit directions on the +Z hemisphere.
pub(crate) fn fibonacci_hemisphere(ray_count: usize) -> Vec<[f64; 3]> {
    let count = ray_count.max(1);
    let golden_angle = std::f64::consts::PI * (3.0 - 5.0f64.sqrt());
    (0..count)
        .map(|i| {
            let offset = i as f64 + 0.5;
            let u = offset / count as f64;
            let z = (1.0 - u).clamp(1e-6, 1.0).sqrt();
            let r = u.clamp(0.0, 1.0).sqrt();
            let phi = offset * golden_angle;
            [r * phi.cos(), r * phi.sin(), z]
        })
        .collect()
}

/// Estimate unoccluded visibility in `[0, 1]` for each undirected mesh edge.
pub(crate) fn estimate_edge_visibility(mesh: &PreparedUvMesh, ray_count: usize) -> Vec<f64> {
    let bvh = TriangleBvh::build(&mesh.original_positions, &mesh.original_faces);
    let hemisphere = fibonacci_hemisphere(ray_count);

    mesh.edges
        .iter()
        .map(|edge| {
            if edge.is_locked_interior {
                return 0.0;
            }
            let (normal, _) = normalize3(edge.normal);
            let reference = if normal[0].abs() < 0.8 {
                [1.0, 0.0, 0.0]
            } else {
                [0.0, 1.0, 0.0]
            };
            let (tangent_1, _) = normalize3(cross3(normal, reference));
            let tangent_2 = cross3(normal, tangent_1);
            let origin = add3(edge.midpoint, scale3(normal, 1e-4));
            let origin_f32 = [origin[0] as f32, origin[1] as f32, origin[2] as f32];

            let mut unoccluded = 0usize;
            for sample in &hemisphere {
                let dir = add3(
                    add3(scale3(tangent_1, sample[0]), scale3(tangent_2, sample[1])),
                    scale3(normal, sample[2]),
                );
                let dir_f32 = [dir[0] as f32, dir[1] as f32, dir[2] as f32];
                if !bvh.intersects_any(origin_f32, dir_f32, 1e-4_f32, 4.0_f32) {
                    unoccluded += 1;
                }
            }
            unoccluded as f64 / hemisphere.len() as f64
        })
        .collect()
}

/// Parse an optional viewing axis hint such as `"z"`, `"-z"`, `"+y"`, `"x"`, or `"auto"`.
pub(crate) fn parse_front_axis(name: Option<&str>) -> Option<(usize, f64)> {
    let raw = name?.trim();
    if raw.is_empty() || raw.eq_ignore_ascii_case("auto") {
        return None;
    }
    let (sign, axis_str) = if let Some(rest) = raw.strip_prefix('-') {
        (-1.0, rest)
    } else if let Some(rest) = raw.strip_prefix('+') {
        (1.0, rest)
    } else {
        (1.0, raw)
    };
    let axis = match axis_str.to_ascii_lowercase().as_str() {
        "x" => 0,
        "y" => 1,
        "z" => 2,
        _ => return None,
    };
    Some((axis, sign))
}
