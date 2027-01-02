use crate::mesh_data::{cross3, dot3, norm_sq3, sub3, IndexHashMap, IndexHashSet, PreparedUvMesh};
use crate::segmentation::{cut_group_to_disks, ChartDisk};
use std::collections::{BinaryHeap, VecDeque};

#[derive(Debug, Clone)]
pub(crate) struct ParameterizedChart {
    pub disk: ChartDisk,
    pub uvs: Vec<[f64; 2]>,
    pub sym_dirichlet_mean: f64,
    pub sym_dirichlet_p95: f64,
    pub max_stretch: f64,
    pub area_3d: f64,
    pub has_defects: bool,
}

#[derive(Clone, Copy)]
struct TriFrame {
    dm_inv: [[f64; 2]; 2],
    area_3d: f64,
    grad: [[f64; 2]; 3],
}

pub(crate) fn parameterize_charts(
    mesh: &PreparedUvMesh,
    initial_disks: Vec<ChartDisk>,
    cut_costs: &[f64],
    sd_limit: f64,
    max_split_depth: usize,
) -> Vec<ParameterizedChart> {
    let mut batch: Vec<(ChartDisk, usize)> = initial_disks.into_iter().map(|d| (d, 0)).collect();
    let mut finished = Vec::new();

    while !batch.is_empty() {
        let mut next_batch = Vec::new();
        for (disk, depth) in batch {
            let chart = parameterize_single_disk(&disk);
            let has_defects = chart.has_defects;
            let allowed_depth = max_split_depth
                + if has_defects {
                    if chart.disk.local_faces.len() >= 12 {
                        8
                    } else {
                        4
                    }
                } else {
                    0
                };
            let needs_split = depth < allowed_depth
                && chart.disk.local_faces.len() >= 4
                && (has_defects
                    || (chart.disk.local_faces.len() >= 24
                        && (chart.sym_dirichlet_p95 > sd_limit || chart.sym_dirichlet_mean > 3.2)));

            if needs_split {
                if let Some((part_a, part_b)) = split_distorted_chart(mesh, &chart, cut_costs) {
                    if !part_a.is_empty() && !part_b.is_empty() {
                        for sub in cut_group_to_disks(mesh, &part_a, cut_costs, depth + 1)
                            .into_iter()
                            .chain(cut_group_to_disks(mesh, &part_b, cut_costs, depth + 1))
                        {
                            next_batch.push((sub, depth + 1));
                        }
                        continue;
                    }
                }
            }

            let final_chart = if has_defects {
                parameterize_single_disk_inner(&chart.disk, true)
            } else {
                chart
            };
            finished.push(final_chart);
        }
        batch = next_batch;
    }

    finished
}

fn split_distorted_chart(
    mesh: &PreparedUvMesh,
    chart: &ParameterizedChart,
    cut_costs: &[f64],
) -> Option<(Vec<usize>, Vec<usize>)> {
    let frames = build_tri_frames(&chart.disk.local_positions, &chart.disk.local_faces);
    let mut worst_face = 0usize;
    let mut worst_sd = -1.0f64;

    for (fi, face) in chart.disk.local_faces.iter().enumerate() {
        if frames[fi].area_3d <= 1e-12 {
            continue;
        }
        let (_, sd) = triangle_svd_and_sd(&chart.uvs, face, &frames[fi]);
        if sd > worst_sd {
            worst_sd = sd;
            worst_face = fi;
        }
    }

    let face_count = chart.disk.global_faces.len();
    let mut global_to_local: IndexHashMap<usize, usize> =
        IndexHashMap::with_capacity_and_hasher(face_count, Default::default());
    for (lf, &gf) in chart.disk.global_faces.iter().enumerate() {
        global_to_local.insert(gf, lf);
    }

    let mut dual_adj: Vec<Vec<(usize, f64)>> = vec![Vec::new(); face_count];
    for (lf, &gf) in chart.disk.global_faces.iter().enumerate() {
        for corner in 0..3 {
            if let Some(nbr) = mesh.face_neighbors[gf][corner] {
                if let Some(&nl) = global_to_local.get(&nbr) {
                    let eid = mesh.face_edge_indices[gf][corner];
                    let w = if mesh.edges[eid].is_locked_interior {
                        0.0
                    } else {
                        cut_costs[eid].max(1e-6)
                    };
                    dual_adj[lf].push((nl, w));
                }
            }
        }
    }

    let dist_seed = dijkstra_faces(&dual_adj, &[worst_face]);
    let end_a = dist_seed
        .iter()
        .enumerate()
        .filter(|(_, d)| d.is_finite())
        .max_by(|(_, a), (_, b)| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal))
        .map(|(idx, _)| idx)
        .unwrap_or(worst_face);

    let dist_a = dijkstra_faces(&dual_adj, &[end_a]);
    let end_b = dist_a
        .iter()
        .enumerate()
        .filter(|(_, d)| d.is_finite())
        .max_by(|(_, a), (_, b)| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal))
        .map(|(idx, _)| idx)
        .unwrap_or((end_a + face_count / 2) % face_count);

    if end_b == end_a {
        return None;
    }
    let dist_b = dijkstra_faces(&dual_adj, &[end_b]);

    let mut poly_slot: IndexHashMap<u32, usize> =
        IndexHashMap::with_capacity_and_hasher(face_count, Default::default());
    let mut poly_members: Vec<Vec<usize>> = Vec::with_capacity(face_count);
    for (lf, &gf) in chart.disk.global_faces.iter().enumerate() {
        let gid = mesh.face_groups[gf];
        if let Some(&slot) = poly_slot.get(&gid) {
            poly_members[slot].push(lf);
        } else {
            let slot = poly_members.len();
            poly_slot.insert(gid, slot);
            poly_members.push(vec![lf]);
        }
    }
    if poly_members.len() < 2 {
        return None;
    }

    let mut poly_dists: Vec<(usize, f64, f64)> = Vec::with_capacity(poly_members.len());
    for (slot, members) in poly_members.iter().enumerate() {
        let n = members.len() as f64;
        let ma = members.iter().map(|&lf| dist_a[lf]).sum::<f64>() / n;
        let mb = members.iter().map(|&lf| dist_b[lf]).sum::<f64>() / n;
        poly_dists.push((slot, ma, mb));
    }

    let mut part_a = Vec::new();
    let mut part_b = Vec::new();
    for &(slot, ma, mb) in &poly_dists {
        let target = if ma <= mb { &mut part_a } else { &mut part_b };
        for &lf in &poly_members[slot] {
            target.push(chart.disk.global_faces[lf]);
        }
    }

    if part_a.len().min(part_b.len()) < face_count / 5 {
        poly_dists.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal));
        part_a.clear();
        part_b.clear();
        let half = face_count / 2;
        let total = poly_dists.len();
        for (rank, &(slot, _, _)) in poly_dists.iter().enumerate() {
            let put_first = rank == 0 || (part_a.len() < half && rank + 1 < total);
            let target = if put_first { &mut part_a } else { &mut part_b };
            for &lf in &poly_members[slot] {
                target.push(chart.disk.global_faces[lf]);
            }
        }
    }

    if part_a.is_empty() || part_b.is_empty() {
        None
    } else {
        Some((part_a, part_b))
    }
}

#[derive(Clone, Copy, PartialEq)]
struct FaceDist {
    distance: f64,
    face: usize,
}
impl Eq for FaceDist {}
impl Ord for FaceDist {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        other
            .distance
            .total_cmp(&self.distance)
            .then_with(|| other.face.cmp(&self.face))
    }
}
impl PartialOrd for FaceDist {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

fn dijkstra_faces(adj: &[Vec<(usize, f64)>], seeds: &[usize]) -> Vec<f64> {
    let mut dist = vec![f64::INFINITY; adj.len()];
    let mut heap = BinaryHeap::with_capacity(adj.len());
    for &seed in seeds {
        dist[seed] = 0.0;
        heap.push(FaceDist {
            distance: 0.0,
            face: seed,
        });
    }
    while let Some(FaceDist { distance, face }) = heap.pop() {
        if distance > dist[face] {
            continue;
        }
        for &(next_f, w) in &adj[face] {
            let cand = distance + w;
            if cand < dist[next_f] {
                dist[next_f] = cand;
                heap.push(FaceDist {
                    distance: cand,
                    face: next_f,
                });
            }
        }
    }
    dist
}

pub(crate) fn parameterize_single_disk(disk: &ChartDisk) -> ParameterizedChart {
    parameterize_single_disk_inner(disk, false)
}

fn parameterize_single_disk_inner(disk: &ChartDisk, guard_boundary: bool) -> ParameterizedChart {
    let vert_count = disk.local_positions.len();
    let face_count = disk.local_faces.len();

    if face_count == 1 {
        let face = disk.local_faces[0];
        let p0 = disk.local_positions[face[0]];
        let p1 = disk.local_positions[face[1]];
        let p2 = disk.local_positions[face[2]];
        let e1 = sub3(p1, p0);
        let e2 = sub3(p2, p0);
        let len1 = norm_sq3(e1).sqrt();
        let mut uvs = vec![[0.0, 0.0]; vert_count];
        if len1 > 1e-12 {
            let x_hat = [e1[0] / len1, e1[1] / len1, e1[2] / len1];
            let area2 = norm_sq3(cross3(e1, e2)).sqrt();
            uvs[face[0]] = [0.0, 0.0];
            uvs[face[1]] = [len1, 0.0];
            uvs[face[2]] = [dot3(e2, x_hat), (area2 / len1).max(1e-6)];
        } else {
            uvs[face[0]] = [0.0, 0.0];
            uvs[face[1]] = [1e-4, 0.0];
            uvs[face[2]] = [0.0, 1e-4];
        }
        return ParameterizedChart {
            disk: disk.clone(),
            uvs,
            sym_dirichlet_mean: 2.0,
            sym_dirichlet_p95: 2.0,
            max_stretch: 1.0,
            area_3d: 0.5 * norm_sq3(cross3(e1, e2)).sqrt(),
            has_defects: false,
        };
    }

    let frames = build_tri_frames(&disk.local_positions, &disk.local_faces);
    let total_3d_area: f64 = frames.iter().map(|f| f.area_3d).sum();

    let mut is_bnd = vec![false; vert_count];
    for &bv in &disk.boundary_loop {
        is_bnd[bv] = true;
    }

    if let Some(planar_uvs) = try_planar_projection(disk, &frames) {
        let planar_chart = finalize_chart_metrics(disk, planar_uvs, &frames, total_3d_area);
        if !planar_chart.has_defects {
            return planar_chart;
        }
    }

    let interior_count = is_bnd.iter().filter(|&&f| !f).count();
    if interior_count == 0 && face_count <= 32 {
        if let Some(strip_uvs) = try_isometric_strip_unfold(disk, &frames) {
            return finalize_chart_metrics(disk, strip_uvs, &frames, total_3d_area);
        }
    }

    let mut uvs = tutte_initialize_pcg(disk);
    let total_signed: f64 = disk
        .local_faces
        .iter()
        .zip(frames.iter())
        .filter(|(_, f)| f.area_3d > 1e-12)
        .map(|(face, _)| signed_uv_area(&uvs, *face))
        .sum();
    if total_signed < 0.0 {
        for uv in &mut uvs {
            uv[1] = -uv[1];
        }
    }

    let init_2d_area: f64 = disk
        .local_faces
        .iter()
        .zip(frames.iter())
        .filter(|(_, f)| f.area_3d > 1e-12)
        .map(|(face, _)| signed_uv_area(&uvs, *face).abs())
        .sum();
    if init_2d_area > 1e-14 && total_3d_area > 1e-14 {
        let scale = (total_3d_area / init_2d_area).sqrt();
        for uv in &mut uvs {
            uv[0] *= scale;
            uv[1] *= scale;
        }
    }

    let has_initial_flips = disk
        .local_faces
        .iter()
        .zip(frames.iter())
        .any(|(face, f)| f.area_3d > 1e-12 && signed_uv_area(&uvs, *face) <= 0.0);

    if !has_initial_flips && total_3d_area > 1e-12 {
        optimize_symmetric_dirichlet(disk, &frames, total_3d_area, &mut uvs, guard_boundary);
    }

    finalize_chart_metrics(disk, uvs, &frames, total_3d_area)
}

const NO_SLOT: usize = usize::MAX;

struct PcgScratch {
    inv_diag: Vec<[[f64; 2]; 2]>,
    matrix_vec: Vec<[f64; 2]>,
    residual: Vec<[f64; 2]>,
    precond: Vec<[f64; 2]>,
    dir: Vec<[f64; 2]>,
    mat_dir: Vec<[f64; 2]>,
    sol: Vec<[f64; 2]>,
}

impl PcgScratch {
    fn new(n: usize) -> Self {
        Self {
            inv_diag: vec![[[0.0, 0.0], [0.0, 0.0]]; n],
            matrix_vec: vec![[0.0, 0.0]; n],
            residual: vec![[0.0, 0.0]; n],
            precond: vec![[0.0, 0.0]; n],
            dir: vec![[0.0, 0.0]; n],
            mat_dir: vec![[0.0, 0.0]; n],
            sol: vec![[0.0, 0.0]; n],
        }
    }
}

fn optimize_symmetric_dirichlet(
    disk: &ChartDisk,
    frames: &[TriFrame],
    total_3d_area: f64,
    uvs: &mut [[f64; 2]],
    guard_boundary: bool,
) {
    let vert_count = disk.local_positions.len();
    let valid_faces: Vec<usize> = (0..disk.local_faces.len())
        .filter(|&fi| frames[fi].area_3d > 1e-12)
        .collect();
    if valid_faces.is_empty() || vert_count < 3 {
        return;
    }

    let reg = 1e-7 * (total_3d_area / valid_faces.len() as f64);

    let mut neighbor_sets: Vec<Vec<usize>> = vec![Vec::new(); vert_count];
    for &fi in &valid_faces {
        let face = disk.local_faces[fi];
        for (ca, &va) in face.iter().enumerate() {
            for (cb, &vb) in face.iter().enumerate() {
                if ca == cb {
                    continue;
                }
                if va != 0 && vb != 0 && !neighbor_sets[va].contains(&vb) {
                    neighbor_sets[va].push(vb);
                }
            }
        }
    }

    let mut row_offsets = Vec::with_capacity(vert_count + 1);
    let mut total_slots = 0usize;
    row_offsets.push(0usize);
    for nbrs in &mut neighbor_sets {
        nbrs.sort_unstable();
        total_slots += nbrs.len();
        row_offsets.push(total_slots);
    }
    let mut col_indices = Vec::with_capacity(total_slots);
    for nbrs in &neighbor_sets {
        col_indices.extend_from_slice(nbrs);
    }
    drop(neighbor_sets);

    let mut face_off_slots: Vec<[[usize; 3]; 3]> = Vec::with_capacity(valid_faces.len());
    for &fi in &valid_faces {
        let face = disk.local_faces[fi];
        let mut slots = [[NO_SLOT; 3]; 3];
        for ca in 0..3 {
            let va = face[ca];
            if va == 0 {
                continue;
            }
            let start = row_offsets[va];
            let cols = &col_indices[start..row_offsets[va + 1]];
            for cb in 0..3 {
                let vb = face[cb];
                if vb == va || vb == 0 {
                    continue;
                }
                if let Ok(pos) = cols.binary_search(&vb) {
                    slots[ca][cb] = start + pos;
                }
            }
        }
        face_off_slots.push(slots);
    }

    let mut diag_blocks = vec![[[0.0, 0.0], [0.0, 0.0]]; vert_count];
    let mut off_blocks = vec![[[0.0, 0.0], [0.0, 0.0]]; total_slots];
    let mut rhs = vec![[0.0, 0.0]; vert_count];
    let mut delta = vec![[0.0, 0.0]; vert_count];
    let mut candidate = vec![[0.0, 0.0]; vert_count];
    let mut scratch = PcgScratch::new(vert_count);

    let mut current_energy = total_sd_energy(uvs, &disk.local_faces, frames, &valid_faces);

    for _iter in 0..14 {
        diag_blocks.fill([[reg, 0.0], [0.0, reg]]);
        diag_blocks[0] = [[1.0, 0.0], [0.0, 1.0]];
        off_blocks.fill([[0.0, 0.0], [0.0, 0.0]]);
        rhs[0] = uvs[0];
        for vi in 1..vert_count {
            rhs[vi] = [reg * uvs[vi][0], reg * uvs[vi][1]];
        }

        for (&fi, off_slots) in valid_faces.iter().zip(face_off_slots.iter()) {
            let face = disk.local_faces[fi];
            let frame = &frames[fi];
            let jac = compute_jacobian(uvs, &face, frame);
            let (rot, wmat) = local_polar_weights(jac);
            let area = frame.area_3d;

            for ca in 0..3 {
                let va = face[ca];
                if va == 0 {
                    continue;
                }
                let ga = frame.grad[ca];
                let rg = [
                    rot[0][0] * ga[0] + rot[0][1] * ga[1],
                    rot[1][0] * ga[0] + rot[1][1] * ga[1],
                ];
                rhs[va][0] += area * (wmat[0][0] * rg[0] + wmat[0][1] * rg[1]);
                rhs[va][1] += area * (wmat[0][1] * rg[0] + wmat[1][1] * rg[1]);

                for cb in 0..3 {
                    let vb = face[cb];
                    let gb = frame.grad[cb];
                    let coeff = area * (ga[0] * gb[0] + ga[1] * gb[1]);
                    let block = [
                        [coeff * wmat[0][0], coeff * wmat[0][1]],
                        [coeff * wmat[0][1], coeff * wmat[1][1]],
                    ];
                    if vb == va {
                        diag_blocks[va][0][0] += block[0][0];
                        diag_blocks[va][0][1] += block[0][1];
                        diag_blocks[va][1][0] += block[1][0];
                        diag_blocks[va][1][1] += block[1][1];
                    } else if vb == 0 {
                        rhs[va][0] -= block[0][0] * uvs[0][0] + block[0][1] * uvs[0][1];
                        rhs[va][1] -= block[1][0] * uvs[0][0] + block[1][1] * uvs[0][1];
                    } else if off_slots[ca][cb] != NO_SLOT {
                        let slot = &mut off_blocks[off_slots[ca][cb]];
                        slot[0][0] += block[0][0];
                        slot[0][1] += block[0][1];
                        slot[1][0] += block[1][0];
                        slot[1][1] += block[1][1];
                    }
                }
            }
        }

        solve_block_jacobi_pcg(
            &diag_blocks,
            &row_offsets,
            &col_indices,
            &off_blocks,
            &rhs,
            uvs,
            100,
            1e-6,
            &mut scratch,
        );

        let mut step_sq = 0.0f64;
        for vi in 0..vert_count {
            let dx = scratch.sol[vi][0] - uvs[vi][0];
            let dy = scratch.sol[vi][1] - uvs[vi][1];
            delta[vi] = [dx, dy];
            step_sq += dx * dx + dy * dy;
        }
        if step_sq <= 1e-16 * total_3d_area {
            break;
        }

        let max_alpha = max_flip_free_step(uvs, &delta, &disk.local_faces, frames, &valid_faces);
        let mut alpha = (0.85 * max_alpha).min(1.0);
        let mut improved = false;
        let max_bt = if guard_boundary { 18 } else { 14 };
        let min_alpha = if guard_boundary { 1e-6 } else { 1e-5 };

        for _bt in 0..max_bt {
            if alpha < min_alpha {
                break;
            }
            for vi in 0..vert_count {
                candidate[vi] = [
                    uvs[vi][0] + alpha * delta[vi][0],
                    uvs[vi][1] + alpha * delta[vi][1],
                ];
            }
            let any_flip = valid_faces
                .iter()
                .any(|&fi| signed_uv_area(&candidate, disk.local_faces[fi]) <= 1e-15);
            let bnd_hit =
                guard_boundary && boundary_self_intersects(&candidate, &disk.boundary_loop);
            if !any_flip && !bnd_hit {
                let cand_energy =
                    total_sd_energy(&candidate, &disk.local_faces, frames, &valid_faces);
                if cand_energy < current_energy {
                    uvs.copy_from_slice(&candidate);
                    let rel = (current_energy - cand_energy) / current_energy.max(1.0);
                    current_energy = cand_energy;
                    improved = true;
                    if rel < 1e-5 {
                        return;
                    }
                    break;
                }
            }
            alpha *= 0.5;
        }

        if !improved {
            break;
        }
    }
}

#[inline]
fn local_polar_weights(jac: [[f64; 2]; 2]) -> ([[f64; 2]; 2], [[f64; 2]; 2]) {
    let r = closest_rotation_2x2(jac);
    let s00 = r[0][0] * jac[0][0] + r[1][0] * jac[1][0];
    let s01_raw = r[0][0] * jac[0][1] + r[1][0] * jac[1][1];
    let s10_raw = r[0][1] * jac[0][0] + r[1][1] * jac[1][0];
    let s11 = r[0][1] * jac[0][1] + r[1][1] * jac[1][1];
    let s01 = 0.5 * (s01_raw + s10_raw);

    let phi = 0.5 * (2.0 * s01).atan2(s00 - s11);
    let (sp, cp) = phi.sin_cos();
    let v = [[cp, -sp], [sp, cp]];
    let u = [
        [
            r[0][0] * v[0][0] + r[0][1] * v[1][0],
            r[0][0] * v[0][1] + r[0][1] * v[1][1],
        ],
        [
            r[1][0] * v[0][0] + r[1][1] * v[1][0],
            r[1][0] * v[0][1] + r[1][1] * v[1][1],
        ],
    ];

    let trace = s00 + s11;
    let diff = s00 - s11;
    let rad = (diff * diff + 4.0 * s01 * s01).sqrt();
    let s1 = (0.5 * (trace + rad)).clamp(1e-4, 1e4);
    let s2 = (0.5 * (trace - rad)).clamp(1e-4, 1e4);

    let w1 = ((s1 * s1 * s1 + s1 * s1 + s1 + 1.0) / (2.0 * s1 * s1 * s1)).min(1e5);
    let w2 = ((s2 * s2 * s2 + s2 * s2 + s2 + 1.0) / (2.0 * s2 * s2 * s2)).min(1e5);

    let m00 = w1 * u[0][0] * u[0][0] + w2 * u[0][1] * u[0][1];
    let m01 = w1 * u[0][0] * u[1][0] + w2 * u[0][1] * u[1][1];
    let m11 = w1 * u[1][0] * u[1][0] + w2 * u[1][1] * u[1][1];
    (r, [[m00, m01], [m01, m11]])
}

#[allow(clippy::too_many_arguments)]
fn solve_block_jacobi_pcg(
    diag_blocks: &[[[f64; 2]; 2]],
    row_offsets: &[usize],
    col_indices: &[usize],
    off_blocks: &[[[f64; 2]; 2]],
    rhs: &[[f64; 2]],
    init: &[[f64; 2]],
    max_iters: usize,
    tol: f64,
    scratch: &mut PcgScratch,
) {
    let n = diag_blocks.len();
    scratch.sol.copy_from_slice(init);

    for row in 0..n {
        let b = diag_blocks[row];
        let det = b[0][0] * b[1][1] - b[0][1] * b[1][0];
        scratch.inv_diag[row] = if det.abs() <= 1e-18 {
            [[1.0, 0.0], [0.0, 1.0]]
        } else {
            let inv = 1.0 / det;
            [
                [b[1][1] * inv, -b[0][1] * inv],
                [-b[1][0] * inv, b[0][0] * inv],
            ]
        };
    }

    let mat_vec = |vec_in: &[[f64; 2]], vec_out: &mut [[f64; 2]]| -> f64 {
        let mut dot = 0.0f64;
        let rows = vec_out
            .iter_mut()
            .zip(diag_blocks)
            .zip(vec_in)
            .zip(row_offsets.windows(2));
        for (((out, db), own), range) in rows {
            let mut ax = db[0][0] * own[0] + db[0][1] * own[1];
            let mut ay = db[1][0] * own[0] + db[1][1] * own[1];
            let cols = &col_indices[range[0]..range[1]];
            let offs = &off_blocks[range[0]..range[1]];
            for (&col, off) in cols.iter().zip(offs) {
                let o = vec_in[col];
                ax += off[0][0] * o[0] + off[0][1] * o[1];
                ay += off[1][0] * o[0] + off[1][1] * o[1];
            }
            *out = [ax, ay];
            dot += own[0] * ax + own[1] * ay;
        }
        dot
    };

    mat_vec(&scratch.sol, &mut scratch.matrix_vec);

    let mut rhs_sq = 0.0f64;
    let mut rz_old = 0.0f64;
    let mut res_sq = 0.0f64;
    for row in 0..n {
        let rx = rhs[row][0] - scratch.matrix_vec[row][0];
        let ry = rhs[row][1] - scratch.matrix_vec[row][1];
        scratch.residual[row] = [rx, ry];
        res_sq += rx * rx + ry * ry;
        rhs_sq += rhs[row][0] * rhs[row][0] + rhs[row][1] * rhs[row][1];
        let inv = scratch.inv_diag[row];
        let px = inv[0][0] * rx + inv[0][1] * ry;
        let py = inv[1][0] * rx + inv[1][1] * ry;
        scratch.precond[row] = [px, py];
        scratch.dir[row] = [px, py];
        rz_old += rx * px + ry * py;
    }

    let stop_sq = tol * tol * rhs_sq.max(1e-16);
    for _ in 0..max_iters {
        if res_sq <= stop_sq || !rz_old.is_finite() || rz_old.abs() <= 1e-30 {
            break;
        }
        let d_ap = mat_vec(&scratch.dir, &mut scratch.mat_dir);
        if d_ap <= 1e-30 || !d_ap.is_finite() {
            break;
        }
        let alpha = rz_old / d_ap;
        let mut rz_new = 0.0f64;
        res_sq = 0.0;
        for row in 0..n {
            scratch.sol[row][0] += alpha * scratch.dir[row][0];
            scratch.sol[row][1] += alpha * scratch.dir[row][1];
            let rx = scratch.residual[row][0] - alpha * scratch.mat_dir[row][0];
            let ry = scratch.residual[row][1] - alpha * scratch.mat_dir[row][1];
            scratch.residual[row] = [rx, ry];
            res_sq += rx * rx + ry * ry;
            let inv = scratch.inv_diag[row];
            let px = inv[0][0] * rx + inv[0][1] * ry;
            let py = inv[1][0] * rx + inv[1][1] * ry;
            scratch.precond[row] = [px, py];
            rz_new += rx * px + ry * py;
        }
        if !rz_new.is_finite() {
            break;
        }
        let beta = rz_new / rz_old;
        for row in 0..n {
            scratch.dir[row][0] = scratch.precond[row][0] + beta * scratch.dir[row][0];
            scratch.dir[row][1] = scratch.precond[row][1] + beta * scratch.dir[row][1];
        }
        rz_old = rz_new;
    }
}

fn max_flip_free_step(
    uvs: &[[f64; 2]],
    delta: &[[f64; 2]],
    faces: &[[usize; 3]],
    frames: &[TriFrame],
    valid_faces: &[usize],
) -> f64 {
    let mut min_root = 1.0f64;
    for &fi in valid_faces {
        let face = faces[fi];
        let j = compute_jacobian(uvs, &face, &frames[fi]);
        let dj = compute_jacobian(delta, &face, &frames[fi]);
        let c = j[0][0] * j[1][1] - j[0][1] * j[1][0];
        if c <= 0.0 {
            continue;
        }
        let b = j[0][0] * dj[1][1] + dj[0][0] * j[1][1] - j[0][1] * dj[1][0] - dj[0][1] * j[1][0];
        let a = dj[0][0] * dj[1][1] - dj[0][1] * dj[1][0];
        if a.abs() < 1e-15 {
            if b < -1e-15 {
                let root = -c / b;
                if root > 0.0 {
                    min_root = min_root.min(root);
                }
            }
        } else {
            let disc = b * b - 4.0 * a * c;
            if disc >= 0.0 {
                let sd = disc.sqrt();
                let r1 = (-b - sd) / (2.0 * a);
                let r2 = (-b + sd) / (2.0 * a);
                if r1 > 0.0 {
                    min_root = min_root.min(r1);
                }
                if r2 > 0.0 {
                    min_root = min_root.min(r2);
                }
            }
        }
    }
    min_root.max(1e-6)
}

fn total_sd_energy(
    uvs: &[[f64; 2]],
    faces: &[[usize; 3]],
    frames: &[TriFrame],
    valid_faces: &[usize],
) -> f64 {
    valid_faces
        .iter()
        .map(|&fi| frames[fi].area_3d * triangle_svd_and_sd(uvs, &faces[fi], &frames[fi]).1)
        .sum()
}

fn tutte_initialize_pcg(disk: &ChartDisk) -> Vec<[f64; 2]> {
    let vert_count = disk.local_positions.len();
    let mut uvs = vec![[0.0, 0.0]; vert_count];
    let boundary = &disk.boundary_loop;
    let bnd_len = boundary.len();
    if bnd_len < 3 {
        return uvs;
    }

    let mut is_bnd = vec![false; vert_count];
    let mut arcs = Vec::with_capacity(bnd_len);
    let mut total_perim = 0.0f64;
    for i in 0..bnd_len {
        let va = boundary[i];
        let vb = boundary[(i + 1) % bnd_len];
        is_bnd[va] = true;
        arcs.push(total_perim);
        total_perim += norm_sq3(sub3(disk.local_positions[vb], disk.local_positions[va]))
            .sqrt()
            .max(1e-6);
    }
    let radius = (total_perim / std::f64::consts::TAU).max(1e-3);
    for (i, &v) in boundary.iter().enumerate() {
        let theta = std::f64::consts::TAU * (arcs[i] / total_perim.max(1e-8));
        uvs[v] = [radius * theta.cos(), radius * theta.sin()];
    }

    let mut adj: Vec<Vec<(usize, f64)>> = vec![Vec::new(); vert_count];
    let mut seen: IndexHashSet<(usize, usize)> = IndexHashSet::default();
    for face in &disk.local_faces {
        for c in 0..3 {
            let va = face[c];
            let vb = face[(c + 1) % 3];
            let key = if va <= vb { (va, vb) } else { (vb, va) };
            if seen.insert(key) {
                let len = norm_sq3(sub3(disk.local_positions[vb], disk.local_positions[va]))
                    .sqrt()
                    .max(1e-5);
                let w = 1.0 / len;
                adj[va].push((vb, w));
                adj[vb].push((va, w));
            }
        }
    }

    let mut interior_idx = vec![usize::MAX; vert_count];
    let mut interior_verts = Vec::new();
    for v in 0..vert_count {
        if !is_bnd[v] && !adj[v].is_empty() {
            interior_idx[v] = interior_verts.len();
            interior_verts.push(v);
        }
    }

    let int_count = interior_verts.len();
    if int_count > 0 {
        let mut diag = vec![0.0f64; int_count];
        let mut int_nbrs: Vec<Vec<(usize, f64)>> = vec![Vec::new(); int_count];
        let mut rhs_x = vec![0.0f64; int_count];
        let mut rhs_y = vec![0.0f64; int_count];
        for (row, &v) in interior_verts.iter().enumerate() {
            let mut sum_w = 0.0f64;
            for &(nbr, w) in &adj[v] {
                sum_w += w;
                let nr = interior_idx[nbr];
                if nr != usize::MAX {
                    int_nbrs[row].push((nr, w));
                } else {
                    rhs_x[row] += w * uvs[nbr][0];
                    rhs_y[row] += w * uvs[nbr][1];
                }
            }
            diag[row] = sum_w.max(1e-12);
        }
        let sx = solve_scalar_pcg(&diag, &int_nbrs, &rhs_x, 400, 1e-9);
        let sy = solve_scalar_pcg(&diag, &int_nbrs, &rhs_y, 400, 1e-9);
        for (row, &v) in interior_verts.iter().enumerate() {
            uvs[v] = [sx[row], sy[row]];
        }
        for _ in 0..5 {
            for &v in &interior_verts {
                let mut sw = 0.0;
                let mut ax = 0.0;
                let mut ay = 0.0;
                for &(nbr, w) in &adj[v] {
                    ax += w * uvs[nbr][0];
                    ay += w * uvs[nbr][1];
                    sw += w;
                }
                if sw > 1e-12 {
                    uvs[v] = [ax / sw, ay / sw];
                }
            }
        }
    }
    uvs
}

fn solve_scalar_pcg(
    diag: &[f64],
    nbrs: &[Vec<(usize, f64)>],
    rhs: &[f64],
    max_iters: usize,
    tol: f64,
) -> Vec<f64> {
    let n = diag.len();
    let mut x = vec![0.0f64; n];
    let mut r = rhs.to_vec();
    let mut z: Vec<f64> = r.iter().zip(diag).map(|(&ri, &di)| ri / di).collect();
    let mut p = z.clone();
    let mut rz_old: f64 = r.iter().zip(&z).map(|(&a, &b)| a * b).sum();
    let rhs_sq: f64 = rhs.iter().map(|&b| b * b).sum();
    let stop_sq = tol * tol * rhs_sq.max(1e-16);
    let mut ap = vec![0.0f64; n];

    for _ in 0..max_iters {
        let res_sq: f64 = r.iter().map(|&v| v * v).sum();
        if res_sq <= stop_sq || !rz_old.is_finite() || rz_old <= 1e-30 {
            break;
        }
        for i in 0..n {
            let mut acc = diag[i] * p[i];
            for &(nbr, w) in &nbrs[i] {
                acc -= w * p[nbr];
            }
            ap[i] = acc;
        }
        let p_ap: f64 = p.iter().zip(&ap).map(|(&a, &b)| a * b).sum();
        if p_ap <= 1e-30 || !p_ap.is_finite() {
            break;
        }
        let alpha = rz_old / p_ap;
        for i in 0..n {
            x[i] += alpha * p[i];
            r[i] -= alpha * ap[i];
            z[i] = r[i] / diag[i];
        }
        let rz_new: f64 = r.iter().zip(&z).map(|(&a, &b)| a * b).sum();
        if !rz_new.is_finite() {
            break;
        }
        let beta = rz_new / rz_old;
        for i in 0..n {
            p[i] = z[i] + beta * p[i];
        }
        rz_old = rz_new;
    }
    x
}

fn boundary_self_intersects(uvs: &[[f64; 2]], boundary_loop: &[usize]) -> bool {
    let count = boundary_loop.len();
    if count < 4 {
        return false;
    }
    let mut segs = Vec::with_capacity(count);
    for i in 0..count {
        let va = boundary_loop[i];
        let vb = boundary_loop[(i + 1) % count];
        let pa = uvs[va];
        let pb = uvs[vb];
        segs.push((
            pa,
            pb,
            [pa[0].min(pb[0]), pa[1].min(pb[1])],
            [pa[0].max(pb[0]), pa[1].max(pb[1])],
            va,
            vb,
        ));
    }
    segs.sort_unstable_by(|a, b| a.2[0].total_cmp(&b.2[0]));
    for i in 0..count {
        let (a1, a2, min_a, max_a, va1, va2) = segs[i];
        for &(b1, b2, min_b, max_b, vb1, vb2) in segs.iter().take(count).skip(i + 1) {
            if min_b[0] > max_a[0] {
                break;
            }
            if va1 == vb1 || va1 == vb2 || va2 == vb1 || va2 == vb2 {
                continue;
            }
            if max_a[1] < min_b[1] || max_b[1] < min_a[1] {
                continue;
            }
            if segments_intersect_2d(a1, a2, b1, b2) {
                return true;
            }
        }
    }
    false
}

#[inline]
fn orient2d(a: [f64; 2], b: [f64; 2], c: [f64; 2]) -> f64 {
    (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
}

#[inline]
fn segments_intersect_2d(a1: [f64; 2], a2: [f64; 2], b1: [f64; 2], b2: [f64; 2]) -> bool {
    let la = ((a2[0] - a1[0]).powi(2) + (a2[1] - a1[1]).powi(2)).sqrt();
    let lb = ((b2[0] - b1[0]).powi(2) + (b2[1] - b1[1]).powi(2)).sqrt();
    if la <= 1e-12 || lb <= 1e-12 {
        return false;
    }
    let d1 = orient2d(b1, b2, a1);
    let d2 = orient2d(b1, b2, a2);
    let d3 = orient2d(a1, a2, b1);
    let d4 = orient2d(a1, a2, b2);
    let eps = 1e-9 * la * lb;
    ((d1 > eps && d2 < -eps) || (d1 < -eps && d2 > eps))
        && ((d3 > eps && d4 < -eps) || (d3 < -eps && d4 > eps))
}

fn finalize_chart_metrics(
    disk: &ChartDisk,
    mut uvs: Vec<[f64; 2]>,
    frames: &[TriFrame],
    total_3d_area: f64,
) -> ParameterizedChart {
    let final_2d_area: f64 = disk
        .local_faces
        .iter()
        .zip(frames.iter())
        .filter(|(_, f)| f.area_3d > 1e-12)
        .map(|(face, _)| signed_uv_area(&uvs, *face).abs())
        .sum();
    if final_2d_area > 1e-14 && total_3d_area > 1e-14 {
        let scale = (total_3d_area / final_2d_area).sqrt();
        for uv in &mut uvs {
            uv[0] *= scale;
            uv[1] *= scale;
        }
    }

    let mut sd_values = Vec::with_capacity(disk.local_faces.len());
    let mut weighted_sd = 0.0f64;
    let mut valid_weight = 0.0f64;
    let mut max_stretch = 1.0f64;
    for (fi, face) in disk.local_faces.iter().enumerate() {
        if frames[fi].area_3d <= 1e-12 {
            continue;
        }
        let ([s1, s2], sd) = triangle_svd_and_sd(&uvs, face, &frames[fi]);
        let capped = sd.min(1e4);
        sd_values.push(capped);
        weighted_sd += capped * frames[fi].area_3d;
        valid_weight += frames[fi].area_3d;
        let ratio = (s1 / s2.max(1e-8)).min(1e4);
        max_stretch = max_stretch.max(ratio);
    }

    let sym_dirichlet_mean = if valid_weight > 1e-12 {
        weighted_sd / valid_weight
    } else {
        2.0
    };
    sd_values.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let sym_dirichlet_p95 = if sd_values.is_empty() {
        2.0
    } else {
        let idx = ((sd_values.len() - 1) as f64 * 0.95).round() as usize;
        sd_values[idx.min(sd_values.len() - 1)]
    };

    let has_flipped = disk
        .local_faces
        .iter()
        .zip(frames.iter())
        .any(|(face, f)| f.area_3d > 1e-12 && signed_uv_area(&uvs, *face) <= 1e-10);
    let has_defects = has_flipped || boundary_self_intersects(&uvs, &disk.boundary_loop);

    ParameterizedChart {
        disk: disk.clone(),
        uvs,
        sym_dirichlet_mean,
        sym_dirichlet_p95,
        max_stretch,
        area_3d: total_3d_area,
        has_defects,
    }
}

const PLANAR_NORMAL_TOL_DEG: f64 = 0.5;

fn try_planar_projection(disk: &ChartDisk, frames: &[TriFrame]) -> Option<Vec<[f64; 2]>> {
    let mut sum_n = [0.0f64; 3];
    for (face, frame) in disk.local_faces.iter().zip(frames.iter()) {
        if frame.area_3d <= 1e-12 {
            continue;
        }
        let a = disk.local_positions[face[0]];
        let b = disk.local_positions[face[1]];
        let c = disk.local_positions[face[2]];
        let n = cross3(sub3(b, a), sub3(c, a));
        sum_n[0] += n[0];
        sum_n[1] += n[1];
        sum_n[2] += n[2];
    }
    let len = norm_sq3(sum_n).sqrt();
    if len <= 1e-12 {
        return None;
    }
    let mean_n = [sum_n[0] / len, sum_n[1] / len, sum_n[2] / len];
    let min_cos = PLANAR_NORMAL_TOL_DEG.to_radians().cos();

    for (face, frame) in disk.local_faces.iter().zip(frames.iter()) {
        if frame.area_3d <= 1e-12 {
            continue;
        }
        let a = disk.local_positions[face[0]];
        let b = disk.local_positions[face[1]];
        let c = disk.local_positions[face[2]];
        let n = cross3(sub3(b, a), sub3(c, a));
        let flen = norm_sq3(n).sqrt();
        if dot3(n, mean_n) < min_cos * flen {
            return None;
        }
    }

    let mut axis = 0;
    for k in 1..3 {
        if mean_n[k].abs() < mean_n[axis].abs() {
            axis = k;
        }
    }
    let mut seed = [0.0f64; 3];
    seed[axis] = 1.0;
    let t_raw = cross3(mean_n, seed);
    let t_len = norm_sq3(t_raw).sqrt();
    let tangent = [t_raw[0] / t_len, t_raw[1] / t_len, t_raw[2] / t_len];
    let bitangent = cross3(mean_n, tangent);

    Some(
        disk.local_positions
            .iter()
            .map(|p| [dot3(*p, tangent), dot3(*p, bitangent)])
            .collect(),
    )
}

fn try_isometric_strip_unfold(disk: &ChartDisk, frames: &[TriFrame]) -> Option<Vec<[f64; 2]>> {
    let vc = disk.local_positions.len();
    let fc = disk.local_faces.len();
    if fc < 2 {
        return None;
    }

    let mut edge_faces: IndexHashMap<(usize, usize), Vec<usize>> = IndexHashMap::default();
    for (fi, face) in disk.local_faces.iter().enumerate() {
        for c in 0..3 {
            let va = face[c];
            let vb = face[(c + 1) % 3];
            let key = if va <= vb { (va, vb) } else { (vb, va) };
            edge_faces.entry(key).or_default().push(fi);
        }
    }

    let mut uvs = vec![[0.0, 0.0]; vc];
    let mut placed_v = vec![false; vc];
    let mut placed_f = vec![false; fc];
    let f0 = disk.local_faces[0];
    let flat0 = flatten_triangle_2d(
        disk.local_positions[f0[0]],
        disk.local_positions[f0[1]],
        disk.local_positions[f0[2]],
    );
    for c in 0..3 {
        uvs[f0[c]] = flat0[c];
        placed_v[f0[c]] = true;
    }
    placed_f[0] = true;

    let mut queue = VecDeque::new();
    queue.push_back(0usize);
    while let Some(cur) = queue.pop_front() {
        let face = disk.local_faces[cur];
        for c in 0..3 {
            let va = face[c];
            let vb = face[(c + 1) % 3];
            let key = if va <= vb { (va, vb) } else { (vb, va) };
            let Some(inc) = edge_faces.get(&key) else {
                continue;
            };
            for &nf in inc {
                if placed_f[nf] {
                    continue;
                }
                let nface = disk.local_faces[nf];
                let Some(vc_idx) = nface.iter().copied().find(|&v| v != va && v != vb) else {
                    continue;
                };
                if placed_v[vc_idx] {
                    return None;
                }
                let pa = disk.local_positions[va];
                let pb = disk.local_positions[vb];
                let pc = disk.local_positions[vc_idx];
                let edge_v = sub3(pb, pa);
                let edge_len = norm_sq3(edge_v).sqrt();
                if edge_len <= 1e-12 {
                    return None;
                }
                let ac = sub3(pc, pa);
                let proj = dot3(ac, edge_v) / edge_len;
                let perp = (norm_sq3(ac) - proj * proj).max(0.0).sqrt();

                let ua = uvs[va];
                let ub = uvs[vb];
                let ue = [ub[0] - ua[0], ub[1] - ua[1]];
                let ulen = (ue[0] * ue[0] + ue[1] * ue[1]).sqrt();
                if ulen <= 1e-12 {
                    return None;
                }
                let ux = [ue[0] / ulen, ue[1] / ulen];
                let uy = [-ux[1], ux[0]];

                let mut sign = 1.0f64;
                for k in 0..3 {
                    if nface[k] == va && nface[(k + 1) % 3] == vb {
                        sign = 1.0;
                        break;
                    }
                    if nface[k] == vb && nface[(k + 1) % 3] == va {
                        sign = -1.0;
                        break;
                    }
                }
                uvs[vc_idx] = [
                    ua[0] + ux[0] * proj + uy[0] * (perp * sign),
                    ua[1] + ux[1] * proj + uy[1] * (perp * sign),
                ];
                if frames[nf].area_3d > 1e-12 && signed_uv_area(&uvs, nface) <= 1e-12 {
                    return None;
                }
                placed_v[vc_idx] = true;
                placed_f[nf] = true;
                queue.push_back(nf);
            }
        }
    }

    if !placed_f.iter().all(|&f| f) {
        return None;
    }
    for i in 0..fc {
        for j in (i + 1)..fc {
            let fa = disk.local_faces[i];
            let fb = disk.local_faces[j];
            if triangles_overlap_2d(
                [uvs[fa[0]], uvs[fa[1]], uvs[fa[2]]],
                [uvs[fb[0]], uvs[fb[1]], uvs[fb[2]]],
            ) {
                return None;
            }
        }
    }
    Some(uvs)
}

fn triangles_overlap_2d(a: [[f64; 2]; 3], b: [[f64; 2]; 3]) -> bool {
    let separated = |first: [[f64; 2]; 3], second: [[f64; 2]; 3]| {
        (0..3).any(|i| {
            let s = first[i];
            let e = first[(i + 1) % 3];
            second.iter().all(|&p| orient2d(s, e, p) <= 0.0)
        })
    };
    !separated(a, b) && !separated(b, a)
}

fn flatten_triangle_2d(p0: [f64; 3], p1: [f64; 3], p2: [f64; 3]) -> [[f64; 2]; 3] {
    let e1 = sub3(p1, p0);
    let e2 = sub3(p2, p0);
    let l1 = norm_sq3(e1).sqrt();
    if l1 <= 1e-12 {
        return [[0.0, 0.0], [1e-6, 0.0], [0.0, 1e-6]];
    }
    let x_hat = [e1[0] / l1, e1[1] / l1, e1[2] / l1];
    let twice_area = norm_sq3(cross3(e1, e2)).sqrt();
    [[0.0, 0.0], [l1, 0.0], [dot3(e2, x_hat), twice_area / l1]]
}

fn build_tri_frames(positions: &[[f64; 3]], faces: &[[usize; 3]]) -> Vec<TriFrame> {
    faces
        .iter()
        .map(|face| {
            let pts =
                flatten_triangle_2d(positions[face[0]], positions[face[1]], positions[face[2]]);
            let m00 = pts[1][0];
            let m01 = pts[2][0];
            let m11 = pts[2][1];
            let det = m00 * m11;
            let area_3d = 0.5 * det.abs();
            if area_3d <= 1e-12 {
                TriFrame {
                    dm_inv: [[0.0, 0.0], [0.0, 0.0]],
                    area_3d: 0.0,
                    grad: [[0.0, 0.0]; 3],
                }
            } else {
                let dm_inv = [[1.0 / m00, -m01 / det], [0.0, 1.0 / m11]];
                let g1 = [dm_inv[0][0], dm_inv[0][1]];
                let g2 = [dm_inv[1][0], dm_inv[1][1]];
                let g0 = [-(g1[0] + g2[0]), -(g1[1] + g2[1])];
                TriFrame {
                    dm_inv,
                    area_3d,
                    grad: [g0, g1, g2],
                }
            }
        })
        .collect()
}

#[inline]
pub(crate) fn signed_uv_area(uvs: &[[f64; 2]], face: [usize; 3]) -> f64 {
    let a = uvs[face[0]];
    let b = uvs[face[1]];
    let c = uvs[face[2]];
    0.5 * ((b[0] - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (b[1] - a[1]))
}

#[inline]
fn compute_jacobian(uvs: &[[f64; 2]], face: &[usize; 3], frame: &TriFrame) -> [[f64; 2]; 2] {
    let q0 = uvs[face[0]];
    let q1 = uvs[face[1]];
    let q2 = uvs[face[2]];
    let ds = [
        [q1[0] - q0[0], q2[0] - q0[0]],
        [q1[1] - q0[1], q2[1] - q0[1]],
    ];
    [
        [
            ds[0][0] * frame.dm_inv[0][0] + ds[0][1] * frame.dm_inv[1][0],
            ds[0][0] * frame.dm_inv[0][1] + ds[0][1] * frame.dm_inv[1][1],
        ],
        [
            ds[1][0] * frame.dm_inv[0][0] + ds[1][1] * frame.dm_inv[1][0],
            ds[1][0] * frame.dm_inv[0][1] + ds[1][1] * frame.dm_inv[1][1],
        ],
    ]
}

#[inline]
fn closest_rotation_2x2(m: [[f64; 2]; 2]) -> [[f64; 2]; 2] {
    let a00 = m[0][0] + m[1][1];
    let a10 = m[1][0] - m[0][1];
    let norm = (a00 * a00 + a10 * a10).sqrt();
    if norm <= 1e-12 {
        return [[1.0, 0.0], [0.0, 1.0]];
    }
    let c = a00 / norm;
    let s = a10 / norm;
    [[c, -s], [s, c]]
}

#[inline]
fn triangle_svd_and_sd(uvs: &[[f64; 2]], face: &[usize; 3], frame: &TriFrame) -> ([f64; 2], f64) {
    let j = compute_jacobian(uvs, face, frame);
    let frob_sq = j[0][0] * j[0][0] + j[0][1] * j[0][1] + j[1][0] * j[1][0] + j[1][1] * j[1][1];
    let det = (j[0][0] * j[1][1] - j[0][1] * j[1][0]).abs().max(1e-10);
    let disc = (frob_sq * frob_sq - 4.0 * det * det).max(0.0).sqrt();
    let s1_sq = 0.5 * (frob_sq + disc);
    let s2_sq = (det * det / s1_sq.max(1e-14)).max(1e-12);
    let sd = 0.5 * (s1_sq + 1.0 / s1_sq.max(1e-12) + s2_sq + 1.0 / s2_sq.max(1e-12));
    ([s1_sq.sqrt(), s2_sq.sqrt()], sd)
}

pub(crate) fn within_join_limits(chart: &ParameterizedChart) -> bool {
    let disk = &chart.disk;
    let frames = build_tri_frames(&disk.local_positions, &disk.local_faces);
    disk.local_faces.iter().zip(frames).all(|(face, frame)| {
        let ([major, minor], _) = triangle_svd_and_sd(&chart.uvs, face, &frame);
        frame.area_3d > 1e-12 && major <= 2.5 * minor && (0.5..=2.0).contains(&(major * minor))
    })
}

struct Wedge<'a> {
    face: &'a [usize; 3],
    frame: &'a TriFrame,
    max_ratio: f64,
    left: usize,
    right: usize,
    left_weight: f64,
    right_weight: f64,
}

fn stretch_limit(uvs: &[[f64; 2]], face: &[usize; 3], frame: &TriFrame) -> f64 {
    let ([major, minor], _) = triangle_svd_and_sd(uvs, face, frame);
    (major / minor).max(2.5)
}

fn relax_vertex(uvs: &mut [[f64; 2]], vertex: usize, fan: &[Wedge<'_>]) {
    const SMOOTHING: f64 = 0.125;
    let original = uvs[vertex];
    let mut step = [0.0; 2];
    let mut weight = 0.0;
    for wedge in fan {
        let left = uvs[wedge.left];
        let right = uvs[wedge.right];
        let grad = [0.5 * (left[1] - right[1]), 0.5 * (right[0] - left[0])];
        let area = signed_uv_area(uvs, [vertex, wedge.left, wedge.right]);
        let err = (wedge.frame.area_3d - area) / wedge.frame.area_3d;
        for axis in 0..2 {
            let smooth = wedge.left_weight * (left[axis] - original[axis])
                + wedge.right_weight * (right[axis] - original[axis]);
            step[axis] += err * grad[axis] + SMOOTHING * smooth;
        }
        weight += (grad[0].powi(2) + grad[1].powi(2)) / wedge.frame.area_3d
            + SMOOTHING * (wedge.left_weight + wedge.right_weight);
    }
    if weight <= 0.0 || !weight.is_finite() {
        return;
    }
    uvs[vertex] = [
        original[0] + step[0] / weight,
        original[1] + step[1] / weight,
    ];
    if fan.iter().any(|w| {
        let ([major, minor], _) = triangle_svd_and_sd(uvs, w.face, w.frame);
        signed_uv_area(uvs, *w.face) < 0.1 * w.frame.area_3d || major > w.max_ratio * minor
    }) {
        uvs[vertex] = original;
    }
}

fn improves_chart(chart: &ParameterizedChart, candidate: &[[f64; 2]], frames: &[TriFrame]) -> bool {
    let mut gain = 0.0;
    let mut stretch = 0.0;
    for (face, frame) in chart.disk.local_faces.iter().zip(frames) {
        let before = signed_uv_area(&chart.uvs, *face);
        let after = signed_uv_area(candidate, *face);
        if after <= 1e-10 {
            return false;
        }
        gain += (before - frame.area_3d).abs() - (after - frame.area_3d).abs();
        let ([major, minor], energy) = triangle_svd_and_sd(candidate, face, frame);
        if major > 2.5 * minor && major / minor > stretch_limit(&chart.uvs, face, frame) {
            return false;
        }
        stretch += frame.area_3d * energy;
    }
    gain > 0.0 && stretch <= chart.sym_dirichlet_mean * chart.area_3d * 1.01
}

/// Relax interior vertices to equalize texel density while keeping chart boundaries fixed.
pub(crate) fn balance_area(chart: &mut ParameterizedChart) {
    let disk = &chart.disk;
    if chart.has_defects
        || disk.boundary_loop.len() == chart.uvs.len()
        || chart.sym_dirichlet_mean < 2.0001
    {
        return;
    }
    let frames = build_tri_frames(&disk.local_positions, &disk.local_faces);
    let mut fans: Vec<Vec<Wedge<'_>>> = (0..chart.uvs.len()).map(|_| Vec::new()).collect();
    let mut fixed = vec![false; chart.uvs.len()];
    for &v in &disk.boundary_loop {
        fixed[v] = true;
    }
    for (face, frame) in disk.local_faces.iter().zip(&frames) {
        if frame.area_3d <= 1e-12 {
            return;
        }
        let max_ratio = stretch_limit(&chart.uvs, face, frame);
        for corner in 0..3 {
            let vertex = face[corner];
            if fixed[vertex] {
                continue;
            }
            let left = face[(corner + 1) % 3];
            let right = face[(corner + 2) % 3];
            let edge = sub3(disk.local_positions[left], disk.local_positions[right]);
            let tip = sub3(disk.local_positions[vertex], disk.local_positions[right]);
            let left_weight = 0.25 * dot3(edge, tip) / frame.area_3d;
            let right_weight = 0.25 * norm_sq3(edge) / frame.area_3d - left_weight;
            fans[vertex].push(Wedge {
                face,
                frame,
                max_ratio,
                left,
                right,
                left_weight,
                right_weight,
            });
        }
    }

    let mut candidate = chart.uvs.clone();
    for _ in 0..12 {
        for (v, fan) in fans.iter().enumerate() {
            if !fan.is_empty() {
                relax_vertex(&mut candidate, v, fan);
            }
        }
    }
    for attempt in 0..3 {
        if attempt > 0 {
            for (uv, old) in candidate.iter_mut().zip(&chart.uvs) {
                uv[0] = (uv[0] + old[0]) * 0.5;
                uv[1] = (uv[1] + old[1]) * 0.5;
            }
        }
        if improves_chart(chart, &candidate, &frames) {
            chart.uvs = candidate;
            break;
        }
    }
}
