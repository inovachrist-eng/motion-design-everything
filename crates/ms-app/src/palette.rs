//! Every page and every action in one list, found by typing: Ctrl P, as in the editors people already know.

use crate::barre::ombre;
use crate::mouvement::arrivee;
use crate::style::{dessin, ecris, espace, etiquette, l, raccourci, texte, Teintes};
use eframe::egui::{
    self, pos2, vec2, Area, Color32, Context, Frame, Id, Key, Margin, Order, Rect, ScrollArea,
    Sense, TextEdit,
};

/// One line of the list.
pub struct Entree {
    pub quoi: &'static str,
    pub nom: String,
    /// The group it is shown under: « Aller à », « Films ouverts », « Actions ».
    pub groupe: &'static str,
    pub cle: &'static str,
}

#[derive(Default)]
pub struct Palette {
    pub ouverte: bool,
    cherche: String,
    ici: usize,
}

/// Lower case, without accents: « reglages » finds « Réglages ».
fn simple(s: &str) -> String {
    s.chars()
        .flat_map(char::to_lowercase)
        .map(|c| match c {
            'à' | 'â' | 'ä' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'î' | 'ï' => 'i',
            'ô' | 'ö' => 'o',
            'ù' | 'û' | 'ü' => 'u',
            'ç' => 'c',
            c => c,
        })
        .collect()
}

/// Every word typed is somewhere in the name, in any order.
pub fn garde(nom: &str, cherche: &str) -> bool {
    let nom = simple(nom);
    simple(cherche).split_whitespace().all(|m| nom.contains(m))
}

const LARGE: f32 = 560.0;
const LIGNE: f32 = 38.0;

impl Palette {
    pub fn ouvre(&mut self) {
        self.ouverte = true;
        self.cherche.clear();
        self.ici = 0;
    }

    /// Gives back the position, in `entrees`, of the one chosen.
    pub fn montre(&mut self, ctx: &Context, entrees: &[Entree], t: &Teintes) -> Option<usize> {
        if !self.ouverte {
            ctx.data_mut(|d| d.remove::<f64>(Id::unique("palette-venue")));
            return None;
        }
        let gardees: Vec<usize> = (0..entrees.len())
            .filter(|i| garde(&entrees[*i].nom, &self.cherche))
            .collect();
        self.ici = self.ici.min(gardees.len().saturating_sub(1));
        let (bas, haut, entre, sort) = ctx.input_mut(|i| {
            (
                i.consume_key(egui::Modifiers::NONE, Key::ArrowDown),
                i.consume_key(egui::Modifiers::NONE, Key::ArrowUp),
                i.consume_key(egui::Modifiers::NONE, Key::Enter),
                i.consume_key(egui::Modifiers::NONE, Key::Escape),
            )
        });
        if bas && !gardees.is_empty() {
            self.ici = (self.ici + 1) % gardees.len();
        }
        if haut && !gardees.is_empty() {
            self.ici = (self.ici + gardees.len() - 1) % gardees.len();
        }
        let mut pris = if entre {
            gardees.get(self.ici).copied()
        } else {
            None
        };
        let mut ferme = sort;
        let ecran = ctx.content_rect();
        let la = arrivee(ctx, Id::unique("palette-venue"), 0.0);
        Area::new(Id::unique("palette-voile"))
            .order(Order::Foreground)
            .fixed_pos(ecran.min)
            .show(ctx, |ui| {
                let r = ui.allocate_rect(ecran, Sense::click());
                ui.painter()
                    .rect_filled(ecran, 0.0, Color32::from_black_alpha((90.0 * la) as u8));
                ferme |= r.clicked();
            });
        let large = LARGE.min(ecran.width() - 40.0);
        Area::new(Id::unique("palette"))
            .order(Order::Tooltip)
            .pivot(egui::Align2::CENTER_TOP)
            .fixed_pos(pos2(
                ecran.center().x,
                ecran.top() + 90.0 + (1.0 - la) * 10.0,
            ))
            .show(ctx, |ui| {
                ui.multiply_opacity(la);
                Frame::new()
                    .fill(t.eleve)
                    .corner_radius(espace::RAYON_LG)
                    .stroke((1.0, t.filet_fort))
                    .shadow(ombre(150))
                    .inner_margin(Margin::same(espace::MENU_PAD))
                    .show(ui, |ui| {
                        ui.set_width(large - 16.0);
                        ui.spacing_mut().item_spacing = vec2(0.0, espace::MENU_GAP);
                        let champ = ui.add(
                            TextEdit::singleline(&mut self.cherche)
                                .id(Id::unique("palette-champ"))
                                .hint_text(l(
                                    "Aller à une page, un film, une action…",
                                    "Go to a page, a film, an action…",
                                ))
                                .font(egui::FontId::proportional(15.5))
                                .frame(egui::Frame::NONE)
                                .margin(Margin::symmetric(12, 10))
                                .desired_width(f32::INFINITY),
                        );
                        champ.request_focus();
                        if champ.changed() {
                            self.ici = 0;
                        }
                        let (filet, _) =
                            ui.allocate_exact_size(vec2(ui.available_width(), 9.0), Sense::hover());
                        ui.painter()
                            .hline(filet.x_range(), filet.center().y, (1.0, t.filet));
                        if gardees.is_empty() {
                            let (r, _) = ui.allocate_exact_size(
                                vec2(ui.available_width(), 44.0),
                                Sense::hover(),
                            );
                            ecris(
                                ui.painter(),
                                pos2(r.left() + 12.0, r.center().y),
                                texte(
                                    l("Rien ne correspond.", "Nothing matches."),
                                    13.5,
                                    450.0,
                                    t.doux,
                                ),
                            );
                            return;
                        }
                        ScrollArea::vertical()
                            .max_height(380.0)
                            .auto_shrink([false, true])
                            .show(ui, |ui| {
                                let mut groupe = "";
                                for (k, i) in gardees.iter().enumerate() {
                                    let e = &entrees[*i];
                                    if e.groupe != groupe {
                                        groupe = e.groupe;
                                        let (r, _) = ui.allocate_exact_size(
                                            vec2(ui.available_width(), 26.0),
                                            Sense::hover(),
                                        );
                                        ecris(
                                            ui.painter(),
                                            pos2(r.left() + 12.0, r.bottom() - 9.0),
                                            texte(groupe, 11.5, 620.0, t.doux),
                                        );
                                    }
                                    let (r, rep) = ui.allocate_exact_size(
                                        vec2(ui.available_width(), LIGNE),
                                        Sense::click(),
                                    );
                                    if rep.hovered()
                                        && rep.ctx.input(|i| i.pointer.delta() != egui::Vec2::ZERO)
                                    {
                                        self.ici = k;
                                    }
                                    let la = k == self.ici;
                                    if la {
                                        ui.painter().rect_filled(r, espace::RAYON_MD, t.survol);
                                        if bas || haut {
                                            ui.scroll_to_rect(r, None);
                                        }
                                    }
                                    let encre = if la {
                                        t.encre
                                    } else {
                                        t.doux.lerp_to_gamma(t.encre, 0.5)
                                    };
                                    dessin(
                                        ui.painter(),
                                        pos2(r.left() + 22.0, r.center().y),
                                        e.quoi,
                                        16.0,
                                        encre,
                                    );
                                    let g = etiquette(
                                        ui.painter(),
                                        &e.nom,
                                        14.0,
                                        520.0,
                                        encre,
                                        r.width() - 150.0,
                                    );
                                    ui.painter().galley(
                                        pos2(r.left() + 44.0, r.center().y - g.size().y / 2.0),
                                        g,
                                        encre,
                                    );
                                    if !e.cle.is_empty() {
                                        raccourci(
                                            ui.painter(),
                                            pos2(r.right() - 10.0, r.center().y),
                                            e.cle,
                                            t,
                                        );
                                    }
                                    rep.widget_info(|| {
                                        egui::WidgetInfo::selected(
                                            egui::Role::Button,
                                            true,
                                            la,
                                            &e.nom,
                                        )
                                    });
                                    if rep.clicked() {
                                        pris = Some(*i);
                                    }
                                }
                            });
                        let (pied, _) = ui
                            .allocate_exact_size(vec2(ui.available_width(), 30.0), Sense::hover());
                        let r = Rect::from_min_max(pied.min, pied.max);
                        ecris(
                            ui.painter(),
                            pos2(r.left() + 12.0, r.center().y + 2.0),
                            texte(
                                l(
                                    "↑ ↓ pour choisir, Entrée pour y aller, Échap pour fermer",
                                    "↑ ↓ to choose, Enter to go, Esc to close",
                                ),
                                11.5,
                                450.0,
                                t.doux,
                            ),
                        );
                    });
            });
        if pris.is_some() || ferme {
            self.ouverte = false;
        }
        pris
    }
}

#[cfg(test)]
mod tests {
    use super::garde;

    #[test]
    fn finds_without_accents_and_in_any_order() {
        assert!(garde("Réglages", "reglages"));
        assert!(garde("Outils de l’IA", "ia outils"));
        assert!(!garde("Voix", "atelier"));
        assert!(garde("Atelier", ""));
    }
}
