//! What the keyboard can do, on one sheet: F1, or « ? ».

use crate::barre::ombre;
use crate::mouvement::arrivee;
use crate::style::{bouton_icone, chiffres, ecris, icone, l, texte, titre, Teintes};
use eframe::egui::{
    self, pos2, vec2, Area, Color32, Context, Frame, Id, Key, Margin, Order, Rect, Sense,
};

type Ligne = (&'static str, &'static str, &'static str, &'static str);
/// Keys in French and in English, then what they do.
const FILM: [Ligne; 11] = [
    (
        "Espace",
        "Space",
        "Lire ou mettre en pause",
        "Play or pause",
    ),
    (
        "← →",
        "← →",
        "Plan précédent, plan suivant",
        "Previous scene, next scene",
    ),
    (
        "Maj ← →",
        "Shift ← →",
        "Une seconde en arrière, en avant",
        "One second back, forward",
    ),
    (
        ", .",
        ", .",
        "Une image en arrière, en avant",
        "One picture back, forward",
    ),
    (
        "Début, Fin",
        "Home, End",
        "Début ou fin du film",
        "Start or end of the film",
    ),
    ("F", "F", "Plein écran", "Full screen"),
    (
        "+ - 0",
        "+ - 0",
        "Agrandir, réduire, remettre l’image",
        "Zoom in, zoom out, fit the picture",
    ),
    ("G", "G", "Zones sûres", "Safe areas"),
    (
        "V",
        "V",
        "Voir la vidéo ou les plans",
        "Watch the video or the scenes",
    ),
    (
        "C",
        "C",
        "Commenter un endroit de la vidéo",
        "Comment a place of the video",
    ),
    ("Ctrl E", "Ctrl E", "Exporter", "Export"),
];
const RESTE: [Ligne; 14] = [
    (
        "M",
        "M",
        "Ouvrir ou fermer le montage",
        "Open or close editing",
    ),
    (
        "Suppr",
        "Del",
        "Retirer le plan (en montage)",
        "Remove the scene (in editing)",
    ),
    (
        "Ctrl D",
        "Ctrl D",
        "Doubler le plan (en montage)",
        "Duplicate the scene (in editing)",
    ),
    (
        "Alt ← →",
        "Alt ← →",
        "Déplacer le plan (en montage)",
        "Move the scene (in editing)",
    ),
    ("Ctrl Z", "Ctrl Z", "Annuler", "Undo"),
    ("Ctrl Maj Z", "Ctrl Shift Z", "Refaire", "Redo"),
    ("Ctrl K", "Ctrl K", "Écrire à l’IA", "Write to the AI"),
    ("Ctrl M", "Ctrl M", "Dicter à l’IA", "Dictate to the AI"),
    ("Ctrl F", "Ctrl F", "Chercher", "Search"),
    (
        "Ctrl 1 à 8",
        "Ctrl 1 to 8",
        "Changer de page",
        "Change page",
    ),
    (
        "Ctrl Tab",
        "Ctrl Tab",
        "Film ouvert suivant",
        "Next open film",
    ),
    (
        "Ctrl P",
        "Ctrl P",
        "Tout trouver : pages, films, actions",
        "Find anything: pages, films, actions",
    ),
    (
        "Ctrl B",
        "Ctrl B",
        "Replier ou déplier le menu",
        "Fold or unfold the menu",
    ),
    ("F1", "F1", "Cette liste", "This list"),
];

pub fn aide(ctx: &Context, ouvert: &mut bool, t: &Teintes) {
    if !*ouvert {
        ctx.data_mut(|d| d.remove::<f64>(Id::unique("aide-venue")));
        return;
    }
    let ecran = ctx.content_rect();
    let la = arrivee(ctx, Id::unique("aide-venue"), 0.0);
    let mut ferme = ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, Key::Escape));
    Area::new(Id::unique("aide-voile"))
        .order(Order::Foreground)
        .fixed_pos(ecran.min)
        .show(ctx, |ui| {
            let r = ui.allocate_rect(ecran, Sense::click());
            ui.painter()
                .rect_filled(ecran, 0.0, Color32::from_black_alpha((130.0 * la) as u8));
            ferme |= r.clicked();
        });
    let large = 780.0f32.min(ecran.width() - 60.0);
    Area::new(Id::unique("aide"))
        .order(Order::Tooltip)
        .pivot(egui::Align2::CENTER_CENTER)
        .fixed_pos(ecran.center() + vec2(0.0, (1.0 - la) * 14.0))
        .show(ctx, |ui| {
            ui.multiply_opacity(la);
            Frame::new()
                .fill(t.surface)
                .corner_radius(20.0)
                .shadow(ombre(150))
                .inner_margin(Margin::same(26))
                .show(ui, |ui| {
                    ui.spacing_mut().item_spacing = vec2(0.0, 0.0);
                    let (r, _) = ui.allocate_exact_size(vec2(large - 52.0, 44.0), Sense::hover());
                    ecris(
                        ui.painter(),
                        pos2(r.left(), r.top() + 14.0),
                        titre(l("Au clavier", "By keyboard"), 21.0, t.encre),
                    );
                    let coin = Rect::from_min_size(
                        pos2(r.right() - 30.0, r.top() - 4.0),
                        vec2(36.0, 36.0),
                    );
                    ui.scope_builder(egui::UiBuilder::new().max_rect(coin), |ui| {
                        ferme |= bouton_icone(ui, icone::FERMER, l("Fermer", "Close"), false, t)
                            .clicked();
                    });
                    let moitie = (large - 52.0) / 2.0;
                    // Two columns that need not be as long as each other.
                    for i in 0..FILM.len().max(RESTE.len()) {
                        let (r, _) =
                            ui.allocate_exact_size(vec2(large - 52.0, 31.0), Sense::hover());
                        let cotes = [
                            (FILM.get(i), r.left()),
                            (RESTE.get(i), r.left() + moitie + 14.0),
                        ];
                        for (k, x) in cotes.into_iter().filter_map(|(k, x)| Some((k?, x))) {
                            let (cle, dit) = (l(k.0, k.1), l(k.2, k.3));
                            let g = ui.painter().layout_job(chiffres(cle, 12.5, t.encre));
                            let fond = Rect::from_min_size(
                                pos2(x, r.center().y - 11.5),
                                vec2(g.size().x + 16.0, 23.0),
                            );
                            ui.painter().rect_filled(fond, 6.0, t.creux);
                            ui.painter()
                                .galley(fond.center() - g.size() / 2.0, g, t.encre);
                            let rep = ecris(
                                ui.painter(),
                                pos2(x + 102.0, r.center().y),
                                texte(dit, 13.5, 450.0, t.doux),
                            );
                            let _ = rep;
                        }
                    }
                });
        });
    if ferme {
        *ouvert = false;
    }
}
