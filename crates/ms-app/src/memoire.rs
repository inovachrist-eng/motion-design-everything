//! How full the memory of the AI is: a small ring beside its name, and what fills it once pressed.
//!
//! The parts are three depths of one ink, not three colours: here blue only says « now ». Pointing at one names it.

use crate::mouvement::{arrivee, eveil, ressort};
use crate::style::{bouton, ecris, etiquette, l, phrase, puce, texte, titre, touche, Teintes};
use crate::trace::{nombre, virgule};
use eframe::egui::{
    self, epaint::PathShape, pos2, vec2, Color32, Frame, Id, Margin, Rect, Response, Sense, Shape,
    Stroke, Ui,
};
use ms_agents::Memoire;
use ms_core::dis;

/// From here on, the person is told.
const PLEINE: f32 = 0.8;
/// Under this many tokens, an AI on the PC forgets the film while it works. Ollama starts at 4,096.
const PETITE: u64 = 12_000;
fn parts() -> [&'static str; 3] {
    l(
        ["Consigne et outils", "Ce que l’IA a lu", "La discussion"],
        [
            "Instructions and tools",
            "What the AI has read",
            "The conversation",
        ],
    )
}

/// How full it is, from 0 to 1, when the AI says its size.
fn plein(m: &Memoire) -> Option<f32> {
    m.place.map(|p| m.pris as f32 / p.max(1) as f32)
}
fn pour_cent(part: f32) -> String {
    let p = part * 100.0;
    match p {
        p if p > 0.0 && p < 0.1 => l("moins de 0,1 %", "less than 0.1%").into(),
        p if p > 0.0 && p < 9.95 => dis!("{} %", "{}%", virgule(format!("{p:.1}"))),
        p => dis!("{:.0} %", "{:.0}%", p),
    }
}
fn encre_de(i: usize, t: &Teintes) -> Color32 {
    t.encre
        .lerp_to_gamma(t.surface, [0.0, 0.38, 0.64][i.min(2)])
}

pub fn anneau(ui: &mut Ui, m: &Memoire, ouvert: bool, t: &Teintes) -> Response {
    let part = plein(m);
    let mot = part.map_or_else(|| nombre(m.pris), pour_cent);
    let alerte = part.is_some_and(|p| p >= PLEINE);
    let g = ui.painter().layout_job(texte(&mot, 12.5, 560.0, t.doux));
    let (b, rep) = ui.allocate_exact_size(vec2(g.size().x + 42.0, 32.0), Sense::click());
    let vu = eveil(ui.ctx(), rep.id.with("vu"), rep.hovered() || ouvert);
    ui.painter()
        .rect_filled(b, 16.0, t.creux.gamma_multiply(vu * 0.8));
    let encre = if alerte {
        t.mal
    } else {
        t.doux.lerp_to_gamma(t.encre, vu)
    };
    let (c, r) = (pos2(b.left() + 17.0, b.center().y), 6.5);
    ui.painter().circle_stroke(c, r, Stroke::new(2.5, t.filet));
    let a = ressort(
        ui.ctx(),
        rep.id.with("plein"),
        part.unwrap_or(0.0).min(1.0),
        0.5,
    );
    if a > 0.004 {
        let n = (a * 40.0).ceil().max(2.0);
        let arc = (0..=n as usize)
            .map(|i| {
                let angle = (i as f32 / n * a - 0.25) * std::f32::consts::TAU;
                c + r * egui::Vec2::angled(angle)
            })
            .collect();
        ui.painter()
            .add(PathShape::line(arc, Stroke::new(2.5, encre)));
    }
    ui.painter().galley_with_override_text_color(
        pos2(b.left() + 31.0, b.center().y - g.size().y / 2.0),
        g,
        encre,
    );
    let nom = dis!("Mémoire de l’IA, {mot}", "Memory of the AI, {mot}");
    touche(ui, &rep, &nom, ouvert, t);
    rep.on_hover_text(if ouvert {
        l("Refermer", "Close")
    } else {
        l(
            "Ce qui remplit la mémoire de l’IA",
            "What fills the memory of the AI",
        )
    })
}

/// What fills it. True when the person wants to start afresh.
pub fn detail(ui: &mut Ui, m: &Memoire, occupe: bool, t: &Teintes) -> bool {
    let mut neuf = false;
    let id = Id::unique("memoire-detail");
    let part = plein(m);
    let alerte = part.is_some_and(|p| p >= PLEINE);
    let vise: Option<usize> = ui.data(|d| d.get_temp(id)).flatten();
    let mut suivant = None;
    Frame::new()
        .fill(t.surface.lerp_to_gamma(t.creux, 0.55))
        .corner_radius(14.0)
        .inner_margin(Margin::same(16))
        .outer_margin(Margin {
            left: 14,
            right: 14,
            top: 2,
            bottom: 10,
        })
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            let large = ui.available_width();
            let (r, _) = ui.allocate_exact_size(vec2(large, 26.0), Sense::hover());
            let (gros, suite) = match (vise, m.place) {
                (Some(i), Some(p)) => (
                    nombre(m.parts[i]),
                    dis!("{} de sa mémoire", "{} of its memory", pour_cent(m.parts[i] as f32 / p as f32)),
                ),
                (Some(i), None) => (nombre(m.parts[i]), "jetons".into()),
                (None, Some(p)) => (nombre(m.pris), dis!("sur {} jetons", "of {} tokens", nombre(p))),
                (None, None) => (
                    nombre(m.pris),
                    l("jetons, taille totale non annoncée", "tokens, total size not given").into(),
                ),
            };
            let a = ecris(
                ui.painter(),
                pos2(r.left(), r.center().y),
                titre(gros, 20.0, t.encre),
            );
            let g = etiquette(
                ui.painter(),
                &suite,
                13.0,
                450.0,
                t.doux,
                r.right() - a.right() - 8.0,
            );
            ui.painter().galley(
                pos2(a.right() + 7.0, r.center().y + 2.0 - g.size().y / 2.0),
                g,
                t.doux,
            );
            ui.add_space(10.0);
            suivant = barre(ui, id, m, vise, t);
            ui.add_space(10.0);
            for (i, nom) in parts().iter().enumerate() {
                if ligne(ui, id.with(i), nom, m.parts[i], encre_de(i, t), vise == Some(i), t) {
                    suivant = Some(i);
                }
            }
            if let Some(p) = m.place {
                let libre = p.saturating_sub(m.pris);
                ligne(ui, id.with("libre"), l("Libre", "Free"), libre, t.filet, false, t);
            }
            ui.add_space(10.0);
            let petite = m.place.is_some_and(|p| p < PETITE);
            let (mots, encre) = if petite && alerte {
                (l("Sa mémoire est trop petite pour un film. Agrandis-la dans son logiciel (« context length »), à 16 000 au moins.", "Its memory is too small for a film. Make it larger in its program (“context length”), at least 16,000."), t.mal)
            } else if alerte {
                (l("Bientôt pleine : le début de la discussion risque d’être oublié.", "Nearly full: the start of the conversation may be forgotten."), t.mal)
            } else {
                (l("L’IA relit tout ceci à chaque demande. Le total vient d’elle, la répartition est estimée.", "The AI reads all this again at each request. The total comes from it, the shares are estimated."), t.doux)
            };
            ui.label(phrase(mots, 12.5, encre));
            ui.add_space(8.0);
            ui.add_enabled_ui(!occupe, |ui| {
                let b = if alerte {
                    bouton(ui, l("Repartir à neuf", "Start afresh"), true, t)
                } else {
                    puce(ui, "", l("Repartir à neuf", "Start afresh"), false, t)
                };
                neuf = b
                    .on_hover_text(l("Le film reste. La discussion s’efface, et l’IA reprend avec une mémoire vide.", "The film stays. The conversation is cleared, and the AI starts again with an empty memory."))
                    .clicked();
            });
        });
    if suivant != vise {
        ui.data_mut(|d| d.insert_temp(id, suivant));
        ui.ctx().request_repaint();
    }
    neuf
}

/// One piece for each part, as wide as it is; the rest is free.
fn barre(ui: &mut Ui, id: Id, m: &Memoire, vise: Option<usize>, t: &Teintes) -> Option<usize> {
    let (b, rep) = ui.allocate_exact_size(vec2(ui.available_width(), 26.0), Sense::hover());
    ui.painter().rect_filled(b, 7.0, t.creux);
    let venu = arrivee(ui.ctx(), id.with("venu"), 0.05);
    let tout = m.place.unwrap_or(m.pris).max(m.pris).max(1) as f32;
    let (mut x, mut dessous) = (b.left(), None);
    for (i, n) in m.parts.iter().enumerate().filter(|(_, n)| **n > 0) {
        let voulu = (*n as f32 / tout * b.width()).max(6.0);
        let large = (ressort(ui.ctx(), id.with(("part", i)), voulu, 0.5) * venu).max(0.0);
        let r = Rect::from_min_max(
            pos2(x, b.top()),
            pos2((x + large).min(b.right()), b.bottom()),
        );
        x = r.right() + 2.0;
        if rep.hover_pos().is_some_and(|p| r.expand(1.0).contains(p)) {
            dessous = Some(i);
        }
        let haut = eveil(ui.ctx(), id.with(("haut", i)), vise == Some(i));
        let bas = eveil(ui.ctx(), id.with(("bas", i)), vise.is_some_and(|v| v != i));
        ui.painter().add(Shape::rect_filled(
            r.expand2(vec2(0.0, 2.0 * haut)),
            5.0,
            encre_de(i, t).gamma_multiply(1.0 - 0.62 * bas),
        ));
    }
    let dits: Vec<String> = parts()
        .iter()
        .zip(m.parts)
        .map(|(p, n)| format!("{p} : {}", nombre(n)))
        .collect();
    rep.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Image, true, dits.join(", ")));
    dessous
}

fn ligne(ui: &mut Ui, id: Id, nom: &str, n: u64, teinte: Color32, vise: bool, t: &Teintes) -> bool {
    let (b, rep) = ui.allocate_exact_size(vec2(ui.available_width(), 26.0), Sense::hover());
    let la = eveil(ui.ctx(), id, vise);
    ui.painter()
        .rect_filled(b.expand2(vec2(8.0, 0.0)), 8.0, t.creux.gamma_multiply(la));
    let y = b.center().y;
    ui.painter()
        .circle_filled(pos2(b.left() + 5.0, y), 4.5, teinte);
    let encre = t.doux.lerp_to_gamma(t.encre, la);
    ecris(
        ui.painter(),
        pos2(b.left() + 18.0, y),
        texte(nom, 13.0, 480.0, encre),
    );
    let g = ui
        .painter()
        .layout_job(texte(nombre(n), 13.0, 560.0, encre));
    ui.painter()
        .galley(pos2(b.right() - g.size().x, y - g.size().y / 2.0), g, encre);
    rep.hovered()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shares_are_short_and_never_say_zero_for_something() {
        let dit = |p| pour_cent(p);
        assert_eq!(dit(0.0), "0 %");
        assert_eq!(dit(0.0004), "moins de 0,1 %");
        assert_eq!(dit(0.041), "4,1 %");
        assert_eq!(dit(0.0996), "10 %");
        assert_eq!(dit(1.2), "120 %");
        assert_eq!(
            plein(&Memoire {
                pris: 5,
                ..Default::default()
            }),
            None
        );
    }
}
