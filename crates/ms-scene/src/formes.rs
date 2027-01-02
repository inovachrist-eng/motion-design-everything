//! Les formes prêtes à l'emploi. Chacune est posée au sol, centrée, en mètres.
use crate::maille::{surface, Maille};
use glam::{vec2, vec3, Mat3, Vec2, Vec3};
use std::f32::consts::{PI, TAU};

/// Nom, ce que c'est, matières par défaut (une par partie).
pub const FORMES: &[(&str, &str, &[&str])] = &[
    ("boite", "une boîte aux arêtes adoucies", &["platre"]),
    ("sphere", "une boule", &["platre"]),
    ("cylindre", "un cylindre", &["platre"]),
    ("cone", "un cône", &["platre"]),
    ("tore", "un anneau debout", &["or"]),
    ("socle", "un plateau rond aux bords doux", &["platre"]),
    (
        "photo",
        "une image debout, plate, visible des deux côtés",
        &["image"],
    ),
    (
        "ecran",
        "un panneau épais avec une image allumée",
        &["noir", "ecran"],
    ),
    (
        "pyramide",
        "une pyramide nubienne à gradins, avec sa chapelle",
        &["gres"],
    ),
    (
        "pyramide-lisse",
        "une grande pyramide aux faces lisses",
        &["gres"],
    ),
    ("obelisque", "un obélisque", &["granit", "or"]),
    ("colonne", "une colonne à chapiteau ouvert", &["gres"]),
    ("portique", "deux piliers et une poutre", &["gres"]),
    ("mur", "un mur", &["gres"]),
    ("escalier", "sept marches", &["gres"]),
    ("statue", "un roi debout sur son socle", &["granit"]),
    (
        "personne",
        "une personne en robe et turban",
        &["lin", "peau", "lin"],
    ),
    (
        "femme",
        "une personne en robe et foulard",
        &["nuit", "peau", "turquoise"],
    ),
    ("palmier", "un palmier", &["ecorce", "feuille"]),
    ("arbre", "un arbre rond", &["ecorce", "feuille"]),
    ("sapin", "un sapin", &["ecorce", "feuille"]),
    ("herbe", "une touffe d'herbe", &["herbe"]),
    ("rocher", "un rocher", &["roche"]),
    ("falaise", "une falaise large", &["roche"]),
    ("bateau", "un bateau à deux voiles", &["bois", "lin"]),
    (
        "maison",
        "une petite maison à toit en pente",
        &["platre", "tuile", "bois"],
    ),
    (
        "maison-terre",
        "une maison basse en terre",
        &["terre", "bois"],
    ),
    ("batiment", "un immeuble avec ses fenêtres", &["facade"]),
    ("tour", "une tour à deux étages en retrait", &["facade"]),
    ("lampadaire", "un lampadaire", &["noir", "lampe"]),
    ("vase", "un vase", &["terre"]),
    ("feu", "un feu de bois", &["bois", "flamme"]),
    (
        "profil",
        "une pièce tournée : ton « profil » (rayon, hauteur) autour d'un axe, ronde ou carrée",
        &["graphite"],
    ),
    (
        "polygone",
        "un polygone plat extrudé à partir de son « contour » 2D",
        &["platre"],
    ),
];

fn pas(a: f32, b: f32, x: f32) -> f32 {
    let k = ((x - a) / (b - a)).clamp(0., 1.);
    k * k * (3. - 2. * k)
}
fn mix(a: f32, b: f32, k: f32) -> f32 {
    a + (b - a) * k
}
fn smin(a: f32, b: f32, k: f32) -> f32 {
    let h = (k - (a - b).abs()).max(0.) / k;
    a.min(b) - h * h * k * 0.25
}
fn bo(p: Vec3, b: Vec3) -> f32 {
    let q = p.abs() - b;
    q.max(Vec3::ZERO).length() + q.max_element().min(0.)
}
fn ca(p: Vec3, a: Vec3, b: Vec3, r: f32) -> f32 {
    let (pa, ba) = (p - a, b - a);
    (pa - ba * (pa.dot(ba) / ba.length_squared()).clamp(0., 1.)).length() - r
}
fn el(p: Vec3, r: Vec3) -> f32 {
    let (k0, k1) = ((p / r).length(), (p / (r * r)).length().max(1e-6));
    k0 * (k0 - 1.) / k1
}
fn co(p: Vec3, h: f32, a: f32, b: f32) -> f32 {
    let r = mix(a, b, (p.y / h).clamp(0., 1.));
    (vec2(p.x, p.z).length() - r).max((-p.y).max(p.y - h)) * 0.85
}

/// Le bruit : le même hasard à chaque fois.
pub fn hasard(n: f32) -> f32 {
    ((n * 91.345).sin() * 47453.547).rem_euclid(1.)
}
fn h2(p: Vec2) -> f32 {
    let q = vec2((p.x * 123.34).rem_euclid(1.), (p.y * 456.21).rem_euclid(1.));
    let q = q + q.dot(q + 45.32);
    (q.x * q.y).rem_euclid(1.)
}
pub fn bruit(p: Vec2) -> f32 {
    let i = p.floor();
    let f = p - i;
    let f = f * f * (3. - 2. * f);
    mix(
        mix(h2(i), h2(i + Vec2::X), f.x),
        mix(h2(i + Vec2::Y), h2(i + Vec2::ONE), f.x),
        f.y,
    )
}
fn bruit3(p: Vec3) -> f32 {
    (bruit(vec2(p.x, p.y) + p.z * 3.1)
        + bruit(vec2(p.y, p.z) * 1.03 + 7. + p.x * 2.7)
        + bruit(vec2(p.z, p.x) * 0.97 + 13. + p.y * 2.3))
        / 3.
}

// Une statue de roi debout, 2,6 m.
fn roi_haut(p: Vec3) -> f32 {
    let m = vec3(p.x.abs(), p.y, p.z);
    let y = p.y;
    let w = mix(0.150, 0.285, pas(1.3, 1.86, y)) - 0.03 * pas(1.9, 2.02, y);
    let z = mix(0.105, 0.140, pas(1.3, 1.8, y)) - 0.03 * pas(1.88, 2.02, y);
    let mut d = el(
        vec3(p.x * 0.16 / w, y - 1.62, p.z * 0.16 / z),
        vec3(0.16, 0.60, 0.16),
    );
    d = (d * 0.62).max((1.24 - y).max(y - 2.03));
    d = smin(
        d,
        ca(m, vec3(0.06, 1.945, -0.01), vec3(0.30, 1.90, -0.005), 0.082),
        0.09,
    );
    d = smin(
        d,
        el(m - vec3(0.115, 1.775, 0.085), vec3(0.118, 0.088, 0.062)),
        0.05,
    );
    let mut b = ca(m, vec3(0.335, 1.885, -0.005), vec3(0.345, 1.47, 0.0), 0.074).min(ca(
        m,
        vec3(0.345, 1.47, 0.0),
        vec3(0.300, 1.10, 0.045),
        0.060,
    ));
    b = smin(
        b,
        bo(m - vec3(0.292, 1.01, 0.06), vec3(0.030, 0.052, 0.052)) - 0.024,
        0.03,
    );
    d = smin(d, b, 0.045);
    smin(
        d,
        ca(p, vec3(0., 1.93, -0.01), vec3(0., 2.17, 0.012), 0.082),
        0.07,
    )
}
fn roi_tete(p: Vec3) -> f32 {
    let m = vec3(p.x.abs(), p.y, p.z);
    let mut d = smin(
        el(p - vec3(0., 2.335, 0.015), vec3(0.122, 0.165, 0.142)),
        el(p - vec3(0., 2.215, 0.055), vec3(0.080, 0.070, 0.088)),
        0.08,
    );
    d = -smin(
        -d,
        el(m - vec3(0.054, 2.338, 0.168), vec3(0.034, 0.014, 0.030)),
        0.018,
    );
    d = smin(
        d,
        el(m - vec3(0.052, 2.336, 0.128), vec3(0.026, 0.011, 0.016)),
        0.008,
    );
    d = smin(
        d,
        ca(
            m,
            vec3(0.022, 2.368, 0.146),
            vec3(0.085, 2.366, 0.118),
            0.006,
        ),
        0.014,
    );
    d = smin(
        d,
        ca(p, vec3(0., 2.350, 0.146), vec3(0., 2.286, 0.172), 0.013),
        0.020,
    );
    d = smin(
        d,
        el(m - vec3(0.016, 2.280, 0.158), vec3(0.015, 0.012, 0.016)),
        0.012,
    );
    d = smin(
        d,
        el(p - vec3(0., 2.246, 0.140), vec3(0.040, 0.010, 0.020)),
        0.010,
    );
    d = smin(
        d,
        el(p - vec3(0., 2.226, 0.136), vec3(0.034, 0.011, 0.020)),
        0.010,
    );
    d = d.min(el(
        m - vec3(0.134, 2.315, -0.004),
        vec3(0.018, 0.050, 0.034),
    ));
    let c = el(p - vec3(0., 2.388, -0.008), vec3(0.142, 0.158, 0.164))
        .max(2.388 - p.y - p.z * 0.10 + p.x.abs() * 0.05);
    d = d.min(c);
    let mut u = ca(
        m,
        vec3(0.021, 2.405, 0.150),
        vec3(0.021, 2.475, 0.131),
        0.011,
    )
    .min(el(m - vec3(0.021, 2.428, 0.158), vec3(0.017, 0.026, 0.012)));
    u = u.min(ca(
        m,
        vec3(0.021, 2.475, 0.131),
        vec3(0.018, 2.540, 0.040),
        0.007,
    ));
    smin(d, u, 0.006)
}
fn roi_bas(p: Vec3) -> f32 {
    let mut d = bo(p - vec3(0., 1.12, -0.215), vec3(0.115, 1.02, 0.075));
    let k = ((p.y - 0.76) / 0.52).clamp(0., 1.);
    let w = mix(0.232, 0.158, k);
    let pl = 0.0045 * (p.x * 95.).sin() * pas(0.9, 0.2, k);
    let mut ki = (vec2(p.x, (p.z - 0.035 * (1. - k)) * 1.28).length() - w + pl)
        .max((0.76 - 0.05 * pas(0.09, 0.0, p.x.abs()) - p.y).max(p.y - 1.28))
        * 0.82;
    ki = ki.min(bo(
        p - vec3(0., 1.0, mix(0.215, 0.13, k)),
        vec3(mix(0.075, 0.03, k), 0.22, 0.012),
    ));
    d = d.min(ki);
    d = d.min((vec2(p.x, p.z * 1.3).length() - 0.172).max((p.y - 1.275).abs() - 0.026) * 0.85);
    let r = 0.083 - 0.02 * pas(0.6, 0.3, p.y);
    d = d.min(
        ca(p, vec3(0.10, 0.85, 0.07), vec3(0.105, 0.32, 0.25), r).min(ca(
            p,
            vec3(-0.10, 0.85, 0.),
            vec3(-0.105, 0.32, -0.05),
            r,
        )),
    );
    d.min(
        el(p - vec3(0.105, 0.262, 0.34), vec3(0.066, 0.050, 0.165))
            .min(el(p - vec3(-0.105, 0.262, 0.04), vec3(0.066, 0.050, 0.165))),
    )
}

/// Une personne : 0 robe, 1 peau, 2 coiffe.
fn gens(p: Vec3, foulard: bool) -> (f32, u32) {
    let br = vec3(0.235, 0.84, 0.05);
    let m = vec3(p.x.abs(), p.y, p.z);
    let f = (p.x.atan2(p.z) * 11.).sin() * 0.010 * pas(1.1, 0.1, p.y);
    let mut d = co(p * vec3(1., 1., 1.2), 1.36, 0.235, 0.125) + f;
    d = smin(
        d,
        ca(m, vec3(0., 1.40, 0.), vec3(0.155, 1.375, 0.), 0.062),
        0.07,
    );
    let sh = vec3(0.185, 1.365, 0.);
    let co2 = sh.lerp(br, 0.5) + vec3(0.045, -0.02, -0.07);
    d = smin(
        d,
        ca(m, sh, co2, 0.056).min(ca(m, co2, co2.lerp(br, 0.82), 0.050)),
        0.04,
    );
    let mut r = (d, 0);
    let mut t = el(p - vec3(0., 1.585, 0.012), vec3(0.080, 0.112, 0.094)).min(ca(
        p,
        vec3(0., 1.40, -0.005),
        vec3(0., 1.52, 0.0),
        0.044,
    ));
    t = t.min(el(m - br, vec3(0.03, 0.045, 0.035)));
    if t < r.0 {
        r = (t, 1);
    }
    let c = if foulard {
        let mut c = el(p - vec3(0., 1.592, -0.012), vec3(0.098, 0.130, 0.112))
            .max((p.z - 0.045) - (p.y - 1.63).max(0.) * 1.2);
        c = smin(
            c,
            el(p - vec3(0., 1.405, -0.012), vec3(0.185, 0.075, 0.125)),
            0.06,
        );
        smin(
            c,
            ca(p, vec3(0.06, 1.42, -0.09), vec3(0.11, 1.0, -0.13), 0.045),
            0.05,
        )
    } else {
        el(p - vec3(0., 1.665, -0.004), vec3(0.112, 0.050, 0.120))
            .min(el(p - vec3(0., 1.700, -0.01), vec3(0.082, 0.048, 0.088)))
            + 0.004 * ((p.x + p.y * 2.6) * 90.).sin()
    };
    if c * 0.9 < r.0 {
        r = (c * 0.9, 2);
    }
    r
}

/// Une boule de `n` × `2n` facettes, déformée par `f` (direction → rayon).
fn boule(m: &mut Maille, n: usize, centre: Vec3, mat: u32, f: &dyn Fn(Vec3) -> f32) {
    let base = m.s.len() as u32;
    let dir = |a: f32, b: f32| vec3(b.sin() * a.sin(), b.cos(), b.sin() * a.cos());
    let at = |a: f32, b: f32| {
        let d = dir(a, b);
        d * f(d)
    };
    for j in 0..=n {
        for k in 0..=2 * n {
            let (a, b) = (
                k as f32 / n as f32 * PI,
                (j as f32 / n as f32 * PI).clamp(1e-3, PI - 1e-3),
            );
            let e = 0.7 / n as f32;
            let nor = (at(a, b + e) - at(a, b - e))
                .cross(at(a + e, b) - at(a - e, b))
                .normalize_or(dir(a, b));
            m.sommet(
                centre + at(a, b),
                nor,
                vec2(k as f32 / (2 * n) as f32, j as f32 / n as f32),
                mat,
            );
        }
    }
    let t = 2 * n as u32 + 1;
    for j in 0..n as u32 {
        for k in 0..2 * n as u32 {
            let a = base + j * t + k;
            m.i.extend([a, a + t, a + t + 1, a, a + t + 1, a + 1]);
        }
    }
}

/// Un volume à base carrée : pour chaque étage, demi-largeur et hauteur.
fn carre(m: &mut Maille, etages: &[(f32, f32)], centre: Vec3, k: Vec2, mat: u32) {
    for w in etages.windows(2) {
        let ((a, y0), (b, y1)) = (w[0], w[1]);
        for c in 0..4 {
            let r = Mat3::from_rotation_y(c as f32 * PI / 2.);
            let v = |x: f32, y: f32, z: f32| centre + r * vec3(x, y, z) * vec3(k.x, 1., k.y);
            m.quad([v(-a, y0, a), v(a, y0, a), v(b, y1, b), v(-b, y1, b)], mat);
        }
    }
    let (h, y) = etages[etages.len() - 1];
    if h > 0.001 {
        let v = |x: f32, z: f32| centre + vec3(x * h * k.x, y, z * h * k.y);
        m.quad([v(-1., 1.), v(1., 1.), v(1., -1.), v(-1., -1.)], mat);
    }
}

/// La maille d'une forme, ou `None` si le nom n'existe pas. `cotes` : la vraie taille d'une boîte, pour que l'arête reste fine.
#[cfg(test)]
pub fn forme(nom: &str, cotes: Option<Vec3>) -> Option<Maille> {
    forme_avec_arrondi(nom, cotes, None)
}

/// Comme `forme`, avec un rayon d'arrondi explicite pour les boîtes et murs.
pub fn forme_avec_arrondi(nom: &str, cotes: Option<Vec3>, arrondi: Option<f32>) -> Option<Maille> {
    let mut m = Maille::default();
    match nom {
        "boite" | "mur" => {
            let d = cotes.unwrap_or(if nom == "mur" {
                vec3(6., 3., 0.6)
            } else {
                Vec3::ONE
            });
            let r = arrondi
                .map(|a| a.clamp(0., d.min_element() * 0.45))
                .unwrap_or_else(|| (d.min_element() * 0.04).min(0.03));
            m.boite(vec3(0., d.y / 2., 0.), d / 2., r, 0);
        }
        "profil" => {
            return Some(profil(
                &[[0., 0.], [0.5, 0.], [0.5, 0.3], [0., 0.3]],
                0.,
                0.03,
            ))
        }
        "polygone" => {
            return Some(polygone(&[
                [-0.5, -0.5],
                [0.5, -0.5],
                [0.5, 0.5],
                [-0.5, 0.5],
            ]))
        }
        "sphere" => boule(&mut m, 40, vec3(0., 0.5, 0.), 0, &|_| 0.5),
        "cylindre" => m.tour(
            &[
                (0., 0.),
                (0.485, 0.),
                (0.5, 0.015),
                (0.5, 0.985),
                (0.485, 1.),
                (0., 1.),
            ],
            64,
            0,
        ),
        "cone" => m.tour(&[(0., 0.), (0.5, 0.), (0., 1.)], 64, 0),
        "socle" => m.tour(
            &[
                (0., 0.),
                (0.985, 0.),
                (1., 0.015),
                (1., 0.16),
                (0.99, 0.19),
                (0.965, 0.2),
                (0., 0.2),
            ],
            96,
            0,
        ),
        "tore" => {
            let l: Vec<_> = (0..=72)
                .map(|k| k as f32 / 72. * TAU)
                .map(|a| (vec3(a.cos() * 0.37, 0.5 + a.sin() * 0.37, 0.), 0.13))
                .collect();
            m.tube(&l, 28, 0);
        }
        "photo" => m.quad(
            [
                vec3(-0.5, 0., 0.),
                vec3(0.5, 0., 0.),
                vec3(0.5, 1., 0.),
                vec3(-0.5, 1., 0.),
            ],
            0,
        ),
        "ecran" => {
            let d = cotes.unwrap_or(vec3(1.6, 1., 0.04));
            let b = d.y * 0.02;
            m.boite(
                vec3(0., d.y / 2., -d.z / 2. - 0.002),
                d / 2. + vec3(b, b, 0.),
                b * 0.8,
                0,
            );
            let (x, y) = (d.x / 2., d.y);
            m.quad(
                [
                    vec3(-x, 0., 0.001),
                    vec3(x, 0., 0.001),
                    vec3(x, y, 0.001),
                    vec3(-x, y, 0.001),
                ],
                1,
            );
        }
        "pyramide" => {
            // Vingt-quatre assises en retrait : la lumière rasante les dessine une à une.
            let (n, k, h) = (24, 0.42f32, 0.94f32);
            let mut e = vec![];
            for j in 0..n {
                let (y, y1) = (j as f32 / n as f32 * h, (j + 1) as f32 / n as f32 * h);
                let w = (1. - y) * k;
                e.extend([(w, y), (w - 0.004, y1)]);
            }
            carre(&mut m, &e, Vec3::ZERO, Vec2::ONE, 0);
            let w = 0.13;
            for x in [-1., 1.] {
                carre(
                    &mut m,
                    &[
                        (w * 0.62, 0.),
                        (w * 0.45, w * 2.3),
                        (w * 0.5, w * 2.34),
                        (w * 0.5, w * 2.42),
                    ],
                    vec3(x * w * 0.95, 0., k + w * 1.4),
                    vec2(1., 0.7),
                    0,
                );
            }
            m.boite(
                vec3(0., w * 0.75, k + w * 0.3),
                vec3(w * 1.05, w * 0.75, w * 1.2),
                0.004,
                0,
            );
            // La porte est un creux sombre.
            let (p, z) = (m.s.len(), k + w * 1.52);
            m.quad(
                [
                    vec3(-w * 0.3, 0., z),
                    vec3(w * 0.3, 0., z),
                    vec3(w * 0.26, w * 1.25, z),
                    vec3(-w * 0.26, w * 1.25, z),
                ],
                0,
            );
            m.s[p..].iter_mut().for_each(|s| s.ao = 0.04);
        }
        "pyramide-lisse" => carre(
            &mut m,
            &[(0.78, 0.), (0.0005, 1.)],
            Vec3::ZERO,
            Vec2::ONE,
            0,
        ),
        "obelisque" => {
            carre(
                &mut m,
                &[(0.085, 0.), (0.085, 0.05), (0.055, 0.05), (0.036, 0.93)],
                Vec3::ZERO,
                Vec2::ONE,
                0,
            );
            carre(
                &mut m,
                &[(0.036, 0.93), (0.0005, 1.)],
                Vec3::ZERO,
                Vec2::ONE,
                1,
            );
        }
        "colonne" => {
            let r = |y: f32| 0.082 + 0.008 * (y * 3.1).sin() + 0.075 * pas(0.74, 0.93, y).powi(2);
            let mut p = vec![
                (0., 0.),
                (0.118, 0.),
                (0.122, 0.004),
                (0.122, 0.026),
                (0.114, 0.032),
                (0.080, 0.032),
            ];
            for j in 0..=40 {
                let y = 0.032 + (0.93 - 0.032) * j as f32 / 40.;
                p.push((r(y), y));
                // Les liens sous le chapiteau.
                if (26..30).contains(&j) {
                    p.extend([
                        (r(y) + 0.004, y + 0.002),
                        (r(y) + 0.004, y + 0.012),
                        (r(y), y + 0.014),
                    ]);
                }
            }
            p.push((0., 0.93));
            m.tour(&p, 40, 0);
            m.boite(vec3(0., 0.965, 0.), vec3(0.085, 0.035, 0.085), 0.004, 0);
        }
        "portique" => {
            for x in [-0.42, 0.42] {
                m.boite(vec3(x, 0.4, 0.), vec3(0.09, 0.4, 0.10), 0.008, 0);
            }
            m.boite(vec3(0., 0.89, 0.), vec3(0.56, 0.09, 0.12), 0.008, 0);
            m.boite(vec3(0., 0.99, 0.), vec3(0.60, 0.018, 0.145), 0.006, 0);
        }
        "escalier" => {
            for j in 0..7 {
                let y = (j + 1) as f32 / 7.;
                m.boite(
                    vec3(0., y / 2., 0.75 - j as f32 * 0.25),
                    vec3(1.4, y / 2., 0.127),
                    0.008,
                    0,
                );
            }
        }
        "statue" => {
            m = surface(
                vec3(-0.5, 0.18, -0.36),
                vec3(0.5, 2.24, 0.56),
                0.0135,
                &|p| (roi_bas(p).min(roi_haut(p)) * 0.88, 0),
            );
            let tete = surface(
                vec3(-0.18, 2.12, -0.2),
                vec3(0.18, 2.58, 0.22),
                0.0052,
                &|p| (roi_tete(p) * 0.88, 0),
            );
            m.ajoute(&tete, Mat3::IDENTITY, Vec3::ZERO, None);
            m.boite(vec3(0., 0.11, 0.03), vec3(0.34, 0.11, 0.54), 0.012, 0);
        }
        "personne" | "femme" => {
            let f = nom == "femme";
            m = surface(
                vec3(-0.33, -0.02, -0.26),
                vec3(0.33, 1.78, 0.26),
                0.0155,
                &move |p| gens(p, f),
            );
        }
        "palmier" => {
            let l: Vec<_> = (0..=26)
                .map(|j| j as f32 / 26.)
                .map(|k| {
                    (
                        vec3(k * k * 0.10, k * 0.80, k * 0.02),
                        0.021 - 0.007 * k
                            + if (k * 26.) as i32 % 2 == 0 {
                                0.0022
                            } else {
                                0.
                            },
                    )
                })
                .collect();
            m.tube(&l, 12, 0);
            let tete = vec3(0.10, 0.80, 0.02);
            for f in 0..17 {
                let a = f as f32 * 2.399;
                let leve = 1.15 - f as f32 / 17. * 1.55;
                let long = 0.34 + 0.07 * hasard(f as f32);
                let d = vec3(a.cos(), 0., a.sin());
                let c = Vec3::Y.cross(d);
                let at = |k: f32| {
                    tete + d * long * (k * (1. - 0.25 * k))
                        + Vec3::Y * long * (leve * k - 1.15 * k * k) * 0.8
                };
                m.tube(
                    &(0..=8)
                        .map(|j| (at(j as f32 / 8.), 0.0035 * (1. - j as f32 / 9.)))
                        .collect::<Vec<_>>(),
                    5,
                    1,
                );
                for j in 2..26 {
                    let k = j as f32 / 26.;
                    let (p, q) = (at(k), at((k + 0.05).min(1.)));
                    let w = 0.085 * (k * PI).sin().max(0.12).powf(0.6);
                    for s in [-1.0f32, 1.] {
                        let bout = p + c * s * w + (q - p) * 1.6 - Vec3::Y * w * 0.55;
                        m.triangle([p, q, bout], 1);
                        let n = m.s.len();
                        for v in &mut m.s[n - 3..] {
                            v.n = (Vec3::Y * 0.8 + d * 0.3 + c * s * 0.35).normalize().into();
                            v.uv = [0.5, 0.3 + 0.7 * k];
                        }
                    }
                }
            }
        }
        "arbre" => {
            m.tube(
                &[
                    (vec3(0., 0., 0.), 0.045),
                    (vec3(0.01, 0.06, 0.), 0.032),
                    (vec3(0., 0.25, 0.01), 0.026),
                    (vec3(0.015, 0.5, 0.), 0.018),
                ],
                10,
                0,
            );
            for b in 0..5 {
                let a = b as f32 * 2.4;
                m.tube(
                    &[
                        (vec3(0.005, 0.28 + b as f32 * 0.04, 0.), 0.014),
                        (vec3(a.cos() * 0.16, 0.52, a.sin() * 0.16), 0.006),
                    ],
                    6,
                    0,
                );
            }
            for b in 0..15 {
                let g = b as f32;
                let (a, r) = (g * 2.399, 0.24 * (g / 15.).sqrt());
                let c = vec3(
                    a.cos() * r,
                    0.62 + 0.24 * (1. - (r / 0.25).powi(2)) * (hasard(g + 3.) - 0.15),
                    a.sin() * r,
                );
                let t = 0.12 + 0.05 * hasard(g + 9.);
                boule(&mut m, 12, c, 1, &|d| {
                    t * (0.72 + 0.62 * bruit3(d * 2.6 + g * 5.))
                });
            }
            for v in &mut m.s {
                v.uv[1] = v.p[1];
                if v.m == 1 {
                    v.ao = pas(0.45, 0.85, v.p[1]) * 0.6 + 0.4;
                }
            }
        }
        "sapin" => {
            m.tour(&[(0.028, 0.), (0.02, 0.4), (0.004, 0.95)], 8, 0);
            for e in 0..9 {
                let k = e as f32 / 9.;
                let (y, r) = (0.12 + k * 0.76, 0.24 * (1. - k * 0.88));
                let n = 22;
                for j in 0..n {
                    let at = |j: usize, r: f32| {
                        let a = (j as f32 + e as f32 * 0.37) / n as f32 * TAU;
                        vec3(a.sin() * r, 0., a.cos() * r)
                    };
                    let bas = |j: usize| {
                        at(j, r * if j.is_multiple_of(2) { 1. } else { 0.62 })
                            + Vec3::Y * (y - if j.is_multiple_of(2) { 0.035 } else { 0.005 })
                    };
                    let haut = Vec3::Y * (y + 0.17 * (1. - k * 0.45));
                    m.triangle([bas(j), bas((j + 1) % n), haut], 1);
                    let l = m.s.len();
                    m.s[l - 1].ao = 0.45;
                    m.triangle([bas((j + 1) % n), bas(j), Vec3::Y * (y + 0.03)], 1);
                    m.s[l..].iter_mut().for_each(|v| v.ao = 0.35);
                }
            }
        }
        "herbe" => {
            for b in 0..14 {
                let g = b as f32;
                let (a, r) = (g * 2.399, 0.5 * (g / 14.).sqrt());
                let p = vec3(a.cos() * r, 0., a.sin() * r);
                let d = vec3((a * 3.).cos(), 0., (a * 3.).sin());
                let c = Vec3::Y.cross(d) * 0.028;
                let h = 0.6 + 0.4 * hasard(g);
                let (p1, p2) = (
                    p + d * 0.05 + Vec3::Y * h * 0.55,
                    p + d * 0.24 + Vec3::Y * h,
                );
                let k = m.s.len() as u32;
                for (q, v) in [
                    (p - c, 0.),
                    (p + c, 0.),
                    (p1 - c * 0.7, 0.55),
                    (p1 + c * 0.7, 0.55),
                    (p2, 1.),
                ] {
                    m.sommet(q, (Vec3::Y + d * 0.4).normalize(), vec2(0.5, v), 0);
                    m.s.last_mut().unwrap().ao = 0.35 + 0.65 * v;
                }
                m.i.extend([k, k + 1, k + 3, k, k + 3, k + 2, k + 2, k + 3, k + 4]);
            }
        }
        "rocher" => {
            boule(&mut m, 28, vec3(0., 0.42, 0.), 0, &|d| {
                0.42 + 0.34 * bruit3(d * 1.7 + 3.) + 0.10 * bruit3(d * 5.3) - 0.14
            });
            m.s.iter_mut().for_each(|v| v.p[1] = v.p[1].max(-0.05));
        }
        "falaise" => {
            let f = |p: Vec3| {
                let q = p + vec3(0., 0.17, 0.);
                let k = co(q * 13., 12., 12., 4.5) / 13.
                    - (bruit3(q * vec3(5.5, 2.1, 5.5)) * 4.2
                        + bruit3(q * 14.) * 0.7
                        + bruit3(q * 34.) * 0.25
                        - 1.6)
                        / 13.;
                (
                    k.max(q.y - 0.77 - bruit(vec2(q.x, q.z) * 6.5) * 0.15) * 0.6,
                    0,
                )
            };
            m = surface(vec3(-1.3, -0.12, -1.3), vec3(1.3, 0.85, 1.3), 0.021, &f);
        }
        "bateau" => {
            let f = |q: Vec3| {
                let w = 0.62 * (1. - (q.x.abs() / 2.3).powf(2.2)) * pas(-0.95, 0.25, q.y);
                let c = (q.z.abs() - w)
                    .max(q.x.abs() - 2.3)
                    .max((q.y - 0.32 - 0.035 * q.x * q.x).max(-q.y - 0.9))
                    * 0.7;
                // L'intérieur est creusé.
                let creux = (q.z.abs() - w + 0.07)
                    .max(q.x.abs() - 2.1)
                    .max(-(q.y + 0.1 - 0.03 * q.x * q.x))
                    * 0.7;
                (c.max(-creux), 0)
            };
            m = surface(vec3(-2.45, -1., -0.75), vec3(2.45, 0.65, 0.75), 0.034, &f);
            m.tube(
                &[(vec3(0.25, 0., 0.), 0.05), (vec3(0.2, 5.5, 0.), 0.03)],
                10,
                0,
            );
            let mut voile = |f: &dyn Fn(f32, f32) -> Vec3| {
                const N: usize = 16;
                let k = m.s.len() as u32;
                for j in 0..=N {
                    for i in 0..=N {
                        let (u, v) = (i as f32 / N as f32, j as f32 / N as f32);
                        let e = 0.01;
                        let n = (f(u + e, v) - f(u - e, v))
                            .cross(f(u, v + e) - f(u, v - e))
                            .normalize_or(Vec3::Z);
                        m.sommet(f(u, v), n, vec2(u, v), 1);
                    }
                }
                let t = N as u32 + 1;
                for j in 0..N as u32 {
                    for i in 0..N as u32 {
                        let a = k + j * t + i;
                        m.i.extend([a, a + 1, a + t + 1, a, a + t + 1, a + t]);
                    }
                }
            };
            voile(&|u, h| {
                let x = mix(-2.1 * (1. - h), 0.17, u);
                vec3(
                    x,
                    0.75 + 4.5 * h,
                    0.34 * (h * PI).sin().max(0.) * (u * PI).sin().max(0.),
                )
            });
            voile(&|u, h| {
                vec3(
                    mix(0.33, 0.33 + 1.7 * (1. - h), u),
                    0.6 + 4.3 * h,
                    0.24 * (h * PI).sin().max(0.) * (u * PI).sin().max(0.),
                )
            });
        }
        "maison" => {
            m.boite(vec3(0., 0.3, 0.), vec3(0.5, 0.3, 0.4), 0.004, 0);
            let (y, h, x, z) = (0.58, 1.0, 0.56, 0.47);
            let v = |a: f32, b: f32, c: f32| vec3(a * x, b, c * z);
            m.quad(
                [v(-1., y, 1.), v(1., y, 1.), v(1., h, 0.), v(-1., h, 0.)],
                1,
            );
            m.quad(
                [v(1., y, -1.), v(-1., y, -1.), v(-1., h, 0.), v(1., h, 0.)],
                1,
            );
            for s in [-1.0f32, 1.] {
                let (a, b, c) = (
                    vec3(s * 0.5, 0.6, s * 0.4),
                    vec3(s * 0.5, 0.6, -s * 0.4),
                    vec3(s * 0.5, 0.95, 0.),
                );
                m.triangle([a, b, c], 0);
            }
            m.boite(vec3(0., 0.17, 0.4), vec3(0.075, 0.17, 0.012), 0.003, 2);
            for x in [-0.28, 0.28] {
                m.boite(vec3(x, 0.33, 0.4), vec3(0.065, 0.08, 0.01), 0.003, 2);
            }
            m.boite(vec3(0.27, 0.92, -0.12), vec3(0.05, 0.14, 0.05), 0.004, 0);
        }
        "maison-terre" => {
            carre(
                &mut m,
                &[
                    (0.62, 0.),
                    (0.57, 0.94),
                    (0.60, 0.95),
                    (0.59, 1.),
                    (0.53, 1.),
                    (0.53, 0.92),
                ],
                Vec3::ZERO,
                vec2(1.25, 0.9),
                0,
            );
            m.boite(vec3(0.05, 0.31, 0.545), vec3(0.12, 0.31, 0.02), 0.004, 1);
            for x in [-0.42, 0.45] {
                m.boite(vec3(x, 0.6, 0.53), vec3(0.055, 0.075, 0.015), 0.004, 1);
            }
            for j in 0..7 {
                m.tube(
                    &[
                        (vec3(-0.6 + j as f32 * 0.2, 0.84, 0.5), 0.014),
                        (vec3(-0.6 + j as f32 * 0.2, 0.84, 0.62), 0.014),
                    ],
                    6,
                    1,
                );
            }
        }
        "batiment" => m.boite(vec3(0., 0.5, 0.), vec3(0.2, 0.5, 0.2), 0.0, 0),
        "tour" => {
            m.boite(vec3(0., 0.41, 0.), vec3(0.16, 0.41, 0.16), 0.0, 0);
            m.boite(vec3(0., 0.90, 0.), vec3(0.10, 0.10, 0.10), 0.0, 0);
            m.tube(
                &[(vec3(0., 0.99, 0.), 0.004), (vec3(0., 1.10, 0.), 0.001)],
                5,
                0,
            );
        }
        "lampadaire" => {
            m.tour(
                &[(0.02, 0.), (0.018, 0.04), (0.012, 0.06), (0.010, 0.94)],
                10,
                0,
            );
            m.tube(
                &[
                    (vec3(0., 0.93, 0.), 0.009),
                    (vec3(0.05, 0.985, 0.), 0.008),
                    (vec3(0.25, 1., 0.), 0.006),
                ],
                8,
                0,
            );
            boule(&mut m, 10, vec3(0.25, 0.975, 0.), 1, &|_| 0.03);
        }
        "vase" => {
            let p: Vec<_> = (0..=30)
                .map(|j| j as f32 / 30.)
                .map(|y| {
                    (
                        0.13 + 0.22 * (y * 2.7).sin().max(0.).powf(1.3) - 0.03 * y
                            + 0.10 * pas(0.86, 1., y),
                        y,
                    )
                })
                .collect();
            let mut p2 = vec![(0., 0.)];
            p2.extend(p);
            p2.extend([(0.17, 0.99), (0.13, 0.9), (0., 0.6)]);
            m.tour(&p2, 48, 0);
        }
        "feu" => {
            for j in 0..6 {
                let a = j as f32 / 6. * TAU;
                m.tube(
                    &[
                        (vec3(a.cos() * 0.5, 0.05, a.sin() * 0.5), 0.07),
                        (vec3(-a.cos() * 0.1, 0.32, -a.sin() * 0.1), 0.055),
                    ],
                    8,
                    0,
                );
            }
            for j in 0..5 {
                let g = j as f32;
                let (a, h) = (g * 2.399, 1. - g * 0.12);
                let c = vec3(a.cos() * 0.13, 0.1, a.sin() * 0.13) * if j == 0 { 0. } else { 1. };
                let k = m.s.len();
                m.tour(
                    &[
                        (0.001, 0.05),
                        (0.13, 0.16),
                        (0.16, 0.3),
                        (0.10, 0.6),
                        (0.03, 0.88),
                        (0.001, 1.),
                    ]
                    .map(|(r, y)| (r, y * h)),
                    14,
                    1,
                );
                for v in &mut m.s[k..] {
                    v.p[0] += c.x;
                    v.p[2] += c.z;
                    v.uv[1] = v.p[1];
                }
            }
        }
        _ => return None,
    }
    Some(m)
}

/// Chaque angle d'un profil devient un petit arrondi : c'est lui qui accroche la lumière d'un produit.
fn arrondis(p: &[[f32; 2]], r: f32) -> Vec<Vec2> {
    let p: Vec<Vec2> = p.iter().map(|q| Vec2::from(*q)).collect();
    let mut out = vec![p[0]];
    for w in p.windows(3) {
        let (a, b, c) = (w[0], w[1], w[2]);
        let (u, v) = (a - b, c - b);
        let k = r.min(u.length() * 0.45).min(v.length() * 0.45);
        if k < 1e-5 || u.normalize_or_zero().dot(v.normalize_or_zero()) < -0.999 {
            out.push(b);
            continue;
        }
        let (d, f) = (b + u.normalize() * k, b + v.normalize() * k);
        out.extend((0..=8).map(|i| {
            let t = i as f32 / 8.;
            d.lerp(b, t).lerp(b.lerp(f, t), t)
        }));
    }
    out.push(p[p.len() - 1]);
    out
}
/// Un profil (rayon, hauteur), du bas vers le haut, qui tourne autour de l'axe. `carre` va du rond au carré aux coins doux.
pub fn profil(p: &[[f32; 2]], carre: f32, arrondi: f32) -> Maille {
    let mut m = Maille::default();
    let p = arrondis(p, arrondi);
    let puissance = 2. + 10. * carre * carre;
    let cotes = 192usize;
    // Le tour de la section : où il passe, et vers où il regarde.
    let tour: Vec<(Vec2, Vec2)> = (0..=cotes)
        .map(|k| {
            let (s, c) = (k as f32 / cotes as f32 * TAU).sin_cos();
            let q = vec2(s, c).map(|x| x.signum() * x.abs().powf(2. / puissance));
            let n = q.map(|x| x.signum() * x.abs().powf(puissance - 1.));
            (q, n.normalize())
        })
        .collect();
    let seg: Vec<Vec2> = p
        .windows(2)
        .map(|w| vec2(w[1].y - w[0].y, w[0].x - w[1].x).normalize_or(Vec2::X))
        .collect();
    for k in 0..seg.len() {
        let doux = |j: Option<usize>| {
            j.and_then(|j| seg.get(j))
                .filter(|n| n.dot(seg[k]) > 0.9)
                .map_or(seg[k], |n| (*n + seg[k]).normalize())
        };
        let n = [doux(k.checked_sub(1)), doux(Some(k + 1))];
        let base = m.s.len() as u32;
        for (c, (q, dehors)) in tour.iter().enumerate() {
            for e in 0..2 {
                let r = p[k + e];
                let v = vec3(
                    dehors.x * n[e].x,
                    n[e].y * q.dot(*dehors),
                    dehors.y * n[e].x,
                );
                m.sommet(
                    vec3(q.x * r.x, r.y, q.y * r.x),
                    v.normalize_or(Vec3::Y),
                    vec2(c as f32 / cotes as f32, r.y),
                    0,
                );
            }
        }
        for c in 0..cotes as u32 {
            let a = base + c * 2;
            m.i.extend([a, a + 2, a + 3, a, a + 3, a + 1]);
        }
    }
    m
}

fn cross2(a: Vec2, b: Vec2, c: Vec2) -> f32 {
    (b.x - a.x) * (c.y - a.y) - (b.y - a.y) * (c.x - a.x)
}

fn point_in_tri_2d(p: Vec2, a: Vec2, b: Vec2, c: Vec2) -> bool {
    let eps = -1e-6;
    cross2(a, b, p) >= eps && cross2(b, c, p) >= eps && cross2(c, a, p) >= eps
}

/// Triangulates a simple 2D polygon (CCW winding) via ear clipping.
/// Returns vertex index triplets into `pts`.
pub fn trianguler_polygone(pts: &[Vec2]) -> Vec<[usize; 3]> {
    let n = pts.len();
    if n < 3 {
        return vec![];
    }
    let mut rem: Vec<usize> = (0..n).collect();
    let mut tris = Vec::with_capacity(n - 2);
    let mut guard = n * n;
    while rem.len() > 3 && guard > 0 {
        guard -= 1;
        let len = rem.len();
        let mut clipped = false;
        for i in 0..len {
            let prev = rem[(i + len - 1) % len];
            let curr = rem[i];
            let next = rem[(i + 1) % len];
            let (a, b, c) = (pts[prev], pts[curr], pts[next]);
            if cross2(a, b, c) <= 1e-7 {
                continue;
            }
            let contains_other = rem.iter().any(|&idx| {
                idx != prev && idx != curr && idx != next && point_in_tri_2d(pts[idx], a, b, c)
            });
            if !contains_other {
                tris.push([prev, curr, next]);
                rem.remove(i);
                clipped = true;
                break;
            }
        }
        if !clipped {
            break;
        }
    }
    if rem.len() == 3 {
        tris.push([rem[0], rem[1], rem[2]]);
    }
    tris
}

fn signed_area2(pts: &[Vec2]) -> f32 {
    (0..pts.len())
        .map(|i| {
            let j = (i + 1) % pts.len();
            pts[i].x * pts[j].y - pts[j].x * pts[i].y
        })
        .sum()
}

/// Bridges a CW hole ring into a CCW outer ring by finding the rightmost hole vertex
/// and connecting it to a mutually visible vertex on the outer ring.
fn bridge_hole(mut outer: Vec<Vec2>, hole: Vec<Vec2>) -> Vec<Vec2> {
    let (h_idx, m) = hole
        .iter()
        .enumerate()
        .max_by(|a, b| {
            a.1.x
                .total_cmp(&b.1.x)
                .then_with(|| a.1.y.total_cmp(&b.1.y))
        })
        .map(|(i, p)| (i, *p))
        .unwrap();

    // Shoot +X ray from m to find closest intersection with an outer edge.
    let n = outer.len();
    let mut best_x = f32::INFINITY;
    let mut best_edge = 0usize;
    let mut best_pt = Vec2::ZERO;
    for i in 0..n {
        let a = outer[i];
        let b = outer[(i + 1) % n];
        if (a.y <= m.y && b.y > m.y) || (b.y <= m.y && a.y > m.y) {
            let dy = b.y - a.y;
            if dy.abs() > 1e-8 {
                let t = (m.y - a.y) / dy;
                let ix = a.x + t * (b.x - a.x);
                if ix >= m.x - 1e-6 && ix < best_x {
                    best_x = ix;
                    best_edge = i;
                    best_pt = vec2(ix, m.y);
                }
            }
        }
    }

    // Candidate vertex: endpoint of intersected edge with largest X.
    let mut vis = if outer[best_edge].x >= outer[(best_edge + 1) % n].x {
        best_edge
    } else {
        (best_edge + 1) % n
    };
    let p_cand = outer[vis];

    // Check if any reflex outer vertex lies strictly inside triangle (m, best_pt, p_cand).
    let tri_area = cross2(m, best_pt, p_cand);
    if tri_area.abs() > 1e-7 {
        let (t0, t1, t2) = if tri_area > 0. {
            (m, best_pt, p_cand)
        } else {
            (m, p_cand, best_pt)
        };
        let mut best_score = f32::INFINITY;
        for i in 0..n {
            if i == vis {
                continue;
            }
            let prev = outer[(i + n - 1) % n];
            let curr = outer[i];
            let next = outer[(i + 1) % n];
            // Reflex vertex check on CCW polygon
            if cross2(prev, curr, next) < 0. && point_in_tri_2d(curr, t0, t1, t2) {
                let dx = curr.x - m.x;
                let dy = curr.y - m.y;
                let angle_score = if dx > 1e-6 {
                    (dy / dx).abs()
                } else {
                    f32::INFINITY
                };
                if angle_score < best_score {
                    best_score = angle_score;
                    vis = i;
                }
            }
        }
    }

    // Splice: outer[0..=vis], hole[h_idx..], hole[..=h_idx], outer[vis..]
    let mut merged = Vec::with_capacity(outer.len() + hole.len() + 2);
    merged.extend_from_slice(&outer[..=vis]);
    merged.extend_from_slice(&hole[h_idx..]);
    merged.extend_from_slice(&hole[..=h_idx]);
    merged.extend_from_slice(&outer[vis..]);
    outer = merged;
    outer
}

/// Extrudes a 2D simple polygon contour `[x, z]` from `y = 0` to `y = 1` with outward normals.
pub fn polygone(contour: &[[f32; 2]]) -> Maille {
    polygone_avec_options(contour, &[], "xz")
}

/// Extrudes a 2D polygon with optional holes and extrusion plane (`"xz"` along +Y, or `"xy"` along +Z).
pub fn polygone_avec_options(contour: &[[f32; 2]], trous: &[Vec<[f32; 2]>], plan: &str) -> Maille {
    let mut pts: Vec<Vec2> = contour.iter().map(|p| Vec2::from(*p)).collect();
    if pts.len() >= 2 && pts.first().unwrap().distance(*pts.last().unwrap()) < 1e-6 {
        pts.pop();
    }
    if pts.len() < 3 {
        return Maille::default();
    }
    if signed_area2(&pts) < 0. {
        pts.reverse();
    }

    // Normalize holes to CW and sort by rightmost X descending for clean bridging.
    let mut holes: Vec<Vec<Vec2>> = trous
        .iter()
        .filter_map(|h| {
            let mut hp: Vec<Vec2> = h.iter().map(|p| Vec2::from(*p)).collect();
            if hp.len() >= 2 && hp.first().unwrap().distance(*hp.last().unwrap()) < 1e-6 {
                hp.pop();
            }
            if hp.len() < 3 {
                return None;
            }
            if signed_area2(&hp) > 0. {
                hp.reverse();
            }
            Some(hp)
        })
        .collect();
    holes.sort_by(|a, b| {
        let max_ax = a.iter().map(|p| p.x).fold(f32::NEG_INFINITY, f32::max);
        let max_bx = b.iter().map(|p| p.x).fold(f32::NEG_INFINITY, f32::max);
        max_bx.total_cmp(&max_ax)
    });

    // Save rings for side walls before bridging mutates vertex ordering.
    let outer_ring = pts.clone();
    let hole_rings = holes.clone();

    let mut bridged = pts;
    for hole in holes {
        bridged = bridge_hole(bridged, hole);
    }

    let mut m = Maille::default();
    let tris = trianguler_polygone(&bridged);
    let xy = plan == "xy";
    let cap_n_back = if xy { Vec3::NEG_Z } else { Vec3::NEG_Y };
    let cap_n_front = if xy { Vec3::Z } else { Vec3::Y };
    let to3 = |p: Vec2, d: f32| {
        if xy {
            vec3(p.x, p.y, d)
        } else {
            vec3(p.x, d, p.y)
        }
    };

    // Back/bottom cap (d = 0)
    for &[i0, i1, i2] in &tris {
        let (p0, p1, p2) = (bridged[i0], bridged[i1], bridged[i2]);
        let a = m.sommet(to3(p0, 0.), cap_n_back, p0, 0);
        let b = m.sommet(to3(p1, 0.), cap_n_back, p1, 0);
        let c = m.sommet(to3(p2, 0.), cap_n_back, p2, 0);
        if xy {
            m.i.extend([a, c, b]);
        } else {
            m.i.extend([a, b, c]);
        }
    }
    // Front/top cap (d = 1)
    for &[i0, i1, i2] in &tris {
        let (p0, p1, p2) = (bridged[i0], bridged[i1], bridged[i2]);
        let a = m.sommet(to3(p0, 1.), cap_n_front, p0, 0);
        let b = m.sommet(to3(p1, 1.), cap_n_front, p1, 0);
        let c = m.sommet(to3(p2, 1.), cap_n_front, p2, 0);
        if xy {
            m.i.extend([a, b, c]);
        } else {
            m.i.extend([a, c, b]);
        }
    }
    // Side walls for outer ring and each hole ring (hole rings are CW so walls face inward toward the hole void).
    let mut emit_walls = |ring: &[Vec2]| {
        for i in 0..ring.len() {
            let j = (i + 1) % ring.len();
            let (p, q) = (ring[i], ring[j]);
            let a0 = to3(p, 0.);
            let b0 = to3(q, 0.);
            let b1 = to3(q, 1.);
            let a1 = to3(p, 1.);
            if xy {
                m.quad([a0, b0, b1, a1], 0);
            } else {
                m.quad([a0, a1, b1, b0], 0);
            }
        }
    };
    emit_walls(&outer_ring);
    for hr in &hole_rings {
        emit_walls(hr);
    }
    m
}

/// La hauteur d'un terrain en un point.
pub fn terrain(nom: &str, p: Vec2) -> f32 {
    match nom {
        "dunes" => {
            let a = bruit(p * 0.032 + 3.) * 7.5 + bruit(p * 0.085 + 1.) * 2.3;
            // La crête : une arête vive entre la pente douce et la pente raide.
            let c = bruit(p * 0.05 + 9.);
            a - 4.6 + (c - 0.5).abs() * 2.2 - 2. * pas(26., 4., (p - vec2(1., 0.)).length())
        }
        "collines" => bruit(p * 0.045) * 3.4 + bruit(p * 0.16) * 0.7,
        "montagnes" => {
            let w = pas(12., -120., p.y + p.x * 0.2);
            let (mut a, mut s, mut f, mut q) = (0., 1., 0.021, p);
            for i in 0..5 {
                let v = 1. - (bruit(q * f + i as f32 * 7.3) * 2. - 1.).abs();
                a += v * v * s;
                s *= 0.44;
                f *= 2.13;
                q = vec2(0.8253 * q.x + 0.5646 * q.y, -0.5646 * q.x + 0.8253 * q.y);
            }
            a * (8. + 13. * w) - 6. + w
        }
        _ => 0.,
    }
}

/// Le sol : fin près du sujet, large au loin.
pub fn sol(nom: &str, centre: Vec2, rayon: f32) -> Maille {
    let relief = matches!(nom, "dunes" | "collines" | "montagnes");
    let n: usize = if relief { 340 } else { 24 };
    let mut m = Maille::default();
    let at = |k: usize| {
        let u = k as f32 / n as f32 * 2. - 1.;
        u.signum() * (u.abs() * 0.28 + u.abs().powf(2.6) * 0.72) * rayon
    };
    for z in 0..=n {
        for x in 0..=n {
            let p = centre + vec2(at(x), at(z));
            let e = 0.12 + (p - centre).length() * 0.006;
            let h = |d: Vec2| terrain(nom, p + d);
            let nor = if relief {
                vec3(
                    h(vec2(-e, 0.)) - h(vec2(e, 0.)),
                    2. * e,
                    h(vec2(0., -e)) - h(vec2(0., e)),
                )
                .normalize()
            } else {
                Vec3::Y
            };
            m.sommet(vec3(p.x, h(Vec2::ZERO), p.y), nor, p, 0);
        }
    }
    let t = n as u32 + 1;
    for z in 0..n as u32 {
        for x in 0..n as u32 {
            let a = z * t + x;
            m.i.extend([a, a + t, a + t + 1, a, a + t + 1, a + 1]);
        }
    }
    m
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chaque_forme_est_pleine_posee_et_tournee_vers_dehors() {
        for (nom, _, matieres) in FORMES {
            let m = forme(nom, None).unwrap_or_else(|| panic!("{nom} n'est pas dessinée"));
            assert!(m.i.len() >= 6, "{nom} est vide");
            assert!(
                m.i.iter().all(|i| (*i as usize) < m.s.len()),
                "{nom} : un triangle sort de la liste"
            );
            assert!(
                m.s.iter()
                    .all(|s| Vec3::from(s.p).is_finite()
                        && (Vec3::from(s.n).length() - 1.).abs() < 0.01),
                "{nom} : un point est faux"
            );
            assert!(
                m.s.iter().all(|s| (s.m as usize) < matieres.len()),
                "{nom} : une partie n'a pas de matière"
            );
            let (bas, haut) = m.bornes();
            assert!(
                bas.y > -0.2 * (haut.y - bas.y) && bas.y < 0.05,
                "{nom} n'est pas posée au sol : {bas} {haut}"
            );
        }
        assert!(forme("licorne", None).is_none());
    }

    #[test]
    fn les_formes_pleines_ont_leurs_faces_dehors() {
        // Le volume signé d'une forme fermée est positif quand ses faces regardent dehors.
        for nom in [
            "boite",
            "sphere",
            "statue",
            "personne",
            "socle",
            "falaise",
            "tore",
            "cylindre",
            "cone",
            "pyramide-lisse",
            "rocher",
            "colonne",
            "profil",
            "polygone",
        ] {
            let m = forme(nom, None).unwrap();
            let v: f32 = m
                .i
                .chunks(3)
                .map(|t| {
                    Vec3::from(m.s[t[0] as usize].p)
                        .dot(Vec3::from(m.s[t[1] as usize].p).cross(m.s[t[2] as usize].p.into()))
                })
                .sum();
            assert!(v > 0., "{nom} est à l'envers ({v})");
            let accord = m.i.chunks(3).filter(|t| {
                let p: Vec<Vec3> = t.iter().map(|i| m.s[*i as usize].p.into()).collect();
                (p[1] - p[0])
                    .cross(p[2] - p[0])
                    .dot(m.s[t[0] as usize].n.into())
                    >= -1e-7
            });
            assert!(
                accord.count() * 3 > m.i.len() * 95 / 100,
                "{nom} : des normales sont à l'envers"
            );
        }
    }

    #[test]
    fn polygone_concave_l_shape_extrusion() {
        let l_shape = [[0., 0.], [2., 0.], [2., 1.], [1., 1.], [1., 2.], [0., 2.]];
        let pts: Vec<Vec2> = l_shape.iter().map(|p| Vec2::from(*p)).collect();
        let tris = trianguler_polygone(&pts);
        assert_eq!(tris.len(), l_shape.len() - 2);

        let m = polygone(&l_shape);
        let (bas, haut) = m.bornes();
        assert!((bas.y - 0.).abs() < 1e-5 && (haut.y - 1.).abs() < 1e-5);
        // Area of L-shape is 2*1 + 1*1 = 3.0; extruded height 1.0 -> signed volume * 6 = 18.0
        let v6: f32 =
            m.i.chunks(3)
                .map(|t| {
                    Vec3::from(m.s[t[0] as usize].p)
                        .dot(Vec3::from(m.s[t[1] as usize].p).cross(m.s[t[2] as usize].p.into()))
                })
                .sum();
        assert!((v6 - 18.0).abs() < 1e-3, "expected 6*vol=18.0, got {v6}");
        // Reversed winding produces the same positive volume
        let mut rev = l_shape;
        rev.reverse();
        let mr = polygone(&rev);
        let vr6: f32 =
            mr.i.chunks(3)
                .map(|t| {
                    Vec3::from(mr.s[t[0] as usize].p)
                        .dot(Vec3::from(mr.s[t[1] as usize].p).cross(mr.s[t[2] as usize].p.into()))
                })
                .sum();
        assert!((vr6 - 18.0).abs() < 1e-3, "reversed winding 6*vol={vr6}");
    }
}
