//! The timeline: the scenes with their picture, the layers of each, the voice, and the moments it calls.

use crate::ecran::{heure, Ecran, MARQUE};
use crate::edition::{EditCommand, TrackId};
use crate::film::{COURT, ONDE};
use crate::mouvement::{est_calme, eveil, glisse, insiste, TRAJET, VITE};
use crate::style::{chiffres, ecris, etiquette, l, texte, titre, touche, Teintes};
use eframe::egui::{self, epaint::RectShape, pos2, vec2, Color32, Rect, ScrollArea, Sense, Ui};
use ms_core::dis;

const NOMS: f32 = 136.0;
const REGLE: f32 = 26.0;
const PLANS: f32 = 74.0;
const CALQUE: f32 = 24.0;
const VOIX: f32 = 46.0;
const VIDE: f32 = 6.0;

struct TrackPill<'a> {
    id: egui::Id,
    rect: Rect,
    letter: &'a str,
    active: bool,
    accent: Color32,
    tip: &'a str,
}

fn track_pill(ui: &mut Ui, pill: TrackPill<'_>, t: &Teintes) -> bool {
    let rep = ui
        .interact(pill.rect, pill.id, Sense::click())
        .on_hover_text(pill.tip);
    let fill = if pill.active {
        pill.accent.gamma_multiply(0.28)
    } else if rep.hovered() {
        t.filet
    } else {
        t.creux
    };
    let stroke = if pill.active { pill.accent } else { t.filet };
    let ink = if pill.active { pill.accent } else { t.doux };
    ui.painter().rect(
        pill.rect,
        4.0,
        fill,
        (1.0, stroke),
        egui::StrokeKind::Inside,
    );
    let g = ui
        .painter()
        .layout_job(texte(pill.letter, 10.0, 700.0, ink));
    ui.painter()
        .galley(pill.rect.center() - g.size() / 2.0, g, ink);
    rep.clicked()
}

/// Seconds between two marks of the ruler, far enough apart to be read.
fn pas(zoom: f32) -> f32 {
    [1.0, 2.0, 5.0, 10.0, 15.0, 30.0, 60.0]
        .into_iter()
        .find(|s| s * zoom >= 64.0)
        .unwrap_or(120.0)
}

/// Silence spans overlapping `[start_sec, end_sec]`, clamped to that window.
pub(crate) fn visible_silence_spans(
    silences: &[[f32; 2]],
    start_sec: f32,
    end_sec: f32,
) -> Vec<[f32; 2]> {
    silences
        .iter()
        .copied()
        .filter_map(|[a, b]| {
            let s = a.max(start_sec);
            let e = b.min(end_sec);
            (e > s).then_some([s, e])
        })
        .collect()
}

/// Total duration (in seconds) covered by silence spans.
pub(crate) fn total_silence_duration(silences: &[[f32; 2]]) -> f32 {
    silences.iter().map(|&[a, b]| (b - a).max(0.0)).sum()
}

/// Returns `true` when `t` lies within any silence span `[a, b)`.
pub(crate) fn is_in_silence(t: f32, silences: &[[f32; 2]]) -> bool {
    silences.iter().any(|&[a, b]| t >= a && t < b)
}

/// Detect silence spans directly from the voice envelope `onde` (sampled at `rate_hz`).
pub(crate) fn detect_silences_from_onde(
    onde: &[f32],
    rate_hz: f32,
    threshold: f32,
    min_sec: f32,
) -> Vec<[f32; 2]> {
    if onde.is_empty() || rate_hz <= 0.0 {
        return Vec::new();
    }
    let min_samples = (min_sec.max(0.05) * rate_hz).ceil() as usize;
    let mut out = Vec::new();
    let mut start: Option<usize> = None;
    for (i, &amp) in onde.iter().enumerate() {
        if amp <= threshold {
            if start.is_none() {
                start = Some(i);
            }
        } else if let Some(s) = start.take() {
            if i - s >= min_samples {
                out.push([s as f32 / rate_hz, i as f32 / rate_hz]);
            }
        }
    }
    if let Some(s) = start {
        if onde.len() - s >= min_samples {
            out.push([s as f32 / rate_hz, onde.len() as f32 / rate_hz]);
        }
    }
    out
}

/// Build a `ms_films::montage::MontageTimeline` from detected silence spans and the toggle state.
pub(crate) fn montage_timeline_from_silences(
    duration_sec: f32,
    silences: &[[f32; 2]],
    cut_enabled: bool,
) -> ms_films::montage::MontageTimeline {
    let cuts = silences
        .iter()
        .map(|&[a, b]| ms_films::montage::MontageCut {
            start_sec: a as f64,
            end_sec: b as f64,
            reason: "silence".to_string(),
            active: cut_enabled,
        })
        .collect();
    let plan = ms_films::montage::MontagePlan {
        duration_sec: duration_sec.max(0.0) as f64,
        cuts,
        restored: Vec::new(),
        speech: Vec::new(),
        silences_enabled: false,
        margin_sec: 0.08,
        join_sec: 0.09,
    };
    ms_films::montage::build_montage_timeline(&plan)
}

impl Ecran {
    pub(crate) fn frise(&mut self, ui: &mut Ui, t: &Teintes) {
        let place = ui.available_rect_before_wrap();
        // The voice stays in sight under the pictures; the layers go on below.
        let voix = if self.film.onde.is_empty() {
            0.0
        } else {
            VOIX + VIDE
        };
        let haut = [REGLE, REGLE + PLANS + VIDE + voix, REGLE + PLANS + VIDE];
        let rows = [
            (TrackId::Scenes, l("Plans", "Scenes"), haut[0] + 18.0),
            (TrackId::Layers, l("Calques", "Layers"), haut[1] + 10.0),
            (TrackId::Voice, l("Voix", "Voice"), haut[2] + 12.0),
        ];
        for (track_id, nom, y) in rows {
            if place.top() + y + 14.0 >= place.bottom()
                || (track_id == TrackId::Voice && voix <= 0.0)
            {
                continue;
            }
            let flags = self.edition.flags(track_id);
            let label_color = if self.edition.is_track_audible(track_id) {
                t.doux
            } else {
                t.doux.gamma_multiply(0.5)
            };
            ecris(
                ui.painter(),
                pos2(place.left() + 12.0, place.top() + y),
                texte(nom, 12.0, 600.0, label_color),
            );
            let pill_y = place.top() + y - 9.0;
            let pill_x = place.left() + NOMS - 66.0;
            let base_id = ui.scope_id().with(("track-flags", track_id));
            if track_pill(
                ui,
                TrackPill {
                    id: base_id.with("m"),
                    rect: Rect::from_min_size(pos2(pill_x, pill_y), vec2(18.0, 18.0)),
                    letter: "M",
                    active: flags.mute,
                    accent: t.mal,
                    tip: l("Couper cette piste (Mute)", "Mute this track"),
                },
                t,
            ) {
                let _ = self
                    .edition
                    .apply(EditCommand::ToggleMute { track: track_id });
            }
            if track_pill(
                ui,
                TrackPill {
                    id: base_id.with("s"),
                    rect: Rect::from_min_size(pos2(pill_x + 20.0, pill_y), vec2(18.0, 18.0)),
                    letter: "S",
                    active: flags.solo,
                    accent: t.avert,
                    tip: l("Isoler cette piste (Solo)", "Solo this track"),
                },
                t,
            ) {
                let _ = self
                    .edition
                    .apply(EditCommand::ToggleSolo { track: track_id });
            }
            if track_pill(
                ui,
                TrackPill {
                    id: base_id.with("l"),
                    rect: Rect::from_min_size(pos2(pill_x + 40.0, pill_y), vec2(18.0, 18.0)),
                    letter: "L",
                    active: flags.lock,
                    accent: t.vif,
                    tip: l("Verrouiller cette piste (Lock)", "Lock this track"),
                },
                t,
            ) {
                let _ = self
                    .edition
                    .apply(EditCommand::ToggleLock { track: track_id });
            }
            if track_id == TrackId::Voice {
                let audible = self.edition.is_track_audible(TrackId::Voice);
                let gain_label = if audible {
                    format!("{:+.1} dB", self.edition.audio_gain_db())
                } else {
                    l("MUET", "MUTE").to_owned()
                };
                ecris(
                    ui.painter(),
                    pos2(place.left() + 12.0, place.top() + y + 18.0),
                    chiffres(gain_label, 10.5, if audible { t.doux } else { t.mal }),
                );
                let cut_rect = Rect::from_min_size(
                    pos2(place.left() + 62.0, place.top() + y + 9.0),
                    vec2(66.0, 18.0),
                );
                let cut_label = if self.couper_silences && !self.silences.is_empty() {
                    format!("-{:.1}s", total_silence_duration(&self.silences))
                } else {
                    l("Silences", "Silences").to_owned()
                };
                let cut_tip = if self.couper_silences {
                    l(
                        "Couper silences actif : cliquer pour désactiver",
                        "Cut silences active: click to disable",
                    )
                } else {
                    l(
                        "Détecter et couper les silences de la voix",
                        "Detect and cut voice silences",
                    )
                };
                let rep = ui
                    .interact(cut_rect, base_id.with("cut-silences"), Sense::click())
                    .on_hover_text(cut_tip);
                let fill = if self.couper_silences {
                    t.avert.gamma_multiply(0.28)
                } else if rep.hovered() {
                    t.filet
                } else {
                    t.creux
                };
                let stroke = if self.couper_silences {
                    t.avert
                } else {
                    t.filet
                };
                let ink = if self.couper_silences {
                    t.avert
                } else {
                    t.doux
                };
                ui.painter()
                    .rect(cut_rect, 4.0, fill, (1.0, stroke), egui::StrokeKind::Inside);
                let g = ui.painter().layout_job(texte(cut_label, 10.0, 650.0, ink));
                ui.painter()
                    .galley(cut_rect.center() - g.size() / 2.0, g, ink);
                if rep.clicked() {
                    self.couper_silences = !self.couper_silences;
                    if self.couper_silences
                        && self.silences.is_empty()
                        && !self.film.onde.is_empty()
                    {
                        self.silences =
                            detect_silences_from_onde(&self.film.onde, ONDE as f32, 0.04, 0.25);
                    }
                    let timeline = montage_timeline_from_silences(
                        self.film.duree(),
                        &self.silences,
                        self.couper_silences,
                    );
                    if let Some(dir) = self.film.fichier.parent() {
                        let _ = ms_films::montage::save_montage_cuts(dir, &timeline);
                    }
                }
            }
        }
        let droite = Rect::from_min_max(pos2(place.left() + NOMS, place.top()), place.max);
        // A film opens whole; a long one keeps pictures wide enough to be seen.
        if self.zoom <= 0.0 {
            self.zoom = ((droite.width() - 80.0) / self.film.duree().max(1.0)).clamp(4.0, 60.0);
        }
        ui.scope_builder(egui::UiBuilder::new().max_rect(droite), |ui| {
            // The wheel moves along time; with Ctrl it comes closer, around the pointer.
            let (roue, pres) = ui.input(|i| (i.smooth_scroll_delta(), i.zoom_delta()));
            let dessus = ui.rect_contains_pointer(droite);
            let mut zone = ScrollArea::horizontal().auto_shrink(false).id_salt("temps");
            let id = ui.make_persistent_id("frise-place");
            let mut x: f32 = ui.data(|d| d.get_temp(id)).unwrap_or(0.0);
            let etait = x;
            if dessus && pres != 1.0 {
                let souris = ui
                    .input(|i| i.pointer.hover_pos())
                    .map_or(0.0, |p| p.x - droite.left());
                let neuf = (self.zoom * pres).clamp(1.5, 120.0);
                x = ((x + souris) * neuf / self.zoom - souris).max(0.0);
                self.zoom = neuf;
            } else if dessus && roue.y != 0.0 {
                x = (x - roue.y).max(0.0);
            }
            // While it plays, the head stays in sight.
            let tete = self.temps * self.zoom;
            if self.lecture && !(x..x + droite.width() - 60.0).contains(&tete) {
                x = (tete - 60.0).max(0.0);
            }
            // The keyboard can choose a scene out of sight: the timeline goes to it.
            let choix: usize = ui.data(|d| d.get_temp(id.with("choix"))).unwrap_or(0);
            if choix != self.choisi
                && !self.lecture
                && !(x..x + droite.width() - 60.0).contains(&tete)
            {
                ui.data_mut(|d| d.insert_temp(id.with("cible"), Some((tete - 60.0).max(0.0))));
            }
            ui.data_mut(|d| d.insert_temp(id.with("choix"), self.choisi));
            if let Some(cible) = ui
                .data(|d| d.get_temp::<Option<f32>>(id.with("cible")))
                .flatten()
            {
                let part = if est_calme(ui.ctx()) {
                    1.0
                } else {
                    1.0 - (-14.0 * ui.input(|i| i.stable_dt).min(0.05)).exp()
                };
                x += (cible - x) * part;
                let fini = (cible - x).abs() < 1.0 || (dessus && roue.y != 0.0);
                ui.data_mut(|d| {
                    d.insert_temp(id.with("cible"), if fini { None } else { Some(cible) })
                });
                ui.ctx().request_repaint();
            }
            if x != etait {
                zone = zone.horizontal_scroll_offset(x);
            }
            // Closer or farther happens before the eyes, so that no one loses their place.
            let (voulu, a) = (
                self.zoom,
                glisse(ui.ctx(), id.with("zoom"), self.zoom, TRAJET),
            );
            if pres == 1.0 && (a - voulu).abs() > 0.001 {
                let avant: f32 = ui.data(|d| d.get_temp(id.with("zoom-vu"))).unwrap_or(a);
                let tenu = (self.temps * avant - x).clamp(0.0, droite.width());
                x = (self.temps * a - tenu).max(0.0);
                zone = zone.horizontal_scroll_offset(x);
                self.zoom = a;
            }
            ui.data_mut(|d| d.insert_temp(id.with("zoom-vu"), self.zoom));
            let vu = zone.show(ui, |ui| {
                let large = (self.film.duree() * self.zoom + 80.0).max(droite.width());
                let (r, _) =
                    ui.allocate_exact_size(vec2(large, droite.height() - 10.0), Sense::hover());
                self.rangees(ui, r, haut, t);
            });
            ui.data_mut(|d| d.insert_temp(id, vu.state.unclamped_offset().x));
            self.zoom = voulu;
        });
    }

    fn rangees(&mut self, ui: &mut Ui, r: Rect, haut: [f32; 3], t: &Teintes) {
        let vu = ui.clip_rect();
        let zoom = self.zoom;
        let ctx = ui.ctx().clone();
        let x = |s: f32| r.left() + s * zoom;
        let regle = Rect::from_min_size(r.min, vec2(r.width(), REGLE));
        let temps = ui.interact(regle, ui.scope_id().with("regle"), Sense::click_and_drag());
        temps.widget_info(|| {
            egui::WidgetInfo::slider(
                true,
                self.temps as f64,
                l("Moment du film", "Moment of the film"),
            )
        });
        if let Some(p) = temps.interact_pointer_pos() {
            self.lecture = false;
            self.va((p.x - r.left()) / zoom);
        }
        let saut = pas(zoom);
        let mut s = ((vu.left() - r.left()) / zoom / saut).floor().max(0.0) * saut;
        while x(s) < vu.right() && s <= self.film.duree() + saut {
            let mot = heure(s);
            ecris(
                ui.painter(),
                pos2(x(s) + 5.0, regle.center().y),
                chiffres(mot.trim_end_matches(".0"), 11.0, t.doux),
            );
            ui.painter().vline(
                x(s),
                regle.center().y - 4.0..=regle.center().y + 4.0,
                (1.0, t.filet),
            );
            s += saut;
        }

        let mut va = None;
        let mut choisi_calque: Option<(usize, usize)> = None;
        let mut montre = None;
        let mut vise = None;
        let (mut lache, mut poignee) = (None, None);
        let (mut voeu, mut pose) = (None, None);
        let n = self.film.plans.len();
        let maintenant = ctx.input(|i| i.time);
        let marque = (1.0 - (maintenant - self.touche) / MARQUE).clamp(0.0, 1.0) as f32;
        if marque > 0.0 {
            ctx.request_repaint();
        }
        for (i, p) in self.film.plans.iter().enumerate() {
            let boite = Rect::from_min_max(
                pos2(x(p.debut), r.top() + haut[0]),
                pos2(x(p.debut + p.duree) - 2.0, r.top() + haut[0] + PLANS),
            );
            if boite.right() < vu.left() || boite.left() > vu.right() || boite.width() < 1.0 {
                continue;
            }
            let ici = i == self.choisi;
            let rep = ui.interact(
                boite,
                ui.scope_id().with(("plan", i)),
                Sense::click_and_drag(),
            );
            touche(
                ui,
                &rep,
                &dis!("Plan {}, {}", "Scene {}, {}", p.cle, heure(p.duree)),
                ici,
                t,
            );
            if rep.clicked() {
                va = Some(i);
            }
            if let Some(v) = crate::menus::plan(&rep, i, n, t) {
                voeu = Some((i, v));
            }
            // Carried along the film, it goes between two others.
            if let Some(q) = rep.interact_pointer_pos().filter(|_| rep.dragged()) {
                self.porte = Some(i);
                pose = Some((q.x - r.left()) / zoom);
            }
            if rep.drag_stopped() {
                pose = rep.interact_pointer_pos().map(|q| (q.x - r.left()) / zoom);
            }
            let eveille = eveil(&ctx, rep.id.with("vu"), rep.hovered() || rep.has_focus());
            let la = eveil(&ctx, rep.id.with("la"), ici);
            if insiste(&ctx, rep.id.with("insiste"), rep.hovered() && !ici) {
                montre = Some((i, boite));
            }
            let dedans = ui.painter().with_clip_rect(boite.intersect(vu));
            ui.painter().rect_filled(boite, 5.0, t.creux);
            // The picture keeps its shape and repeats along a long scene.
            if let Some(v) = self.vues.petite(i) {
                let l = PLANS * v.aspect_ratio();
                let mut a = boite.left();
                while a < boite.right().min(vu.right()) {
                    let fin = (a + l).min(boite.right());
                    if fin > vu.left() {
                        let coin = |oui: bool| if oui { 5 } else { 0 };
                        let (g, d) = (coin(a == boite.left()), coin(fin == boite.right()));
                        let morceau =
                            Rect::from_min_max(pos2(a, boite.top()), pos2(fin, boite.bottom()));
                        let uv = Rect::from_min_max(pos2(0.0, 0.0), pos2((fin - a) / l, 1.0));
                        dedans.add(
                            RectShape::filled(
                                morceau,
                                egui::CornerRadius {
                                    nw: g,
                                    sw: g,
                                    ne: d,
                                    se: d,
                                },
                                Color32::WHITE,
                            )
                            .with_texture(v.id(), uv),
                        );
                    }
                    a += l;
                }
            }
            // The end of the chosen scene can be pulled: its new length shows before it is kept.
            if ici && boite.width() > 16.0 {
                let bout = Rect::from_min_max(
                    pos2(boite.right() - 7.0, boite.top()),
                    pos2(boite.right() + 5.0, boite.bottom()),
                );
                let prise = ui.interact(bout, ui.scope_id().with(("bout", i)), Sense::drag());
                prise.widget_info(|| {
                    egui::WidgetInfo::slider(
                        true,
                        p.duree as f64,
                        dis!("Durée du plan {}", "Length of scene {}", p.cle),
                    )
                });
                if prise.hovered() || prise.dragged() {
                    ctx.set_cursor_icon(egui::CursorIcon::ResizeHorizontal);
                }
                if let Some(q) = prise.interact_pointer_pos().filter(|_| prise.dragged()) {
                    self.tire = Some((i, ((q.x - r.left()) / zoom - p.debut).max(COURT)));
                }
                if prise.drag_stopped() {
                    lache = self.tire.take();
                }
                poignee = Some((
                    bout,
                    eveil(
                        &ctx,
                        prise.id.with("vu"),
                        prise.hovered() || prise.dragged(),
                    ),
                ));
            }
            // The scenes around the one being worked on step back; the pointer brings them forward.
            let voile = (1.0 - la.max(eveille)) * if self.sombre { 0.38 } else { 0.16 };
            dedans.rect_filled(boite, 5.0, t.page.gamma_multiply(voile));
            if boite.width() > 34.0 {
                let g = etiquette(
                    ui.painter(),
                    &p.cle,
                    12.5,
                    600.0,
                    Color32::WHITE,
                    boite.width() - 20.0,
                );
                let fond = Rect::from_min_size(
                    pos2(boite.left() + 5.0, boite.bottom() - 24.0),
                    g.size() + vec2(10.0, 3.0),
                );
                dedans.rect_filled(fond, 4.0, Color32::from_black_alpha(170));
                dedans.galley(fond.min + vec2(5.0, 1.5), g, Color32::WHITE);
            }
            for (k, c) in p.calques.iter().take(6).enumerate() {
                let b = Rect::from_min_size(
                    pos2(boite.left(), r.top() + haut[1] + k as f32 * CALQUE),
                    vec2(boite.width(), CALQUE - 4.0),
                );
                if b.bottom() > vu.bottom() {
                    break;
                }
                // What was made for this film stands out from what the library lends.
                let (fond, encre) = if c.maison {
                    (t.filet, t.encre)
                } else {
                    (t.creux, t.doux)
                };
                let calque = ui.interact(b, ui.scope_id().with(("calque", i, k)), Sense::click());
                calque.widget_info(|| {
                    egui::WidgetInfo::labeled(
                        egui::Role::Button,
                        true,
                        dis!("Calque {}, plan {}", "Layer {}, scene {}", c.nom, p.cle),
                    )
                });
                if calque.hovered() && ici {
                    vise = Some(k);
                }
                if calque.clicked() {
                    va = Some(i);
                    choisi_calque = Some((i, k));
                }
                let selected = ici && self.couche_choisie == Some(k);
                // The same layer lights up in the list beside, and the other way round.
                let vif = eveil(
                    &ctx,
                    calque.id.with("vu"),
                    selected || calque.hovered() || (ici && self.vise == Some(k)),
                );
                let (fond, encre) = (
                    fond.lerp_to_gamma(t.vif, vif * if selected { 0.45 } else { 0.35 }),
                    encre.lerp_to_gamma(t.encre, vif),
                );
                ui.painter().rect_filled(b, 4.0, fond);
                if selected {
                    ui.painter()
                        .rect_stroke(b, 4.0, (1.2, t.vif), egui::StrokeKind::Inside);
                }
                if b.width() > 30.0 {
                    let g = etiquette(ui.painter(), &c.nom, 12.0, 520.0, encre, b.width() - 14.0);
                    ui.painter().with_clip_rect(b.intersect(vu)).galley(
                        pos2(b.left() + 7.0, b.center().y - g.size().y / 2.0),
                        g,
                        encre,
                    );
                }
            }
        }
        // What an AI has just written stands out for a moment.
        for i in self.film.touches.iter().filter(|_| marque > 0.0) {
            let Some(p) = self.film.plans.get(*i) else {
                continue;
            };
            let b = Rect::from_min_max(
                pos2(x(p.debut), r.top() + haut[0]),
                pos2(x(p.debut + p.duree) - 2.0, r.top() + haut[0] + PLANS),
            );
            ui.painter()
                .rect_filled(b, 5.0, t.vif.gamma_multiply(0.4 * marque));
        }
        let mut depose = None;
        if let (Some(i), Some(s)) = (self.porte, pose) {
            let rang = self
                .film
                .plans
                .partition_point(|p| p.debut + p.duree / 2.0 <= s);
            let vers = if rang > i { rang - 1 } else { rang };
            if ctx.input(|i| i.pointer.any_down()) {
                ctx.set_cursor_icon(egui::CursorIcon::Grabbing);
                let la = self
                    .film
                    .plans
                    .get(rang)
                    .map_or(self.film.duree(), |p| p.debut);
                let haut_ = r.top() + haut[0];
                ui.painter().rect_filled(
                    Rect::from_min_max(
                        pos2(x(la) - 2.5, haut_ - 4.0),
                        pos2(x(la) + 1.5, haut_ + PLANS + 4.0),
                    ),
                    2.0,
                    t.encre,
                );
                let g = etiquette(
                    ui.painter(),
                    &self.film.plans[i].cle,
                    12.5,
                    600.0,
                    t.page,
                    160.0,
                );
                let fond = Rect::from_center_size(
                    pos2(x(s), haut_ + PLANS / 2.0),
                    g.size() + vec2(18.0, 10.0),
                );
                ui.painter().rect_filled(fond, 7.0, t.encre);
                ui.painter()
                    .galley(fond.center() - g.size() / 2.0, g, t.page);
            } else {
                self.porte = None;
                depose = Some((i, vers));
            }
        } else {
            self.porte = None;
        }
        // One frame for the chosen scene, that travels from one to the next.
        if let Some(p) = self.film.plans.get(self.choisi) {
            let dure = if self.lecture { 0.0001 } else { TRAJET };
            let g = glisse(&ctx, ui.scope_id().with("cadre-de"), p.debut, dure);
            let d = glisse(&ctx, ui.scope_id().with("cadre-a"), p.debut + p.duree, dure);
            let b = Rect::from_min_max(
                pos2(x(g), r.top() + haut[0]),
                pos2(x(d) - 2.0, r.top() + haut[0] + PLANS),
            );
            ui.painter()
                .rect_stroke(b, 5.0, (2.0, t.vif), egui::StrokeKind::Inside);
        }
        if let Some((b, vu)) = poignee {
            let c = pos2(b.center().x - 2.0, b.center().y);
            ui.painter().rect_filled(
                Rect::from_center_size(c, vec2(3.0, 26.0 + 16.0 * vu)),
                1.5,
                t.vif,
            );
        }
        if let Some((i, s)) = self.tire {
            let p = &self.film.plans[i];
            let b = Rect::from_min_max(
                pos2(x(p.debut), r.top() + haut[0]),
                pos2(x(p.debut + s) - 2.0, r.top() + haut[0] + PLANS),
            );
            ui.painter().rect(
                b,
                5.0,
                t.vif.gamma_multiply(0.22),
                (2.0, t.vif),
                egui::StrokeKind::Inside,
            );
            let g = ui
                .painter()
                .layout_job(chiffres(format!("{s:.1} s"), 13.0, t.page));
            let fond =
                Rect::from_center_size(pos2(b.right(), b.top() - 12.0), g.size() + vec2(14.0, 6.0));
            ui.painter().rect_filled(fond, 6.0, t.encre);
            ui.painter()
                .galley(fond.center() - g.size() / 2.0, g, t.page);
        }
        if let Some((i, s)) = lache {
            self.dure(&ctx, i, s);
            return;
        }
        if let Some((de, vers)) = depose {
            self.deplace(&ctx, de, vers);
            return;
        }
        if let Some((i, v)) = voeu {
            self.exauce(&ctx, i, v);
            return;
        }
        if vise.is_some() {
            self.vise = vise;
            self.vise_ici = true;
        }
        if let Some(i) = va {
            self.va_au_plan(i);
        }
        if let Some((i, k)) = choisi_calque {
            if self.choisi == i {
                self.couche_choisie = Some(k);
                let _ = self.edition.apply(EditCommand::SelectLayer {
                    scene: i,
                    layer: Some(k),
                });
            }
        }
        self.carte(&ctx, montre, t);

        let milieu = r.top() + haut[2] + VOIX / 2.0;
        if milieu < vu.bottom() && !self.film.onde.is_empty() {
            let voice_audible = self.edition.is_track_audible(TrackId::Voice);
            let win_start = ((vu.left().max(r.left()) - r.left()) / zoom).max(0.0);
            let win_end = ((vu.right() - r.left()) / zoom).max(win_start);
            // Draw detected silence regions behind the voice waveform.
            for [s, e] in visible_silence_spans(&self.silences, win_start, win_end) {
                let rect = Rect::from_min_max(
                    pos2(x(s), milieu - VOIX / 2.0 + 2.0),
                    pos2(x(e), milieu + VOIX / 2.0 - 2.0),
                );
                if rect.width() < 1.0 {
                    continue;
                }
                let (fill, stroke) = if self.couper_silences {
                    (t.mal.gamma_multiply(0.18), t.mal.gamma_multiply(0.45))
                } else {
                    (t.doux.gamma_multiply(0.09), t.doux.gamma_multiply(0.22))
                };
                ui.painter()
                    .rect(rect, 3.0, fill, (1.0, stroke), egui::StrokeKind::Inside);
            }
            // One stroke every three points, as tall as the loudest moment it covers.
            let mut a = vu.left().max(r.left());
            while a < vu.right() {
                let sec = (a - r.left()) / zoom;
                let de = (sec * ONDE as f32) as usize;
                let fin = (((a + 3.0 - r.left()) / zoom * ONDE as f32) as usize).max(de + 1);
                let Some(son) = self
                    .film
                    .onde
                    .get(de..fin.min(self.film.onde.len()))
                    .filter(|s| !s.is_empty())
                else {
                    break;
                };
                let h = (son.iter().copied().fold(0.0, f32::max).sqrt() * VOIX / 2.0).max(0.75);
                let passe = a - r.left() <= self.temps * zoom;
                let in_cut_silence = self.couper_silences && is_in_silence(sec, &self.silences);
                let stroke_color = if !voice_audible || in_cut_silence {
                    t.doux.gamma_multiply(0.22)
                } else if passe {
                    t.encre
                } else {
                    t.doux.gamma_multiply(0.55)
                };
                ui.painter()
                    .vline(a + 1.0, milieu - h..=milieu + h, (2.0, stroke_color));
                a += 3.0;
            }
        }
        if let Some(p) = self.film.plans.get(self.choisi) {
            for s in &p.reperes {
                ui.painter()
                    .circle_filled(pos2(x(*s), r.top() + haut[0] - 4.0), 2.5, t.vif);
            }
        }
        // Where a press would go, before pressing.
        if let Some(p) = temps.hover_pos().filter(|_| !temps.dragged()) {
            let s = (p.x - r.left()) / zoom;
            ui.painter().vline(
                p.x,
                r.top() + 6.0..=vu.bottom(),
                (1.0, t.doux.gamma_multiply(0.6)),
            );
            let g = ui.painter().layout_job(chiffres(heure(s), 11.5, t.page));
            let b = Rect::from_min_size(
                pos2(p.x + 6.0, regle.top() + 3.0),
                g.size() + vec2(12.0, 5.0),
            );
            ui.painter().rect_filled(b, 5.0, t.encre);
            ui.painter().galley(b.min + vec2(6.0, 2.5), g, t.page);
            ctx.set_cursor_icon(egui::CursorIcon::ResizeHorizontal);
        }
        // It follows the hand and the voice at once, and glides only when it jumps to a scene.
        let dure = if self.lecture || temps.dragged() {
            0.0001
        } else {
            TRAJET
        };
        let tete = x(glisse(&ctx, ui.scope_id().with("tete"), self.temps, dure));
        let tenue = eveil(
            &ctx,
            ui.scope_id().with("tete-tenue"),
            temps.hovered() || temps.dragged(),
        );
        ui.painter()
            .vline(tete, r.top() + 6.0..=vu.bottom(), (1.5, t.encre));
        ui.painter()
            .circle_filled(pos2(tete, r.top() + 7.0), 4.5 + 1.5 * tenue, t.encre);
    }

    /// The scene under the pointer, large enough to be recognised, above the timeline.
    fn carte(&self, ctx: &egui::Context, quoi: Option<(usize, Rect)>, t: &Teintes) {
        let id = egui::Id::unique("carte-du-plan");
        let dernier = quoi.or_else(|| ctx.data(|d| d.get_temp(id)));
        let la = glisse(
            ctx,
            id.with("la"),
            f32::from(u8::from(quoi.is_some())),
            VITE * 1.3,
        );
        let Some((i, boite)) = dernier.filter(|_| la > 0.01) else {
            return;
        };
        ctx.data_mut(|d| d.insert_temp(id, (i, boite)));
        let (Some(v), Some(p)) = (self.vues.petite(i), self.film.plans.get(i)) else {
            return;
        };
        let large = (ctx.content_rect().width() * 0.195).clamp(180.0, 264.0);
        let image = vec2(large, large / v.aspect_ratio());
        let taille = image + vec2(0.0, 50.0);
        let ecran = ctx.content_rect().shrink(12.0);
        let milieu = glisse(
            ctx,
            id.with("x"),
            boite.center().x,
            if la < 0.3 { 0.0001 } else { TRAJET },
        );
        let gauche = (milieu - large / 2.0).clamp(ecran.left(), ecran.right() - large);
        let place = Rect::from_min_size(
            pos2(gauche, boite.top() - taille.y - 34.0 + (1.0 - la) * 10.0),
            taille,
        );
        let pinceau = ctx
            .layer_painter(egui::LayerId::new(egui::Order::Tooltip, id))
            .with_clip_rect(ctx.content_rect());
        let mut pinceau = pinceau;
        pinceau.set_opacity(la);
        pinceau.add(
            egui::Shadow {
                offset: [0, 10],
                blur: 28,
                spread: 0,
                color: Color32::from_black_alpha(110),
            }
            .as_shape(place, 9.0),
        );
        pinceau.rect_filled(place, 9.0, t.creux);
        let haut = Rect::from_min_size(place.min, image);
        pinceau.add(
            RectShape::filled(
                haut,
                egui::CornerRadius {
                    nw: 9,
                    ne: 9,
                    sw: 0,
                    se: 0,
                },
                Color32::WHITE,
            )
            .with_texture(v.id(), Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0))),
        );
        let y = haut.bottom() + 25.0;
        ecris(
            &pinceau,
            pos2(place.left() + 14.0, y),
            titre(&p.cle, 15.5, t.encre),
        );
        let g = pinceau.layout_job(chiffres(
            format!("{}  +{}", heure(p.debut), heure(p.duree)),
            12.0,
            t.doux,
        ));
        pinceau.galley(
            pos2(place.right() - 14.0 - g.size().x, y - g.size().y / 2.0),
            g,
            t.doux,
        );
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_ruler_can_be_read_at_any_size() {
        for zoom in [1.5, 4.0, 9.0, 40.0, 120.0] {
            assert!(super::pas(zoom) * zoom >= 64.0);
        }
    }

    #[test]
    fn silence_helpers_detect_filter_and_build_timeline() {
        // 10 Hz envelope: 1.0s loud, 0.5s silent, 1.0s loud
        let mut onde = vec![0.5f32; 10];
        onde.extend(std::iter::repeat_n(0.01f32, 5));
        onde.extend(std::iter::repeat_n(0.5f32, 10));

        let silences = super::detect_silences_from_onde(&onde, 10.0, 0.04, 0.25);
        assert_eq!(silences, vec![[1.0, 1.5]]);
        assert!((super::total_silence_duration(&silences) - 0.5).abs() < 1e-5);
        assert!(super::is_in_silence(1.2, &silences));
        assert!(!super::is_in_silence(0.5, &silences));

        let visible = super::visible_silence_spans(&silences, 1.1, 1.4);
        assert_eq!(visible, vec![[1.1, 1.4]]);

        let tl_cut = super::montage_timeline_from_silences(2.5, &silences, true);
        assert!(tl_cut.montage_duration_sec < 2.1);
        assert!(!tl_cut.is_kept(1.2));

        let tl_keep = super::montage_timeline_from_silences(2.5, &silences, false);
        assert!((tl_keep.montage_duration_sec - 2.5).abs() < 1e-3);
        assert!(tl_keep.is_kept(1.2));
    }
}
