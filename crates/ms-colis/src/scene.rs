//! The top of the page: the words « Motion Studio » in volume, in a real place, and the ball that dots their « i ».
//!
//! The second « i » has no dot as long as the program is not there. While it is being put in place, the ball bounces
//! from letter to letter, a day goes by, and the last bounce ends on that « i ».

use eframe::egui::{
    epaint::{Mesh, RectShape, Vertex},
    pos2, vec2, Color32, ColorImage, Context, Painter, Pos2, Rect, TextureHandle, TextureOptions,
};
use ms_style::mouvement::est_calme;

pub const LARGE: f32 = 980.0;
pub const HAUT: f32 = 400.0;

/// The tops of the letters the ball touches, read on the pictures (`images/fabrication`), from one « i » to the other.
const HALTES: [[f32; 2]; 8] = [
    [321.5, 269.0],
    [377.0, 267.5],
    [457.5, 266.5],
    [555.0, 249.0],
    [624.0, 252.0],
    [707.0, 267.5],
    [782.5, 244.5],
    [817.5, 267.0],
];
const DERNIERE: usize = HALTES.len() - 1;
const RAYON: f32 = 18.0;
/// The dot of an « i » does not touch it.
const JOUR: f32 = 6.0;

const LIEUX: [&[u8]; 5] = [
    include_bytes!("../images/mer.jpg"),
    include_bytes!("../images/statue.jpg"),
    include_bytes!("../images/foret.jpg"),
    include_bytes!("../images/desert.jpg"),
    include_bytes!("../images/ville.jpg"),
];
/// The place opens when the ball lands on this letter.
const S_OUVRE: [usize; 5] = [0, 2, 3, 5, DERNIERE];
/// On the sea, the words stand a little higher than on the ground.
const MONTE: [f32; 5] = [11.0, 0.0, 0.0, 0.0, 0.0];

/// Seconds of a bounce, and of the opening of a place.
const BOND: f64 = 0.56;
const OUVERTURE: f64 = 0.85;

#[derive(Clone, Copy, PartialEq)]
pub enum But {
    /// The second « i » waits for its dot.
    Attend,
    /// How much is done, from 0 to 1.
    Avance(f32),
    /// Both have their dot.
    Pose,
    /// Neither has any more.
    Retire,
}

#[derive(Clone, Copy)]
struct Bond {
    de: usize,
    vers: usize,
    depart: f64,
}

pub struct Scene {
    lieux: [Option<TextureHandle>; 5],
    boule: TextureHandle,
    lieu: usize,
    avant: usize,
    ouvert: f64,
    ou_ouvert: Pos2,
    bond: Option<Bond>,
    la: usize,
    ne: Option<f64>,
    tombe: Option<f64>,
}

fn lis(b: &[u8]) -> ColorImage {
    let i = image::load_from_memory(b)
        .expect("a picture of the installer")
        .to_rgba8();
    ColorImage::from_rgba_unmultiplied([i.width() as usize, i.height() as usize], &i)
}

/// The height of a ball let go from `h`, that keeps less than half of its speed at each touch. 0: it rests.
fn chute(t: f32, h: f32) -> f32 {
    const G: f32 = 1900.0;
    let (mut t, mut v) = (t - (2.0 * h / G).sqrt(), (2.0 * G * h).sqrt() * 0.46);
    if t < 0.0 {
        let u = t + (2.0 * h / G).sqrt();
        return h - G * u * u / 2.0;
    }
    while v > 60.0 {
        let dure = 2.0 * v / G;
        if t < dure {
            return v * t - G * t * t / 2.0;
        }
        t -= dure;
        v *= 0.46;
    }
    0.0
}

impl Scene {
    /// `pose`: the program is already there, and both « i » have their dot.
    pub fn new(ctx: &Context, pose: bool) -> Self {
        let mut s = Self {
            lieux: Default::default(),
            boule: ctx.load_texture(
                "boule",
                lis(include_bytes!("../images/boule.png")),
                TextureOptions::LINEAR,
            ),
            lieu: 0,
            avant: 0,
            ouvert: f64::NEG_INFINITY,
            ou_ouvert: Pos2::ZERO,
            bond: None,
            la: if pose { DERNIERE } else { 0 },
            ne: None,
            tombe: None,
        };
        s.prends(ctx, 0);
        s
    }
    /// A place is read when it is about to be seen, and let go after.
    fn prends(&mut self, ctx: &Context, i: usize) {
        if self.lieux[i].is_none() {
            let nom = format!("lieu-{i}");
            self.lieux[i] = Some(ctx.load_texture(nom, lis(LIEUX[i]), TextureOptions::LINEAR));
        }
    }
    /// Back to the start, for another try.
    pub fn recommence(&mut self) {
        (self.la, self.bond, self.tombe) = (0, None, None);
    }
    pub fn est_sombre(&self) -> bool {
        self.lieu == LIEUX.len() - 1
    }
    fn halte(&self, i: usize) -> Pos2 {
        let jour = if i == 0 || i == DERNIERE { JOUR } else { 0.0 };
        pos2(HALTES[i][0], HALTES[i][1] - RAYON - jour - MONTE[self.lieu])
    }
    fn arrive(&mut self, ctx: &Context, i: usize, t: f64) {
        self.la = i;
        let Some(lieu) = S_OUVRE
            .iter()
            .rposition(|h| *h <= i)
            .filter(|l| *l > self.lieu)
        else {
            return;
        };
        self.prends(ctx, lieu);
        (self.avant, self.lieu, self.ouvert) = (self.lieu, lieu, t);
        self.ou_ouvert = self.halte(i);
    }

    /// Draws all, with its top left corner in `r`. True when the last bounce has ended.
    pub fn dessine(&mut self, ctx: &Context, p: &Painter, r: Rect, but: But) -> bool {
        let (t, calme) = (ctx.input(|i| i.time), est_calme(ctx));
        // Where the work allows the ball to be: the last « i » only when all is done.
        let permis = match but {
            // It leaves the first « i » at once: the dot that stays there is another one.
            But::Avance(a) => ((a * DERNIERE as f32) as usize).clamp(1, DERNIERE - 1),
            But::Pose => DERNIERE,
            But::Attend | But::Retire => self.la,
        };
        if calme {
            if permis != self.la {
                self.arrive(ctx, permis, f64::NEG_INFINITY);
            }
            self.bond = None;
        } else if let Some(b) = self.bond.filter(|b| t - b.depart >= BOND) {
            self.arrive(ctx, b.vers, t);
            self.bond = None;
        }
        let en_route = matches!(but, But::Avance(_)) || (but == But::Pose && self.la != DERNIERE);
        if self.bond.is_none() && en_route && !calme {
            self.bond = Some(Bond {
                de: self.la,
                // One letter at a time: what is quick to copy does not make it fly.
                vers: permis.clamp(self.la, self.la + 1),
                depart: t,
            });
        }

        let ouverture = if calme {
            1.0
        } else {
            ((t - self.ouvert) / OUVERTURE).min(1.0) as f32
        };
        if ouverture < 1.0 {
            self.lieu_entier(p, r, self.avant);
            self.rond(p, r, ouverture);
            ctx.request_repaint();
        } else {
            self.lieu_entier(p, r, self.lieu);
            for (i, l) in self.lieux.iter_mut().enumerate() {
                if i != self.lieu {
                    *l = None;
                }
            }
        }

        // The first dot falls in its place when the page opens, and never leaves it.
        let ne = *self.ne.get_or_insert(t);
        let depuis = (t - ne) as f32 - 0.25;
        let haut = if calme {
            0.0
        } else {
            chute(depuis.max(0.0), 330.0)
        };
        if haut > 0.0 {
            ctx.request_repaint();
        }
        let part = match but {
            But::Retire if !calme => {
                let d = *self.tombe.get_or_insert(t);
                ctx.request_repaint();
                Some((t - d) as f32)
            }
            But::Retire => Some(9.0),
            _ => None,
        };
        // Without movement, the ball stands on the letter the work has reached.
        let posee = calme && en_route && self.la != 0;
        for (i, vu) in [
            (0, true),
            (self.la, posee),
            (DERNIERE, self.la == DERNIERE && self.bond.is_none()),
        ] {
            if !vu {
                continue;
            }
            let mut c = self.halte(i) - vec2(0.0, haut);
            if let Some(d) = part {
                // Pushed aside, then falling.
                let d = (d - if i == 0 { 0.12 } else { 0.0 }).max(0.0);
                c += vec2(46.0 * d, 900.0 * d * d - 210.0 * d);
            }
            self.boule(p, r, c, 0.0);
        }
        if let Some(b) = self.bond {
            let k = ((t - b.depart) / BOND) as f32;
            let (de, vers) = (self.halte(b.de), self.halte(b.vers));
            let saut = if b.de == b.vers { 34.0 } else { 74.0 };
            let c = de.lerp(vers, k) - vec2(0.0, saut * 4.0 * k * (1.0 - k));
            // It flattens on the letter, and stretches when it goes fast.
            let touche = 1.0 - (k.min(1.0 - k) / 0.09).min(1.0);
            self.boule(
                p,
                r,
                c,
                0.2 * touche - 0.07 * (2.0 * k - 1.0).abs() * (1.0 - touche),
            );
            ctx.request_repaint();
        }
        but == But::Pose && self.la == DERNIERE && self.bond.is_none() && ouverture >= 1.0
    }

    /// `aplati`: how much shorter, and wider by the same. It stays on its foot.
    fn boule(&self, p: &Painter, r: Rect, c: Pos2, aplati: f32) {
        let t = vec2(RAYON * (1.0 + 0.6 * aplati), RAYON * (1.0 - aplati));
        let c = r.min + c.to_vec2() + vec2(0.0, RAYON - t.y);
        let entier = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
        p.add(
            RectShape::filled(Rect::from_center_size(c, 2.0 * t), 0.0, Color32::WHITE)
                .with_texture(self.boule.id(), entier),
        );
    }
    fn lieu_entier(&self, p: &Painter, r: Rect, i: usize) {
        if let Some(l) = &self.lieux[i] {
            let entier = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
            p.image(l.id(), r, entier, Color32::WHITE);
        }
    }
    /// The new place opens as a circle from the ball that has just landed.
    fn rond(&self, p: &Painter, r: Rect, k: f32) {
        let Some(l) = &self.lieux[self.lieu] else {
            return;
        };
        let k = 1.0 - (1.0 - k).powi(3);
        let c = r.min + self.ou_ouvert.to_vec2();
        let loin = [
            r.left_top(),
            r.right_top(),
            r.left_bottom(),
            r.right_bottom(),
        ]
        .into_iter()
        .fold(0.0f32, |m, q| m.max(q.distance(c)));
        let rayon = k * (loin + 2.0);
        const N: u32 = 128;
        let mut m = Mesh::with_texture(l.id());
        let mut point = |q: Pos2, color| {
            m.vertices.push(Vertex {
                pos: q,
                uv: pos2((q.x - r.left()) / r.width(), (q.y - r.top()) / r.height()),
                color,
            });
        };
        point(c, Color32::WHITE);
        for i in 0..N {
            let a = std::f32::consts::TAU * i as f32 / N as f32;
            let d = vec2(a.cos(), a.sin());
            point(c + d * rayon, Color32::WHITE);
            point(c + d * (rayon + 1.2), Color32::TRANSPARENT);
        }
        for i in 0..N {
            let (a, b) = (1 + 2 * i, 1 + 2 * ((i + 1) % N));
            m.add_triangle(0, a, b);
            m.add_triangle(a, a + 1, b);
            m.add_triangle(b, a + 1, b + 1);
        }
        p.with_clip_rect(r).add(m);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_ball_let_go_falls_bounces_lower_and_rests() {
        assert_eq!(chute(0.0, 330.0), 330.0);
        let hauteurs: Vec<f32> = (0..200).map(|i| chute(i as f32 / 60.0, 330.0)).collect();
        assert!(hauteurs.iter().all(|h| (-0.01..=330.0).contains(h)));
        let touche = hauteurs.windows(2).position(|w| w[1] > w[0]).unwrap();
        assert!(hauteurs[touche..].iter().all(|h| *h < 80.0));
        assert_eq!(hauteurs[199], 0.0);
    }

    #[test]
    fn the_ball_goes_to_the_last_letter_only_when_all_is_done() {
        let ctx = Context::default();
        let mut s = Scene::new(&ctx, false);
        let (mut vues, mut fini) = (vec![], None);
        for i in 0..900 {
            let t = i as f64 / 30.0;
            let but = if t < 8.0 {
                But::Avance((t / 8.0) as f32)
            } else {
                But::Pose
            };
            let entree = eframe::egui::RawInput {
                time: Some(t),
                ..Default::default()
            };
            let mut vu = ctx.run_ui(entree, |ui| {
                let p = ui.painter().clone();
                if s.dessine(
                    ui.ctx(),
                    &p,
                    Rect::from_min_size(Pos2::ZERO, vec2(LARGE, HAUT)),
                    but,
                ) {
                    fini.get_or_insert(t);
                }
            });
            // No graphics card takes the textures here.
            vu.textures_delta.clear();
            assert!(t >= 8.0 || s.la < DERNIERE);
            if vues.last() != Some(&s.lieu) {
                vues.push(s.lieu);
            }
        }
        assert_eq!(vues, [0, 1, 2, 3, 4], "a day goes by, in order");
        assert!(fini.is_some_and(|t| t < 14.0), "{fini:?}");
    }
}
