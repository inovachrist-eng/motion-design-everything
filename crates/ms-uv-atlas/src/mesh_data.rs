use serde::{Deserialize, Serialize};
use std::cmp::Ordering;
use std::hash::{BuildHasherDefault, Hasher};

const HASH_MIX: u64 = 0x517c_c1b7_2722_0a95;

#[derive(Default, Clone, Copy)]
pub(crate) struct IndexHasher {
    state: u64,
}

impl IndexHasher {
    #[inline]
    fn mix(&mut self, word: u64) {
        self.state = (self.state.rotate_left(5) ^ word).wrapping_mul(HASH_MIX);
    }
}

impl Hasher for IndexHasher {
    #[inline]
    fn finish(&self) -> u64 {
        self.state.rotate_left(26)
    }

    fn write(&mut self, bytes: &[u8]) {
        for &byte in bytes {
            self.mix(u64::from(byte));
        }
    }

    fn write_u32(&mut self, value: u32) {
        self.mix(u64::from(value));
    }

    fn write_u64(&mut self, value: u64) {
        self.mix(value);
    }

    fn write_usize(&mut self, value: usize) {
        self.mix(value as u64);
    }
}

pub(crate) type IndexBuildHasher = BuildHasherDefault<IndexHasher>;
pub(crate) type IndexHashMap<K, V> = std::collections::HashMap<K, V, IndexBuildHasher>;
pub(crate) type IndexHashSet<K> = std::collections::HashSet<K, IndexBuildHasher>;

/// Input triangle mesh for automatic UV atlas generation.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct UvMeshInput {
    pub positions: Vec<[f64; 3]>,
    pub indices: Vec<u32>,
    pub normals: Option<Vec<[f64; 3]>>,
    pub forced_seams: Vec<[u32; 2]>,
    pub face_groups: Vec<u32>,
}

impl UvMeshInput {
    /// Construct a mesh input from positions and triangle index triples.
    pub fn from_faces(positions: Vec<[f64; 3]>, faces: &[[u32; 3]]) -> Self {
        let mut indices = Vec::with_capacity(faces.len() * 3);
        for face in faces {
            indices.extend_from_slice(face);
        }
        Self {
            positions,
            indices,
            normals: None,
            forced_seams: Vec::new(),
            face_groups: Vec::new(),
        }
    }

    /// Number of triangles in the mesh.
    pub fn face_count(&self) -> usize {
        self.indices.len() / 3
    }

    /// Returns triangles as `[usize; 3]` index triples.
    pub(crate) fn faces(&self) -> Vec<[usize; 3]> {
        self.indices
            .as_chunks::<3>()
            .0
            .iter()
            .map(|c| [c[0] as usize, c[1] as usize, c[2] as usize])
            .collect()
    }
}

#[derive(Debug, Clone)]
pub(crate) struct InternalMesh {
    pub positions: Vec<[f64; 3]>,
    pub faces: Vec<[usize; 3]>,
    pub forced_seams: Vec<[usize; 2]>,
    pub face_groups: Vec<u32>,
}

#[derive(Debug, Clone)]
pub(crate) struct UndirectedEdge {
    pub vertex_a: usize,
    pub vertex_b: usize,
    pub length: f64,
    pub midpoint: [f64; 3],
    pub normal: [f64; 3],
    pub signed_dihedral_deg: f64,
    pub is_boundary: bool,
    pub is_non_manifold: bool,
    pub is_forced_seam: bool,
    pub is_locked_interior: bool,
}

#[derive(Debug, Clone)]
pub(crate) struct PreparedUvMesh {
    pub original_positions: Vec<[f64; 3]>,
    pub original_faces: Vec<[usize; 3]>,
    pub positions: Vec<[f64; 3]>,
    pub faces: Vec<[usize; 3]>,
    pub face_edge_indices: Vec<[usize; 3]>,
    pub face_neighbors: Vec<[Option<usize>; 3]>,
    pub face_normals: Vec<[f64; 3]>,
    pub face_areas: Vec<f64>,
    pub face_groups: Vec<u32>,
    pub edges: Vec<UndirectedEdge>,
}

#[inline]
pub(crate) fn sub3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

#[inline]
pub(crate) fn add3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

#[inline]
pub(crate) fn scale3(v: [f64; 3], factor: f64) -> [f64; 3] {
    [v[0] * factor, v[1] * factor, v[2] * factor]
}

#[inline]
pub(crate) fn dot3(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

#[inline]
pub(crate) fn cross3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

#[inline]
pub(crate) fn norm_sq3(v: [f64; 3]) -> f64 {
    dot3(v, v)
}

#[inline]
pub(crate) fn normalize3(v: [f64; 3]) -> ([f64; 3], f64) {
    let length = norm_sq3(v).sqrt();
    if length > 1e-12 {
        (scale3(v, 1.0 / length), length)
    } else {
        ([0.0, 1.0, 0.0], 0.0)
    }
}

/// Validate raw input mesh and return a clear error for invalid coordinates or indices.
pub(crate) fn validate_input(input: &UvMeshInput) -> Result<(), String> {
    if input.positions.is_empty() || input.indices.is_empty() {
        return Err("Input mesh has no vertices or triangle indices".to_string());
    }
    if !input.indices.len().is_multiple_of(3) {
        return Err(format!(
            "Triangle index buffer length {} is not a multiple of 3",
            input.indices.len()
        ));
    }
    let vertex_count = input.positions.len();
    for (vi, pos) in input.positions.iter().enumerate() {
        if !pos.iter().all(|c| c.is_finite()) {
            return Err(format!(
                "Vertex {vi} has a non-finite coordinate; pass finite positions"
            ));
        }
    }
    for (fi, tri) in input.indices.as_chunks::<3>().0.iter().enumerate() {
        if tri.iter().any(|&idx| (idx as usize) >= vertex_count) {
            return Err(format!(
                "Face {fi} references a vertex index outside 0..{vertex_count}"
            ));
        }
    }
    for (si, seam) in input.forced_seams.iter().enumerate() {
        if seam.iter().any(|&idx| (idx as usize) >= vertex_count) {
            return Err(format!(
                "Forced seam {si} references a vertex index outside 0..{vertex_count}"
            ));
        }
    }
    if let Some(normals) = &input.normals {
        if normals.len() != vertex_count {
            return Err(format!(
                "Optional normals length {} does not match positions length {}",
                normals.len(),
                vertex_count
            ));
        }
    }
    Ok(())
}

/// Merge coincident vertex positions so split normals/UV seams do not fragment charts.
/// Degenerate faces that would collapse keep private copies of their vertices.
pub(crate) fn weld_coincident_positions(input: &InternalMesh) -> InternalMesh {
    let mut by_pos: std::collections::HashMap<[u64; 3], usize> =
        std::collections::HashMap::with_capacity(input.positions.len());
    let mut welded_positions = Vec::with_capacity(input.positions.len());
    let mut remap = Vec::with_capacity(input.positions.len());

    for pos in &input.positions {
        let key = [
            (pos[0] + 0.0).to_bits(),
            (pos[1] + 0.0).to_bits(),
            (pos[2] + 0.0).to_bits(),
        ];
        let next_idx = welded_positions.len();
        let idx = *by_pos.entry(key).or_insert(next_idx);
        if idx == next_idx {
            welded_positions.push(*pos);
        }
        remap.push(idx);
    }
    if welded_positions.len() == input.positions.len() {
        return input.clone();
    }

    let mut welded_faces = Vec::with_capacity(input.faces.len());
    for face in &input.faces {
        let wf = [remap[face[0]], remap[face[1]], remap[face[2]]];
        if wf[0] == wf[1] || wf[1] == wf[2] || wf[0] == wf[2] {
            let base = welded_positions.len();
            for &vi in face {
                welded_positions.push(input.positions[vi]);
            }
            welded_faces.push([base, base + 1, base + 2]);
        } else {
            welded_faces.push(wf);
        }
    }

    let forced_seams = input
        .forced_seams
        .iter()
        .map(|s| [remap[s[0]], remap[s[1]]])
        .collect();

    InternalMesh {
        positions: welded_positions,
        faces: welded_faces,
        forced_seams,
        face_groups: input.face_groups.clone(),
    }
}

/// Center and scale the mesh into a unit sphere around the bounding-box center so absolute
/// ray offsets and tolerances behave consistently across scales.
pub(crate) fn normalize_to_unit_size(input: &InternalMesh) -> InternalMesh {
    let mut low = [f64::INFINITY; 3];
    let mut high = [f64::NEG_INFINITY; 3];
    for face in &input.faces {
        for &vi in face {
            let p = input.positions[vi];
            for axis in 0..3 {
                low[axis] = low[axis].min(p[axis]);
                high[axis] = high[axis].max(p[axis]);
            }
        }
    }
    let center = [
        0.5 * low[0] + 0.5 * high[0],
        0.5 * low[1] + 0.5 * high[1],
        0.5 * low[2] + 0.5 * high[2],
    ];
    let half_extent = (0..3)
        .map(|a| 0.5 * high[a] - 0.5 * low[a])
        .fold(0.0_f64, f64::max);
    if !(half_extent > 0.0 && half_extent.is_finite()) {
        return input.clone();
    }

    let to_box = |p: [f64; 3]| -> [f64; 3] {
        [
            (p[0] - center[0]) / half_extent,
            (p[1] - center[1]) / half_extent,
            (p[2] - center[2]) / half_extent,
        ]
    };
    let mut max_dist_sq = 0.0_f64;
    for face in &input.faces {
        for &vi in face {
            max_dist_sq = max_dist_sq.max(norm_sq3(to_box(input.positions[vi])));
        }
    }
    let max_dist = max_dist_sq.sqrt();
    if !(max_dist > 0.0 && max_dist.is_finite()) {
        return input.clone();
    }

    let mut normalized = input.clone();
    for pos in &mut normalized.positions {
        let b = to_box(*pos);
        *pos = [b[0] / max_dist, b[1] / max_dist, b[2] / max_dist];
    }
    normalized
}

impl PreparedUvMesh {
    pub(crate) fn from_internal(input: &InternalMesh) -> Self {
        let original_positions = input.positions.clone();
        let original_faces = input.faces.clone();
        let face_count = original_faces.len();

        let mut face_normals = Vec::with_capacity(face_count);
        let mut face_areas = Vec::with_capacity(face_count);
        for face in &original_faces {
            let p0 = original_positions[face[0]];
            let p1 = original_positions[face[1]];
            let p2 = original_positions[face[2]];
            let (normal, twice_area) = normalize3(cross3(sub3(p1, p0), sub3(p2, p0)));
            face_normals.push(normal);
            face_areas.push(0.5 * twice_area);
        }

        type EdgeIncidents = Vec<(usize, usize, bool)>;
        let mut raw_edge_incidents: IndexHashMap<(usize, usize), EdgeIncidents> =
            IndexHashMap::with_capacity_and_hasher(face_count * 2, Default::default());
        for (fi, face) in original_faces.iter().enumerate() {
            for corner in 0..3 {
                let va = face[corner];
                let vb = face[(corner + 1) % 3];
                let key = if va <= vb { (va, vb) } else { (vb, va) };
                let forward = va <= vb;
                raw_edge_incidents
                    .entry(key)
                    .or_default()
                    .push((fi, corner, forward));
            }
        }

        let mut paired_neighbors: Vec<[Option<usize>; 3]> = vec![[None; 3]; face_count];
        for incidents in raw_edge_incidents.values() {
            if incidents.len() == 2 {
                let (f0, c0, fwd0) = incidents[0];
                let (f1, c1, fwd1) = incidents[1];
                if f0 != f1 && fwd0 != fwd1 {
                    paired_neighbors[f0][c0] = Some(f1);
                    paired_neighbors[f1][c1] = Some(f0);
                }
            } else if incidents.len() > 2 {
                let first_dir = incidents[0].2;
                if incidents.iter().all(|inc| inc.2 == first_dir) {
                    continue;
                }
                let mut best_score = f64::NEG_INFINITY;
                let mut best_pair = None;
                for i in 0..incidents.len() {
                    for j in (i + 1)..incidents.len() {
                        let (f0, c0, fwd0) = incidents[i];
                        let (f1, c1, fwd1) = incidents[j];
                        if f0 == f1 || fwd0 == fwd1 {
                            continue;
                        }
                        let score = dot3(face_normals[f0], face_normals[f1])
                            + 0.1 * (face_areas[f0] * face_areas[f1]).sqrt();
                        if score > best_score {
                            best_score = score;
                            best_pair = Some(((f0, c0), (f1, c1)));
                        }
                    }
                }
                if let Some(((f0, c0), (f1, c1))) = best_pair {
                    paired_neighbors[f0][c0] = Some(f1);
                    paired_neighbors[f1][c1] = Some(f0);
                }
            }
        }

        // Split pinch vertices so every vertex owns a single manifold fan.
        let mut vertex_faces: Vec<Vec<usize>> = vec![Vec::new(); original_positions.len()];
        for (fi, face) in original_faces.iter().enumerate() {
            for &v in face {
                vertex_faces[v].push(fi);
            }
        }

        let mut manifold_faces = original_faces.clone();
        let mut manifold_positions = Vec::new();
        let mut manifold_to_original = Vec::new();

        for (orig_v, incident_faces) in vertex_faces.iter().enumerate() {
            if incident_faces.is_empty() {
                continue;
            }
            let incident_set: IndexHashSet<usize> = incident_faces.iter().copied().collect();
            let mut visited: IndexHashSet<usize> =
                IndexHashSet::with_capacity_and_hasher(incident_faces.len(), Default::default());
            for &seed_face in incident_faces {
                if visited.contains(&seed_face) {
                    continue;
                }
                let new_v = manifold_positions.len();
                manifold_positions.push(original_positions[orig_v]);
                manifold_to_original.push(orig_v);

                let mut stack = vec![seed_face];
                visited.insert(seed_face);
                while let Some(cur_face) = stack.pop() {
                    for corner in 0..3 {
                        if original_faces[cur_face][corner] == orig_v {
                            manifold_faces[cur_face][corner] = new_v;
                        }
                        if let Some(nbr) = paired_neighbors[cur_face][corner] {
                            if original_faces[nbr].contains(&orig_v)
                                && incident_set.contains(&nbr)
                                && !visited.contains(&nbr)
                            {
                                visited.insert(nbr);
                                stack.push(nbr);
                            }
                        }
                    }
                }
            }
        }

        let mut edge_map: IndexHashMap<(usize, usize), usize> =
            IndexHashMap::with_capacity_and_hasher(face_count * 2, Default::default());
        let mut edge_incidents: Vec<Vec<(usize, usize)>> = Vec::new();
        let mut face_edge_indices = vec![[0usize; 3]; face_count];

        for (fi, face) in manifold_faces.iter().enumerate() {
            for corner in 0..3 {
                let va = face[corner];
                let vb = face[(corner + 1) % 3];
                let key = if va <= vb { (va, vb) } else { (vb, va) };
                let eid = if let Some(&existing) = edge_map.get(&key) {
                    existing
                } else {
                    let next = edge_incidents.len();
                    edge_map.insert(key, next);
                    edge_incidents.push(Vec::new());
                    next
                };
                edge_incidents[eid].push((fi, corner));
                face_edge_indices[fi][corner] = eid;
            }
        }

        let face_groups: Vec<u32> = if input.face_groups.len() == face_count {
            input.face_groups.clone()
        } else {
            (0..face_count as u32).collect()
        };

        let mut forced_seam_set: IndexHashSet<(usize, usize)> =
            IndexHashSet::with_capacity_and_hasher(input.forced_seams.len(), Default::default());
        for &[va, vb] in &input.forced_seams {
            if va != vb {
                let key = if va <= vb { (va, vb) } else { (vb, va) };
                forced_seam_set.insert(key);
            }
        }

        let mut ordered_keys = vec![(0usize, 0usize); edge_incidents.len()];
        for (key, &eid) in &edge_map {
            ordered_keys[eid] = *key;
        }

        let mut face_neighbors = vec![[None; 3]; face_count];
        let mut edges = Vec::with_capacity(edge_incidents.len());

        for (eid, &(va, vb)) in ordered_keys.iter().enumerate() {
            let pa = manifold_positions[va];
            let pb = manifold_positions[vb];
            let midpoint = scale3(add3(pa, pb), 0.5);
            let length = norm_sq3(sub3(pb, pa)).sqrt();
            let incidents = &edge_incidents[eid];
            let orig_key = {
                let oa = manifold_to_original[va];
                let ob = manifold_to_original[vb];
                if oa <= ob {
                    (oa, ob)
                } else {
                    (ob, oa)
                }
            };
            let is_forced_seam = forced_seam_set.contains(&orig_key);

            if incidents.len() == 2 {
                let (f0, c0) = incidents[0];
                let (f1, c1) = incidents[1];
                let f0_a = manifold_faces[f0][c0];
                let f0_b = manifold_faces[f0][(c0 + 1) % 3];
                let f1_a = manifold_faces[f1][c1];
                let f1_b = manifold_faces[f1][(c1 + 1) % 3];
                if f0_a == f1_b && f0_b == f1_a {
                    let n0 = face_normals[f0];
                    let n1 = face_normals[f1];
                    let (normal, _) = normalize3(add3(n0, n1));
                    let (edge_dir, _) =
                        normalize3(sub3(manifold_positions[f0_b], manifold_positions[f0_a]));
                    let sin_val = dot3(cross3(n0, n1), edge_dir);
                    let cos_val = dot3(n0, n1).clamp(-1.0, 1.0);
                    let signed_dihedral_deg = sin_val.atan2(cos_val).to_degrees();
                    let is_locked_interior = !is_forced_seam && face_groups[f0] == face_groups[f1];

                    face_neighbors[f0][c0] = Some(f1);
                    face_neighbors[f1][c1] = Some(f0);

                    edges.push(UndirectedEdge {
                        vertex_a: va,
                        vertex_b: vb,
                        length,
                        midpoint,
                        normal,
                        signed_dihedral_deg,
                        is_boundary: false,
                        is_non_manifold: false,
                        is_forced_seam,
                        is_locked_interior,
                    });
                    continue;
                }
            }

            let (f0, _) = incidents[0];
            let orig_count = raw_edge_incidents.get(&orig_key).map_or(1, Vec::len);
            edges.push(UndirectedEdge {
                vertex_a: va,
                vertex_b: vb,
                length,
                midpoint,
                normal: face_normals[f0],
                signed_dihedral_deg: 0.0,
                is_boundary: true,
                is_non_manifold: orig_count > 2,
                is_forced_seam,
                is_locked_interior: false,
            });
        }

        Self {
            original_positions,
            original_faces,
            positions: manifold_positions,
            faces: manifold_faces,
            face_edge_indices,
            face_neighbors,
            face_normals,
            face_areas,
            face_groups,
            edges,
        }
    }
}

#[derive(Debug, Clone, Copy)]
struct BvhNode {
    bounds_min: [f32; 3],
    bounds_max: [f32; 3],
    left: u32,
    right: u32,
    start: u32,
    count: u32,
}

#[derive(Debug, Clone, Copy)]
struct BvhTriangle {
    vertex_a: [f32; 3],
    edge_ab: [f32; 3],
    edge_ac: [f32; 3],
}

#[derive(Debug, Clone)]
pub(crate) struct TriangleBvh {
    nodes: Vec<BvhNode>,
    triangles: Vec<BvhTriangle>,
}

impl TriangleBvh {
    pub(crate) fn build(positions: &[[f64; 3]], faces: &[[usize; 3]]) -> Self {
        let mut raw_triangles = Vec::with_capacity(faces.len());
        let mut centroids = Vec::with_capacity(faces.len());
        let mut bounds = Vec::with_capacity(faces.len());
        let mut tri_order: Vec<usize> = (0..faces.len()).collect();

        for face in faces {
            let pa = to_f32(positions[face[0]]);
            let pb = to_f32(positions[face[1]]);
            let pc = to_f32(positions[face[2]]);
            let box_min = [
                pa[0].min(pb[0]).min(pc[0]),
                pa[1].min(pb[1]).min(pc[1]),
                pa[2].min(pb[2]).min(pc[2]),
            ];
            let box_max = [
                pa[0].max(pb[0]).max(pc[0]),
                pa[1].max(pb[1]).max(pc[1]),
                pa[2].max(pb[2]).max(pc[2]),
            ];
            let centroid = [
                (pa[0] + pb[0] + pc[0]) / 3.0,
                (pa[1] + pb[1] + pc[1]) / 3.0,
                (pa[2] + pb[2] + pc[2]) / 3.0,
            ];
            raw_triangles.push(BvhTriangle {
                vertex_a: pa,
                edge_ab: sub3_f32(pb, pa),
                edge_ac: sub3_f32(pc, pa),
            });
            centroids.push(centroid);
            bounds.push((box_min, box_max));
        }

        let mut nodes = Vec::with_capacity(faces.len().max(1) * 2);
        if !faces.is_empty() {
            Self::build_node(
                &mut nodes,
                &mut tri_order,
                &centroids,
                &bounds,
                0,
                faces.len(),
            );
        }

        let triangles = tri_order.into_iter().map(|i| raw_triangles[i]).collect();
        Self { nodes, triangles }
    }

    fn build_node(
        nodes: &mut Vec<BvhNode>,
        tri_order: &mut [usize],
        centroids: &[[f32; 3]],
        bounds: &[([f32; 3], [f32; 3])],
        start: usize,
        end: usize,
    ) -> usize {
        let mut bounds_min = [f32::INFINITY; 3];
        let mut bounds_max = [f32::NEG_INFINITY; 3];
        let mut c_min = [f32::INFINITY; 3];
        let mut c_max = [f32::NEG_INFINITY; 3];

        for &ti in &tri_order[start..end] {
            let (tmin, tmax) = bounds[ti];
            let c = centroids[ti];
            for axis in 0..3 {
                bounds_min[axis] = bounds_min[axis].min(tmin[axis]);
                bounds_max[axis] = bounds_max[axis].max(tmax[axis]);
                c_min[axis] = c_min[axis].min(c[axis]);
                c_max[axis] = c_max[axis].max(c[axis]);
            }
        }

        let node_index = nodes.len();
        let count = end - start;
        nodes.push(BvhNode {
            bounds_min,
            bounds_max,
            left: 0,
            right: 0,
            start: start as u32,
            count: count as u32,
        });
        if count <= 4 {
            return node_index;
        }

        let ext = [
            c_max[0] - c_min[0],
            c_max[1] - c_min[1],
            c_max[2] - c_min[2],
        ];
        let split_axis = if ext[0] >= ext[1] && ext[0] >= ext[2] {
            0
        } else if ext[1] >= ext[2] {
            1
        } else {
            2
        };
        if ext[split_axis] <= 1e-8 {
            return node_index;
        }

        let mid = start + count / 2;
        tri_order[start..end].select_nth_unstable_by(mid - start, |&a, &b| {
            centroids[a][split_axis]
                .partial_cmp(&centroids[b][split_axis])
                .unwrap_or(Ordering::Equal)
        });

        let left = Self::build_node(nodes, tri_order, centroids, bounds, start, mid);
        let right = Self::build_node(nodes, tri_order, centroids, bounds, mid, end);
        nodes[node_index].left = left as u32;
        nodes[node_index].right = right as u32;
        nodes[node_index].count = 0;
        node_index
    }

    pub(crate) fn intersects_any(
        &self,
        origin: [f32; 3],
        direction: [f32; 3],
        t_min: f32,
        t_max: f32,
    ) -> bool {
        if self.nodes.is_empty() {
            return false;
        }
        let inv_dir = [
            if direction[0].abs() > 1e-8 {
                1.0 / direction[0]
            } else {
                1e8_f32.copysign(direction[0])
            },
            if direction[1].abs() > 1e-8 {
                1.0 / direction[1]
            } else {
                1e8_f32.copysign(direction[1])
            },
            if direction[2].abs() > 1e-8 {
                1.0 / direction[2]
            } else {
                1e8_f32.copysign(direction[2])
            },
        ];

        let root = &self.nodes[0];
        if ray_hits_aabb(
            origin,
            inv_dir,
            root.bounds_min,
            root.bounds_max,
            t_min,
            t_max,
        )
        .is_none()
        {
            return false;
        }

        let mut stack = [0usize; 64];
        let mut depth = 1usize;
        stack[0] = 0;
        while depth > 0 {
            depth -= 1;
            let node = &self.nodes[stack[depth]];
            if node.count > 0 {
                let s = node.start as usize;
                let e = s + node.count as usize;
                for tri in &self.triangles[s..e] {
                    if ray_hits_triangle(origin, direction, *tri, t_min, t_max) {
                        return true;
                    }
                }
            } else if depth + 2 <= stack.len() {
                let li = node.left as usize;
                let ri = node.right as usize;
                let lt = ray_hits_aabb(
                    origin,
                    inv_dir,
                    self.nodes[li].bounds_min,
                    self.nodes[li].bounds_max,
                    t_min,
                    t_max,
                );
                let rt = ray_hits_aabb(
                    origin,
                    inv_dir,
                    self.nodes[ri].bounds_min,
                    self.nodes[ri].bounds_max,
                    t_min,
                    t_max,
                );
                match (lt, rt) {
                    (Some(dl), Some(dr)) => {
                        if dl <= dr {
                            stack[depth] = ri;
                            stack[depth + 1] = li;
                        } else {
                            stack[depth] = li;
                            stack[depth + 1] = ri;
                        }
                        depth += 2;
                    }
                    (Some(_), None) => {
                        stack[depth] = li;
                        depth += 1;
                    }
                    (None, Some(_)) => {
                        stack[depth] = ri;
                        depth += 1;
                    }
                    (None, None) => {}
                }
            }
        }
        false
    }
}

#[inline]
fn to_f32(p: [f64; 3]) -> [f32; 3] {
    [p[0] as f32, p[1] as f32, p[2] as f32]
}

#[inline]
fn sub3_f32(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

#[inline]
fn dot3_f32(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

#[inline]
fn cross3_f32(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

#[inline]
fn ray_hits_aabb(
    origin: [f32; 3],
    inv_dir: [f32; 3],
    box_min: [f32; 3],
    box_max: [f32; 3],
    t_min: f32,
    t_max: f32,
) -> Option<f32> {
    let mut low = t_min;
    let mut high = t_max;
    for axis in 0..3 {
        let a = (box_min[axis] - origin[axis]) * inv_dir[axis];
        let b = (box_max[axis] - origin[axis]) * inv_dir[axis];
        low = low.max(a.min(b));
        high = high.min(a.max(b));
        if high < low {
            return None;
        }
    }
    Some(low)
}

#[inline]
fn ray_hits_triangle(
    origin: [f32; 3],
    direction: [f32; 3],
    tri: BvhTriangle,
    t_min: f32,
    t_max: f32,
) -> bool {
    let pvec = cross3_f32(direction, tri.edge_ac);
    let det = dot3_f32(tri.edge_ab, pvec);
    if det.abs() < 1e-8 {
        return false;
    }
    let inv_det = 1.0 / det;
    let tvec = sub3_f32(origin, tri.vertex_a);
    let u = dot3_f32(tvec, pvec) * inv_det;
    if !(0.0..=1.0).contains(&u) {
        return false;
    }
    let qvec = cross3_f32(tvec, tri.edge_ab);
    let v = dot3_f32(direction, qvec) * inv_det;
    if v < 0.0 || u + v > 1.0 {
        return false;
    }
    let t = dot3_f32(tri.edge_ac, qvec) * inv_det;
    t > t_min && t < t_max
}
