//! Project & Details pages and real-time preview synchronization controller.
//!
//! Provides `ProjectDetailsCard` for presenting film metadata and quick actions
//! (Ouvrir / Étudier / Dossier) and `LivePreviewSync` for keeping preview time,
//! adaptive quality mode (`Proxy` / `Auto` / `Hd`), and sound effect audition in sync.

use crate::lecteur::{taille_pour, ModeApercu, QualiteApercu};
use crate::son::Son;
use crate::style::{self, bouton, espace, icone, l, machine, phrase, puce, texte, titre, Teintes};
use eframe::egui::{self, vec2, Context, Frame, Margin, Stroke, Ui};
use ms_films::StudioViewState;
use std::path::{Path, PathBuf};

/// Render lifecycle status shown on a project details card.
#[allow(dead_code)]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProjectRenderStatus {
    Idle,
    Queued,
    Running { progress_pct: u8 },
    Done { output_name: String },
    Failed { reason: String },
}

impl ProjectRenderStatus {
    pub fn label(&self) -> String {
        match self {
            Self::Idle => l("Prêt", "Ready").to_owned(),
            Self::Queued => l("En attente", "Queued").to_owned(),
            Self::Running { progress_pct } => {
                if style::anglais() {
                    format!("Rendering {progress_pct}%")
                } else {
                    format!("Rendu {progress_pct} %")
                }
            }
            Self::Done { output_name } => {
                if style::anglais() {
                    format!("Rendered ({output_name})")
                } else {
                    format!("Rendu ({output_name})")
                }
            }
            Self::Failed { reason } => {
                if style::anglais() {
                    format!("Failed: {reason}")
                } else {
                    format!("Échec : {reason}")
                }
            }
        }
    }
}

/// Actions emitted by a `ProjectDetailsCard`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProjectDetailsAction {
    Open { id: String, path: String },
    Study { id: String, path: String },
    OpenFolder { path: String },
}

/// Metadata card for a film/project in the Studio & Project Details pages.
#[derive(Debug, Clone, PartialEq)]
pub struct ProjectDetailsCard {
    pub id: String,
    pub title: String,
    pub path: String,
    pub duration_sec: f32,
    pub shot_count: usize,
    pub active_style_id: Option<String>,
    pub render_status: ProjectRenderStatus,
}

impl ProjectDetailsCard {
    pub fn new(id: impl Into<String>, title: impl Into<String>, path: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            title: title.into(),
            path: path.into(),
            duration_sec: 0.0,
            shot_count: 0,
            active_style_id: None,
            render_status: ProjectRenderStatus::Idle,
        }
    }

    pub fn formatted_duration(&self) -> String {
        let total = self.duration_sec.max(0.0).round() as u64;
        let mins = total / 60;
        let secs = total % 60;
        if mins > 0 {
            format!("{mins}:{secs:02}")
        } else {
            format!("{secs}s")
        }
    }

    /// Renders the project details card and returns any user-triggered action.
    pub fn show(&self, ui: &mut Ui, t: &Teintes) -> Option<ProjectDetailsAction> {
        let mut action = None;
        let status_color = match &self.render_status {
            ProjectRenderStatus::Done { .. } => t.bien,
            ProjectRenderStatus::Running { .. } | ProjectRenderStatus::Queued => t.vif,
            ProjectRenderStatus::Failed { .. } => t.mal,
            ProjectRenderStatus::Idle => t.doux,
        };
        Frame::new()
            .fill(t.surface)
            .corner_radius(espace::RAYON_MD)
            .stroke(Stroke::new(1.0, t.filet))
            .inner_margin(Margin::same(14))
            .show(ui, |ui| {
                ui.label(titre(&self.title, 16.0, t.encre));
                ui.add_space(espace::U4);
                ui.label(machine(&self.id, 11.5, t.discret));
                ui.add_space(espace::U12);

                egui::Grid::new(("project_details_grid", &self.id))
                    .num_columns(2)
                    .spacing(vec2(14.0, 6.0))
                    .show(ui, |ui| {
                        ui.label(texte(l("Durée", "Duration"), 12.0, 560.0, t.doux));
                        ui.label(phrase(self.formatted_duration(), 12.5, t.encre));
                        ui.end_row();

                        ui.label(texte(l("Plans", "Shots"), 12.0, 560.0, t.doux));
                        ui.label(phrase(self.shot_count.to_string(), 12.5, t.encre));
                        ui.end_row();

                        ui.label(texte(l("Style actif", "Active style"), 12.0, 560.0, t.doux));
                        let style_label = self
                            .active_style_id
                            .as_deref()
                            .unwrap_or_else(|| l("Aucun", "None"));
                        ui.label(phrase(style_label, 12.5, t.encre));
                        ui.end_row();

                        ui.label(texte(
                            l("Statut rendu", "Render status"),
                            12.0,
                            560.0,
                            t.doux,
                        ));
                        ui.label(texte(self.render_status.label(), 12.5, 560.0, status_color));
                        ui.end_row();
                    });

                ui.add_space(espace::U12);
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
                    if bouton(ui, l("Ouvrir", "Open"), true, t).clicked() {
                        action = Some(ProjectDetailsAction::Open {
                            id: self.id.clone(),
                            path: self.path.clone(),
                        });
                    }
                    if puce(ui, icone::CHERCHER, l("Étudier", "Study"), false, t).clicked() {
                        action = Some(ProjectDetailsAction::Study {
                            id: self.id.clone(),
                            path: self.path.clone(),
                        });
                    }
                    if puce(ui, icone::DOSSIER, l("Dossier", "Folder"), false, t).clicked() {
                        action = Some(ProjectDetailsAction::OpenFolder {
                            path: self.path.clone(),
                        });
                    }
                });
            });
        action
    }
}

/// Converts a `ModeApercu` into its persisted string representation.
pub fn preview_mode_key(mode: ModeApercu) -> &'static str {
    match mode {
        ModeApercu::Auto => "auto",
        ModeApercu::Proxy => "proxy",
        ModeApercu::Hd => "hd",
    }
}

/// Parses a persisted string back into a `ModeApercu`.
pub fn parse_preview_mode(raw: &str) -> ModeApercu {
    match raw.trim().to_ascii_lowercase().as_str() {
        "proxy" => ModeApercu::Proxy,
        "hd" => ModeApercu::Hd,
        _ => ModeApercu::Auto,
    }
}

/// Synchronizes live preview playback time, adaptive quality mode, and SFX audition.
#[allow(dead_code)]
pub struct LivePreviewSync {
    pub current_time_sec: f32,
    pub duration_sec: f32,
    pub mode: ModeApercu,
    pub playing: bool,
    pub scrubbing: bool,
    pub native_size: [u32; 2],
    ffmpeg: PathBuf,
    audition: Option<(String, Son)>,
}

#[allow(dead_code)]
impl LivePreviewSync {
    pub fn new(ffmpeg: PathBuf, mode: ModeApercu) -> Self {
        Self {
            current_time_sec: 0.0,
            duration_sec: 0.0,
            mode,
            playing: false,
            scrubbing: false,
            native_size: [1920, 1080],
            ffmpeg,
            audition: None,
        }
    }

    pub fn from_studio_state(ffmpeg: PathBuf, state: &StudioViewState) -> Self {
        Self::new(ffmpeg, parse_preview_mode(&state.preview_mode))
    }

    pub fn set_duration(&mut self, duration_sec: f32) {
        self.duration_sec = duration_sec.max(0.0);
        if self.duration_sec > 0.0 {
            self.current_time_sec = self.current_time_sec.clamp(0.0, self.duration_sec);
        }
    }

    pub fn seek(&mut self, time_sec: f32) {
        let clamped = if self.duration_sec > 0.0 {
            time_sec.clamp(0.0, self.duration_sec)
        } else {
            time_sec.max(0.0)
        };
        self.current_time_sec = clamped;
    }

    pub fn set_mode(&mut self, mode: ModeApercu) {
        self.mode = mode;
    }

    pub fn mode_key(&self) -> &'static str {
        preview_mode_key(self.mode)
    }

    /// Computes effective preview quality and dimensions using `lecteur::taille_pour`.
    pub fn resolved_target(&self) -> (QualiteApercu, [u32; 2]) {
        taille_pour(self.mode, self.playing, self.scrubbing, self.native_size)
    }

    /// Starts or stops auditioning a sound effect file via FFmpeg/Son.
    pub fn audition_sfx(&mut self, effect_id: &str, file: &Path, ctx: &Context) {
        let already = self.audition.take().is_some_and(|(id, _)| id == effect_id);
        if !already && file.is_file() {
            self.audition = Some((
                effect_id.to_owned(),
                Son::joue(self.ffmpeg.clone(), file.to_path_buf(), 0.0, ctx),
            ));
        }
    }

    pub fn stop_audition(&mut self) {
        self.audition = None;
    }

    pub fn active_audition(&self) -> Option<&str> {
        self.audition
            .as_ref()
            .filter(|(_, s)| !s.fini())
            .map(|(id, _)| id.as_str())
    }

    pub fn tick(&mut self) {
        if self.audition.as_ref().is_some_and(|(_, s)| s.fini()) {
            self.audition = None;
        }
    }

    /// Renders compact Proxy / Auto / HD mode chips and current timestamp.
    /// Returns `true` if the user changed the preview mode.
    pub fn show_controls(&mut self, ui: &mut Ui, t: &Teintes) -> bool {
        self.tick();
        let mut mode_changed = false;
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing.x = 4.0;
            for (mode, label) in [
                (ModeApercu::Proxy, "Proxy"),
                (ModeApercu::Auto, "Auto"),
                (ModeApercu::Hd, "HD"),
            ] {
                if puce(ui, "", label, self.mode == mode, t).clicked() && self.mode != mode {
                    self.mode = mode;
                    mode_changed = true;
                }
            }
            let (qualite, [w, h]) = self.resolved_target();
            let q_label = match qualite {
                QualiteApercu::Proxy => "Proxy",
                QualiteApercu::Hd => "HD",
            };
            ui.label(machine(
                format!("{:.2}s · {q_label} {w}×{h}", self.current_time_sec),
                11.0,
                t.discret,
            ));
        });
        mode_changed
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn project_details_card_formats_duration_and_status() {
        let mut card = ProjectDetailsCard::new("film-1", "Tokyo Night", "/films/tokyo-night");
        card.duration_sec = 125.4;
        card.shot_count = 14;
        card.active_style_id = Some("warm-night".into());
        assert_eq!(card.formatted_duration(), "2:05");
        assert_eq!(card.render_status.label(), "Prêt");

        card.duration_sec = 42.0;
        assert_eq!(card.formatted_duration(), "42s");

        card.render_status = ProjectRenderStatus::Running { progress_pct: 64 };
        assert_eq!(card.render_status.label(), "Rendu 64 %");

        card.render_status = ProjectRenderStatus::Done {
            output_name: "film.mp4".into(),
        };
        assert_eq!(card.render_status.label(), "Rendu (film.mp4)");
    }

    #[test]
    fn live_preview_sync_resolves_quality_and_clamps_time() {
        let state = StudioViewState {
            preview_mode: "proxy".into(),
            ..StudioViewState::default()
        };
        let mut sync = LivePreviewSync::from_studio_state(PathBuf::from("ffmpeg"), &state);
        assert_eq!(sync.mode, ModeApercu::Proxy);
        assert_eq!(sync.mode_key(), "proxy");

        sync.set_duration(12.5);
        sync.seek(20.0);
        assert!((sync.current_time_sec - 12.5).abs() < f32::EPSILON);
        sync.seek(-3.0);
        assert_eq!(sync.current_time_sec, 0.0);

        let (q, dims) = sync.resolved_target();
        assert_eq!(q, QualiteApercu::Proxy);
        assert!(dims[0] <= 640 && dims[1] <= 640);

        sync.set_mode(ModeApercu::Auto);
        sync.playing = false;
        sync.scrubbing = false;
        assert_eq!(sync.resolved_target().0, QualiteApercu::Hd);

        sync.scrubbing = true;
        assert_eq!(sync.resolved_target().0, QualiteApercu::Proxy);

        sync.set_mode(ModeApercu::Hd);
        assert_eq!(sync.resolved_target().0, QualiteApercu::Hd);
        assert_eq!(parse_preview_mode("unknown"), ModeApercu::Auto);
    }
}
