//! Ce que voit la caméra, ce qui bouge dans l'image, et combien d'instants il faut mêler.
use super::*;

impl Atelier {
    /// Ce que voit la caméra à cet instant : elle, son ouverture, et de quoi passer du monde à l'image.
    pub(super) fn camera(&self, t: f32) -> (Oeil, f32, Mat4) {
        let oeil = self.p.oeil(t);
        let rapport = self.l as f32 / self.h as f32;
        // Une image debout voit aussi large qu'une image couchée voit haut.
        let ouvert = 2.
            * (0.5 / oeil.foc
                * if rapport < 1. {
                    (1. / rapport).min(1.5)
                } else {
                    1.
                })
            .atan();
        let droit = Mat4::from_rotation_z(oeil.roll);
        let v = droit * Mat4::look_at_rh(oeil.ro, oeil.ta, Vec3::Y);
        (
            oeil,
            ouvert,
            Mat4::perspective_rh(ouvert, rapport, PROCHE, 700.) * v,
        )
    }

    /// Dessine l'instant `t`. L'image est lue plus tard, pendant que la suivante se dessine.
    /// Avec `flou_mouvement`, ce qui bouge est la moyenne de plusieurs instants ; ce qui ne bouge pas n'en coûte qu'un.
    pub fn dessine(&mut self, c: &Carte, t: f32) {
        let pose = self.p.scene.flou_mouvement.unwrap_or(0.).clamp(0., 1.) / self.ips.max(1.);
        let n = if self.somme.is_some() {
            ((self.bouge(t - pose / 2., t + pose / 2.) / PAS_FLOU).ceil() as u32).clamp(1, PARTS)
        } else {
            1
        };
        let part = pose / n as f32;
        let mut calcul = 0.;
        for k in 0..n {
            let a = t - pose / 2. + part * k as f32;
            calcul += self.instant(c, a.max(0.), a.max(0.) + part, k, n);
        }
        if c.chrono.is_some() {
            eprintln!("instants {n}  processeur {calcul:.1} ms");
        }
    }

    /// Le plus grand chemin fait dans l'image entre deux instants, en pixels, hors nuées de points et de traits : elles ont leur flou à elles.
    pub(super) fn bouge(&self, a: f32, b: f32) -> f32 {
        let (a, b) = (a.max(0.), b.max(0.));
        let ((oa, _, va), (_, _, vb)) = (self.camera(a), self.camera(b));
        let moitie = vec2(self.l as f32, self.h as f32) / 2.;
        let ecart = |p: Vec3, q: Vec3| {
            let (x, y) = (va * p.extend(1.), vb * q.extend(1.));
            if x.w < PROCHE || y.w < PROCHE {
                return 0.;
            }
            let (x, y) = (x.truncate() / x.w, y.truncate() / y.w);
            if x.x.abs().min(y.x.abs()) > 1.1 || x.y.abs().min(y.y.abs()) > 1.1 {
                return 0.;
            }
            ((x - y).truncate() * moitie).length()
        };
        let mut plus = 0f32;
        // La caméra, vue sur ce qui est près du sujet.
        if !self.lots.is_empty() {
            let (inv, loin) = (va.inverse(), (oa.ro - oa.ta).length() * 0.6);
            for k in 0..9 {
                let q = inv.project_point3(
                    vec3((k % 3) as f32 - 1., (k / 3) as f32 - 1., 0.9) * vec3(0.9, 0.9, 1.),
                );
                let p = oa.ro + (q - oa.ro).normalize_or_zero() * loin;
                plus = plus.max(ecart(p, p));
            }
        }
        let bouts = |m: Mat4, r: f32| {
            [Vec3::ZERO, Vec3::X * r, Vec3::Y * r, Vec3::Z * r].map(|d| m.transform_point3(d))
        };
        for (lot, no) in self.lots.iter().filter_map(|l| Some((l, l.objet?.0))) {
            if lot.fixes.is_some() {
                continue;
            }
            let o = &self.p.objets[no];
            let r = (lot.maille.haut * lot.grosseur).max_element();
            for (x, y) in self
                .p
                .places(o, a)
                .iter()
                .zip(&self.p.places(o, b))
                .take(200)
            {
                for (p, q) in bouts(x.m.into(), r).into_iter().zip(bouts(y.m.into(), r)) {
                    plus = plus.max(ecart(p, q));
                }
            }
        }
        for n in self
            .p
            .scene
            .nuees
            .iter()
            .flatten()
            .filter(|n| matches!(n.genre(), "voile" | "plaque"))
        {
            for (p, q) in bouts(self.p.etat(n, a).monde, 1.)
                .into_iter()
                .zip(bouts(self.p.etat(n, b).monde, 1.))
            {
                plus = plus.max(ecart(p, q));
            }
        }
        plus
    }
}

/// La boîte de lumière qui couvre une tranche de ce que voit la caméra, calée sur la grille pour ne pas scintiller.
pub(super) fn cascade(
    o: &Oeil,
    ouvert: f32,
    rapport: f32,
    a: f32,
    b: f32,
    soleil: Vec3,
    cote: f32,
) -> Mat4 {
    let f = (o.ta - o.ro).normalize();
    let (th, tl) = ((ouvert / 2.).tan(), (ouvert / 2.).tan() * rapport);
    let k = 1. + th * th + tl * tl;
    // La plus petite boule qui contient la tranche.
    let z = ((a + b) / 2. * k).min(b);
    let r = ((b - z).powi(2) + (k - 1.) * b * b).sqrt().max(1.);
    let r = (r * 4.).ceil() / 4.;
    let c = o.ro + f * z;
    let v = Mat4::look_at_rh(
        Vec3::ZERO,
        -soleil,
        if soleil.y.abs() > 0.98 {
            Vec3::Z
        } else {
            Vec3::Y
        },
    );
    let pas = 2. * r / cote;
    let q = v.transform_point3(c);
    let q = vec3((q.x / pas).round() * pas, (q.y / pas).round() * pas, q.z);
    let recul = 160.;
    Mat4::orthographic_rh(
        q.x - r,
        q.x + r,
        q.y - r,
        q.y + r,
        -q.z - r - recul,
        -q.z + r + 20.,
    ) * v
}
pub(super) fn plans_de(m: Mat4) -> [Vec4; 5] {
    let l = [m.row(0), m.row(1), m.row(2), m.row(3)];
    [l[3] + l[0], l[3] - l[0], l[3] + l[1], l[3] - l[1], l[2]]
        .map(|p| p / p.truncate().length().max(1e-6))
}
