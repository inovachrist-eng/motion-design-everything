//! Cuts a subject out of a picture. Two mixtures of colours, one for the subject and one for what is behind it, then
//! the cheapest border between the two (GrabCut, Rother and others, 2004). The computer needs no model for it: whoever
//! looks at the picture says roughly where the subject is.

/// Colours from 0 to 1, row after row.
pub struct Rgb {
    pub w: usize,
    pub h: usize,
    pub px: Vec<[f32; 3]>,
}

/// What is known before looking.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Known {
    Subject,
    Behind,
    Maybe,
}

const PARTS: usize = 5;
const TURNS: usize = 6;
/// How much a border costs where nothing changes in the picture.
const GAMMA: f32 = 50.0;
const TINY: f32 = 1e-3;
const AROUND: [(i32, i32); 8] = [
    (-1, -1),
    (0, -1),
    (1, -1),
    (-1, 0),
    (1, 0),
    (-1, 1),
    (0, 1),
    (1, 1),
];

fn square(a: [f32; 3], b: [f32; 3]) -> f32 {
    (0..3).map(|k| (a[k] - b[k]).powi(2)).sum()
}

/// Groups of colours, always the same for the same picture.
pub fn k_means(px: &[[f32; 3]], k: usize, turns: usize) -> (Vec<[f32; 3]>, Vec<usize>) {
    if px.is_empty() {
        return (Vec::new(), Vec::new());
    }
    let mean = |l: &mut dyn Iterator<Item = [f32; 3]>| {
        let (mut s, mut n) = ([0.0f32; 3], 0.0f32);
        for p in l {
            for c in 0..3 {
                s[c] += p[c];
            }
            n += 1.0;
        }
        (n > 0.0).then(|| s.map(|v| v / n))
    };
    let mut centres = vec![mean(&mut px.iter().copied()).unwrap_or_default()];
    let mut far: Vec<f32> = px.iter().map(|p| square(*p, centres[0])).collect();
    while centres.len() < k {
        // The farthest among many, but not a lone spot: the one that takes the most distance away from the others.
        let step = (px.len() / 64).max(1);
        let gain = |c: [f32; 3]| -> f32 {
            let l = px.iter().zip(&far).step_by((px.len() / 2000).max(1));
            l.map(|(p, d)| (d - square(*p, c)).max(0.0)).sum()
        };
        let best = (0..px.len())
            .step_by(step)
            .map(|i| (gain(px[i]), i))
            .fold((0.0, 0), |a, b| if b.0 > a.0 { b } else { a });
        if best.0 <= 0.0 {
            break;
        }
        let c = px[best.1];
        for (d, p) in far.iter_mut().zip(px) {
            *d = d.min(square(*p, c));
        }
        centres.push(c);
    }
    let mut of = vec![0; px.len()];
    for _ in 0..turns {
        for (o, p) in of.iter_mut().zip(px) {
            *o = (0..centres.len())
                .min_by(|a, b| square(*p, centres[*a]).total_cmp(&square(*p, centres[*b])))
                .unwrap_or(0);
        }
        for (i, c) in centres.iter_mut().enumerate() {
            let mut own = px.iter().zip(&of).filter(|x| *x.1 == i).map(|x| *x.0);
            if let Some(m) = mean(&mut own) {
                *c = m;
            }
        }
    }
    (centres, of)
}

/// One cloud of colours.
struct Part {
    mean: [f32; 3],
    /// Inverse of its spread, and the logarithm of its weight over the size of that spread.
    inv: [[f32; 3]; 3],
    log: f32,
}
fn parts(px: &[[f32; 3]]) -> Vec<Part> {
    let (centres, of) = k_means(px, PARTS, 6);
    let n = px.len() as f32;
    (0..centres.len())
        .filter_map(|i| {
            let own: Vec<&[f32; 3]> = px
                .iter()
                .zip(&of)
                .filter(|x| *x.1 == i)
                .map(|x| x.0)
                .collect();
            if own.is_empty() {
                return None;
            }
            let (m, weight) = (centres[i], own.len() as f32 / n);
            let mut c = [[0.0f32; 3]; 3];
            for p in &own {
                for a in 0..3 {
                    for b in 0..3 {
                        c[a][b] += (p[a] - m[a]) * (p[b] - m[b]) / own.len() as f32;
                    }
                }
            }
            // A flat colour has no spread: it is given the smallest one the eye sees.
            for (a, line) in c.iter_mut().enumerate() {
                line[a] += 2e-4;
            }
            let cof = |a: usize, b: usize| {
                let (r, s) = ((a + 1) % 3, (a + 2) % 3);
                let (t, u) = ((b + 1) % 3, (b + 2) % 3);
                c[r][t] * c[s][u] - c[r][u] * c[s][t]
            };
            let det = (0..3).map(|b| c[0][b] * cof(0, b)).sum::<f32>().max(1e-14);
            let mut inv = [[0.0; 3]; 3];
            for (a, line) in inv.iter_mut().enumerate() {
                for (b, v) in line.iter_mut().enumerate() {
                    *v = cof(b, a) / det;
                }
            }
            Some(Part {
                mean: m,
                inv,
                log: weight.ln() - 0.5 * det.ln(),
            })
        })
        .collect()
}
/// How badly a colour fits a mixture.
fn misfit(parts: &[Part], p: [f32; 3]) -> f32 {
    let best = parts.iter().map(|g| {
        let d = [p[0] - g.mean[0], p[1] - g.mean[1], p[2] - g.mean[2]];
        let m: f32 = (0..3)
            .map(|a| d[a] * (0..3).map(|b| g.inv[a][b] * d[b]).sum::<f32>())
            .sum();
        0.5 * m - g.log
    });
    best.fold(f32::MAX, f32::min)
}

/// The cheapest border: `pull` above 0 wants to be subject, below 0 wants to be behind. True: subject.
fn border(w: usize, h: usize, mut hold: Vec<[f32; 8]>, mut pull: Vec<f32>) -> Vec<bool> {
    const FAR: u32 = u32::MAX;
    let n = w * h;
    let next = |i: usize, d: usize| -> Option<usize> {
        let (x, y) = ((i % w) as i32 + AROUND[d].0, (i / w) as i32 + AROUND[d].1);
        (x >= 0 && y >= 0 && x < w as i32 && y < h as i32).then(|| y as usize * w + x as usize)
    };
    loop {
        // How far each point is from one that wants to be behind, by ways that are not full.
        let mut level = vec![FAR; n];
        let mut queue: std::collections::VecDeque<usize> =
            (0..n).filter(|i| pull[*i] < -TINY).collect();
        for i in &queue {
            level[*i] = 0;
        }
        while let Some(v) = queue.pop_front() {
            for d in 0..8 {
                if let Some(u) = next(v, d) {
                    if level[u] == FAR && hold[u][7 - d] > TINY {
                        level[u] = level[v] + 1;
                        queue.push_back(u);
                    }
                }
            }
        }
        if !(0..n).any(|i| pull[i] > TINY && level[i] != FAR) {
            return level.iter().map(|l| *l == FAR).collect();
        }
        let mut tried = vec![0usize; n];
        let mut way: Vec<(usize, usize)> = Vec::new();
        for s in 0..n {
            if level[s] == FAR {
                continue;
            }
            let mut u = s;
            way.clear();
            while pull[s] > TINY {
                if pull[u] < -TINY {
                    let most = way.iter().map(|(a, d)| hold[*a][*d]);
                    let f = most.fold(pull[s].min(-pull[u]), f32::min);
                    pull[s] -= f;
                    pull[u] += f;
                    for (a, d) in way.drain(..) {
                        hold[a][d] -= f;
                        if let Some(b) = next(a, d) {
                            hold[b][7 - d] += f;
                        }
                    }
                    u = s;
                    continue;
                }
                let go = (tried[u]..8).find_map(|d| {
                    let v = next(u, d)?;
                    (hold[u][d] > TINY && level[v] != FAR && level[v] + 1 == level[u])
                        .then_some((d, v))
                });
                if let Some((d, v)) = go {
                    tried[u] = d;
                    way.push((u, d));
                    u = v;
                } else {
                    tried[u] = 8;
                    let Some((a, d)) = way.pop() else { break };
                    tried[a] = d + 1;
                    u = a;
                }
            }
        }
    }
}

/// True where the subject is.
pub fn cut(p: &Rgb, known: &[Known]) -> Vec<bool> {
    let (w, h, n) = (p.w, p.h, p.w * p.h);
    let mut hold = vec![[0.0f32; 8]; n];
    let (mut sum, mut count) = (0.0f64, 0u32);
    for i in 0..n {
        for (d, (dx, dy)) in AROUND.iter().enumerate() {
            let (x, y) = ((i % w) as i32 + dx, (i / w) as i32 + dy);
            if x >= 0 && y >= 0 && x < w as i32 && y < h as i32 {
                let s = square(p.px[i], p.px[y as usize * w + x as usize]);
                hold[i][d] = s;
                sum += f64::from(s);
                count += 1;
            } else {
                hold[i][d] = -1.0;
            }
        }
    }
    let beta = (f64::from(count) / (2.0 * sum).max(1e-9)) as f32;
    for line in &mut hold {
        for (d, v) in line.iter_mut().enumerate() {
            let near = if AROUND[d].0 != 0 && AROUND[d].1 != 0 {
                std::f32::consts::FRAC_1_SQRT_2
            } else {
                1.0
            };
            *v = if *v < 0.0 {
                0.0
            } else {
                GAMMA * near * (-beta * *v).exp()
            };
        }
    }
    let mut subject: Vec<bool> = known.iter().map(|k| *k != Known::Behind).collect();
    for _ in 0..TURNS {
        let of = |yes: bool| -> Vec<[f32; 3]> {
            let l = p.px.iter().zip(&subject).filter(|x| *x.1 == yes);
            l.map(|x| *x.0).collect()
        };
        let (inside, outside) = (of(true), of(false));
        if inside.is_empty() || outside.is_empty() {
            break;
        }
        let (a, b) = (parts(&inside), parts(&outside));
        let pull = (0..n)
            .map(|i| match known[i] {
                Known::Subject => 1e4,
                Known::Behind => -1e4,
                Known::Maybe => misfit(&b, p.px[i]) - misfit(&a, p.px[i]),
            })
            .collect();
        let new = border(w, h, hold.clone(), pull);
        let same = new == subject;
        subject = new;
        if same {
            break;
        }
    }
    subject
}

/// Each island of `m` numbered from 1, and how large each one is.
pub fn islands(w: usize, h: usize, m: &[bool]) -> (Vec<u32>, Vec<usize>) {
    let (mut of, mut sizes) = (vec![0u32; m.len()], Vec::new());
    let mut stack = Vec::new();
    for s in 0..m.len() {
        if !m[s] || of[s] != 0 {
            continue;
        }
        let k = sizes.len() as u32 + 1;
        let mut size = 0;
        of[s] = k;
        stack.push(s);
        while let Some(i) = stack.pop() {
            size += 1;
            let (x, y) = (i % w, i / w);
            let l = [
                (x > 0).then(|| i - 1),
                (x + 1 < w).then(|| i + 1),
                (y > 0).then(|| i - w),
                (y + 1 < h).then(|| i + w),
            ];
            for j in l.into_iter().flatten() {
                if m[j] && of[j] == 0 {
                    of[j] = k;
                    stack.push(j);
                }
            }
        }
        sizes.push(size);
    }
    (of, sizes)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A disc on a ground of two colours, each with its grain.
    fn scene() -> (Rgb, Vec<bool>) {
        let (w, h) = (90, 70);
        let mut truth = Vec::new();
        let px = (0..w * h)
            .map(|i| {
                let (x, y) = ((i % w) as f32, (i / w) as f32);
                let grain = ((i * 7919) % 13) as f32 / 260.0;
                let on = (x - 45.0).hypot(y - 36.0) < 20.0;
                truth.push(on);
                if on {
                    [0.8 - grain, 0.25 + grain, 0.2]
                } else if x < 40.0 {
                    [0.2 + grain, 0.3, 0.6]
                } else {
                    [0.7, 0.75 - grain, 0.7 + grain]
                }
            })
            .collect();
        (Rgb { w, h, px }, truth)
    }

    #[test]
    fn a_subject_leaves_its_ground() {
        let (p, truth) = scene();
        let known: Vec<Known> = (0..p.px.len())
            .map(|i| {
                let (x, y) = (i % p.w, i / p.w);
                if (18..72).contains(&x) && (10..62).contains(&y) {
                    Known::Maybe
                } else {
                    Known::Behind
                }
            })
            .collect();
        let got = cut(&p, &known);
        let wrong = got.iter().zip(&truth).filter(|(a, b)| a != b).count();
        assert!(wrong < 12, "{wrong} points on the wrong side");
        let (_, sizes) = islands(p.w, p.h, &got);
        assert_eq!(sizes.len(), 1);
    }

    #[test]
    fn colours_gather_by_likeness() {
        let mut px = vec![[0.9, 0.1, 0.1]; 60];
        px.extend(vec![[0.1, 0.1, 0.9]; 30]);
        let (c, of) = k_means(&px, 2, 5);
        assert_eq!(c.len(), 2);
        assert_ne!(of[0], of[70]);
        assert_eq!(of.iter().filter(|o| **o == of[0]).count(), 60);
    }
}
