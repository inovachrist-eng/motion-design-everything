//! Reads a still picture so that a film can take it apart without drawing it again: the subject cut out, its outline,
//! a mesh over it, a skeleton on the joints somebody pointed at, its colours, its details, and where the frame is empty.

use crate::cut::{self, Known, Rgb};
use crate::types::*;
use image::{imageops, GrayImage, Luma, Rgb as Dot, RgbImage, Rgba, RgbaImage};
use ms_core::langue::l;
use ms_core::{dis, slugify, CoreError};
use std::path::{Component, Path};

/// Longest side of the pictures written, and of the one the cut is computed on.
const LARGE: u32 = 2400;
const SMALL: u32 = 400;
const MESH: usize = 170;

type Place = [f32; 2];
type Area = [f32; 4];

fn bad(m: impl Into<String>) -> CoreError {
    CoreError::Validation(m.into())
}
fn lost(e: impl std::fmt::Display) -> CoreError {
    CoreError::Internal(e.to_string())
}
fn holds(b: Area, p: Place) -> bool {
    p[0] >= b[0] && p[1] >= b[1] && p[0] <= b[0] + b[2] && p[1] <= b[1] + b[3]
}

/// Two joints that hold together in a body. A picture of anything else brings its own bones.
const BONES: [(&str, &str); 14] = [
    ("head", "neck"),
    ("neck", "shoulder_l"),
    ("neck", "shoulder_r"),
    ("shoulder_l", "elbow_l"),
    ("elbow_l", "wrist_l"),
    ("shoulder_r", "elbow_r"),
    ("elbow_r", "wrist_r"),
    ("neck", "pelvis"),
    ("pelvis", "hip_l"),
    ("pelvis", "hip_r"),
    ("hip_l", "knee_l"),
    ("knee_l", "ankle_l"),
    ("hip_r", "knee_r"),
    ("knee_r", "ankle_r"),
];

/// The mean around each point, over a square of `r` points on each side.
fn blur(w: usize, h: usize, v: &[f32], r: usize) -> Vec<f32> {
    let line = |v: &[f32], w: usize, h: usize| {
        let mut out = vec![0.0; v.len()];
        for y in 0..h {
            let row = &v[y * w..(y + 1) * w];
            let mut s: f64 = row.iter().take(r).map(|x| f64::from(*x)).sum();
            for x in 0..w {
                if x + r < w {
                    s += f64::from(row[x + r]);
                }
                if x > r {
                    s -= f64::from(row[x - r - 1]);
                }
                let n = (x + r).min(w - 1) + 1 - x.saturating_sub(r);
                // Turned as it is written: the same pass then does the columns.
                out[x * h + y] = (s / n as f64) as f32;
            }
        }
        out
    };
    line(&line(v, w, h), h, w)
}
fn light(p: [f32; 3]) -> f32 {
    0.299 * p[0] + 0.587 * p[1] + 0.114 * p[2]
}
fn floats(p: &RgbImage) -> Vec<[f32; 3]> {
    p.pixels()
        .map(|c| c.0.map(|v| f32::from(v) / 255.0))
        .collect()
}

/// The hard border of the small picture, laid softly on the large one, along what the large one shows (He, 2010).
fn soften(large: &RgbImage, small: &[bool], sw: usize, sh: usize) -> Vec<f32> {
    let (w, h) = (large.width() as usize, large.height() as usize);
    let m = GrayImage::from_fn(sw as u32, sh as u32, |x, y| {
        Luma([u8::from(small[y as usize * sw + x as usize]) * 255])
    });
    let m = imageops::resize(&m, w as u32, h as u32, imageops::FilterType::Triangle);
    let m: Vec<f32> = m.pixels().map(|p| f32::from(p.0[0]) / 255.0).collect();
    let g: Vec<f32> = floats(large).into_iter().map(light).collect();
    let r = (w.max(h) / 160).max(3);
    let mul = |a: &[f32], b: &[f32]| -> Vec<f32> { a.iter().zip(b).map(|(a, b)| a * b).collect() };
    let (mg, mm) = (blur(w, h, &g, r), blur(w, h, &m, r));
    let (gg, gm) = (blur(w, h, &mul(&g, &g), r), blur(w, h, &mul(&g, &m), r));
    let a: Vec<f32> = (0..w * h)
        .map(|i| (gm[i] - mg[i] * mm[i]) / (gg[i] - mg[i] * mg[i] + 4e-4))
        .collect();
    let b: Vec<f32> = (0..w * h).map(|i| mm[i] - a[i] * mg[i]).collect();
    let (a, b) = (blur(w, h, &a, r), blur(w, h, &b, r));
    // Away from the border nothing is half there, whatever the texture says.
    let wide = blur(w, h, &m, r + r / 2);
    (0..w * h)
        .map(|i| {
            if wide[i] > 0.985 {
                return 1.0;
            }
            if wide[i] < 0.015 {
                return 0.0;
            }
            let v = ((a[i] * g[i] + b[i] - 0.2) / 0.6).clamp(0.0, 1.0);
            v * v * (3.0 - 2.0 * v)
        })
        .collect()
}

/// Colours carried from where they are known (`k`) to where they are not, by ever smaller pictures.
fn fill(w: usize, h: usize, px: &[[f32; 3]], k: &[f32]) -> Vec<[f32; 3]> {
    if w < 2 || h < 2 {
        let n: f32 = k.iter().sum::<f32>().max(1e-6);
        let mean = |c: usize| px.iter().zip(k).map(|(p, k)| p[c] * k).sum::<f32>() / n;
        return vec![[mean(0), mean(1), mean(2)]; px.len()];
    }
    let (hw, hh) = (w.div_ceil(2), h.div_ceil(2));
    let (mut p2, mut k2) = (vec![[0.0f32; 3]; hw * hh], vec![0.0f32; hw * hh]);
    for y in 0..h {
        for x in 0..w {
            let (i, j) = (y * w + x, y / 2 * hw + x / 2);
            for c in 0..3 {
                p2[j][c] += px[i][c] * k[i];
            }
            k2[j] += k[i];
        }
    }
    for (p, k) in p2.iter_mut().zip(&mut k2) {
        if *k > 0.0 {
            *p = p.map(|v| v / *k);
        }
        *k = k.min(1.0);
    }
    let low = fill(hw, hh, &p2, &k2);
    (0..w * h)
        .map(|i| {
            let (x, y) = (((i % w) as f32 - 0.5) / 2.0, ((i / w) as f32 - 0.5) / 2.0);
            let (x, y) = (x.max(0.0), y.max(0.0));
            let (x0, y0) = (x as usize, y as usize);
            let (x1, y1) = ((x0 + 1).min(hw - 1), (y0 + 1).min(hh - 1));
            let (fx, fy) = (x - x0 as f32, y - y0 as f32);
            std::array::from_fn(|c| {
                let up = low[y0 * hw + x0][c] * (1.0 - fx) + low[y0 * hw + x1][c] * fx;
                let down = low[y1 * hw + x0][c] * (1.0 - fx) + low[y1 * hw + x1][c] * fx;
                let far = up * (1.0 - fy) + down * fy;
                px[i][c] * k[i] + far * (1.0 - k[i])
            })
        })
        .collect()
}

/// How much the light changes at each point, thinned to one line where it changes most.
fn edges(w: usize, h: usize, g: &[f32]) -> Vec<f32> {
    let g = blur(w, h, &blur(w, h, g, 1), 1);
    let at = |x: i32, y: i32| {
        g[y.clamp(0, h as i32 - 1) as usize * w + x.clamp(0, w as i32 - 1) as usize]
    };
    let (mut m, mut way) = (vec![0.0f32; w * h], vec![(0i32, 0i32); w * h]);
    for i in 0..w * h {
        let (x, y) = ((i % w) as i32, (i / w) as i32);
        let s = |dx: i32, dy: i32| at(x + dx, y + dy);
        let gx = s(1, -1) + 2.0 * s(1, 0) + s(1, 1) - s(-1, -1) - 2.0 * s(-1, 0) - s(-1, 1);
        let gy = s(-1, 1) + 2.0 * s(0, 1) + s(1, 1) - s(-1, -1) - 2.0 * s(0, -1) - s(1, -1);
        m[i] = gx.hypot(gy);
        let turn = (gy.atan2(gx) / std::f32::consts::FRAC_PI_4).round() as i32;
        way[i] = [(1, 0), (1, 1), (0, 1), (-1, 1)][turn.rem_euclid(4) as usize];
    }
    (0..w * h)
        .map(|i| {
            let (x, y) = ((i % w) as i32, (i / w) as i32);
            let of = |k: i32| {
                let (a, b) = (x + way[i].0 * k, y + way[i].1 * k);
                if a < 0 || b < 0 || a >= w as i32 || b >= h as i32 {
                    0.0
                } else {
                    m[b as usize * w + a as usize]
                }
            };
            if m[i] >= of(1) && m[i] > of(-1) {
                m[i]
            } else {
                0.0
            }
        })
        .collect()
}

/// The way around an island, one point after the other.
fn around(w: usize, h: usize, on: &dyn Fn(i32, i32) -> bool) -> Vec<(i32, i32)> {
    const TURN: [(i32, i32); 8] = [
        (1, 0),
        (1, 1),
        (0, 1),
        (-1, 1),
        (-1, 0),
        (-1, -1),
        (0, -1),
        (1, -1),
    ];
    let first = (0..(w * h) as i32)
        .map(|i| (i % w as i32, i / w as i32))
        .find(|(x, y)| on(*x, *y));
    let Some(s) = first else { return Vec::new() };
    let (mut l, mut p, mut d) = (vec![s], s, 0usize);
    for _ in 0..4 * w * h {
        // From the point behind on the left, all the way round.
        let go = (0..8).map(|k| (d + 6 + k) % 8).find(|k| {
            let t = TURN[*k];
            on(p.0 + t.0, p.1 + t.1)
        });
        let Some(k) = go else { break };
        (p, d) = ((p.0 + TURN[k].0, p.1 + TURN[k].1), k);
        if p == s {
            break;
        }
        l.push(p);
    }
    l
}
/// Leaves out the points a straight line says as well (Douglas and Peucker).
fn simple(l: &[Place], gap: f32) -> Vec<Place> {
    if l.len() < 3 {
        return l.to_vec();
    }
    let (a, b) = (l[0], l[l.len() - 1]);
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let long = dx.hypot(dy);
    let off = |p: &Place| {
        let (x, y) = (p[0] - a[0], p[1] - a[1]);
        if long < 1e-6 {
            x.hypot(y)
        } else {
            (x * dy - y * dx).abs() / long
        }
    };
    let (i, far) = (1..l.len() - 1)
        .map(|i| (i, off(&l[i])))
        .fold((0, 0.0), |m, x| if x.1 > m.1 { x } else { m });
    if far <= gap {
        return vec![a, b];
    }
    let mut out = simple(&l[..=i], gap);
    out.pop();
    out.extend(simple(&l[i..], gap));
    out
}

/// Triangles over points (Bowyer and Watson).
fn triangles(p: &[Place]) -> Vec<[usize; 3]> {
    let n = p.len();
    let mut all = p.to_vec();
    all.extend([[-20.0, -20.0], [20.0, -20.0], [0.0, 30.0]]);
    let holds = |t: &[usize; 3], q: Place| {
        let [a, b, c] = t.map(|i| all[i].map(f64::from));
        let q = q.map(f64::from);
        let (ax, ay) = (a[0] - q[0], a[1] - q[1]);
        let (bx, by) = (b[0] - q[0], b[1] - q[1]);
        let (cx, cy) = (c[0] - q[0], c[1] - q[1]);
        let det = (ax * ax + ay * ay) * (bx * cy - cx * by)
            - (bx * bx + by * by) * (ax * cy - cx * ay)
            + (cx * cx + cy * cy) * (ax * by - bx * ay);
        let side = (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0]);
        det * side.signum() > 0.0
    };
    let mut t = vec![[n, n + 1, n + 2]];
    for (i, q) in p.iter().enumerate() {
        let (out, keep): (Vec<_>, Vec<_>) = t.into_iter().partition(|t| holds(t, *q));
        t = keep;
        let sides = |t: &[usize; 3]| [(t[0], t[1]), (t[1], t[2]), (t[2], t[0])];
        for (k, x) in out.iter().enumerate() {
            for (a, b) in sides(x) {
                let shared = out
                    .iter()
                    .enumerate()
                    .any(|(j, y)| j != k && sides(y).iter().any(|s| *s == (a, b) || *s == (b, a)));
                if !shared {
                    t.push([a, b, i]);
                }
            }
        }
    }
    t.retain(|t| t.iter().all(|i| *i < n));
    t
}

fn to_lab(p: [f32; 3]) -> [f32; 3] {
    let c = p.map(|v| {
        if v <= 0.04045 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    });
    let l = (0.412_221_47 * c[0] + 0.536_332_55 * c[1] + 0.051_445_995 * c[2]).cbrt();
    let m = (0.211_903_5 * c[0] + 0.680_699_5 * c[1] + 0.107_396_96 * c[2]).cbrt();
    let s = (0.088_302_46 * c[0] + 0.281_718_85 * c[1] + 0.629_978_7 * c[2]).cbrt();
    [
        0.210_454_26 * l + 0.793_617_8 * m - 0.004_072_047 * s,
        1.977_998_5 * l - 2.428_592_2 * m + 0.450_593_7 * s,
        0.025_904_037 * l + 0.782_771_77 * m - 0.808_675_77 * s,
    ]
}
/// Groups that differ to the eye: more than asked at first, then the two nearest become one until enough are left.
/// A wide grey ground would otherwise take most of the places for itself.
fn apart(lab: &[[f32; 3]], k: usize) -> (Vec<[f32; 3]>, Vec<usize>) {
    let (mut c, mut of) = cut::k_means(lab, k * 3, 10);
    let mut n: Vec<f32> = vec![0.0; c.len()];
    for o in &of {
        n[*o] += 1.0;
    }
    let far = |a: [f32; 3], b: [f32; 3]| (0..3).map(|i| (a[i] - b[i]).powi(2)).sum::<f32>();
    while n.iter().filter(|n| **n > 0.0).count() > k {
        let pairs = (0..c.len()).flat_map(|a| (a + 1..c.len()).map(move |b| (a, b)));
        let near = pairs
            .filter(|(a, b)| n[*a] > 0.0 && n[*b] > 0.0)
            .min_by(|x, y| far(c[x.0], c[x.1]).total_cmp(&far(c[y.0], c[y.1])));
        let Some((a, b)) = near else { break };
        let all = n[a] + n[b];
        c[a] = std::array::from_fn(|i| (c[a][i] * n[a] + c[b][i] * n[b]) / all);
        (n[a], n[b]) = (all, 0.0);
        for o in &mut of {
            if *o == b {
                *o = a;
            }
        }
    }
    (c, of)
}
/// The colours that count, each with its share and a place where it is seen.
fn palette(w: usize, h: usize, px: &[[f32; 3]], on: &[bool], k: usize) -> Vec<Swatch> {
    let ids: Vec<usize> = (0..px.len()).filter(|i| on[*i]).collect();
    let lab: Vec<[f32; 3]> = ids.iter().map(|i| to_lab(px[*i])).collect();
    let (centres, of) = apart(&lab, k);
    let mut l: Vec<Swatch> = (0..centres.len())
        .filter_map(|c| {
            let own: Vec<usize> = (0..ids.len())
                .filter(|i| of[*i] == c)
                .map(|i| ids[i])
                .collect();
            if own.is_empty() {
                return None;
            }
            let mean: [f32; 3] = std::array::from_fn(|a| {
                own.iter().map(|i| px[*i][a]).sum::<f32>() / own.len() as f32
            });
            // Where it lies thickest: a swatch must leave from a place that has its colour.
            let mut here = vec![0.0; w * h];
            for i in &own {
                here[*i] = 1.0;
            }
            let thick = blur(w, h, &here, w.max(h) / 40 + 1);
            // Between two places as thick, the one nearer to the middle: a corner may be out of the frame of the film.
            let inner = |i: usize| {
                let [x, y] = spot(i, w, h);
                thick[i] * (1.25 - (x - 0.5).hypot(y - 0.5))
            };
            let at = own
                .iter()
                .copied()
                .max_by(|a, b| inner(*a).total_cmp(&inner(*b)))?;
            let [r, g, b] = mean.map(|v| (v * 255.0).round() as u8);
            Some(Swatch {
                hex: format!("#{r:02X}{g:02X}{b:02X}"),
                percent: (own.len() as f32 / ids.len() as f32 * 1000.0).round() / 10.0,
                at: spot(at, w, h),
            })
        })
        .collect();
    l.sort_by(|a, b| b.percent.total_cmp(&a.percent));
    l
}
fn round(v: f32) -> f32 {
    (v * 1e4).round() / 1e4
}
fn spot(i: usize, w: usize, h: usize) -> Place {
    [
        round(((i % w) as f32 + 0.5) / w as f32),
        round(((i / w) as f32 + 0.5) / h as f32),
    ]
}

/// Three places for a panel, the emptiest first. Never over what must stay in sight.
fn quiet(w: usize, h: usize, busy: &[f32], on: &[bool], never: &[Area]) -> Vec<Quiet> {
    const N: usize = 48;
    let mut cost = [[0.0f32; N]; N];
    for i in 0..w * h {
        let (x, y) = (i % w * N / w, i / w * N / h);
        cost[y][x] += busy[i].min(0.6) + if on[i] { 1.2 } else { 0.0 };
    }
    let cell = (w * h) as f32 / (N * N) as f32;
    let (pw, ph) = (N * 24 / 100, N * 36 / 100);
    let mut l: Vec<Quiet> = Vec::new();
    for y in 1..N - ph {
        for x in 1..N - pw {
            let r = [x, y, pw, ph].map(|v| v as f32 / N as f32);
            if never.iter().any(|n| crosses(*n, r)) {
                continue;
            }
            let s: f32 = (y..y + ph)
                .map(|b| cost[b][x..x + pw].iter().sum::<f32>())
                .sum();
            l.push(Quiet {
                area: r.map(round),
                busy: round(s / cell / (pw * ph) as f32),
            });
        }
    }
    l.sort_by(|a, b| a.busy.total_cmp(&b.busy));
    let mut best: Vec<Quiet> = Vec::new();
    for q in l {
        if best.len() < 3 && best.iter().all(|b| !crosses(b.area, q.area)) {
            best.push(q);
        }
    }
    best
}
fn crosses(a: Area, b: Area) -> bool {
    a[0] < b[0] + b[2] && b[0] < a[0] + a[2] && a[1] < b[1] + b[3] && b[1] < a[1] + a[3]
}

/// The point of the subject nearest to a place.
fn nearest(w: usize, h: usize, on: &[bool], p: Place) -> Place {
    let (x, y) = (p[0] * w as f32 - 0.5, p[1] * h as f32 - 0.5);
    let far = |i: &usize| ((i % w) as f32 - x).powi(2) + ((i / w) as f32 - y).powi(2);
    let best = (0..w * h)
        .filter(|i| on[*i])
        .min_by(|a, b| far(a).total_cmp(&far(b)));
    best.map_or(p, |i| spot(i, w, h))
}

fn skeleton(
    ask: &StudyPicture,
    w: usize,
    h: usize,
    on: &[bool],
    said: &mut Vec<String>,
) -> Option<Skeleton> {
    if ask.joints.is_empty() {
        return None;
    }
    let mut joints = ask.joints.clone();
    for (name, p) in &mut joints {
        let i =
            ((p[1] * h as f32) as usize).min(h - 1) * w + ((p[0] * w as f32) as usize).min(w - 1);
        if !on[i] {
            let q = nearest(w, h, on, *p);
            if (q[0] - p[0]).hypot(q[1] - p[1]) > 0.03 {
                said.push(format!(
                    "The joint {name} was off the subject: moved to its edge. Look at reperes.jpg."
                ));
            }
            *p = q;
        }
    }
    let known = |n: &str| joints.contains_key(n);
    let bones: Vec<[String; 2]> = if ask.bones.is_empty() {
        let l = BONES.iter().filter(|(a, b)| known(a) && known(b));
        l.map(|(a, b)| [(*a).to_owned(), (*b).to_owned()]).collect()
    } else {
        ask.bones
            .iter()
            .filter(|b| known(&b[0]) && known(&b[1]))
            .cloned()
            .collect()
    };
    let mut angles = Vec::new();
    for (name, p) in &joints {
        let ends: Vec<Place> = bones
            .iter()
            .filter_map(|[a, b]| {
                if a == name {
                    Some(b)
                } else if b == name {
                    Some(a)
                } else {
                    None
                }
            })
            .map(|o| joints[o])
            .collect();
        // Two bones make an angle; more than two make a crossroads.
        if let [a, b] = ends[..] {
            let ray = |q: Place| ((q[1] - p[1]) * h as f32).atan2((q[0] - p[0]) * w as f32);
            let d = (ray(a) - ray(b)).to_degrees().rem_euclid(360.0);
            angles.push(Angle {
                joint: name.clone(),
                degrees: d.min(360.0 - d).round(),
            });
        }
    }
    Some(Skeleton {
        joints,
        bones,
        angles,
    })
}

/// Digits of three points by five, for the marks of the sheet.
fn digits(img: &mut RgbImage, x: u32, y: u32, n: u32, c: Dot<u8>) {
    const D: [u16; 10] = [
        0b111_101_101_101_111,
        0b010_110_010_010_111,
        0b111_001_111_100_111,
        0b111_001_111_001_111,
        0b101_101_111_001_001,
        0b111_100_111_001_111,
        0b111_100_111_101_111,
        0b111_001_010_010_010,
        0b111_101_111_101_111,
        0b111_101_111_001_111,
    ];
    for (k, d) in n.to_string().bytes().enumerate() {
        for b in 0..15u32 {
            if D[(d - b'0') as usize] >> (14 - b) & 1 == 1 {
                for s in 0..9 {
                    let (px, py) = (x + k as u32 * 12 + b % 3 * 3 + s % 3, y + b / 3 * 3 + s / 3);
                    if px < img.width() && py < img.height() {
                        img.put_pixel(px, py, c);
                    }
                }
            }
        }
    }
}
fn stroke(img: &mut RgbImage, a: Place, b: Place, wide: i32, c: Dot<u8>) {
    let (w, h) = (img.width() as f32, img.height() as f32);
    let n = ((b[0] - a[0]).abs() * w)
        .max((b[1] - a[1]).abs() * h)
        .ceil()
        .max(1.0);
    for i in 0..=n as u32 {
        let t = i as f32 / n;
        let (x, y) = (
            (a[0] + (b[0] - a[0]) * t) * w,
            (a[1] + (b[1] - a[1]) * t) * h,
        );
        for dy in -(wide / 2)..=wide / 2 {
            for dx in -(wide / 2)..=wide / 2 {
                let (px, py) = (x as i32 + dx, y as i32 + dy);
                if px >= 0 && py >= 0 && px < img.width() as i32 && py < img.height() as i32 {
                    img.put_pixel(px as u32, py as u32, c);
                }
            }
        }
    }
}
/// What an AI looks at to judge the study: the picture with its marks, the subject alone, the mesh and the bones.
fn sheet(p: &RgbImage, subject: &RgbaImage, s: &PictureStudy) -> RgbImage {
    let k = (640.0 / p.width() as f32).min(860.0 / p.height() as f32);
    let (w, h) = (
        (p.width() as f32 * k) as u32,
        (p.height() as f32 * k) as u32,
    );
    let small = |i: &RgbImage| imageops::resize(i, w, h, imageops::FilterType::Triangle);
    let mut a = small(p);
    for t in 1..10 {
        let v = t as f32 / 10.0;
        let c = Dot(if t == 5 {
            [255, 210, 0]
        } else {
            [255, 255, 255]
        });
        for x in (0..w).step_by(4) {
            a.put_pixel(x, (v * h as f32) as u32, c);
        }
        for y in (0..h).step_by(4) {
            a.put_pixel((v * w as f32) as u32, y, c);
        }
        digits(
            &mut a,
            (v * w as f32) as u32 + 3,
            4,
            t * 10,
            Dot([255, 210, 0]),
        );
        digits(
            &mut a,
            4,
            (v * h as f32) as u32 + 3,
            t * 10,
            Dot([255, 210, 0]),
        );
    }
    let cream = RgbImage::from_fn(p.width(), p.height(), |x, y| {
        let q = subject.get_pixel(x, y).0;
        let ground = if (x / 24 + y / 24) % 2 == 0 {
            205.0
        } else {
            235.0
        };
        let v = f32::from(q[3]) / 255.0;
        Dot([0, 1, 2].map(|c| (f32::from(q[c]) * v + ground * (1.0 - v)) as u8))
    });
    let b = small(&cream);
    let mut c = small(p);
    for q in c.pixels_mut() {
        q.0 = q.0.map(|v| v / 4);
    }
    for t in &s.mesh.triangles {
        for (i, j) in [(0, 1), (1, 2), (2, 0)] {
            stroke(
                &mut c,
                s.mesh.points[t[i]],
                s.mesh.points[t[j]],
                1,
                Dot([120, 190, 210]),
            );
        }
    }
    for f in &s.features {
        let [x, y, l, m] = f.area;
        let q = [[x, y], [x + l, y], [x + l, y + m], [x, y + m]];
        for i in 0..4 {
            stroke(&mut c, q[i], q[(i + 1) % 4], 2, Dot([255, 210, 0]));
        }
    }
    if let Some(k) = &s.skeleton {
        for [i, j] in &k.bones {
            stroke(&mut c, k.joints[i], k.joints[j], 3, Dot([255, 255, 255]));
        }
        for p in k.joints.values() {
            stroke(&mut c, *p, *p, 9, Dot([255, 90, 60]));
        }
    }
    let mut out = RgbImage::from_pixel(w * 3 + 24, h, Dot([24, 24, 24]));
    for (i, x) in [a, b, c].iter().enumerate() {
        imageops::replace(&mut out, x, i64::from(i as u32 * (w + 12)), 0);
    }
    out
}

fn check(ask: &StudyPicture) -> Result<(), CoreError> {
    let boxes = ask
        .subject
        .iter()
        .chain(&ask.face)
        .chain(ask.features.iter().map(|f| &f.area));
    let points = ask.keep.iter().chain(&ask.leave).chain(ask.joints.values());
    let fine = |v: &f32| (0.0..=1.0).contains(v);
    let boxes_fit = boxes.into_iter().all(|b| {
        b.iter().all(fine)
            && b[2] > 0.0
            && b[3] > 0.0
            && b[0] + b[2] <= 1.001
            && b[1] + b[3] <= 1.001
    });
    if !boxes_fit || !points.into_iter().all(|p| p.iter().all(fine)) {
        return Err(bad(l(
            "Les places se disent de 0 à 1 : une zone est [x, y, largeur, hauteur], depuis le coin en haut à gauche.",
            "Places go from 0 to 1: an area is [x, y, width, height], from the top left corner.",
        )));
    }
    Ok(())
}

/// Reads the picture at `ask.path` of the project in `dir`, and leaves what it found in `medias/<name>/`.
pub fn study(dir: &Path, ask: &StudyPicture) -> Result<PictureStudy, CoreError> {
    check(ask)?;
    let inside = Path::new(&ask.path);
    if !inside
        .components()
        .all(|c| matches!(c, Component::Normal(_) | Component::CurDir))
    {
        return Err(bad(l(
            "L’image doit être dans le projet.",
            "The picture must be in the project.",
        )));
    }
    let file = dir.join(inside);
    let read = image::open(&file).map_err(|e| {
        let n = &ask.path;
        bad(dis!(
            "Cette image ne s’ouvre pas : {n} ({e})",
            "This picture does not open: {n} ({e})"
        ))
    })?;
    let read = if read.width().max(read.height()) > LARGE {
        read.resize(LARGE, LARGE, imageops::FilterType::Lanczos3)
    } else {
        read
    };
    if read.width().min(read.height()) < 32 {
        return Err(bad(l(
            "Cette image est trop petite.",
            "This picture is too small.",
        )));
    }
    let mut said = Vec::new();
    let (p, own) = (read.to_rgb8(), read.to_rgba8());
    let (w, h) = (p.width() as usize, p.height() as usize);
    let k = (SMALL as f32 / w.max(h) as f32).min(1.0);
    let (sw, sh) = (
        ((w as f32 * k) as usize).max(8),
        ((h as f32 * k) as usize).max(8),
    );
    let small = imageops::resize(&p, sw as u32, sh as u32, imageops::FilterType::Triangle);
    let px = floats(&small);

    // A picture already cut out keeps its own edge.
    let clear = own.pixels().filter(|q| q.0[3] < 128).count() as f32 / (w * h) as f32;
    let already = clear > 0.02;
    let mut on: Vec<bool>;
    let alpha: Vec<f32>;
    if already {
        alpha = own.pixels().map(|q| f32::from(q.0[3]) / 255.0).collect();
        on = (0..sw * sh)
            .map(|i| alpha[(i / sw * h / sh) * w + i % sw * w / sw] > 0.5)
            .collect();
    } else {
        let area = ask.subject.unwrap_or([0.06, 0.06, 0.88, 0.88]);
        let near = |l: &[Place], q: Place| {
            l.iter().any(|p| {
                ((p[0] - q[0]) * sw as f32).hypot((p[1] - q[1]) * sh as f32)
                    < sw.max(sh) as f32 * 0.015
            })
        };
        let known: Vec<Known> = (0..sw * sh)
            .map(|i| {
                let q = spot(i, sw, sh);
                if near(&ask.keep, q) {
                    Known::Subject
                } else if near(&ask.leave, q) || !holds(area, q) {
                    Known::Behind
                } else {
                    Known::Maybe
                }
            })
            .collect();
        let behind = known.iter().filter(|k| **k == Known::Behind).count();
        if behind * 50 < known.len() {
            return Err(bad(l(
                "Rien ne dit ce qui est derrière le sujet : resserre « subject », ou donne des points dans « leave ».",
                "Nothing says what is behind the subject: make `subject` tighter, or give points in `leave`.",
            )));
        }
        let rgb = Rgb {
            w: sw,
            h: sh,
            px: px.clone(),
        };
        on = cut::cut(&rgb, &known);
        // Crumbs go; so do the pinholes inside.
        let (of, sizes) = cut::islands(sw, sh, &on);
        let most = sizes.iter().copied().max().unwrap_or(0);
        let shown = |i: usize| known[i] == Known::Subject;
        let kept: Vec<bool> = (1..=sizes.len())
            .map(|k| {
                sizes[k - 1] * 25 >= most || (0..on.len()).any(|i| of[i] == k as u32 && shown(i))
            })
            .collect();
        for (o, k) in on.iter_mut().zip(&of) {
            *o = *k > 0 && kept[*k as usize - 1];
        }
        let not: Vec<bool> = on.iter().map(|o| !o).collect();
        let (of, sizes) = cut::islands(sw, sh, &not);
        for (o, k) in on.iter_mut().zip(&of) {
            *o |= *k > 0 && sizes[*k as usize - 1] * 700 < sw * sh;
        }
        alpha = soften(&p, &on, sw, sh);
    }
    let covers = on.iter().filter(|o| **o).count() as f32 / on.len() as f32;
    if covers < 0.004 {
        return Err(bad(l(
            "Le sujet ne se détache pas. Dis où il est avec « subject », et montre-le avec des points dans « keep ».",
            "The subject does not stand out. Say where it is with `subject`, and show it with points in `keep`.",
        )));
    }

    let name = ask.name.as_deref().map(slugify).filter(|n| !n.is_empty());
    let name =
        name.unwrap_or_else(|| slugify(&inside.file_stem().unwrap_or_default().to_string_lossy()));
    let name = if name.is_empty() {
        "image".to_owned()
    } else {
        name
    };
    let place = format!("medias/{name}");
    let to = dir.join("medias").join(&name);
    std::fs::create_dir_all(&to).map_err(lost)?;

    // The colours of the edge hold a little of what was behind: they are taken from the subject beside them.
    let full = floats(&p);
    let sure: Vec<f32> = alpha
        .iter()
        .map(|a| if *a > 0.97 { 1.0 } else { 0.0 })
        .collect();
    let near = if already {
        full.clone()
    } else {
        fill(w, h, &full, &sure)
    };
    let bytes = |c: [f32; 3]| c.map(|v| (v.clamp(0.0, 1.0) * 255.0).round() as u8);
    let subject = RgbaImage::from_fn(w as u32, h as u32, |x, y| {
        let i = y as usize * w + x as usize;
        let a = alpha[i];
        let c = std::array::from_fn(|k| full[i][k] * a + near[i][k] * (1.0 - a));
        let [r, g, b] = if a > 0.97 {
            p.get_pixel(x, y).0
        } else {
            bytes(c)
        };
        Rgba([r, g, b, (a * 255.0).round() as u8])
    });
    let flat = RgbaImage::from_fn(w as u32, h as u32, |x, y| {
        Rgba([255, 255, 255, subject.get_pixel(x, y).0[3]])
    });
    // What is behind, the hole filled by what surrounds it: the subject may then move in front.
    let wide = blur(w, h, &alpha, w.max(h) / 200 + 2);
    let free: Vec<f32> = wide
        .iter()
        .map(|a| if *a < 0.01 { 1.0 } else { 0.0 })
        .collect();
    let back = fill(w, h, &full, &free);
    let back = RgbImage::from_fn(w as u32, h as u32, |x, y| {
        Dot(bytes(back[y as usize * w + x as usize]))
    });

    let g: Vec<f32> = full.iter().map(|c| light(*c)).collect();
    let e = edges(w, h, &g);
    let mut strong: Vec<f32> = e
        .iter()
        .zip(&alpha)
        .filter(|(e, a)| **e > 0.0 && **a > 0.5)
        .map(|x| *x.0)
        .collect();
    strong.sort_by(f32::total_cmp);
    let top = strong
        .get(strong.len() * 9 / 10)
        .copied()
        .unwrap_or(1.0)
        .max(0.05);
    let lines = RgbaImage::from_fn(w as u32, h as u32, |x, y| {
        let i = y as usize * w + x as usize;
        let v = ((e[i] / top - 0.18) / 0.82).clamp(0.0, 1.0) * alpha[i];
        Rgba([255, 255, 255, (v * 255.0) as u8])
    });

    let (of, sizes) = cut::islands(sw, sh, &on);
    let most = sizes.iter().copied().max().unwrap_or(0);
    let mut order: Vec<usize> = (1..=sizes.len())
        .filter(|k| sizes[k - 1] * 20 >= most)
        .collect();
    order.sort_by_key(|k| std::cmp::Reverse(sizes[k - 1]));
    let outlines: Vec<Vec<Place>> = order
        .iter()
        .map(|k| {
            let is = |x: i32, y: i32| {
                x >= 0
                    && y >= 0
                    && x < sw as i32
                    && y < sh as i32
                    && of[y as usize * sw + x as usize] == *k as u32
            };
            let l: Vec<Place> = around(sw, sh, &is)
                .iter()
                .map(|(x, y)| [(*x as f32 + 0.5) / sw as f32, (*y as f32 + 0.5) / sh as f32])
                .collect();
            simple(&l, 0.0022).iter().map(|p| p.map(round)).collect()
        })
        .collect();

    let on_at = |p: Place| {
        let (x, y) = ((p[0] * sw as f32) as usize, (p[1] * sh as f32) as usize);
        on[y.min(sh - 1) * sw + x.min(sw - 1)]
    };
    // Points on the outline, then on the strongest lines inside, then wherever it is still bare.
    let gs: Vec<f32> = px.iter().map(|c| light(*c)).collect();
    let es = edges(sw, sh, &gs);
    let ratio = sw as f32 / sh as f32;
    let apart = |a: Place, b: Place| ((a[0] - b[0]) * ratio).hypot(a[1] - b[1]);
    let gap = (covers * ratio / MESH as f32).sqrt() * 0.95;
    let mut points: Vec<Place> = Vec::new();
    let mut add = |q: Place, gap: f32| {
        if points.len() < MESH && points.iter().all(|p| apart(*p, q) > gap) {
            points.push(q.map(round));
        }
    };
    for l in &outlines {
        for q in l {
            add(*q, gap * 0.75);
        }
    }
    let mut inner: Vec<usize> = (0..sw * sh).filter(|i| on[*i] && es[*i] > 0.0).collect();
    inner.sort_by(|a, b| es[*b].total_cmp(&es[*a]));
    for i in inner.iter().take(6000) {
        add(spot(*i, sw, sh), gap);
    }
    for i in (0..sw * sh).step_by(7).filter(|i| on[*i]) {
        add(spot(i, sw, sh), gap * 1.25);
    }
    let mut tri = triangles(&points);
    let mid = |a: Place, b: Place| [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0];
    tri.retain(|t| {
        let [a, b, c] = t.map(|i| points[i]);
        let g = [(a[0] + b[0] + c[0]) / 3.0, (a[1] + b[1] + c[1]) / 3.0];
        on_at(g)
            && [mid(a, b), mid(b, c), mid(c, a)]
                .iter()
                .filter(|m| on_at(**m))
                .count()
                >= 2
    });

    let xs = |f: &dyn Fn(usize) -> usize| {
        let l = (0..on.len()).filter(|i| on[*i]).map(f);
        l.fold((usize::MAX, 0), |m, v| (m.0.min(v), m.1.max(v + 1)))
    };
    let ((x0, x1), (y0, y1)) = (xs(&|i| i % sw), xs(&|i| i / sw));
    let area = [
        x0 as f32 / sw as f32,
        y0 as f32 / sh as f32,
        (x1 - x0) as f32 / sw as f32,
        (y1 - y0) as f32 / sh as f32,
    ];
    for (side, out) in [
        ("left", x0 == 0),
        ("top", y0 == 0),
        ("right", x1 == sw),
        ("bottom", y1 == sh),
    ] {
        if out && !already {
            said.push(format!("The subject leaves the picture on the {side} side: do not show that edge in the open."));
        }
    }
    let skeleton = skeleton(ask, sw, sh, &on, &mut said);
    let all = vec![true; on.len()];
    let whole = !already && ask.palette_of.as_deref() != Some("subject");
    let palette = palette(
        sw,
        sh,
        &px,
        if whole { &all } else { &on },
        usize::from(ask.colors.unwrap_or(6).clamp(2, 12)),
    );
    let mut features = Vec::new();
    for f in &ask.features {
        let [x, y, l, m] = f.area;
        let (cw, ch) = (
            ((l * w as f32) as u32).max(8),
            ((m * h as f32) as u32).max(8),
        );
        let c =
            imageops::crop_imm(&p, (x * w as f32) as u32, (y * h as f32) as u32, cw, ch).to_image();
        // A detail is made to be seen large.
        let up = (900.0 / cw.max(ch) as f32).clamp(1.0, 4.0);
        let c = imageops::resize(
            &c,
            (cw as f32 * up) as u32,
            (ch as f32 * up) as u32,
            imageops::FilterType::CatmullRom,
        );
        let file = format!("detail-{}.png", slugify(&f.name));
        c.save(to.join(&file)).map_err(lost)?;
        features.push(Feature {
            name: f.name.clone(),
            area: f.area,
            file: Some(format!("{place}/{file}")),
        });
    }
    let never: Vec<Area> = ask.face.into_iter().collect();
    let busy = blur(sw, sh, &es, 3);
    let quiet = quiet(sw, sh, &busy, &on, &never);

    subject.save(to.join("sujet.png")).map_err(lost)?;
    flat.save(to.join("silhouette.png")).map_err(lost)?;
    lines.save(to.join("traits.png")).map_err(lost)?;
    back.save(to.join("fond.png")).map_err(lost)?;
    let study = PictureStudy {
        folder: place,
        width: w as u32,
        height: h as u32,
        subject: area.map(round),
        covers: round(covers),
        outlines,
        mesh: Mesh {
            points,
            triangles: tri,
        },
        skeleton,
        palette,
        features,
        face: ask.face,
        quiet,
        said,
    };
    sheet(&p, &subject, &study)
        .save(to.join("reperes.jpg"))
        .map_err(lost)?;
    let text = serde_json::to_string(&study).map_err(lost)?;
    std::fs::write(to.join("etude.json"), text).map_err(lost)?;
    Ok(study)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_picture_gives_its_subject_its_mesh_and_its_colours() {
        let d = std::env::temp_dir().join(format!("ms-study-{}", std::process::id()));
        std::fs::create_dir_all(d.join("medias")).unwrap();
        let p = RgbImage::from_fn(300, 240, |x, y| {
            let on = (x as f32 - 150.0).hypot(y as f32 - 125.0) < 70.0;
            let grain = ((x * 7 + y * 13) % 9) as u8;
            Dot(if on {
                [200, 60 + grain, 40]
            } else {
                [40, 70, 140 + grain]
            })
        });
        p.save(d.join("medias/rond.png")).unwrap();
        let mut ask = StudyPicture {
            path: "medias/rond.png".into(),
            subject: Some([0.2, 0.15, 0.6, 0.72]),
            face: Some([0.4, 0.3, 0.2, 0.2]),
            colors: Some(2),
            ..StudyPicture::default()
        };
        for (n, p) in [
            ("head", [0.5, 0.3]),
            ("neck", [0.5, 0.5]),
            ("pelvis", [0.7, 0.5]),
        ] {
            ask.joints.insert(n.into(), p);
        }
        ask.features.push(Feature {
            name: "Le bord".into(),
            area: [0.3, 0.3, 0.1, 0.1],
            file: None,
        });
        let s = study(&d, &ask).unwrap();
        let truth = std::f32::consts::PI * 70.0 * 70.0 / (300.0 * 240.0);
        assert!((s.covers - truth).abs() < 0.01, "{} for {truth}", s.covers);
        assert_eq!(s.outlines.len(), 1);
        assert!(s.mesh.points.len() > 60 && s.mesh.triangles.len() > s.mesh.points.len());
        assert!(s.palette[0].hex.starts_with("#28") && s.palette[1].percent < 25.0);
        let k = s.skeleton.unwrap();
        assert_eq!(
            (
                k.bones.len(),
                k.angles[0].joint.as_str(),
                k.angles[0].degrees
            ),
            (2, "neck", 90.0)
        );
        assert!(s
            .quiet
            .iter()
            .all(|q| !crosses(q.area, [0.4, 0.3, 0.2, 0.2])));
        let cut = image::open(d.join("medias/rond/sujet.png"))
            .unwrap()
            .to_rgba8();
        assert_eq!(
            (cut.get_pixel(150, 125).0[3], cut.get_pixel(10, 10).0[3]),
            (255, 0)
        );
        // The subject is the picture itself, point for point.
        assert_eq!(cut.get_pixel(150, 125).0[..3], p.get_pixel(150, 125).0);
        assert!(d.join("medias/rond/detail-le-bord.png").is_file());
        assert!(study(
            &d,
            &StudyPicture {
                path: "../x.png".into(),
                ..StudyPicture::default()
            }
        )
        .is_err());
        std::fs::remove_dir_all(d).unwrap();
    }
}
