//! The films open at the same time, each with its own screen, conversation, AI and bar. Nothing passes from one to the other.

use crate::barre::Barre;
use crate::discussion::Discussion;
use crate::ecran::Ecran;
use crate::harnais::Harnais;
use crate::mouvement::{eveil, glisse};
use crate::style::{dessin, ecris, etiquette, icone, l, touche, Teintes};
use eframe::egui::{self, pos2, vec2, CornerRadius, Id, Rect, Sense, Ui};
use ms_agents::ias::Ia;
use ms_agents::Modele;
use ms_core::dis;
use std::path::{Path, PathBuf};

/// The question « montage? » is asked once a film, and again when an AI has changed it.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Montage {
    Demande,
    Repondu,
}
/// Who answers, with which model, and how hard it thinks.
#[derive(Clone, Default)]
pub struct Qui {
    pub ia: Option<&'static Ia>,
    pub modele: Option<Modele>,
    pub effort: Option<String>,
}
pub struct Espace {
    /// The id of the film, for the queue and the tools.
    pub film: String,
    pub ecran: Ecran,
    pub discussion: Discussion,
    pub harnais: Harnais,
    pub discute: bool,
    pub barre: Barre,
    pub demande: Montage,
    pub qui: Qui,
}
impl Espace {
    pub fn dossier(&self) -> PathBuf {
        let f = &self.ecran.film.fichier;
        f.parent().unwrap_or(Path::new(".")).to_owned()
    }
    /// Out of sight: what only serves the eye is given back. An AI at work goes on.
    pub fn repose(&mut self) {
        let e = &mut self.ecran;
        (e.lecture, e.lecteur, e.direct) = (false, None, None);
        if !self.discussion.occupe() {
            self.discussion.lache();
        }
    }
}

pub enum Geste {
    Va(usize),
    Ferme(usize),
}
pub const HAUT: f32 = 38.0;

/// One tab for each open film.
pub fn montre(ui: &mut Ui, espaces: &[Espace], ici: usize, t: &Teintes) -> Option<Geste> {
    let mut geste = None;
    let (b, _) = ui.allocate_exact_size(vec2(ui.available_width(), HAUT), Sense::hover());
    let large = ((b.width() - 16.0) / espaces.len() as f32).clamp(64.0, 230.0);
    for (i, e) in espaces.iter().enumerate() {
        let id = Id::unique(("onglet", &e.film));
        let x = glisse(ui.ctx(), id, b.left() + 8.0 + i as f32 * large, 0.2);
        let r = Rect::from_min_size(pos2(x, b.top() + 5.0), vec2(large - 4.0, HAUT - 5.0));
        let rep = ui.interact(r, id, Sense::click());
        let la = eveil(ui.ctx(), id.with("la"), i == ici);
        let vu = eveil(ui.ctx(), id.with("vu"), ui.rect_contains_pointer(r));
        let coin = CornerRadius {
            nw: 10,
            ne: 10,
            sw: 0,
            se: 0,
        };
        ui.painter().rect_filled(
            r,
            coin,
            t.creux.gamma_multiply(0.7 * vu).lerp_to_gamma(t.page, la),
        );
        let (y, mut gauche) = (r.center().y, r.left() + 14.0);
        let (occupe, attend) = (e.discussion.occupe(), e.discussion.attend());
        if occupe {
            ui.painter().circle_filled(pos2(gauche, y), 3.5, t.vif);
            gauche += 12.0;
        }
        let nom = &e.ecran.film.titre;
        let reste = r.right() - gauche - 30.0;
        let encre = t.doux.lerp_to_gamma(t.encre, la.max(vu));
        let g = etiquette(ui.painter(), nom, 13.0, 560.0, encre, reste);
        ui.painter()
            .galley(pos2(gauche, y - g.size().y / 2.0), g, encre);
        let dit = match (attend, occupe) {
            (true, _) => dis!(
                "{nom}, l’IA attend ta réponse",
                "{nom}, the AI waits for your answer"
            ),
            (_, true) => dis!("{nom}, l’IA travaille", "{nom}, the AI is working"),
            _ => nom.clone(),
        };
        touche(ui, &rep, &dit, i == ici, t);
        if rep.clicked() {
            geste = Some(Geste::Va(i));
        }
        let ferme = rep.middle_clicked();
        rep.on_hover_text(dit);
        let c = Rect::from_center_size(pos2(r.right() - 16.0, y), vec2(24.0, 24.0));
        let croix = ui.interact(c, id.with("ferme"), Sense::click());
        let dessus = eveil(ui.ctx(), croix.id.with("vu"), croix.hovered());
        ui.painter()
            .rect_filled(c, 7.0, t.creux.gamma_multiply(dessus));
        if attend && dessus < 0.5 {
            // It waits for the person: said in ink, since blue only says « live ».
            ecris(
                ui.painter(),
                pos2(c.center().x - 3.0, y),
                crate::style::texte("?", 14.0, 700.0, t.encre),
            );
        } else {
            let force = la.max(vu) * 0.8 + 0.2 * dessus;
            dessin(
                ui.painter(),
                c.center(),
                icone::FERMER,
                12.0,
                t.doux.gamma_multiply(force),
            );
        }
        touche(
            ui,
            &croix,
            &dis!("Fermer « {nom} »", "Close “{nom}”"),
            false,
            t,
        );
        let aide = if occupe {
            l(
                "Fermer : l’IA s’arrête, la discussion est gardée (Ctrl W)",
                "Close: the AI stops, the conversation is kept (Ctrl W)",
            )
        } else {
            l(
                "Fermer : la discussion est gardée (Ctrl W)",
                "Close: the conversation is kept (Ctrl W)",
            )
        };
        if croix.on_hover_text(aide).clicked() || ferme {
            geste = Some(Geste::Ferme(i));
        }
    }
    use egui::{Key, Modifiers};
    ui.input_mut(|i| {
        if i.consume_key(Modifiers::CTRL | Modifiers::SHIFT, Key::Tab) {
            geste = Some(Geste::Va((ici + espaces.len() - 1) % espaces.len()));
        } else if i.consume_key(Modifiers::CTRL, Key::Tab) {
            geste = Some(Geste::Va((ici + 1) % espaces.len()));
        } else if i.consume_key(Modifiers::COMMAND, Key::W) {
            geste = Some(Geste::Ferme(ici));
        }
    });
    geste
}
