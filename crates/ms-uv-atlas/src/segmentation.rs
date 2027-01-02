use crate::mesh_data::{add3, dot3, norm_sq3, scale3, IndexHashMap, IndexHashSet, PreparedUvMesh};
use std::cmp::Ordering;
use std::collections::{BinaryHeap, VecDeque};

#[derive(Debug, Clone)]
pub(crate) struct ChartDisk {
    pub global_faces: Vec<usize>,
    pub local_positions: Vec<[f64; 3]>,
    pub local_faces: Vec<[usize; 3]>,
    pub boundary_loop: Vec<usize>,
}

#[derive(Clone, Copy)]
struct HeapItem {
    cost: f64,
    vertex: usize,
}

impl PartialEq for HeapItem {
    fn eq(&self, other: &Self) -> bool {
        self.cost == other.cost && self.vertex == other.vertex
    }
}
impl Eq for HeapItem {}
impl Ord for HeapItem {
    fn cmp(&self, other: &Self) -> Ordering {
        other
            .cost
            .partial_cmp(&self.cost)
            .unwrap_or(Ordering::Equal)
            .then_with(|| self.vertex.cmp(&other.vertex))
    }
}
impl PartialOrd for HeapItem {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

struct DisjointSet {
    parent: Vec<usize>,
}

impl DisjointSet {
    fn new(size: usize) -> Self {
        Self {
            parent: (0..size).collect(),
        }
    }

    fn find(&mut self, mut node: usize) -> usize {
        while self.parent[node] != node {
            self.parent[node] = self.parent[self.parent[node]];
            node = self.parent[node];
        }
        node
    }

    fn union(&mut self, a: usize, b: usize) -> bool {
        let ra = self.find(a);
        let rb = self.find(b);
        if ra == rb {
            return false;
        }
        self.parent[rb] = ra;
        true
    }
}

fn compute_bilateral_normals(mesh: &PreparedUvMesh) -> (Vec<[f64; 3]>, Vec<bool>) {
    let face_count = mesh.faces.len();
    let mut is_interior = vec![false; face_count];

    for fi in 0..face_count {
        if mesh.face_areas[fi] <= 1e-12 {
            continue;
        }
        let mut clean = true;
        for corner in 0..3 {
            let eid = mesh.face_edge_indices[fi][corner];
            let edge = &mesh.edges[eid];
            if mesh.face_neighbors[fi][corner].is_none()
                || edge.is_boundary
                || edge.is_non_manifold
                || edge.is_forced_seam
            {
                clean = false;
                break;
            }
        }
        is_interior[fi] = clean;
    }

    let mut normals = mesh.face_normals.clone();
    let sigma_rad = 32.0_f64.to_radians();
    let max_blend_cos = 62.0_f64.to_radians().cos();

    for _pass in 0..2 {
        let mut next = normals.clone();
        for fi in 0..face_count {
            if !is_interior[fi] {
                continue;
            }
            let center_n = normals[fi];
            let mut accum = scale3(center_n, mesh.face_areas[fi]);
            for corner in 0..3 {
                if let Some(nbr) = mesh.face_neighbors[fi][corner] {
                    if !is_interior[nbr] {
                        continue;
                    }
                    let nbr_n = normals[nbr];
                    let cosine = dot3(center_n, nbr_n).clamp(-1.0, 1.0);
                    if cosine >= max_blend_cos {
                        let ratio = cosine.acos() / sigma_rad;
                        let weight = mesh.face_areas[nbr] * (-0.5 * ratio * ratio).exp();
                        accum = add3(accum, scale3(nbr_n, weight));
                    }
                }
            }
            let len_sq = norm_sq3(accum);
            if len_sq > 1e-16 {
                next[fi] = scale3(accum, 1.0 / len_sq.sqrt());
            }
        }
        normals = next;
    }

    (normals, is_interior)
}

#[inline]
fn effective_crease_deg(
    mesh: &PreparedUvMesh,
    smoothed_normals: &[[f64; 3]],
    is_interior: &[bool],
    face_a: usize,
    face_b: usize,
    edge_id: usize,
) -> f64 {
    if is_interior[face_a] && is_interior[face_b] {
        dot3(smoothed_normals[face_a], smoothed_normals[face_b])
            .clamp(-1.0, 1.0)
            .acos()
            .to_degrees()
    } else {
        mesh.edges[edge_id].signed_dihedral_deg.abs()
    }
}

/// Cluster faces along strong creases and forced seams, then cut every cluster into disk charts.
pub(crate) fn build_disk_charts(mesh: &PreparedUvMesh, cut_costs: &[f64]) -> Vec<ChartDisk> {
    let face_count = mesh.faces.len();
    let (smoothed_normals, is_interior) = compute_bilateral_normals(mesh);
    let mut visited = vec![false; face_count];
    let mut raw_groups: Vec<Vec<usize>> = Vec::new();

    for seed in 0..face_count {
        if visited[seed] {
            continue;
        }
        let mut comp = Vec::new();
        let mut queue = VecDeque::new();
        visited[seed] = true;
        queue.push_back(seed);
        let mut sharp_count = 0usize;
        let mut interior_count = 0usize;

        while let Some(fi) = queue.pop_front() {
            comp.push(fi);
            for corner in 0..3 {
                let eid = mesh.face_edge_indices[fi][corner];
                if let Some(nbr) = mesh.face_neighbors[fi][corner] {
                    interior_count += 1;
                    let edge = &mesh.edges[eid];
                    if !edge.is_locked_interior
                        && (edge.is_forced_seam
                            || effective_crease_deg(
                                mesh,
                                &smoothed_normals,
                                &is_interior,
                                fi,
                                nbr,
                                eid,
                            ) >= 42.0)
                    {
                        sharp_count += 1;
                        continue;
                    }
                    if !visited[nbr] {
                        visited[nbr] = true;
                        queue.push_back(nbr);
                    }
                }
            }
        }

        let is_hard_surface =
            interior_count > 0 && (sharp_count as f64 / interior_count as f64) >= 0.06;
        if is_hard_surface && comp.len() > 24 {
            let subs = split_by_normal_cone(
                mesh,
                &comp,
                92.0_f64.to_radians().cos(),
                &smoothed_normals,
                &is_interior,
            );
            raw_groups.extend(subs);
        } else {
            raw_groups.push(comp);
        }
    }

    let mut charts = Vec::new();
    for group in raw_groups {
        charts.extend(cut_group_to_disks(mesh, &group, cut_costs, 0));
    }
    charts
}

fn split_by_normal_cone(
    mesh: &PreparedUvMesh,
    group: &[usize],
    min_cos: f64,
    smoothed_normals: &[[f64; 3]],
    is_interior: &[bool],
) -> Vec<Vec<usize>> {
    let group_set: IndexHashSet<usize> = group.iter().copied().collect();
    let mut visited: IndexHashSet<usize> =
        IndexHashSet::with_capacity_and_hasher(group.len(), Default::default());
    let mut ordered = group.to_vec();
    ordered.sort_by(|&a, &b| {
        mesh.face_areas[b]
            .partial_cmp(&mesh.face_areas[a])
            .unwrap_or(Ordering::Equal)
    });

    let mut result = Vec::new();
    for seed in ordered {
        if visited.contains(&seed) {
            continue;
        }
        let seed_normal = smoothed_normals[seed];
        let mut sub = Vec::new();
        let mut queue = VecDeque::new();
        visited.insert(seed);
        queue.push_back(seed);
        while let Some(fi) = queue.pop_front() {
            sub.push(fi);
            for corner in 0..3 {
                let eid = mesh.face_edge_indices[fi][corner];
                if let Some(nbr) = mesh.face_neighbors[fi][corner] {
                    let locked = mesh.edges[eid].is_locked_interior;
                    if !locked
                        && (mesh.edges[eid].is_forced_seam
                            || effective_crease_deg(
                                mesh,
                                smoothed_normals,
                                is_interior,
                                fi,
                                nbr,
                                eid,
                            ) >= 42.0)
                    {
                        continue;
                    }
                    if group_set.contains(&nbr)
                        && !visited.contains(&nbr)
                        && (locked || dot3(smoothed_normals[nbr], seed_normal) >= min_cos)
                    {
                        visited.insert(nbr);
                        queue.push_back(nbr);
                    }
                }
            }
        }
        result.push(sub);
    }
    result
}

pub(crate) fn cut_group_to_disks(
    mesh: &PreparedUvMesh,
    group_faces: &[usize],
    cut_costs: &[f64],
    depth: usize,
) -> Vec<ChartDisk> {
    if group_faces.is_empty() {
        return Vec::new();
    }
    let group_set: IndexHashSet<usize> = group_faces.iter().copied().collect();
    let mut seen: IndexHashSet<usize> =
        IndexHashSet::with_capacity_and_hasher(group_faces.len(), Default::default());
    let mut components = Vec::new();

    for &seed in group_faces {
        if seen.contains(&seed) {
            continue;
        }
        let mut comp = Vec::new();
        let mut queue = VecDeque::new();
        seen.insert(seed);
        queue.push_back(seed);
        while let Some(fi) = queue.pop_front() {
            comp.push(fi);
            for nbr in mesh.face_neighbors[fi].into_iter().flatten() {
                if group_set.contains(&nbr) && !seen.contains(&nbr) {
                    seen.insert(nbr);
                    queue.push_back(nbr);
                }
            }
        }
        components.push(comp);
    }

    let mut out = Vec::new();
    for comp in components {
        if let Some(disks) = make_single_disk_or_split(mesh, &comp, cut_costs, depth) {
            out.extend(disks);
        }
    }
    out
}

fn make_single_disk_or_split(
    mesh: &PreparedUvMesh,
    comp_faces: &[usize],
    cut_costs: &[f64],
    depth: usize,
) -> Option<Vec<ChartDisk>> {
    if comp_faces.is_empty() {
        return None;
    }
    if comp_faces.len() == 1 {
        let fi = comp_faces[0];
        let tri = mesh.faces[fi];
        return Some(vec![ChartDisk {
            global_faces: vec![fi],
            local_positions: vec![
                mesh.positions[tri[0]],
                mesh.positions[tri[1]],
                mesh.positions[tri[2]],
            ],
            local_faces: vec![[0, 1, 2]],
            boundary_loop: vec![0, 1, 2],
        }]);
    }

    let mut face_to_local: IndexHashMap<usize, usize> =
        IndexHashMap::with_capacity_and_hasher(comp_faces.len(), Default::default());
    for (li, &gf) in comp_faces.iter().enumerate() {
        face_to_local.insert(gf, li);
    }

    let mut interior_edges: Vec<(usize, usize, usize, f64)> = Vec::new();
    let mut interior_edge_set: IndexHashSet<usize> = IndexHashSet::default();
    let mut forced_cut_edges: Vec<usize> = Vec::new();
    let mut pinned_verts: IndexHashSet<usize> = IndexHashSet::default();

    for (local_f, &global_f) in comp_faces.iter().enumerate() {
        for corner in 0..3 {
            let eid = mesh.face_edge_indices[global_f][corner];
            let edge = &mesh.edges[eid];
            if let Some(nbr) = mesh.face_neighbors[global_f][corner] {
                if let Some(&n_local) = face_to_local.get(&nbr) {
                    if local_f < n_local {
                        if edge.is_forced_seam {
                            forced_cut_edges.push(eid);
                            pinned_verts.insert(edge.vertex_a);
                            pinned_verts.insert(edge.vertex_b);
                        } else {
                            interior_edges.push((eid, local_f, n_local, cut_costs[eid]));
                            interior_edge_set.insert(eid);
                        }
                    }
                    continue;
                }
            }
            pinned_verts.insert(edge.vertex_a);
            pinned_verts.insert(edge.vertex_b);
        }
    }

    // Dual maximum spanning tree keeps expensive edges intact and cuts cheap ones.
    interior_edges.sort_by(|a, b| b.3.partial_cmp(&a.3).unwrap_or(Ordering::Equal));
    let mut dsu = DisjointSet::new(comp_faces.len());
    let mut cut_edge_ids: IndexHashSet<usize> = IndexHashSet::default();
    for &(eid, fa, fb, _) in &interior_edges {
        if !dsu.union(fa, fb) {
            cut_edge_ids.insert(eid);
        }
    }
    for eid in forced_cut_edges {
        cut_edge_ids.insert(eid);
    }

    // For completely closed components, open a short low-cost slit and pin its endpoints.
    if pinned_verts.is_empty() && !interior_edges.is_empty() {
        let mut adj: IndexHashMap<usize, Vec<(usize, usize)>> = IndexHashMap::default();
        for &(eid, _, _, _) in &interior_edges {
            let e = &mesh.edges[eid];
            adj.entry(e.vertex_a).or_default().push((e.vertex_b, eid));
            adj.entry(e.vertex_b).or_default().push((e.vertex_a, eid));
        }
        let seed_edge = interior_edges.last().unwrap().0;
        let mut slit = vec![seed_edge];
        let mut end_a = mesh.edges[seed_edge].vertex_a;
        let mut end_b = mesh.edges[seed_edge].vertex_b;
        let mut used: IndexHashSet<usize> = [end_a, end_b].into_iter().collect();
        let target_len = (comp_faces.len() as f64).sqrt().round().clamp(4.0, 22.0) as usize;

        for step in 1..target_len {
            let tip = if step % 2 == 1 { end_a } else { end_b };
            let mut best: Option<(usize, usize, f64)> = None;
            if let Some(nbrs) = adj.get(&tip) {
                for &(nv, eid) in nbrs {
                    if !used.contains(&nv) {
                        let cost = cut_costs[eid] / mesh.edges[eid].length.max(1e-6);
                        if best.is_none_or(|b| cost < b.2) {
                            best = Some((nv, eid, cost));
                        }
                    }
                }
            }
            if let Some((nv, eid, _)) = best {
                used.insert(nv);
                slit.push(eid);
                cut_edge_ids.insert(eid);
                if step % 2 == 1 {
                    end_a = nv;
                } else {
                    end_b = nv;
                }
            } else {
                break;
            }
        }
        pinned_verts.insert(end_a);
        pinned_verts.insert(end_b);
        for eid in slit {
            cut_edge_ids.insert(eid);
        }
    }

    // Prune non-pinned leaf edges from the cut graph.
    loop {
        let mut degree: IndexHashMap<usize, Vec<usize>> = IndexHashMap::default();
        for &eid in &cut_edge_ids {
            let e = &mesh.edges[eid];
            degree.entry(e.vertex_a).or_default().push(eid);
            degree.entry(e.vertex_b).or_default().push(eid);
        }
        let mut remove = Vec::new();
        for (vert, eids) in &degree {
            if !pinned_verts.contains(vert) && eids.len() == 1 {
                remove.push(eids[0]);
            }
        }
        if remove.is_empty() {
            break;
        }
        for eid in remove {
            cut_edge_ids.remove(&eid);
        }
    }

    for _iter in 0..24 {
        match materialize_cut_chart(mesh, comp_faces, &face_to_local, &cut_edge_ids, cut_costs) {
            MaterializedChart::Disk(disk) => return Some(vec![disk]),
            MaterializedChart::Disconnected => {
                return Some(split_by_cuts_and_recurse(
                    mesh,
                    comp_faces,
                    &face_to_local,
                    &cut_edge_ids,
                    cut_costs,
                    depth + 1,
                ));
            }
            MaterializedChart::NeedsExtraCuts(extra) => {
                let mut added = false;
                for eid in extra {
                    if interior_edge_set.contains(&eid) && cut_edge_ids.insert(eid) {
                        added = true;
                    }
                }
                if !added {
                    break;
                }
            }
        }
    }

    if depth < 8 && comp_faces.len() >= 2 {
        let (half_a, half_b) = split_faces_bfs(mesh, comp_faces, &face_to_local);
        let mut combined = Vec::new();
        if let Some(left) = make_single_disk_or_split(mesh, &half_a, cut_costs, depth + 1) {
            combined.extend(left);
        }
        if let Some(right) = make_single_disk_or_split(mesh, &half_b, cut_costs, depth + 1) {
            combined.extend(right);
        }
        return Some(combined);
    }

    None
}

enum MaterializedChart {
    Disk(ChartDisk),
    Disconnected,
    NeedsExtraCuts(Vec<usize>),
}

/// Attempt to union faces without adding new interior cuts; returns `Some` only if the result
/// is a valid topological disk respecting forced seams.
pub(crate) fn uncut_disk(
    mesh: &PreparedUvMesh,
    faces: &[usize],
    costs: &[f64],
) -> Option<ChartDisk> {
    let mut lookup = IndexHashMap::default();
    for (local, &face) in faces.iter().enumerate() {
        lookup.insert(face, local);
        for corner in 0..3 {
            let edge = &mesh.edges[mesh.face_edge_indices[face][corner]];
            if edge.is_forced_seam
                && mesh.face_neighbors[face][corner].is_some_and(|n| lookup.contains_key(&n))
            {
                return None;
            }
        }
    }
    match materialize_cut_chart(mesh, faces, &lookup, &IndexHashSet::default(), costs) {
        MaterializedChart::Disk(disk) => Some(disk),
        _ => None,
    }
}

fn materialize_cut_chart(
    mesh: &PreparedUvMesh,
    comp_faces: &[usize],
    face_to_local: &IndexHashMap<usize, usize>,
    cut_edge_ids: &IndexHashSet<usize>,
    cut_costs: &[f64],
) -> MaterializedChart {
    let face_count = comp_faces.len();

    let mut visited = vec![false; face_count];
    let mut queue = VecDeque::new();
    visited[0] = true;
    queue.push_back(0usize);
    let mut reached = 0usize;
    while let Some(local_f) = queue.pop_front() {
        reached += 1;
        let global_f = comp_faces[local_f];
        for corner in 0..3 {
            let eid = mesh.face_edge_indices[global_f][corner];
            if cut_edge_ids.contains(&eid) {
                continue;
            }
            if let Some(nbr) = mesh.face_neighbors[global_f][corner] {
                if let Some(&n_local) = face_to_local.get(&nbr) {
                    if !visited[n_local] {
                        visited[n_local] = true;
                        queue.push_back(n_local);
                    }
                }
            }
        }
    }
    if reached != face_count {
        return MaterializedChart::Disconnected;
    }

    let mut corner_dsu = DisjointSet::new(face_count * 3);
    for (local_f, &global_f) in comp_faces.iter().enumerate() {
        for corner in 0..3 {
            let eid = mesh.face_edge_indices[global_f][corner];
            if cut_edge_ids.contains(&eid) {
                continue;
            }
            let Some(nbr) = mesh.face_neighbors[global_f][corner] else {
                continue;
            };
            let Some(&n_local) = face_to_local.get(&nbr) else {
                continue;
            };
            if local_f >= n_local {
                continue;
            }
            let va = mesh.faces[global_f][corner];
            let vb = mesh.faces[global_f][(corner + 1) % 3];
            for nc in 0..3 {
                let na = mesh.faces[nbr][nc];
                let nb = mesh.faces[nbr][(nc + 1) % 3];
                if na == va && nb == vb {
                    corner_dsu.union(local_f * 3 + corner, n_local * 3 + nc);
                    corner_dsu.union(local_f * 3 + (corner + 1) % 3, n_local * 3 + (nc + 1) % 3);
                    break;
                } else if na == vb && nb == va {
                    corner_dsu.union(local_f * 3 + corner, n_local * 3 + (nc + 1) % 3);
                    corner_dsu.union(local_f * 3 + (corner + 1) % 3, n_local * 3 + nc);
                    break;
                }
            }
        }
    }

    let mut root_to_local: IndexHashMap<usize, usize> = IndexHashMap::default();
    let mut local_positions = Vec::new();
    let mut local_faces = Vec::with_capacity(face_count);

    for (local_f, &global_f) in comp_faces.iter().enumerate() {
        let mut tri = [0usize; 3];
        for corner in 0..3 {
            let root = corner_dsu.find(local_f * 3 + corner);
            let local_v = if let Some(&existing) = root_to_local.get(&root) {
                existing
            } else {
                let next_v = local_positions.len();
                let gv = mesh.faces[global_f][corner];
                local_positions.push(mesh.positions[gv]);
                root_to_local.insert(root, next_v);
                next_v
            };
            tri[corner] = local_v;
        }
        local_faces.push(tri);
    }

    let mut edge_counts: IndexHashMap<(usize, usize), usize> = IndexHashMap::default();
    let mut edge_global_id: IndexHashMap<(usize, usize), usize> = IndexHashMap::default();
    let mut local_costs: IndexHashMap<(usize, usize), f64> = IndexHashMap::default();

    for (local_f, tri) in local_faces.iter().enumerate() {
        let global_f = comp_faces[local_f];
        for corner in 0..3 {
            let va = tri[corner];
            let vb = tri[(corner + 1) % 3];
            let key = if va <= vb { (va, vb) } else { (vb, va) };
            *edge_counts.entry(key).or_default() += 1;
            let gid = mesh.face_edge_indices[global_f][corner];
            edge_global_id.insert(key, gid);
            local_costs.insert(key, cut_costs[gid]);
        }
    }

    let vert_count = local_positions.len();
    let edge_count = edge_counts.len();
    let euler = vert_count as isize - edge_count as isize + face_count as isize;

    let mut boundary_next: IndexHashMap<usize, Vec<usize>> = IndexHashMap::default();
    let mut boundary_edge_count = 0usize;
    for tri in &local_faces {
        for corner in 0..3 {
            let va = tri[corner];
            let vb = tri[(corner + 1) % 3];
            let key = if va <= vb { (va, vb) } else { (vb, va) };
            if edge_counts.get(&key).copied().unwrap_or(0) == 1 {
                boundary_next.entry(va).or_default().push(vb);
                boundary_edge_count += 1;
            }
        }
    }

    if boundary_edge_count == 0 {
        if let Some((_, &gid)) = edge_global_id.iter().min_by(|(ka, _), (kb, _)| {
            let ca = local_costs.get(ka).copied().unwrap_or(1.0);
            let cb = local_costs.get(kb).copied().unwrap_or(1.0);
            ca.partial_cmp(&cb).unwrap_or(Ordering::Equal)
        }) {
            return MaterializedChart::NeedsExtraCuts(vec![gid]);
        }
    }

    // Split boundary pinch vertices.
    for (&vert, outs) in &boundary_next {
        if outs.len() > 1 {
            let mut best_unlocked: Option<(usize, f64)> = None;
            let mut best_fallback: Option<(usize, f64)> = None;
            for (&(va, vb), &gid) in &edge_global_id {
                if (va == vert || vb == vert)
                    && edge_counts.get(&(va, vb)).copied().unwrap_or(0) == 2
                {
                    let cost = cut_costs[gid];
                    if !mesh.edges[gid].is_locked_interior {
                        if best_unlocked.is_none_or(|b| cost < b.1) {
                            best_unlocked = Some((gid, cost));
                        }
                    } else if best_fallback.is_none_or(|b| cost < b.1) {
                        best_fallback = Some((gid, cost));
                    }
                }
            }
            if let Some((eid, _)) = best_unlocked.or(best_fallback) {
                return MaterializedChart::NeedsExtraCuts(vec![eid]);
            }
        }
    }

    let mut visited_bnd: IndexHashSet<usize> = IndexHashSet::default();
    let mut loops: Vec<Vec<usize>> = Vec::new();
    let mut starts: Vec<usize> = boundary_next.keys().copied().collect();
    starts.sort_unstable();

    for start in starts {
        if visited_bnd.contains(&start) {
            continue;
        }
        let mut loop_verts = Vec::new();
        let mut cur = start;
        while !visited_bnd.contains(&cur) {
            visited_bnd.insert(cur);
            loop_verts.push(cur);
            if let Some(nxts) = boundary_next.get(&cur) {
                cur = nxts[0];
            } else {
                break;
            }
        }
        if loop_verts.len() >= 3 {
            loops.push(loop_verts);
        }
    }

    if loops.len() == 1 && euler == 1 {
        return MaterializedChart::Disk(ChartDisk {
            global_faces: comp_faces.to_vec(),
            local_positions,
            local_faces,
            boundary_loop: loops.into_iter().next().unwrap(),
        });
    }

    // Connect multiple boundary loops via shortest cut-cost path on interior edges.
    if loops.len() > 1 {
        let loop0_set: IndexHashSet<usize> = loops[0].iter().copied().collect();
        let mut other_set: IndexHashSet<usize> = IndexHashSet::default();
        for other in &loops[1..] {
            other_set.extend(other.iter().copied());
        }

        let mut adj: Vec<Vec<(usize, usize, f64)>> = vec![Vec::new(); vert_count];
        for (&(va, vb), &gid) in &edge_global_id {
            if edge_counts.get(&(va, vb)).copied().unwrap_or(0) == 2 {
                let w = cut_costs[gid].max(1e-8);
                adj[va].push((vb, gid, w));
                adj[vb].push((va, gid, w));
            }
        }

        let mut dist = vec![f64::INFINITY; vert_count];
        let mut prev: Vec<Option<(usize, usize)>> = vec![None; vert_count];
        let mut heap = BinaryHeap::new();
        for &src in &loop0_set {
            dist[src] = 0.0;
            heap.push(HeapItem {
                cost: 0.0,
                vertex: src,
            });
        }

        let mut hit = None;
        while let Some(HeapItem { cost, vertex }) = heap.pop() {
            if cost > dist[vertex] {
                continue;
            }
            if other_set.contains(&vertex) {
                hit = Some(vertex);
                break;
            }
            for &(nxt, gid, w) in &adj[vertex] {
                let nc = cost + w;
                if nc < dist[nxt] {
                    dist[nxt] = nc;
                    prev[nxt] = Some((vertex, gid));
                    heap.push(HeapItem {
                        cost: nc,
                        vertex: nxt,
                    });
                }
            }
        }

        if let Some(mut cur) = hit {
            let mut path = Vec::new();
            while let Some((p, gid)) = prev[cur] {
                path.push(gid);
                cur = p;
            }
            if !path.is_empty() {
                return MaterializedChart::NeedsExtraCuts(path);
            }
        }
    }

    if let Some((_, &gid)) = edge_global_id
        .iter()
        .filter(|(key, &eid)| {
            edge_counts.get(key).copied().unwrap_or(0) == 2 && !mesh.edges[eid].is_locked_interior
        })
        .min_by(|(ka, _), (kb, _)| {
            let ca = local_costs.get(ka).copied().unwrap_or(1.0);
            let cb = local_costs.get(kb).copied().unwrap_or(1.0);
            ca.partial_cmp(&cb).unwrap_or(Ordering::Equal)
        })
        .or_else(|| {
            edge_global_id
                .iter()
                .filter(|(key, _)| edge_counts.get(key).copied().unwrap_or(0) == 2)
                .min_by(|(ka, _), (kb, _)| {
                    let ca = local_costs.get(ka).copied().unwrap_or(1.0);
                    let cb = local_costs.get(kb).copied().unwrap_or(1.0);
                    ca.partial_cmp(&cb).unwrap_or(Ordering::Equal)
                })
        })
    {
        return MaterializedChart::NeedsExtraCuts(vec![gid]);
    }

    MaterializedChart::Disconnected
}

fn split_by_cuts_and_recurse(
    mesh: &PreparedUvMesh,
    comp_faces: &[usize],
    face_to_local: &IndexHashMap<usize, usize>,
    cut_edge_ids: &IndexHashSet<usize>,
    cut_costs: &[f64],
    depth: usize,
) -> Vec<ChartDisk> {
    let face_count = comp_faces.len();
    let mut visited = vec![false; face_count];
    let mut sub_groups = Vec::new();
    for seed in 0..face_count {
        if visited[seed] {
            continue;
        }
        let mut sub = Vec::new();
        let mut queue = VecDeque::new();
        visited[seed] = true;
        queue.push_back(seed);
        while let Some(local_f) = queue.pop_front() {
            let global_f = comp_faces[local_f];
            sub.push(global_f);
            for corner in 0..3 {
                let eid = mesh.face_edge_indices[global_f][corner];
                if cut_edge_ids.contains(&eid) {
                    continue;
                }
                if let Some(nbr) = mesh.face_neighbors[global_f][corner] {
                    if let Some(&n_local) = face_to_local.get(&nbr) {
                        if !visited[n_local] {
                            visited[n_local] = true;
                            queue.push_back(n_local);
                        }
                    }
                }
            }
        }
        sub_groups.push(sub);
    }

    let mut out = Vec::new();
    for sub in sub_groups {
        out.extend(cut_group_to_disks(mesh, &sub, cut_costs, depth));
    }
    out
}

fn split_faces_bfs(
    mesh: &PreparedUvMesh,
    comp_faces: &[usize],
    face_to_local: &IndexHashMap<usize, usize>,
) -> (Vec<usize>, Vec<usize>) {
    let mut group_to_locals: IndexHashMap<u32, Vec<usize>> =
        IndexHashMap::with_capacity_and_hasher(comp_faces.len(), Default::default());
    for (local_f, &global_f) in comp_faces.iter().enumerate() {
        group_to_locals
            .entry(mesh.face_groups[global_f])
            .or_default()
            .push(local_f);
    }

    let target = comp_faces.len() / 2;
    let mut visited = vec![false; comp_faces.len()];
    let mut queue = VecDeque::new();
    let seed_group = mesh.face_groups[comp_faces[0]];
    if let Some(members) = group_to_locals.get(&seed_group) {
        for &m in members {
            visited[m] = true;
            queue.push_back(m);
        }
    }
    let mut half_a = Vec::with_capacity(target);

    while let Some(local_f) = queue.pop_front() {
        let global_f = comp_faces[local_f];
        half_a.push(global_f);
        if half_a.len() >= target && queue.is_empty() {
            break;
        }
        for corner in 0..3 {
            if let Some(nbr) = mesh.face_neighbors[global_f][corner] {
                if let Some(&n_local) = face_to_local.get(&nbr) {
                    if !visited[n_local] {
                        let ng = mesh.face_groups[nbr];
                        if let Some(members) = group_to_locals.get(&ng) {
                            for &m in members {
                                if !visited[m] {
                                    visited[m] = true;
                                    queue.push_back(m);
                                }
                            }
                        }
                    }
                }
            }
        }
        if half_a.len() >= target {
            let started: IndexHashSet<u32> =
                half_a.iter().map(|&fid| mesh.face_groups[fid]).collect();
            while let Some(extra_local) = queue.pop_front() {
                let extra_global = comp_faces[extra_local];
                if started.contains(&mesh.face_groups[extra_global]) {
                    half_a.push(extra_global);
                }
            }
            break;
        }
    }

    let half_a_set: IndexHashSet<usize> = half_a.iter().copied().collect();
    let half_b: Vec<usize> = comp_faces
        .iter()
        .copied()
        .filter(|fid| !half_a_set.contains(fid))
        .collect();
    (half_a, half_b)
}
