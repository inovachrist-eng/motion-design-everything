//! The status bar at the very bottom, as in a code editor or a video editor: who answers, what is being made, and how to find the rest.

use crate::style::{dessin, ecris, icone, l, raccourci, texte, Teintes};
use eframe::egui::{self, pos2, vec2, Rect, Sense, Ui};
use ms_core::dis;
use ms_films::{QueueState, RenderStatus};

pub const HAUT: f32 = 28.0;

pub enum Geste {
    /// Choose or change the AI.
    Modeles,
    /// The film whose video is being made.
    Film(String),
    /// Open the update screen or settings.
    Maj,
    Palette,
}

/// What the bar says about the videos: nothing, one being made, some waiting.
pub fn videos(file: Option<&QueueState>) -> Option<(String, String)> {
    let renders = &file?.renders;
    let encours: Vec<_> = renders
        .iter()
        .filter(|r| r.status == RenderStatus::Running)
        .collect();
    let attente = renders
        .iter()
        .filter(|r| r.status == RenderStatus::Queued)
        .count();
    let premiere = encours
        .first()
        .copied()
        .or_else(|| renders.iter().find(|r| r.status == RenderStatus::Queued))?;
    let mut mots = if premiere.status == RenderStatus::Running {
        dis!(
            "Vidéo de « {} » : {} %",
            "Video of “{}”: {} %",
            premiere.film_title,
            premiere.progress
        )
    } else {
        dis!(
            "« {} » attend son tour",
            "“{}” waits for its turn",
            premiere.film_title
        )
    };
    let autres = encours.len().saturating_sub(1) + attente
        - usize::from(premiere.status == RenderStatus::Queued);
    if autres > 0 {
        mots.push_str(&dis!(", {autres} en attente", ", {autres} waiting"));
    }
    Some((premiere.film_id.clone(), mots))
}

fn zone(ui: &mut Ui, r: Rect, id: &str, nom: &str) -> egui::Response {
    let rep = ui.interact(r, ui.scope_id().with(id), Sense::click());
    if rep.hovered() {
        ui.painter().rect_filled(
            r,
            0.0,
            ui.visuals()
                .widgets
                .hovered
                .weak_bg_fill
                .gamma_multiply(0.6),
        );
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    rep.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, nom));
    rep
}

/// `ia`: the name of who answers and its model, when one is chosen.
pub fn montre(
    ui: &mut Ui,
    ia: Option<(&str, Option<&str>)>,
    occupe: bool,
    videos: Option<(String, String)>,
    maj: Option<(String, bool)>,
    t: &Teintes,
) -> Option<Geste> {
    let mut geste = None;
    let r = ui.max_rect();
    ui.painter().hline(r.x_range(), r.top(), (1.0, t.filet));
    let y = r.center().y;
    let p = ui.painter().clone();

    // Who answers: always in view, as « agent connected » in the tools people know.
    let (point, mots) = match ia {
        Some((nom, Some(m))) => (if occupe { t.vif } else { t.bien }, format!("{nom} · {m}")),
        Some((nom, None)) => (if occupe { t.vif } else { t.bien }, nom.to_owned()),
        None => (
            t.mal,
            l(
                "Aucune IA choisie : clique pour en choisir une",
                "No AI chosen: click to choose one",
            )
            .to_owned(),
        ),
    };
    let g = p.layout_job(texte(&mots, 12.0, 520.0, t.doux));
    let ici = Rect::from_min_size(pos2(r.left(), r.top()), vec2(g.size().x + 40.0, r.height()));
    let nom = l("Choisir l’IA", "Choose the AI");
    if zone(ui, ici, "pied-ia", nom).on_hover_text(nom).clicked() {
        geste = Some(Geste::Modeles);
    }
    p.circle_filled(pos2(ici.left() + 16.0, y), 4.0, point);
    p.galley(pos2(ici.left() + 28.0, y - g.size().y / 2.0), g, t.doux);

    // The video being made, wherever the person is.
    let mut x = ici.right() + 6.0;
    let (film, mots) = videos.map_or(
        (
            None,
            l("Aucune vidéo en cours", "No video being made").to_owned(),
        ),
        |(f, m)| (Some(f), m),
    );
    let g = p.layout_job(texte(&mots, 12.0, 480.0, t.doux));
    let la = Rect::from_min_size(pos2(x, r.top()), vec2(g.size().x + 36.0, r.height()));
    if let Some(f) = film {
        let nom = l("Ouvrir ce film", "Open this film");
        if zone(ui, la, "pied-video", nom).on_hover_text(nom).clicked() {
            geste = Some(Geste::Film(f));
        }
    }
    dessin(
        &p,
        pos2(la.left() + 13.0, y),
        icone::PELLICULE,
        13.0,
        t.doux,
    );
    p.galley(pos2(la.left() + 26.0, y - g.size().y / 2.0), g, t.doux);
    x = la.right();
    let _ = x;

    // On the right: how to find everything, and the version.
    let version = format!("Motion Studio {}", env!("CARGO_PKG_VERSION"));
    let fin = ecris(
        &p,
        pos2(
            r.right() - 14.0 - p.layout_job(texte(&version, 11.5, 450.0, t.doux)).size().x,
            y,
        ),
        texte(&version, 11.5, 450.0, t.doux),
    );
    let mots = l("Tout trouver", "Find anything");
    let g = p.layout_job(texte(mots, 12.0, 480.0, t.doux));
    let chercher = Rect::from_min_max(
        pos2(fin.left() - 24.0 - g.size().x - 70.0, r.top()),
        pos2(fin.left() - 12.0, r.bottom()),
    );
    if zone(ui, chercher, "pied-palette", mots).clicked() {
        geste = Some(Geste::Palette);
    }
    p.galley(
        pos2(chercher.left() + 10.0, y - g.size().y / 2.0),
        g,
        t.doux,
    );
    raccourci(&p, pos2(chercher.right() - 8.0, y), "Ctrl P", t);
    if let Some((texte_maj, actif)) = maj {
        let col = if actif { t.vif } else { t.doux };
        let gm = p.layout_job(texte(&texte_maj, 11.5, 480.0, col));
        let rm = Rect::from_min_max(
            pos2(chercher.left() - gm.size().x - 28.0, r.top()),
            pos2(chercher.left() - 8.0, r.bottom()),
        );
        if zone(ui, rm, "pied-maj", &texte_maj).clicked() {
            geste = Some(Geste::Maj);
        }
        p.circle_filled(pos2(rm.left() + 8.0, y), 3.5, col);
        p.galley(pos2(rm.left() + 16.0, y - gm.size().y / 2.0), gm, col);
    }
    geste
}

#[cfg(test)]
mod tests {
    use super::videos;
    use ms_films::{QueueState, Render, RenderStatus};

    fn rendu(id: &str, status: RenderStatus, progress: u8) -> Render {
        Render {
            id: id.into(),
            film_id: format!("film-{id}"),
            film_title: format!("Film {id}"),
            profile: "preview".into(),
            status,
            priority: 0,
            progress,
            step: String::new(),
            scene: String::new(),
            frame_index: None,
            avg_ms_per_frame: None,
            eta_sec: None,
            output_name: String::new(),
            error: None,
            created_at: String::new(),
            started_at: None,
            finished_at: None,
        }
    }

    #[test]
    fn says_the_running_video_first_then_the_others() {
        assert!(videos(None).is_none());
        let file = QueueState {
            paused: false,
            max_renders: 1,
            advised_renders: 1,
            renders: vec![
                rendu("a", RenderStatus::Done, 100),
                rendu("b", RenderStatus::Queued, 0),
                rendu("c", RenderStatus::Running, 42),
            ],
        };
        let (film, mots) = videos(Some(&file)).unwrap();
        assert_eq!(film, "film-c");
        assert!(mots.contains("42"), "{mots}");
        assert!(mots.contains('1'), "{mots}");
        let vide = QueueState {
            renders: vec![rendu("a", RenderStatus::Done, 100)],
            ..file
        };
        assert!(videos(Some(&vide)).is_none());
    }
}
