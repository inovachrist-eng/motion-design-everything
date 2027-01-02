use crate::mesh_data::PreparedUvMesh;
use crate::visibility_score;

/// Score each edge for seam placement using ray visibility, dihedral crease angle,
/// forced/protected seams, and optional front viewing direction preference.
pub(crate) fn compute_cut_costs(
    mesh: &PreparedUvMesh,
    visibilities: &[f64],
    front_axis: Option<(usize, f64)>,
) -> Vec<f64> {
    let mut costs: Vec<f64> = mesh
        .edges
        .iter()
        .zip(visibilities.iter())
        .map(|(edge, &visibility)| {
            let base_len = edge.length.max(1e-6);
            if edge.is_locked_interior {
                return 1e6 * base_len;
            }
            let vis_factor = 0.30 + 0.70 * visibility.clamp(0.0, 1.0);
            let abs_angle = edge.signed_dihedral_deg.abs();
            let crease_factor = if edge.is_boundary || edge.is_forced_seam {
                0.05
            } else if abs_angle >= 32.0 {
                0.14
            } else if edge.signed_dihedral_deg <= -12.0 {
                0.24
            } else if abs_angle >= 18.0 {
                0.48
            } else {
                1.20
            };
            base_len * vis_factor * crease_factor
        })
        .collect();

    if let Some((axis, sign)) = front_axis {
        protect_front_edges(mesh, &mut costs, axis, sign);
    }

    costs
}

/// Discourage placing seams on smooth surfaces facing the primary view direction.
fn protect_front_edges(mesh: &PreparedUvMesh, costs: &mut [f64], axis: usize, sign: f64) {
    for (edge, cost) in mesh.edges.iter().zip(costs.iter_mut()) {
        if edge.is_locked_interior || edge.is_forced_seam || edge.is_boundary {
            continue;
        }
        let facing = (sign * edge.normal[axis]).clamp(0.0, 1.0);
        let depth = (sign * edge.midpoint[axis]).clamp(-1.0, 1.0);
        let fold = if edge.signed_dihedral_deg < -12.0 {
            0.5
        } else {
            1.0
        };
        *cost *= fold * (1.0 + 4.0 * facing * facing + 0.75 * depth);
    }
}

/// Convenience helper combining ray-occlusion visibility scoring and seam cost calculation.
pub(crate) fn estimate_cut_costs(
    mesh: &PreparedUvMesh,
    ray_count: usize,
    front_axis: Option<&str>,
) -> Vec<f64> {
    let vis = visibility_score::estimate_edge_visibility(mesh, ray_count);
    let parsed_front = visibility_score::parse_front_axis(front_axis);
    compute_cut_costs(mesh, &vis, parsed_front)
}

/// Compute total 3D length of UV seam edges (shared interior edges whose UV corners were split).
pub(crate) fn compute_seam_length(mesh: &PreparedUvMesh, face_uvs: &[[u32; 3]]) -> f64 {
    use crate::mesh_data::IndexHashMap;
    let mut edge_seen: IndexHashMap<(usize, usize), (u32, u32, f64)> = IndexHashMap::default();
    let mut total_seam_len = 0.0;

    for (fi, face) in mesh.original_faces.iter().enumerate() {
        let uv_tri = face_uvs[fi];
        for corner in 0..3 {
            let va = face[corner];
            let vb = face[(corner + 1) % 3];
            let uva = uv_tri[corner];
            let uvb = uv_tri[(corner + 1) % 3];
            let (key, oriented_uv) = if va <= vb {
                ((va, vb), (uva, uvb))
            } else {
                ((vb, va), (uvb, uva))
            };
            let len = {
                let pa = mesh.original_positions[va];
                let pb = mesh.original_positions[vb];
                let dx = pb[0] - pa[0];
                let dy = pb[1] - pa[1];
                let dz = pb[2] - pa[2];
                (dx * dx + dy * dy + dz * dz).sqrt()
            };
            if let Some(&(prev_a, prev_b, _)) = edge_seen.get(&key) {
                if prev_a != oriented_uv.0 || prev_b != oriented_uv.1 {
                    total_seam_len += len;
                }
            } else {
                edge_seen.insert(key, (oriented_uv.0, oriented_uv.1, len));
            }
        }
    }
    total_seam_len
}
