//! Des triangles : ce que la carte graphique dessine vite.
use glam::{vec3, Mat3, Quat, Vec2, Vec3};

/// Un coin de triangle. `m` choisit une des quatre matières de l'objet, `ao` dit s'il est dans un creux.
#[repr(C)]
#[derive(Clone, Copy, Debug, bytemuck::Pod, bytemuck::Zeroable)]
pub struct Sommet {
    pub p: [f32; 3],
    pub n: [f32; 3],
    pub uv: [f32; 2],
    pub ao: f32,
    pub m: u32,
}

#[derive(Clone, Default, Debug)]
pub struct Maille {
    pub s: Vec<Sommet>,
    pub i: Vec<u32>,
}

impl Maille {
    pub fn sommet(&mut self, p: Vec3, n: Vec3, uv: Vec2, m: u32) -> u32 {
        self.s.push(Sommet {
            p: p.into(),
            n: n.into(),
            uv: uv.into(),
            ao: 1.0,
            m,
        });
        self.s.len() as u32 - 1
    }
    /// Quatre coins dans l'ordre, vus de face.
    pub fn quad(&mut self, c: [Vec3; 4], m: u32) {
        let n = (c[1] - c[0]).cross(c[3] - c[0]).normalize_or(Vec3::Y);
        self.quad_doux(c.map(|p| (p, n)), m);
    }
    /// Quatre coins qui ont chacun leur normale : la lumière glisse de l'un à l'autre.
    fn quad_doux(&mut self, c: [(Vec3, Vec3); 4], m: u32) {
        let uv = [Vec2::ZERO, Vec2::X, Vec2::ONE, Vec2::Y];
        let k: Vec<u32> = (0..4)
            .map(|j| self.sommet(c[j].0, c[j].1, uv[j], m))
            .collect();
        self.i.extend([k[0], k[1], k[2], k[0], k[2], k[3]]);
    }
    pub fn triangle(&mut self, c: [Vec3; 3], m: u32) {
        let n = (c[1] - c[0]).cross(c[2] - c[0]).normalize_or(Vec3::Y);
        let k: Vec<u32> = c
            .iter()
            .map(|&p| self.sommet(p, n, Vec2::ZERO, m))
            .collect();
        self.i.extend(k);
    }
    pub fn ajoute(&mut self, autre: &Maille, tourne: Mat3, vers: Vec3, m: Option<u32>) {
        let debut = self.s.len() as u32;
        let normale = tourne.inverse().transpose();
        self.s.extend(autre.s.iter().map(|s| Sommet {
            p: (tourne * Vec3::from(s.p) + vers).into(),
            n: (normale * Vec3::from(s.n)).normalize_or(Vec3::Y).into(),
            m: m.unwrap_or(s.m),
            ..*s
        }));
        self.i.extend(autre.i.iter().map(|i| i + debut));
    }
    pub fn bornes(&self) -> (Vec3, Vec3) {
        self.s.iter().fold(
            (Vec3::splat(f32::MAX), Vec3::splat(f32::MIN)),
            |(a, b), s| (a.min(s.p.into()), b.max(s.p.into())),
        )
    }

    /// Une boîte aux arêtes adoucies : c'est l'arête qui accroche la lumière.
    pub fn boite(&mut self, centre: Vec3, demi: Vec3, biseau: f32, m: u32) {
        let b = biseau.min(demi.min_element() * 0.6);
        let d = demi - Vec3::splat(b);
        // Chaque coin a trois points, un par face.
        let coin = |s: Vec3, axe: usize| {
            let mut p = d * s;
            p[axe] = demi[axe] * s[axe];
            centre + p
        };
        // Un coin garde la normale de sa face : l'arête est ronde, et non une bande claire.
        let rond = |s: Vec3, axe: usize| (coin(s, axe), Vec3::AXES[axe] * s[axe].signum());
        for axe in 0..3 {
            let (u, v) = ((axe + 1) % 3, (axe + 2) % 3);
            for sens in [-1.0f32, 1.0] {
                let at = |a: f32, b: f32| {
                    let mut s = Vec3::ZERO;
                    s[axe] = sens;
                    s[u] = a * sens;
                    s[v] = b;
                    s
                };
                let q = [at(-1., -1.), at(1., -1.), at(1., 1.), at(-1., 1.)];
                self.quad(q.map(|s| coin(s, axe)), m);
                if b <= 0.0 {
                    continue;
                }
                // Les douze arêtes, quatre par axe.
                let e = |a: f32, l: f32| {
                    let mut s = Vec3::ZERO;
                    s[axe] = l;
                    s[u] = sens;
                    s[v] = a;
                    s
                };
                for a in [-1.0f32, 1.0] {
                    let (p, q) = (e(a, -1.), e(a, 1.));
                    let c = [rond(p, u), rond(q, u), rond(q, v), rond(p, v)];
                    self.quad_doux(
                        if sens * a > 0.0 {
                            [c[3], c[2], c[1], c[0]]
                        } else {
                            c
                        },
                        m,
                    );
                }
            }
        }
        if b > 0.0 {
            for k in 0..8 {
                let s = vec3(
                    if k & 1 == 0 { -1. } else { 1. },
                    if k & 2 == 0 { -1. } else { 1. },
                    if k & 4 == 0 { -1. } else { 1. },
                );
                let k = [0, 1, 2].map(|a| {
                    let (p, n) = rond(s, a);
                    self.sommet(p, n, Vec2::ZERO, m)
                });
                self.i.extend(if s.x * s.y * s.z > 0.0 {
                    k
                } else {
                    [k[0], k[2], k[1]]
                });
            }
        }
    }

    /// Un profil (rayon, hauteur) qui tourne autour de l'axe. Les angles vifs restent vifs.
    pub fn tour(&mut self, profil: &[(f32, f32)], cotes: usize, m: u32) {
        let seg: Vec<Vec2> = profil
            .windows(2)
            .map(|w| Vec2::new(w[1].1 - w[0].1, w[0].0 - w[1].0).normalize_or(Vec2::X))
            .collect();
        for k in 0..seg.len() {
            let doux = |j: Option<usize>| {
                j.and_then(|j| seg.get(j))
                    .filter(|n| n.dot(seg[k]) > 0.75)
                    .map_or(seg[k], |n| (*n + seg[k]).normalize())
            };
            let n = [doux(k.checked_sub(1)), doux(Some(k + 1))];
            let base = self.s.len() as u32;
            for c in 0..=cotes {
                let a = c as f32 / cotes as f32 * std::f32::consts::TAU;
                let (s, o) = a.sin_cos();
                for e in 0..2 {
                    let (r, y) = profil[k + e];
                    self.sommet(
                        vec3(r * s, y, r * o),
                        vec3(n[e].x * s, n[e].y, n[e].x * o),
                        Vec2::new(c as f32 / cotes as f32, y),
                        m,
                    );
                }
            }
            for c in 0..cotes as u32 {
                let a = base + c * 2;
                self.i.extend([a, a + 2, a + 3, a, a + 3, a + 1]);
            }
        }
    }

    /// Un tube qui suit une ligne, chaque point avec son rayon.
    pub fn tube(&mut self, ligne: &[(Vec3, f32)], cotes: usize, m: u32) {
        let base = self.s.len() as u32;
        let n = ligne.len();
        // Une ligne qui revient à son départ : ses deux bouts regardent dans le même sens.
        let ferme = n > 3 && ligne[0].0.distance(ligne[n - 1].0) < 1e-3 * ligne[0].1;
        let sens = |k: usize| {
            let (a, b) = match k {
                0 if ferme => (n - 2, 1),
                k if ferme && k == n - 1 => (n - 2, 1),
                k => (k.saturating_sub(1), (k + 1).min(n - 1)),
            };
            (ligne[b].0 - ligne[a].0).normalize_or(Vec3::Y)
        };
        // Le tour de chaque point suit celui d'avant : repris de zéro, il pivoterait d'un coup et le tube aurait des coutures.
        let mut d = sens(0);
        let mut u = d
            .cross(if d.x.abs() < 0.8 { Vec3::X } else { Vec3::Z })
            .normalize();
        let mut tours = Vec::with_capacity(n);
        for k in 0..n {
            let e = sens(k);
            u = (Quat::from_rotation_arc(d, e) * u)
                .reject_from(e)
                .normalize_or(u);
            d = e;
            tours.push((d, u));
        }
        // Ce qui manque pour que la fin rejoigne le début est réparti tout du long.
        let reste = if ferme {
            let (d, u0) = tours[0];
            u.cross(u0).dot(d).atan2(u.dot(u0))
        } else {
            0.
        };
        for (k, &(p, r)) in ligne.iter().enumerate() {
            let (d, u) = tours[k];
            let u = Quat::from_axis_angle(d, reste * k as f32 / (n - 1) as f32) * u;
            let v = d.cross(u);
            for c in 0..=cotes {
                let (s, o) = (c as f32 / cotes as f32 * std::f32::consts::TAU).sin_cos();
                let n = u * o + v * s;
                self.sommet(
                    p + n * r,
                    n,
                    Vec2::new(c as f32 / cotes as f32, k as f32 / (ligne.len() - 1) as f32),
                    m,
                );
            }
        }
        let t = cotes as u32 + 1;
        for k in 0..ligne.len() as u32 - 1 {
            for c in 0..cotes as u32 {
                let a = base + k * t + c;
                self.i.extend([a, a + t + 1, a + t, a, a + 1, a + t + 1]);
            }
        }
    }
}

/// La surface d'une forme donnée par sa distance (« surface nets »), rangée en triangles une fois pour toutes.
/// `f` rend la distance et le numéro de matière.
pub fn surface(bas: Vec3, haut: Vec3, pas: f32, f: &(dyn Fn(Vec3) -> (f32, u32) + Sync)) -> Maille {
    let n = ((haut - bas) / pas).ceil().as_uvec3() + 1;
    let (nx, ny, nz) = (n.x as usize, n.y as usize, n.z as usize);
    let mut val = vec![1.0f32; nx * ny * nz];
    let coup = std::thread::available_parallelism().map_or(2, |n| n.get());
    // Par tranches : un bloc loin de la surface n'est pas calculé point par point.
    const B: usize = 6;
    std::thread::scope(|s| {
        let tranche = nx * ny * B * nz.div_ceil(B).div_ceil(coup);
        for (no, part) in val.chunks_mut(tranche).enumerate() {
            s.spawn(move || {
                let z0 = no * tranche / (nx * ny);
                let hz = part.len() / (nx * ny);
                for bz in (0..hz).step_by(B) {
                    for by in (0..ny).step_by(B) {
                        for bx in (0..nx).step_by(B) {
                            let c = bas
                                + (vec3(bx as f32, by as f32, (z0 + bz) as f32) + B as f32 * 0.5)
                                    * pas;
                            let loin = f(c).0;
                            let vide = loin.abs() > B as f32 * pas * 1.1;
                            for z in bz..(bz + B).min(hz) {
                                for y in by..(by + B).min(ny) {
                                    for x in bx..(bx + B).min(nx) {
                                        part[z * nx * ny + y * nx + x] = if vide {
                                            loin
                                        } else {
                                            f(bas + vec3(x as f32, y as f32, (z0 + z) as f32) * pas)
                                                .0
                                        };
                                    }
                                }
                            }
                        }
                    }
                }
            });
        }
    });
    let at = |x: usize, y: usize, z: usize| z * nx * ny + y * nx + x;
    let mut m = Maille::default();
    let mut no = vec![u32::MAX; val.len()];
    for z in 0..nz - 1 {
        for y in 0..ny - 1 {
            for x in 0..nx - 1 {
                let coin = |k: usize| (x + (k & 1), y + (k >> 1 & 1), z + (k >> 2 & 1));
                let v: [f32; 8] = std::array::from_fn(|k| {
                    let c = coin(k);
                    val[at(c.0, c.1, c.2)]
                });
                let dedans = v.iter().filter(|d| **d < 0.0).count();
                if dedans == 0 || dedans == 8 {
                    continue;
                }
                let (mut p, mut c) = (Vec3::ZERO, 0.0);
                for (a, b) in [
                    (0, 1),
                    (2, 3),
                    (4, 5),
                    (6, 7),
                    (0, 2),
                    (1, 3),
                    (4, 6),
                    (5, 7),
                    (0, 4),
                    (1, 5),
                    (2, 6),
                    (3, 7),
                ] {
                    if (v[a] < 0.0) != (v[b] < 0.0) {
                        let k = v[a] / (v[a] - v[b]);
                        let q = |i: usize| {
                            vec3((i & 1) as f32, (i >> 1 & 1) as f32, (i >> 2 & 1) as f32)
                        };
                        p += q(a).lerp(q(b), k);
                        c += 1.0;
                    }
                }
                no[at(x, y, z)] = m.s.len() as u32;
                m.sommet(
                    bas + (vec3(x as f32, y as f32, z as f32) + p / c) * pas,
                    Vec3::Y,
                    Vec2::ZERO,
                    0,
                );
            }
        }
    }
    for z in 1..nz - 1 {
        for y in 1..ny - 1 {
            for x in 1..nx - 1 {
                let a = val[at(x, y, z)] < 0.0;
                let mut face = |b: bool, c: [usize; 4]| {
                    if a != b {
                        let k = c.map(|c| no[c]);
                        if k.contains(&u32::MAX) {
                            return;
                        }
                        m.i.extend(if a {
                            [k[0], k[1], k[2], k[0], k[2], k[3]]
                        } else {
                            [k[0], k[2], k[1], k[0], k[3], k[2]]
                        });
                    }
                };
                face(
                    val[at(x + 1, y, z)] < 0.0,
                    [
                        at(x, y - 1, z - 1),
                        at(x, y, z - 1),
                        at(x, y, z),
                        at(x, y - 1, z),
                    ],
                );
                face(
                    val[at(x, y + 1, z)] < 0.0,
                    [
                        at(x - 1, y, z - 1),
                        at(x - 1, y, z),
                        at(x, y, z),
                        at(x, y, z - 1),
                    ],
                );
                face(
                    val[at(x, y, z + 1)] < 0.0,
                    [
                        at(x - 1, y - 1, z),
                        at(x, y - 1, z),
                        at(x, y, z),
                        at(x - 1, y, z),
                    ],
                );
            }
        }
    }
    // Chaque point est ramené exactement sur la forme, avec sa vraie pente.
    let par = m.s.len().div_ceil(coup).max(1);
    std::thread::scope(|s| {
        for part in m.s.chunks_mut(par) {
            s.spawn(move || {
                for v in part {
                    let mut p = Vec3::from(v.p);
                    let e = pas * 0.5;
                    let pente = |p: Vec3| {
                        [
                            vec3(1., -1., -1.),
                            vec3(-1., -1., 1.),
                            vec3(-1., 1., -1.),
                            vec3(1., 1., 1.),
                        ]
                        .iter()
                        .map(|k| *k * f(p + *k * e).0)
                        .sum::<Vec3>()
                        .normalize_or(Vec3::Y)
                    };
                    let mut n = pente(p);
                    for _ in 0..2 {
                        p -= n * f(p).0.clamp(-pas * 0.6, pas * 0.6);
                    }
                    n = pente(p);
                    v.ao = (0.35 + 0.65 * f(p + n * 0.25).0 / 0.25).clamp(0.3, 1.0);
                    v.m = f(p).1;
                    v.p = p.into();
                    v.n = n.into();
                }
            });
        }
    });
    m
}

#[cfg(test)]
mod tests {
    use super::*;
    /// Un tube dont la ligne change de direction, ou se referme, ne pivote jamais d'un coup : sinon il a des coutures et une fente.
    #[test]
    fn un_tube_n_a_pas_de_couture() {
        let cotes = 28;
        let anneau: Vec<_> = (0..=72)
            .map(|k| k as f32 / 72. * std::f32::consts::TAU)
            .map(|a| (vec3(a.cos(), a.sin(), 0.3 * (2. * a).sin()), 0.2))
            .collect();
        let mut m = Maille::default();
        m.tube(&anneau, cotes, 0);
        let tour = cotes + 1;
        let normale = |k: usize| Vec3::from(m.s[k].n);
        for k in 0..m.s.len() - tour {
            let ecart = normale(k).dot(normale(k + tour));
            assert!(ecart > 0.97, "couture au point {k} : {ecart}");
        }
        for c in 0..tour {
            let (a, b) = (m.s[c].p, m.s[m.s.len() - tour + c].p);
            assert!(
                Vec3::from(a).distance(b.into()) < 1e-3,
                "fente au point {c}"
            );
        }
    }
}
