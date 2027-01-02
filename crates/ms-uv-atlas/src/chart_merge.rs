use crate::mesh_data::PreparedUvMesh;
use crate::segmentation::uncut_disk;
use crate::uv_unwrap::{
    parameterize_single_disk, signed_uv_area, within_join_limits, ParameterizedChart,
};

pub(crate) const SMALL_CHART_FACES: usize = 12;
const MAX_COMBINED_FACES: usize = 384;
const MAX_NEIGHBORS: usize = 3;

/// Merge small UV islands into neighboring charts when doing so keeps the chart disk-shaped,
/// flip-free, and within stretch and area-error bounds.
pub(crate) fn merge_small_charts(
    mesh: &PreparedUvMesh,
    charts: Vec<ParameterizedChart>,
    costs: &[f64],
    max_faces: usize,
    conservative: bool,
) -> Vec<ParameterizedChart> {
    let area_limit = if conservative {
        0.01 * mesh.face_areas.iter().sum::<f64>()
    } else {
        f64::INFINITY
    };

    let mut owner = vec![usize::MAX; mesh.faces.len()];
    let mut queue = Vec::new();
    for (idx, chart) in charts.iter().enumerate() {
        for &face in &chart.disk.global_faces {
            owner[face] = idx;
        }
        let size = chart.disk.global_faces.len();
        if size <= max_faces && chart.area_3d <= area_limit {
            queue.push((size, idx));
        }
    }
    queue.sort_unstable();

    let mut slots: Vec<Option<ParameterizedChart>> = charts.into_iter().map(Some).collect();
    for (_, idx) in queue {
        let Some(small) = slots[idx].as_ref() else {
            continue;
        };
        if small.disk.global_faces.len() > max_faces || small.area_3d > area_limit {
            continue;
        }

        let mut neighbors = Vec::new();
        for &face in &small.disk.global_faces {
            for corner in 0..3 {
                let eid = mesh.face_edge_indices[face][corner];
                let edge = &mesh.edges[eid];
                let Some(other) = mesh.face_neighbors[face][corner] else {
                    continue;
                };
                let target = owner[other];
                if target == usize::MAX
                    || idx == target
                    || edge.is_forced_seam
                    || edge.is_non_manifold
                {
                    continue;
                }
                neighbors.push((target, costs[eid]));
            }
        }
        neighbors.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));

        let mut tried = Vec::new();
        for (target, _) in neighbors {
            if tried.contains(&target) {
                continue;
            }
            if tried.len() == MAX_NEIGHBORS {
                break;
            }
            tried.push(target);
            let Some(other) = slots.get(target).and_then(Option::as_ref) else {
                continue;
            };
            if let Some(merged) = try_merge(mesh, small, other, costs, conservative) {
                for &face in &small.disk.global_faces {
                    owner[face] = target;
                }
                slots[idx] = None;
                slots[target] = Some(merged);
                break;
            }
        }
    }

    slots.into_iter().flatten().collect()
}

fn area_error(mesh: &PreparedUvMesh, chart: &ParameterizedChart) -> f64 {
    chart
        .disk
        .global_faces
        .iter()
        .zip(&chart.disk.local_faces)
        .map(|(&global, &local)| {
            (signed_uv_area(&chart.uvs, local) - mesh.face_areas[global]).abs()
        })
        .sum()
}

fn try_merge(
    mesh: &PreparedUvMesh,
    small: &ParameterizedChart,
    neighbor: &ParameterizedChart,
    costs: &[f64],
    conservative: bool,
) -> Option<ParameterizedChart> {
    let combined = small.disk.global_faces.len() + neighbor.disk.global_faces.len();
    if combined > MAX_COMBINED_FACES || small.area_3d <= 1e-12 || neighbor.area_3d <= 1e-12 {
        return None;
    }

    let mut faces = neighbor.disk.global_faces.clone();
    faces.extend_from_slice(&small.disk.global_faces);
    let disk = uncut_disk(mesh, &faces, costs)?;
    let merged = parameterize_single_disk(&disk);

    let prev_energy =
        small.sym_dirichlet_mean * small.area_3d + neighbor.sym_dirichlet_mean * neighbor.area_3d;
    let worst_p95 = small.sym_dirichlet_p95.max(neighbor.sym_dirichlet_p95);

    if merged.has_defects
        || merged.sym_dirichlet_mean * merged.area_3d > prev_energy * 1.005
        || merged.sym_dirichlet_p95 > worst_p95.max(2.08)
        || area_error(mesh, &merged)
            > area_error(mesh, small) + area_error(mesh, neighbor) + 0.01 * merged.area_3d
        || !within_join_limits(&merged)
    {
        return None;
    }

    if conservative {
        let eps = 1e-8 * merged.area_3d;
        if merged.sym_dirichlet_mean * merged.area_3d > prev_energy + eps
            || merged.sym_dirichlet_p95 > worst_p95 + 1e-8
            || area_error(mesh, &merged)
                > area_error(mesh, small) + area_error(mesh, neighbor) + eps
        {
            return None;
        }
    }

    Some(merged)
}
