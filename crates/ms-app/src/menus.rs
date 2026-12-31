//! The menus of the window: one frame, one kind of line, whether they open from a button or from a right click.

use crate::barre::ombre;
use crate::mouvement::eveil;
use crate::style::{dessin, ecris, espace, icone, l, texte, touche, Teintes};
use eframe::egui::{pos2, vec2, Frame, Margin, Popup, PopupCloseBehavior, Response, Sense, Ui};

pub fn cadre(t: &Teintes) -> Frame {
    Frame::new()
        .fill(t.eleve)
        .corner_radius(espace::RAYON_LG)
        .inner_margin(Margin::same(espace::MENU_PAD))
        .stroke((1.0, t.filet_fort))
        .shadow(ombre(120))
}

/// What a right click offers on something.
pub fn droit(rep: &Response, t: &Teintes, dedans: impl FnOnce(&mut Ui)) {
    Popup::context_menu(rep)
        .gap(espace::POPUP_GAP)
        .frame(cadre(t))
        .close_behavior(PopupCloseBehavior::CloseOnClick)
        .show(|ui| {
            ui.set_width(250.0);
            ui.spacing_mut().item_spacing.y = espace::MENU_GAP;
            dedans(ui);
        });
}

/// One thing to do, its key beside it.
pub fn choix(ui: &mut Ui, quoi: &str, nom: &str, cle: &str, va: bool, t: &Teintes) -> bool {
    let sens = if va { Sense::click() } else { Sense::hover() };
    let (b, rep) = ui.allocate_exact_size(vec2(ui.available_width(), espace::MENU_ROW), sens);
    let vu = eveil(
        ui.ctx(),
        rep.id.with("vu"),
        va && (rep.hovered() || rep.has_focus()),
    );
    ui.painter()
        .rect_filled(b, espace::RAYON_MD, t.survol.gamma_multiply(vu));
    let force = if va { 1.0 } else { 0.4 };
    let y = b.center().y;
    dessin(
        ui.painter(),
        pos2(b.left() + 17.0, y),
        quoi,
        15.0,
        t.doux.gamma_multiply(force),
    );
    ecris(
        ui.painter(),
        pos2(b.left() + 34.0, y),
        texte(nom, 13.5, 560.0, t.encre.gamma_multiply(force)),
    );
    let g = ui.painter().layout_job(texte(cle, 12.0, 440.0, t.doux));
    ui.painter().galley(
        pos2(b.right() - 10.0 - g.size().x, y - g.size().y / 2.0),
        g,
        t.doux,
    );
    touche(ui, &rep, nom, false, t);
    va && rep.clicked()
}

/// What can be done to a scene, wherever it is shown.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Voeu {
    Lire,
    Demander,
    Doubler,
    Avant,
    Apres,
    Retirer,
    Copier,
}
pub fn plan(rep: &Response, i: usize, n: usize, t: &Teintes) -> Option<Voeu> {
    let mut v = None;
    droit(rep, t, |ui| {
        for (quoi, d, nom, cle, va) in [
            (
                Voeu::Lire,
                icone::LIRE,
                l("Lire à partir d’ici", "Play from here"),
                "",
                true,
            ),
            (
                Voeu::Demander,
                icone::IA,
                l("Demander un changement à l’IA", "Ask the AI for a change"),
                "",
                true,
            ),
            (
                Voeu::Doubler,
                icone::DOUBLER,
                l("Doubler", "Duplicate"),
                "Ctrl D",
                true,
            ),
            (
                Voeu::Avant,
                icone::VERS_AVANT,
                l("Placer avant", "Move before"),
                l("Alt ←", "Alt ←"),
                i > 0,
            ),
            (
                Voeu::Apres,
                icone::VERS_APRES,
                l("Placer après", "Move after"),
                l("Alt →", "Alt →"),
                i + 1 < n,
            ),
            (
                Voeu::Copier,
                icone::COPIER,
                l("Copier son code", "Copy its code"),
                "",
                true,
            ),
            (
                Voeu::Retirer,
                icone::RETIRER,
                l("Retirer", "Remove"),
                l("Suppr", "Del"),
                n > 1,
            ),
        ] {
            if choix(ui, d, nom, cle, va, t) {
                v = Some(quoi);
            }
        }
    });
    v
}
