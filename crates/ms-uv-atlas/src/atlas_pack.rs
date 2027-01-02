use crate::uv_unwrap::{balance_area, signed_uv_area, ParameterizedChart};
use crate::UvChartInfo;
use std::cmp::Ordering;

const GRID_SIZE: usize = 1024;
const WORDS_PER_ROW: usize = GRID_SIZE / 64;
const COARSE_GRID: usize = 64;

const ANGLES_8: [f64; 8] = [
    0.0,
    std::f64::consts::FRAC_PI_4,
    std::f64::consts::FRAC_PI_2,
    3.0 * std::f64::consts::FRAC_PI_4,
    std::f64::consts::PI,
    5.0 * std::f64::consts::FRAC_PI_4,
    3.0 * std::f64::consts::FRAC_PI_2,
    7.0 * std::f64::consts::FRAC_PI_4,
];
const ANGLES_4: [f64; 4] = [
    0.0,
    std::f64::consts::FRAC_PI_2,
    std::f64::consts::PI,
    3.0 * std::f64::consts::FRAC_PI_2,
];
const ANGLES_2: [f64; 2] = [0.0, std::f64::consts::FRAC_PI_2];

#[derive(Clone)]
struct RasterMask {
    width_cells: usize,
    height_cells: usize,
    words: Vec<u64>,
    word_stride: usize,
    non_zero_words: Vec<(usize, usize, u64)>,
    probe_x: usize,
    probe_y: usize,
}

#[derive(Clone)]
struct PlacedChart {
    chart_index: usize,
    rotation_rad: f64,
    min_x: f64,
    min_y: f64,
    offset_u: f64,
    offset_v: f64,
}

struct BoardState {
    rows: Vec<u64>,
    row_full: Vec<bool>,
    coarse_full: Vec<u64>,
    size_cursors: [usize; 5],
}

impl BoardState {
    fn new() -> Self {
        Self {
            rows: vec![0u64; GRID_SIZE * WORDS_PER_ROW],
            row_full: vec![false; GRID_SIZE],
            coarse_full: vec![0u64; COARSE_GRID],
            size_cursors: [0; 5],
        }
    }

    fn reset(&mut self) {
        self.rows.fill(0u64);
        self.row_full.fill(false);
        self.coarse_full.fill(0u64);
        self.size_cursors = [0; 5];
    }

    #[inline]
    fn stamp(&mut self, mask: &RasterMask, gx: usize, gy: usize) {
        let word_shift = gx >> 6;
        let bit_shift = gx & 63;
        for row in 0..mask.height_cells {
            let py = gy + row;
            let board_row = py * WORDS_PER_ROW;
            let mask_row = row * mask.word_stride;
            for wc in 0..mask.word_stride {
                let word = mask.words[mask_row + wc];
                if word == 0 {
                    continue;
                }
                let bc = word_shift + wc;
                self.rows[board_row + bc] |= word << bit_shift;
                if bit_shift != 0 && bc + 1 < WORDS_PER_ROW {
                    self.rows[board_row + bc + 1] |= word >> (64 - bit_shift);
                }
            }
            if !self.row_full[py] {
                let slice = &self.rows[board_row..board_row + WORDS_PER_ROW];
                if slice.iter().all(|&w| w == u64::MAX) {
                    self.row_full[py] = true;
                }
            }
        }

        let by0 = gy >> 4;
        let by1 = (gy + mask.height_cells).saturating_sub(1) >> 4;
        let bx0 = gx >> 4;
        let bx1 = (gx + mask.width_cells).saturating_sub(1) >> 4;
        for by in by0..=by1.min(COARSE_GRID - 1) {
            for bx in bx0..=bx1.min(COARSE_GRID - 1) {
                if (self.coarse_full[by] & (1u64 << bx)) != 0 {
                    continue;
                }
                let y_start = by << 4;
                let wc = bx >> 2;
                let sub_shift = (bx & 3) * 16;
                let bmask = 0xFFFFu64 << sub_shift;
                let mut all_full = true;
                for row in y_start..y_start + 16 {
                    if (self.rows[row * WORDS_PER_ROW + wc] & bmask) != bmask {
                        all_full = false;
                        break;
                    }
                }
                if all_full {
                    self.coarse_full[by] |= 1u64 << bx;
                }
            }
        }
    }

    #[inline]
    fn fits(&self, mask: &RasterMask, gx: usize, gy: usize) -> bool {
        self.blocked_advance(mask, gx, gy) == 0
    }

    #[inline]
    fn blocked_advance(&self, mask: &RasterMask, gx: usize, gy: usize) -> usize {
        if mask.width_cells >= 16 && mask.height_cells >= 16 {
            let bx = (gx + 8) >> 4;
            let by = (gy + 8) >> 4;
            if bx < COARSE_GRID && by < COARSE_GRID && (self.coarse_full[by] & (1u64 << bx)) != 0 {
                return 1;
            }
        }
        let word_shift = gx >> 6;
        let bit_shift = gx & 63;
        if bit_shift == 0 {
            for &(row, wc, word) in &mask.non_zero_words {
                let br = (gy + row) * WORDS_PER_ROW;
                let hit = self.rows[br + word_shift + wc] & word;
                if hit != 0 {
                    return set_run_below(word, 63 - hit.leading_zeros() as usize);
                }
            }
        } else {
            let inv_shift = 64 - bit_shift;
            for &(row, wc, word) in &mask.non_zero_words {
                let br = (gy + row) * WORDS_PER_ROW;
                let bc = word_shift + wc;
                let lo = self.rows[br + bc] & (word << bit_shift);
                if lo != 0 {
                    let bit = 63 - lo.leading_zeros() as usize - bit_shift;
                    return set_run_below(word, bit);
                }
                let up = word >> inv_shift;
                if up != 0 && bc + 1 < WORDS_PER_ROW {
                    let hi = self.rows[br + bc + 1] & up;
                    if hi != 0 {
                        let bit = 63 - hi.leading_zeros() as usize + inv_shift;
                        return set_run_below(word, bit);
                    }
                }
            }
        }
        0
    }
}

#[inline]
fn set_run_below(word: u64, bit: usize) -> usize {
    (!(word << (63 - bit))).leading_zeros() as usize
}

pub(crate) struct PackResult {
    pub uvs: Vec<[f64; 2]>,
    pub face_uvs: Vec<[u32; 3]>,
    pub charts: Vec<UvChartInfo>,
    pub fill_rate: f64,
    pub flipped_triangles: usize,
}

/// Pack parameterized charts into `[0, 1]^2` with gutter `margin_px` at `resolution`.
pub(crate) fn pack_charts(
    face_count: usize,
    mut charts: Vec<ParameterizedChart>,
    margin_px: u32,
    resolution: u32,
    do_balance: bool,
    compact_strategy: bool,
) -> PackResult {
    if charts.is_empty() {
        return PackResult {
            uvs: vec![[0.0, 0.0]],
            face_uvs: vec![[0, 0, 0]; face_count],
            charts: Vec::new(),
            fill_rate: 0.0,
            flipped_triangles: 0,
        };
    }

    let mut base_rotations = Vec::with_capacity(charts.len());
    let mut extents = Vec::with_capacity(charts.len());
    let mut total_area_2d = 0.0f64;
    for chart in &charts {
        let (angle, w, h) = min_area_box_stats(&chart.uvs);
        base_rotations.push(angle);
        extents.push(w.max(h));
        total_area_2d += chart.area_3d.max(1e-8);
    }

    let mut order: Vec<usize> = (0..charts.len()).collect();
    order.sort_by(|&a, &b| {
        charts[b]
            .area_3d
            .partial_cmp(&charts[a].area_3d)
            .unwrap_or(Ordering::Equal)
    });

    let margin_cells = (margin_px as usize)
        .saturating_mul(GRID_SIZE)
        .div_ceil((resolution as usize).max(1));
    let half_margin = margin_cells.div_ceil(2).clamp(1, 8);

    let mut board = BoardState::new();
    let mut rotated_scratch = Vec::new();
    let mut dilation_scratch = Vec::new();

    let theoretical_max_scale = (0.95 / total_area_2d.max(1e-12)).sqrt();
    let initial_probe = 0.78 * theoretical_max_scale;

    let mut low = initial_probe;
    let mut high = theoretical_max_scale;
    let mut best_scale = 0.02 * theoretical_max_scale;
    let mut best_placements = Vec::new();

    if let Some(p) = try_pack_at_scale(
        &charts,
        &base_rotations,
        &order,
        initial_probe,
        half_margin,
        &mut board,
        &mut rotated_scratch,
        &mut dilation_scratch,
    ) {
        best_scale = initial_probe;
        best_placements = p;
    } else {
        high = initial_probe;
        low = initial_probe * 0.75;
        for _ in 0..10 {
            if let Some(p) = try_pack_at_scale(
                &charts,
                &base_rotations,
                &order,
                low,
                half_margin,
                &mut board,
                &mut rotated_scratch,
                &mut dilation_scratch,
            ) {
                best_scale = low;
                best_placements = p;
                break;
            }
            high = low;
            low *= 0.65;
        }
    }

    for _ in 0..7 {
        let mid = 0.5 * (low + high);
        if let Some(p) = try_pack_at_scale(
            &charts,
            &base_rotations,
            &order,
            mid,
            half_margin,
            &mut board,
            &mut rotated_scratch,
            &mut dilation_scratch,
        ) {
            best_scale = mid;
            best_placements = p;
            low = mid;
        } else {
            high = mid;
        }
    }

    if compact_strategy && !best_placements.is_empty() {
        let mut longest_first = order.clone();
        longest_first.sort_by(|&a, &b| extents[b].total_cmp(&extents[a]));
        if longest_first != order {
            let mut upper = theoretical_max_scale;
            for _ in 0..8 {
                let scale = 0.5 * (best_scale + upper);
                if let Some(p) = try_pack_at_scale(
                    &charts,
                    &base_rotations,
                    &longest_first,
                    scale,
                    half_margin,
                    &mut board,
                    &mut rotated_scratch,
                    &mut dilation_scratch,
                ) {
                    best_scale = scale;
                    best_placements = p;
                } else {
                    upper = scale;
                }
            }
        }
    }

    if best_placements.len() != charts.len() {
        let (gs, gp) = grid_fallback_placements(&charts, &base_rotations, &mut rotated_scratch);
        best_scale = gs;
        best_placements = gp;
    }

    let mut placed_by_chart: Vec<Option<&PlacedChart>> = vec![None; charts.len()];
    for p in &best_placements {
        placed_by_chart[p.chart_index] = Some(p);
    }

    let mut out_uvs = Vec::new();
    let mut out_face_uvs = vec![[0u32; 3]; face_count];
    let mut chart_infos = Vec::with_capacity(charts.len());
    let mut flipped_triangles = 0usize;
    let mut covered_uv_area = 0.0f64;

    for (ci, chart) in charts.iter_mut().enumerate() {
        let Some(placed) = placed_by_chart[ci] else {
            continue;
        };
        if do_balance {
            balance_area(chart);
        }
        let uv_offset = out_uvs.len();
        let (sin_a, cos_a) = placed.rotation_rad.sin_cos();

        let mut min_u = f64::INFINITY;
        let mut min_v = f64::INFINITY;
        let mut max_u = f64::NEG_INFINITY;
        let mut max_v = f64::NEG_INFINITY;

        for &uv in &chart.uvs {
            let rx = (uv[0] * cos_a - uv[1] * sin_a) * best_scale;
            let ry = (uv[0] * sin_a + uv[1] * cos_a) * best_scale;
            let pu = (rx - placed.min_x + placed.offset_u).clamp(0.0, 1.0);
            let pv = (ry - placed.min_y + placed.offset_v).clamp(0.0, 1.0);
            min_u = min_u.min(pu);
            min_v = min_v.min(pv);
            max_u = max_u.max(pu);
            max_v = max_v.max(pv);
            out_uvs.push([pu, pv]);
        }

        let mut chart_uv_area = 0.0f64;
        for (&gf, lf) in chart
            .disk
            .global_faces
            .iter()
            .zip(chart.disk.local_faces.iter())
        {
            let tri = [
                (uv_offset + lf[0]) as u32,
                (uv_offset + lf[1]) as u32,
                (uv_offset + lf[2]) as u32,
            ];
            out_face_uvs[gf] = tri;
            let area = signed_uv_area(
                &out_uvs,
                [tri[0] as usize, tri[1] as usize, tri[2] as usize],
            );
            if area < -1e-12 {
                flipped_triangles += 1;
            }
            chart_uv_area += area.abs();
        }
        covered_uv_area += chart_uv_area;

        chart_infos.push(UvChartInfo {
            id: ci,
            face_count: chart.disk.global_faces.len(),
            uv_bounds: if min_u.is_finite() {
                [min_u, min_v, max_u, max_v]
            } else {
                [0.0, 0.0, 0.0, 0.0]
            },
            area_fraction: (chart.area_3d / total_area_2d.max(1e-12)).clamp(0.0, 1.0),
            max_stretch: chart.max_stretch,
        });
    }

    PackResult {
        uvs: out_uvs,
        face_uvs: out_face_uvs,
        charts: chart_infos,
        fill_rate: covered_uv_area.clamp(0.0, 1.0),
        flipped_triangles,
    }
}

fn grid_fallback_placements(
    charts: &[ParameterizedChart],
    base_rotations: &[f64],
    rotated_scratch: &mut Vec<[f64; 2]>,
) -> (f64, Vec<PlacedChart>) {
    let cols = (charts.len() as f64).sqrt().ceil().max(1.0) as usize;
    let cell = 1.0 / cols as f64;
    let pad = 0.1 * cell;

    let mut max_ext = 0.0f64;
    for (chart, &rot) in charts.iter().zip(base_rotations.iter()) {
        let (x0, y0, x1, y1) = rotate_and_scale(&chart.uvs, rot, 1.0, rotated_scratch);
        let ext = (x1 - x0).max(y1 - y0);
        if ext.is_finite() {
            max_ext = max_ext.max(ext);
        }
    }
    let scale = if max_ext > 1e-12 {
        (cell - 2.0 * pad) / max_ext
    } else {
        1.0
    };

    let placements = charts
        .iter()
        .zip(base_rotations.iter())
        .enumerate()
        .map(|(ci, (chart, &rot))| {
            let (x0, y0, _, _) = rotate_and_scale(&chart.uvs, rot, scale, rotated_scratch);
            PlacedChart {
                chart_index: ci,
                rotation_rad: rot,
                min_x: if x0.is_finite() { x0 } else { 0.0 },
                min_y: if y0.is_finite() { y0 } else { 0.0 },
                offset_u: (ci % cols) as f64 * cell + pad,
                offset_v: (ci / cols) as f64 * cell + pad,
            }
        })
        .collect();
    (scale, placements)
}

#[allow(clippy::too_many_arguments)]
fn try_pack_at_scale(
    charts: &[ParameterizedChart],
    base_rotations: &[f64],
    order: &[usize],
    scale: f64,
    half_margin: usize,
    board: &mut BoardState,
    rotated_scratch: &mut Vec<[f64; 2]>,
    dilation_scratch: &mut Vec<u64>,
) -> Option<Vec<PlacedChart>> {
    board.reset();
    let mut placements = Vec::with_capacity(charts.len());

    for (rank, &ci) in order.iter().enumerate() {
        let chart = &charts[ci];
        let base_angle = base_rotations[ci];
        let (angles, first_fit_only): (&[f64], bool) = if rank < 12 {
            (&ANGLES_8, false)
        } else if rank < 36 {
            (&ANGLES_4, false)
        } else {
            (&ANGLES_2, true)
        };

        let mut best: Option<(usize, usize, usize, f64, f64, f64, RasterMask)> = None;

        for &delta in angles {
            let rot = base_angle + delta;
            let (min_x, min_y, max_x, max_y) =
                rotate_and_scale(&chart.uvs, rot, scale, rotated_scratch);
            let w = ((max_x - min_x) * GRID_SIZE as f64).ceil();
            let h = ((max_y - min_y) * GRID_SIZE as f64).ceil();
            if !(0.0..GRID_SIZE as f64).contains(&w) || !(0.0..GRID_SIZE as f64).contains(&h) {
                continue;
            }
            let wc = w as usize + 1;
            let hc = h as usize + 1;
            if wc + 2 * half_margin > GRID_SIZE || hc + 2 * half_margin > GRID_SIZE {
                continue;
            }
            let min_score = (wc.max(hc) + 2 * half_margin) * 4;
            if best.as_ref().is_some_and(|b| min_score >= b.2) {
                continue;
            }

            let triangles = chart
                .disk
                .local_faces
                .iter()
                .map(|f| f.map(|i| rotated_scratch[i]));
            let mask = rasterize_island(
                triangles,
                min_x,
                min_y,
                wc,
                hc,
                half_margin,
                dilation_scratch,
            );
            if let Some((gx, gy, score)) = find_fit(board, &mask, first_fit_only) {
                if best.as_ref().is_none_or(|b| score < b.2) {
                    best = Some((gx, gy, score, rot, min_x, min_y, mask));
                    if first_fit_only {
                        break;
                    }
                }
            }
        }

        let (gx, gy, _, rot, min_x, min_y, mask) = best?;
        let bucket = size_bucket(mask.width_cells.max(mask.height_cells));
        board.stamp(&mask, gx, gy);
        if bucket < board.size_cursors.len() {
            board.size_cursors[bucket] = gy.saturating_sub(4);
        }
        placements.push(PlacedChart {
            chart_index: ci,
            rotation_rad: rot,
            min_x,
            min_y,
            offset_u: (gx + half_margin) as f64 / GRID_SIZE as f64,
            offset_v: (gy + half_margin) as f64 / GRID_SIZE as f64,
        });
    }

    Some(placements)
}

#[inline]
fn size_bucket(max_dim: usize) -> usize {
    if max_dim <= 8 {
        0
    } else if max_dim <= 16 {
        1
    } else if max_dim <= 32 {
        2
    } else if max_dim <= 64 {
        3
    } else {
        4
    }
}

fn find_fit(
    board: &BoardState,
    mask: &RasterMask,
    first_fit_only: bool,
) -> Option<(usize, usize, usize)> {
    let max_x = GRID_SIZE.saturating_sub(mask.width_cells);
    let max_y = GRID_SIZE.saturating_sub(mask.height_cells);
    let max_dim = mask.width_cells.max(mask.height_cells);
    let step = if max_dim > 128 {
        4
    } else if max_dim > 32 {
        2
    } else {
        1
    };

    if first_fit_only {
        let bucket = size_bucket(max_dim);
        let start_y = board.size_cursors[bucket].min(max_y);
        for range in [start_y..=max_y, 0..=start_y.saturating_sub(1)] {
            let mut gy = *range.start();
            let end_y = *range.end();
            while gy <= end_y {
                if board.row_full[gy] {
                    gy += step;
                    continue;
                }
                let proff = (gy + mask.probe_y) * WORDS_PER_ROW;
                let mut gx = 0usize;
                while gx <= max_x {
                    let bx = gx + mask.probe_x;
                    let shifted = board.rows[proff + (bx >> 6)] >> (bx & 63);
                    if (shifted & 1) != 0 {
                        let ones = (!shifted).trailing_zeros() as usize;
                        gx += if step == 1 {
                            ones
                        } else {
                            ones.div_ceil(step) * step
                        };
                        continue;
                    }
                    let blocked = board.blocked_advance(mask, gx, gy);
                    if blocked == 0 {
                        let score =
                            (gx + mask.width_cells).max(gy + mask.height_cells) * 4 + gy + gx;
                        return Some((gx, gy, score));
                    }
                    gx += blocked.div_ceil(step) * step;
                }
                gy += step;
            }
        }
        return None;
    }

    let mut best: Option<(usize, usize, usize)> = None;
    let mut gy = 0usize;
    while gy <= max_y {
        let min_row_score = (gy + mask.height_cells) * 4 + gy;
        if best.is_some_and(|b| min_row_score >= b.2) {
            break;
        }
        if board.row_full[gy] {
            gy += step;
            continue;
        }
        let proff = (gy + mask.probe_y) * WORDS_PER_ROW;
        let mut gx = 0usize;
        while gx <= max_x {
            let score = (gx + mask.width_cells).max(gy + mask.height_cells) * 4 + gy + gx;
            if best.is_some_and(|b| score >= b.2) {
                break;
            }
            let bx = gx + mask.probe_x;
            let shifted = board.rows[proff + (bx >> 6)] >> (bx & 63);
            if (shifted & 1) != 0 {
                let ones = (!shifted).trailing_zeros() as usize;
                gx += if step == 1 {
                    ones
                } else {
                    ones.div_ceil(step) * step
                };
                continue;
            }
            let blocked = board.blocked_advance(mask, gx, gy);
            if blocked == 0 {
                best = Some((gx, gy, score));
                break;
            }
            gx += blocked.div_ceil(step) * step;
        }
        gy += step;
    }

    if let Some((bx, by, mut best_score)) = best {
        if step > 1 {
            let mut best_xy = (bx, by);
            for gy_f in by.saturating_sub(3)..=(by + 3).min(max_y) {
                for gx_f in bx.saturating_sub(3)..=(bx + 3).min(max_x) {
                    let score =
                        (gx_f + mask.width_cells).max(gy_f + mask.height_cells) * 4 + gy_f + gx_f;
                    if score < best_score && board.fits(mask, gx_f, gy_f) {
                        best_score = score;
                        best_xy = (gx_f, gy_f);
                    }
                }
            }
            return Some((best_xy.0, best_xy.1, best_score));
        }
    }

    best
}

fn rotate_and_scale(
    uvs: &[[f64; 2]],
    angle: f64,
    scale: f64,
    out: &mut Vec<[f64; 2]>,
) -> (f64, f64, f64, f64) {
    let (sin_a, cos_a) = angle.sin_cos();
    let mut min_x = f64::INFINITY;
    let mut min_y = f64::INFINITY;
    let mut max_x = f64::NEG_INFINITY;
    let mut max_y = f64::NEG_INFINITY;
    out.clear();
    out.reserve(uvs.len());
    for &p in uvs {
        let rx = (p[0] * cos_a - p[1] * sin_a) * scale;
        let ry = (p[0] * sin_a + p[1] * cos_a) * scale;
        min_x = min_x.min(rx);
        min_y = min_y.min(ry);
        max_x = max_x.max(rx);
        max_y = max_y.max(ry);
        out.push([rx, ry]);
    }
    (min_x, min_y, max_x, max_y)
}

#[inline]
fn fill_row_span(row_words: &mut [u64], first: usize, last: usize) {
    let fw = first >> 6;
    let lw = last >> 6;
    let lo = u64::MAX << (first & 63);
    let hi = u64::MAX >> (63 - (last & 63));
    if fw == lw {
        row_words[fw] |= lo & hi;
        return;
    }
    row_words[fw] |= lo;
    for w in &mut row_words[fw + 1..lw] {
        *w = u64::MAX;
    }
    row_words[lw] |= hi;
}

fn rasterize_island(
    triangles: impl Iterator<Item = [[f64; 2]; 3]>,
    min_x: f64,
    min_y: f64,
    inner_w: usize,
    inner_h: usize,
    half_margin: usize,
    dilation_scratch: &mut Vec<u64>,
) -> RasterMask {
    let width_cells = inner_w + 2 * half_margin;
    let height_cells = inner_h + 2 * half_margin;
    let word_stride = width_cells.div_ceil(64);
    let total_words = height_cells * word_stride;
    let mut words = vec![0u64; total_words];
    let pad = half_margin as f64;
    let scale = GRID_SIZE as f64;

    for tri in triangles {
        let [p0, p1, p2] = tri.map(|[x, y]| [(x - min_x) * scale + pad, (y - min_y) * scale + pad]);
        let first_row = p0[1].min(p1[1]).min(p2[1]).floor() as usize;
        let last_row = (p0[1].max(p1[1]).max(p2[1]).floor() as usize).min(height_cells - 1);
        let edges = [(p0, p1), (p1, p2), (p2, p0)].map(|(s, e)| {
            let (low, high) = if s[1] <= e[1] { (s, e) } else { (e, s) };
            let h = high[1] - low[1];
            let slope = if h > 0.0 { (high[0] - low[0]) / h } else { 0.0 };
            (low, high, slope)
        });
        for row in first_row..=last_row {
            let bottom = row as f64;
            let top = bottom + 1.0;
            let mut left = f64::INFINITY;
            let mut right = f64::NEG_INFINITY;
            for (low, high, slope) in edges {
                if high[1] < bottom || low[1] > top {
                    continue;
                }
                let s = if low[1] >= bottom {
                    low[0]
                } else {
                    low[0] + (bottom - low[1]) * slope
                };
                let e = if high[1] <= top {
                    high[0]
                } else {
                    low[0] + (top - low[1]) * slope
                };
                left = left.min(s.min(e));
                right = right.max(s.max(e));
            }
            if left <= right && left < width_cells as f64 && right >= 0.0 {
                let first = (left.floor() as usize).min(width_cells - 1);
                let last = (right.floor() as usize).min(width_cells - 1);
                fill_row_span(&mut words[row * word_stride..], first, last);
            }
        }
    }

    let rem = width_cells & 63;
    let last_mask = if rem == 0 {
        u64::MAX
    } else {
        (1u64 << rem) - 1
    };

    for _ in 0..half_margin {
        for row in 0..height_cells {
            let off = row * word_stride;
            let mut carry = 0u64;
            for wc in 0..word_stride {
                let cur = words[off + wc];
                let borrow = if wc + 1 < word_stride {
                    (words[off + wc + 1] & 1) << 63
                } else {
                    0
                };
                let dilated = cur | (cur << 1) | (cur >> 1) | carry | borrow;
                carry = cur >> 63;
                words[off + wc] = if wc + 1 == word_stride {
                    dilated & last_mask
                } else {
                    dilated
                };
            }
        }
    }

    dilation_scratch.resize(total_words, 0u64);
    for _ in 0..half_margin {
        dilation_scratch[..total_words].copy_from_slice(&words);
        for row in 0..height_cells {
            let off = row * word_stride;
            for wc in 0..word_stride {
                let mut combined = dilation_scratch[off + wc];
                if row > 0 {
                    combined |= dilation_scratch[(row - 1) * word_stride + wc];
                }
                if row + 1 < height_cells {
                    combined |= dilation_scratch[(row + 1) * word_stride + wc];
                }
                words[off + wc] = combined;
            }
        }
    }

    let mut row_counts = Vec::with_capacity(height_cells);
    let mut probe_x = 0usize;
    let mut probe_y = 0usize;
    let mut best_pop = 0u32;
    for row in 0..height_cells {
        let off = row * word_stride;
        let pop: u32 = words[off..off + word_stride]
            .iter()
            .map(|w| w.count_ones())
            .sum();
        if pop > best_pop {
            best_pop = pop;
            probe_y = row;
            for wc in 0..word_stride {
                let w = words[off + wc];
                if w != 0 {
                    probe_x = wc * 64 + w.trailing_zeros() as usize;
                    break;
                }
            }
        }
        if pop > 0 {
            row_counts.push((row, pop));
        }
    }

    if row_counts.len() > 2 {
        let last = row_counts.len() - 1;
        row_counts.swap(1, last);
        row_counts[2..].sort_unstable_by_key(|a| std::cmp::Reverse(a.1));
    }
    let mut non_zero_words = Vec::with_capacity(row_counts.len() * word_stride);
    for (row, _) in row_counts {
        let off = row * word_stride;
        for wc in 0..word_stride {
            let w = words[off + wc];
            if w != 0 {
                non_zero_words.push((row, wc, w));
            }
        }
    }

    RasterMask {
        width_cells,
        height_cells,
        words,
        word_stride,
        non_zero_words,
        probe_x,
        probe_y,
    }
}

fn min_area_box_stats(uvs: &[[f64; 2]]) -> (f64, f64, f64) {
    if uvs.len() < 3 {
        return (0.0, 0.0, 0.0);
    }
    let hull = convex_hull_2d(uvs);
    if hull.len() < 3 {
        return (0.0, 0.0, 0.0);
    }
    let mut best_angle = 0.0f64;
    let mut best_area = f64::INFINITY;
    let mut best_w = 0.0f64;
    let mut best_h = 0.0f64;
    for i in 0..hull.len() {
        let a = hull[i];
        let b = hull[(i + 1) % hull.len()];
        let dx = b[0] - a[0];
        let dy = b[1] - a[1];
        if dx * dx + dy * dy <= 1e-16 {
            continue;
        }
        let angle = -dy.atan2(dx);
        let (sin_a, cos_a) = angle.sin_cos();
        let mut x0 = f64::INFINITY;
        let mut y0 = f64::INFINITY;
        let mut x1 = f64::NEG_INFINITY;
        let mut y1 = f64::NEG_INFINITY;
        for &p in &hull {
            let rx = p[0] * cos_a - p[1] * sin_a;
            let ry = p[0] * sin_a + p[1] * cos_a;
            x0 = x0.min(rx);
            y0 = y0.min(ry);
            x1 = x1.max(rx);
            y1 = y1.max(ry);
        }
        let w = x1 - x0;
        let h = y1 - y0;
        if w * h < best_area {
            best_area = w * h;
            best_angle = angle;
            best_w = w;
            best_h = h;
        }
    }
    (best_angle, best_w, best_h)
}

fn convex_hull_2d(points: &[[f64; 2]]) -> Vec<[f64; 2]> {
    let mut sorted = points.to_vec();
    sorted.sort_by(|a, b| {
        a[0].partial_cmp(&b[0])
            .unwrap_or(Ordering::Equal)
            .then_with(|| a[1].partial_cmp(&b[1]).unwrap_or(Ordering::Equal))
    });
    sorted.dedup_by(|a, b| (a[0] - b[0]).abs() < 1e-12 && (a[1] - b[1]).abs() < 1e-12);
    if sorted.len() < 3 {
        return sorted;
    }

    let cross2 = |o: [f64; 2], a: [f64; 2], b: [f64; 2]| -> f64 {
        (a[0] - o[0]) * (b[1] - o[1]) - (a[1] - o[1]) * (b[0] - o[0])
    };
    let mut lower = Vec::new();
    for &p in &sorted {
        while lower.len() >= 2 && cross2(lower[lower.len() - 2], lower[lower.len() - 1], p) <= 0.0 {
            lower.pop();
        }
        lower.push(p);
    }
    let mut upper = Vec::new();
    for &p in sorted.iter().rev() {
        while upper.len() >= 2 && cross2(upper[upper.len() - 2], upper[upper.len() - 1], p) <= 0.0 {
            upper.pop();
        }
        upper.push(p);
    }
    lower.pop();
    upper.pop();
    lower.extend(upper);
    lower
}
