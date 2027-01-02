//! A film as a glass folder: its pictures stand inside, seen sharp above the glass and blurred through it.
//!
//! The window has no blur of what is behind. So each picture has a second one, small and already blurred,
//! and the glass is cut in upright strips: only the part of a blurred picture inside the glass is drawn.

use crate::mouvement::{est_calme, eveil, glisse, ressort};
use crate::style::{etiquette, touche, Teintes};
use eframe::egui::{
    self,
    epaint::{Mesh, RectShape, Vertex, WHITE_UV},
    pos2, vec2, Color32, ColorImage, Context, Pos2, Rect, Response, Sense, TextureHandle,
    TextureId, TextureOptions, Ui, Vec2,
};
use image::{imageops, RgbaImage};

/// The folder is drawn in these units, then brought to its place.
const LARGE: f32 = 340.0;
const HAUT: f32 = 272.0;
/// Room above it, for the pictures that rise.
const AIR: f32 = 58.0;
const COIN: f32 = 22.0;
const FEUILLE: Vec2 = vec2(288.0, 168.0);
/// Width of a blurred picture, and the empty border its blur spreads in.
const FLOU: u32 = 64;
const MARGE: u32 = 10;

/// A picture and its blur. The blur carries its empty border.
#[derive(Clone)]
pub struct Vue {
    pub nette: TextureHandle,
    floue: TextureHandle,
}
/// The same before it goes to the graphics card.
pub struct VueLue {
    nette: ColorImage,
    floue: ColorImage,
}
fn image_de(i: &RgbaImage) -> ColorImage {
    // Blurred with its empty border, a picture has its light already multiplied.
    ColorImage::from_rgba_premultiplied([i.width() as usize, i.height() as usize], i)
}
pub fn floute(i: &RgbaImage) -> ColorImage {
    let h = (FLOU * i.height() / i.width().max(1)).max(1);
    let petite = imageops::resize(i, FLOU, h, imageops::FilterType::Triangle);
    let mut large = RgbaImage::new(FLOU + 2 * MARGE, h + 2 * MARGE);
    imageops::replace(&mut large, &petite, MARGE.into(), MARGE.into());
    image_de(&imageops::blur(&large, 2.6))
}
/// Reads a picture and keeps the middle that fits a sheet.
pub fn lis(p: &std::path::Path) -> Option<VueLue> {
    let i = image::open(p).ok()?;
    let nette = i
        .resize_to_fill(480, 280, imageops::FilterType::Triangle)
        .to_rgba8();
    Some(VueLue {
        floue: floute(&nette),
        nette: image_de(&nette),
    })
}
impl VueLue {
    pub fn pose(self, ctx: &Context, nom: &str) -> Vue {
        let douce = TextureOptions {
            mipmap_mode: Some(egui::TextureFilter::Linear),
            ..TextureOptions::LINEAR
        };
        Vue {
            nette: ctx.load_texture(nom, self.nette, douce),
            floue: ctx.load_texture(format!("{nom}-flou"), self.floue, TextureOptions::LINEAR),
        }
    }
}

fn doux(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
fn coin(x: f32) -> f32 {
    let d = COIN - x.min(LARGE - x);
    if d <= 0.0 {
        0.0
    } else {
        COIN - (COIN * COIN - d * d).max(0.0).sqrt()
    }
}
fn haut_du_dos(x: f32) -> f32 {
    34.0 * (1.0 - doux((x - 146.0) / 52.0)) + coin(x)
}
fn haut_du_verre(x: f32) -> f32 {
    82.0 + 30.0 * doux((x - 118.0) / 54.0) + coin(x)
}
fn colonnes() -> Vec<f32> {
    let bord = [0.0, 0.4, 1.6, 3.6, 6.4, 10.0, 15.0, 22.0];
    let milieu = (0..=13).map(|i| 112.0 + i as f32 * 7.0);
    let mut x: Vec<f32> = bord
        .into_iter()
        .chain([52.0, 82.0])
        .chain(milieu)
        .chain([232.0, 262.0, 290.0])
        .collect();
    x.extend(bord.iter().rev().map(|b| LARGE - b));
    x
}

/// A shape between two edges, cut in upright strips.
struct Forme {
    haut: Vec<Pos2>,
    bas: Vec<Pos2>,
}
impl Forme {
    fn new(haut: impl Fn(f32) -> f32, pose: impl Fn(Pos2) -> Pos2) -> Self {
        let x = colonnes();
        Self {
            haut: x.iter().map(|x| pose(pos2(*x, haut(*x)))).collect(),
            bas: x.iter().map(|x| pose(pos2(*x, HAUT - coin(*x)))).collect(),
        }
    }
    /// Its skin: the colour is asked at each point, and the edge fades over one pixel.
    fn peau(
        &self,
        image: TextureId,
        uv: impl Fn(Pos2) -> Pos2,
        teinte: impl Fn(Pos2, f32) -> Color32,
    ) -> Mesh {
        const RANGS: usize = 9;
        let mut m = Mesh::with_texture(image);
        let n = self.haut.len();
        for (h, b) in self.haut.iter().zip(&self.bas) {
            for k in 0..=RANGS {
                let v = k as f32 / RANGS as f32;
                let pos = h.lerp(*b, v);
                m.vertices.push(Vertex {
                    pos,
                    uv: uv(pos),
                    color: teinte(pos, v),
                });
            }
        }
        let rang = (RANGS + 1) as u32;
        for i in 0..n as u32 - 1 {
            for k in 0..RANGS as u32 {
                let (a, d) = (i * rang + k, (i + 1) * rang + k);
                m.add_triangle(a, d, a + 1);
                m.add_triangle(a + 1, d, d + 1);
            }
        }
        // The edge, all around: one more point outside, that has no colour.
        let tour: Vec<u32> = (0..n as u32)
            .map(|i| i * rang)
            .chain((0..n as u32).rev().map(|i| i * rang + RANGS as u32))
            .collect();
        let premier = m.vertices.len() as u32;
        let l = tour.len();
        for i in 0..l {
            let p = |k: usize| m.vertices[tour[k % l] as usize].pos;
            let sens = p(i + 1) - p(i + l - 1);
            let dehors = if sens.length() > 0.01 {
                vec2(sens.y, -sens.x).normalized()
            } else {
                Vec2::ZERO
            };
            let v = m.vertices[tour[i] as usize];
            m.vertices.push(Vertex {
                pos: v.pos + dehors,
                uv: v.uv,
                color: Color32::TRANSPARENT,
            });
        }
        for i in 0..l {
            let (a, b) = (tour[i], tour[(i + 1) % l]);
            let (c, d) = (premier + i as u32, premier + ((i + 1) % l) as u32);
            m.add_triangle(a, c, b);
            m.add_triangle(b, c, d);
        }
        m
    }
    /// The part of a turned picture that is inside.
    fn dedans(&self, f: &Feuille, image: TextureId, teinte: Color32) -> Mesh {
        let mut m = Mesh::with_texture(image);
        // The blurred picture is larger than the sheet, by its empty border on each side.
        let marge = f.taille * (MARGE as f32 / FLOU as f32) * vec2(1.0, f.taille.x / f.taille.y);
        let taille = f.taille + 2.0 * marge;
        let tour = egui::emath::Rot2::from_angle(f.angle);
        let quatre = [
            vec2(-0.5, -0.5),
            vec2(0.5, -0.5),
            vec2(0.5, 0.5),
            vec2(-0.5, 0.5),
        ];
        let feuille: Vec<Pos2> = quatre
            .iter()
            .map(|q| f.centre + tour * (*q * taille))
            .collect();
        for i in 1..self.haut.len() {
            let bande = [self.haut[i - 1], self.haut[i], self.bas[i], self.bas[i - 1]];
            let reste = (0..4).fold(feuille.clone(), |p, k| {
                coupe(&p, bande[k], bande[(k + 1) % 4])
            });
            let premier = m.vertices.len() as u32;
            for p in &reste {
                let q = tour.inverse() * (*p - f.centre) / taille;
                m.vertices.push(Vertex {
                    pos: *p,
                    uv: pos2(q.x + 0.5, q.y + 0.5),
                    color: teinte,
                });
            }
            for k in 2..reste.len() as u32 {
                m.add_triangle(premier, premier + k - 1, premier + k);
            }
        }
        m
    }
}
/// Keeps what is on the right of the way from `a` to `b`, as the eye sees it.
fn coupe(p: &[Pos2], a: Pos2, b: Pos2) -> Vec<Pos2> {
    let cote = |q: Pos2| (b.x - a.x) * (q.y - a.y) - (b.y - a.y) * (q.x - a.x);
    let mut reste = Vec::with_capacity(p.len() + 1);
    for i in 0..p.len() {
        let (q, r) = (p[i], p[(i + 1) % p.len()]);
        let (cq, cr) = (cote(q), cote(r));
        if cq >= 0.0 {
            reste.push(q);
        }
        if (cq >= 0.0) != (cr >= 0.0) {
            reste.push(q.lerp(r, cq / (cq - cr)));
        }
    }
    reste
}

struct Feuille {
    centre: Pos2,
    taille: Vec2,
    angle: f32,
}

pub struct Dossier<'a> {
    pub titre: &'a str,
    pub dessous: &'a str,
    /// The first is the ground of the folder, the others stand in it.
    pub vues: &'a [Vue],
    /// It has been pressed and gives its film.
    pub ouvert: bool,
    /// Its place among those that arrive together.
    pub rang: usize,
}

/// Height of a folder `large` points wide.
pub fn hauteur(large: f32) -> f32 {
    (HAUT + AIR) * large / LARGE
}

pub fn dossier(ui: &mut Ui, large: f32, d: &Dossier, t: &Teintes) -> Response {
    let (place, rep) = ui.allocate_exact_size(vec2(large, hauteur(large)), Sense::click());
    let ctx = ui.ctx().clone();
    let e = large / LARGE;
    let vivant = rep.hovered() || rep.has_focus() || d.ouvert;
    // They come one after the other, once.
    let maintenant = ctx.input(|i| i.time);
    let ne: f64 =
        ctx.data_mut(|m| *m.get_temp_mut_or_insert_with(rep.id.with("ne"), || maintenant));
    let venu = maintenant - ne > 0.055 * d.rang as f64;
    if !venu {
        ctx.request_repaint();
    }
    let la = if est_calme(&ctx) {
        1.0
    } else {
        glisse(&ctx, rep.id.with("venu"), f32::from(u8::from(venu)), 0.5)
    };
    let arrive = ressort(&ctx, rep.id.with("arrive"), f32::from(u8::from(venu)), 0.62);
    let origine = place.min + vec2(0.0, AIR * e + (1.0 - la) * 18.0);
    let vers = |p: Pos2| origine + p.to_vec2() * e;
    let mut p = ui.painter().clone();
    p.multiply_opacity(la.clamp(0.0, 1.0));
    let blanc = |a: f32| Color32::from_white_alpha((a.clamp(0.0, 1.0) * 255.0) as u8);
    let noir = |a: f32| Color32::from_black_alpha((a.clamp(0.0, 1.0) * 255.0) as u8);

    // Its shadow sinks when it opens: the folder leaves the ground.
    let leve = ressort(&ctx, rep.id.with("leve"), f32::from(u8::from(vivant)), 0.5);
    let base = Rect::from_min_max(
        vers(pos2(14.0, 60.0)),
        vers(pos2(LARGE - 14.0, HAUT + 6.0 + 5.0 * leve)),
    );
    p.add(
        RectShape::filled(
            base,
            26.0 * e,
            noir(if ui.visuals().dark_mode { 0.55 } else { 0.22 }),
        )
        .with_blur_width((26.0 + 16.0 * leve) * e),
    );

    let dos = Forme::new(haut_du_dos, vers);
    let sol = Rect::from_min_max(vers(pos2(0.0, 0.0)), vers(pos2(LARGE, HAUT)));
    // The picture covers the whole back and keeps its shape.
    let fond = |marge: bool| {
        move |q: Pos2| {
            let (l, h) = (FLOU as f32, FLOU as f32 * 280.0 / 480.0);
            let voit = (sol.width() / sol.height()) / (l / h);
            let u = 0.5 + ((q.x - sol.left()) / sol.width() - 0.5) * voit;
            let v = ((q.y - sol.top()) / sol.height()).clamp(0.0, 1.0);
            if !marge {
                return pos2(u, v);
            }
            // Inside its border, where the blur has not faded yet.
            let (m, u, v) = (MARGE as f32, u.clamp(0.04, 0.96), 0.06 + 0.88 * v);
            pos2(
                (m + u * l) / (l + 2.0 * m),
                (m + v * h.floor()) / (h.floor() + 2.0 * m),
            )
        }
    };
    let papier = [
        Color32::from_rgb(92, 94, 104),
        Color32::from_rgb(62, 63, 71),
    ];
    let ombre = |_: Pos2, v: f32| Color32::WHITE.lerp_to_gamma(Color32::from_gray(120), v);
    match d.vues.first() {
        Some(v) => p.add(dos.peau(v.nette.id(), fond(false), ombre)),
        None => p.add(dos.peau(
            TextureId::default(),
            |_| WHITE_UV,
            |_, v| papier[0].lerp_to_gamma(papier[1], v),
        )),
    };
    p.line(dos.haut.clone(), (1.0, blanc(0.28)));

    // The farther a sheet stands, the later it answers.
    let feuilles: Vec<Feuille> = (0..3)
        .map(|k| {
            let s =
                |nom: &str, a: f32| ressort(&ctx, rep.id.with((nom, k)), a, 0.42 + 0.07 * k as f32);
            let (h, o) = (
                s("survol", f32::from(u8::from(vivant))),
                s("ouvre", f32::from(u8::from(d.ouvert))),
            );
            let cote = [-1.0, 1.0, 0.12][k];
            let y =
                84.0 - 11.0 * k as f32 - h * (24.0 + 9.0 * k as f32) - o * (34.0 + 12.0 * k as f32)
                    + (1.0 - arrive) * (70.0 + 20.0 * k as f32);
            Feuille {
                centre: vers(pos2(
                    LARGE / 2.0 + cote * (h * 11.0 + o * 26.0),
                    y + FEUILLE.y / 2.0,
                )),
                taille: FEUILLE * e * (1.0 - 0.02 * k as f32),
                angle: (cote * (0.4 + h * 2.9 + o * 4.0)).to_radians(),
            }
        })
        .collect();
    let entier = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
    let vue = |k: usize| d.vues.get(k + 1).or(d.vues.last());
    for (k, f) in feuilles.iter().enumerate().rev() {
        let r = Rect::from_center_size(f.centre, f.taille);
        p.add(
            RectShape::filled(r.translate(vec2(0.0, 2.0 * e)), 13.0 * e, noir(0.42))
                .with_blur_width(12.0 * e)
                .with_angle(f.angle),
        );
        match vue(k) {
            Some(v) => p.add(
                RectShape::filled(r, 11.0 * e, Color32::from_gray(255 - 26 * k as u8))
                    .with_texture(v.nette.id(), entier)
                    .with_angle(f.angle),
            ),
            None => p.add(
                RectShape::filled(r, 11.0 * e, Color32::from_gray(232 - 22 * k as u8))
                    .with_angle(f.angle),
            ),
        };
        p.add(
            RectShape::new(
                r,
                11.0 * e,
                Color32::TRANSPARENT,
                (1.0, blanc(0.2)),
                egui::StrokeKind::Inside,
            )
            .with_angle(f.angle),
        );
    }

    // The glass leans toward the person: its top comes down, and grows a little.
    let penche = ressort(
        &ctx,
        rep.id.with("penche"),
        if d.ouvert {
            24.0
        } else if vivant {
            13.0
        } else {
            0.0
        },
        0.5,
    )
    .to_radians();
    let incline = |q: Pos2| {
        let h = HAUT - q.y;
        vers(pos2(
            LARGE / 2.0 + (q.x - LARGE / 2.0) * (1.0 + 0.0011 * h * penche.sin()),
            HAUT - h * (1.0 - 0.62 * penche.sin()),
        ))
    };
    let verre = Forme::new(haut_du_verre, incline);
    p.add(
        RectShape::filled(
            Rect::from_min_max(
                incline(pos2(6.0, 96.0)),
                incline(pos2(LARGE - 6.0, HAUT - 20.0)),
            ),
            20.0 * e,
            noir(0.32),
        )
        .with_blur_width(20.0 * e),
    );
    match d.vues.first() {
        Some(v) => p.add(verre.peau(v.floue.id(), fond(true), |_, _| Color32::from_gray(150))),
        None => p.add(verre.peau(TextureId::default(), |_| WHITE_UV, |_, _| papier[1])),
    };
    for (k, f) in feuilles.iter().enumerate().rev() {
        if let Some(v) = vue(k) {
            p.add(verre.dedans(f, v.floue.id(), Color32::from_gray(225)));
        }
    }
    // Frost, then the dark that carries the words, then the light of the pointer.
    let souris = rep.hover_pos();
    let lueur = eveil(&ctx, rep.id.with("lueur"), souris.is_some());
    let ou = ctx.data_mut(|m| {
        let garde = m.get_temp_mut_or_insert_with(rep.id.with("ou"), || place.center());
        *garde = souris.unwrap_or(*garde);
        *garde
    });
    p.add(verre.peau(
        TextureId::default(),
        |_| WHITE_UV,
        |_, v| noir(0.10 + 0.62 * doux(v * 1.15)),
    ));
    p.add(verre.peau(
        TextureId::default(),
        |_| WHITE_UV,
        |q, v| {
            let pres = 1.0 - (q.distance(ou) / (150.0 * e)).min(1.0);
            blanc(0.055 + 0.15 * (1.0 - v * 2.4).max(0.0) + 0.17 * lueur * pres * pres)
        },
    ));
    p.line(verre.haut.clone(), (1.2, blanc(0.55)));
    let bord: Vec<Pos2> = verre.bas.to_vec();
    p.line(bord, (1.0, blanc(0.12)));

    let large_du_mot = (LARGE - 44.0) * e;
    let g = etiquette(&p, d.titre, 17.0, 640.0, Color32::WHITE, large_du_mot);
    p.galley(
        vers(pos2(22.0, HAUT - 45.0)) - vec2(0.0, g.size().y / 2.0),
        g,
        Color32::WHITE,
    );
    let g = etiquette(
        &p,
        d.dessous,
        13.0,
        480.0,
        Color32::from_gray(214),
        large_du_mot,
    );
    p.galley(
        vers(pos2(22.0, HAUT - 22.0)) - vec2(0.0, g.size().y / 2.0),
        g,
        Color32::WHITE,
    );
    touche(ui, &rep, &format!("{}, {}", d.titre, d.dessous), false, t);
    rep
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_part_behind_the_glass_is_kept() {
        let carre = [
            pos2(0.0, 0.0),
            pos2(10.0, 0.0),
            pos2(10.0, 10.0),
            pos2(0.0, 10.0),
        ];
        let bande = [
            pos2(4.0, -5.0),
            pos2(6.0, -5.0),
            pos2(6.0, 5.0),
            pos2(4.0, 5.0),
        ];
        let reste = (0..4).fold(carre.to_vec(), |p, k| {
            coupe(&p, bande[k], bande[(k + 1) % 4])
        });
        let r = Rect::from_points(&reste);
        assert!(
            r.min.distance(pos2(4.0, 0.0)) + r.max.distance(pos2(6.0, 5.0)) < 0.001,
            "{r:?}"
        );
        let loin = (0..4).fold(carre.to_vec(), |p, k| {
            coupe(
                &p,
                bande[k] + vec2(20.0, 0.0),
                bande[(k + 1) % 4] + vec2(20.0, 0.0),
            )
        });
        assert!(loin.is_empty());
    }

    #[test]
    fn the_glass_stays_under_the_top_of_the_folder() {
        for x in colonnes() {
            assert!(haut_du_verre(x) > haut_du_dos(x), "{x}");
        }
        assert!(colonnes().windows(2).all(|w| w[0] < w[1]));
    }
}
