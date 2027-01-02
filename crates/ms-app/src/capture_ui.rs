//! Screen/camera capture panel and clip import modal wired to `ms_films::capture`.

use crate::style::{self, bouton, ecris, l, phrase, texte, titre, Teintes};
use eframe::egui::{self, vec2, Color32, RichText, ScrollArea, Ui};
use ms_films::capture::{
    import_clip_into_project, parse_ffmpeg_devices, recover_interrupted_take, scan_project_media,
    CaptureDevice, CaptureDeviceKind, CaptureKind, CaptureSession, CaptureState, CreatorProfile,
    MediaItem, RecoveredTake,
};
use std::path::{Path, PathBuf};

const IMPORT_EXTS: [&str; 12] = [
    "mp4", "mov", "mkv", "webm", "m4v", "avi", "mp3", "wav", "m4a", "png", "jpg", "jpeg",
];

/// State for the capture & clip import panel displayed from `accueil.rs`.
pub struct CaptureUi {
    pub open: bool,
    pub session: CaptureSession,
    pub data_dir: PathBuf,
    pub target_dir: PathBuf,
    pub profile: CreatorProfile,
    pub devices: Vec<CaptureDevice>,
    pub imported: Vec<MediaItem>,
    pub recovered: Option<RecoveredTake>,
    pub status: Option<String>,
    pub error: Option<String>,
    ffmpeg_tool: PathBuf,
}

impl CaptureUi {
    pub fn new(data_dir: PathBuf, target_dir: PathBuf, ffmpeg_tool: PathBuf) -> Self {
        let captures_root = data_dir.join("captures");
        let recovered = first_interrupted_take(&captures_root);
        let take_dir = captures_root.join(ms_core::new_id());
        let profile = CreatorProfile::load(&data_dir);
        let imported = scan_project_media(&target_dir);
        Self {
            open: false,
            session: CaptureSession::new(CaptureKind::CameraAndScreen, take_dir),
            data_dir,
            target_dir,
            profile,
            devices: Vec::new(),
            imported,
            recovered,
            status: None,
            error: None,
            ffmpeg_tool,
        }
    }

    pub fn open_panel(&mut self) {
        self.open = true;
        self.error = None;
        self.imported = scan_project_media(&self.target_dir);
    }

    #[allow(dead_code)]
    pub fn close_panel(&mut self) {
        self.open = false;
    }

    /// Query FFmpeg for available video/audio capture devices on the current OS.
    pub fn refresh_devices(&mut self) {
        let mut cmd = crate::son::outil(&self.ffmpeg_tool);
        cmd.args(["-hide_banner", "-list_devices", "true"]);
        if cfg!(windows) {
            cmd.args(["-f", "dshow", "-i", "dummy"]);
        } else if cfg!(target_os = "macos") {
            cmd.args(["-f", "avfoundation", "-i", ""]);
        } else {
            cmd.args(["-f", "v4l2", "-list_formats", "all", "-i", "/dev/video0"]);
        }
        match cmd.output() {
            Ok(out) => {
                let mut combined = String::from_utf8_lossy(&out.stdout).into_owned();
                combined.push('\n');
                combined.push_str(&String::from_utf8_lossy(&out.stderr));
                self.devices = parse_ffmpeg_devices(&combined);
                if self.session.camera_device.is_none() {
                    self.session.camera_device = self
                        .devices
                        .iter()
                        .find(|d| d.kind == CaptureDeviceKind::Video)
                        .cloned();
                }
                if self.session.audio_device.is_none() {
                    self.session.audio_device = self
                        .devices
                        .iter()
                        .find(|d| d.kind == CaptureDeviceKind::Audio)
                        .cloned();
                }
                self.status = Some(if self.devices.is_empty() {
                    l(
                        "Aucun périphérique détecté par FFmpeg.",
                        "No device detected by FFmpeg.",
                    )
                    .to_string()
                } else {
                    format!(
                        "{} {}",
                        self.devices.len(),
                        l("périphérique(s) détecté(s).", "device(s) detected.")
                    )
                });
                self.error = None;
            }
            Err(e) => {
                self.error = Some(format!(
                    "{} {e}",
                    l("FFmpeg indisponible :", "FFmpeg unavailable:")
                ));
            }
        }
    }

    /// Start recording (transitions `CaptureSession` to `Recording`).
    pub fn start_recording(&mut self) {
        self.error = None;
        if let Err(e) = self.session.prepare().and_then(|()| self.session.start()) {
            self.error = Some(e.to_string());
            return;
        }
        self.status = Some(l("Enregistrement en cours…", "Recording in progress…").to_string());
    }

    /// Toggle pause on the active session.
    pub fn toggle_pause(&mut self) {
        let paused = self.session.toggle_pause();
        self.status = Some(if paused {
            l("Enregistrement en pause.", "Recording paused.").to_string()
        } else {
            l("Enregistrement repris.", "Recording resumed.").to_string()
        });
    }

    /// Finalize and complete the current recording session.
    pub fn stop_recording(&mut self) {
        self.error = None;
        if let Err(e) = self.session.complete() {
            self.error = Some(e.to_string());
            return;
        }
        self.status = Some(format!(
            "{} ({})",
            l("Prise enregistrée", "Take saved"),
            format_duration(self.session.elapsed_sec())
        ));
    }

    /// Import an external clip into `target_dir/medias/` and track it in `self.imported`.
    pub fn import_clip(&mut self, source: &Path) -> Result<MediaItem, String> {
        let item = import_clip_into_project(&self.target_dir, source).map_err(|e| e.to_string())?;
        self.imported.insert(0, item.clone());
        self.status = Some(format!(
            "{} : {}",
            l("Clip importé", "Clip imported"),
            item.filename
        ));
        self.error = None;
        Ok(item)
    }

    /// Persist the creator profile atomically into `data_dir`.
    pub fn save_profile(&mut self) -> Result<(), String> {
        self.profile.onboarded = true;
        self.profile
            .save(&self.data_dir)
            .map_err(|e| e.to_string())?;
        self.status = Some(l("Profil créateur enregistré.", "Creator profile saved.").to_string());
        self.error = None;
        Ok(())
    }

    /// Concise label describing the current capture session state for `accueil.rs`.
    pub fn status_badge(&self) -> String {
        let state = match self.session.state {
            CaptureState::Idle => l("Prêt", "Ready"),
            CaptureState::Preparing => l("Préparation", "Preparing"),
            CaptureState::Recording => l("En cours", "Recording"),
            CaptureState::Paused => l("En pause", "Paused"),
            CaptureState::Finalizing => l("Finalisation", "Finalizing"),
            CaptureState::Completed => l("Terminé", "Completed"),
            CaptureState::Recovered => l("Récupéré", "Recovered"),
        };
        if matches!(
            self.session.state,
            CaptureState::Recording | CaptureState::Paused | CaptureState::Completed
        ) {
            format!("{state} · {}", format_duration(self.session.elapsed_sec()))
        } else {
            state.to_string()
        }
    }

    /// Draw the capture & import modal panel. Returns a clip path if the user chooses to edit one.
    pub fn show(&mut self, ctx: &egui::Context, t: &Teintes) -> Option<PathBuf> {
        if !self.open {
            return None;
        }
        let mut open = self.open;
        let mut chosen_to_edit = None;
        let mut pick_import = false;

        egui::Window::new(l("Capturer écran / caméra", "Capture screen / camera"))
            .open(&mut open)
            .collapsible(false)
            .resizable(true)
            .default_width(640.0)
            .show(ctx, |ui| {
                ScrollArea::vertical().max_height(520.0).show(ui, |ui| {
                    ui.spacing_mut().item_spacing = vec2(8.0, 10.0);

                    // Recovery notice if an interrupted take exists on disk.
                    if let Some(rec) = &self.recovered {
                        let msg = format!(
                            "{} ({})",
                            l("Prise interrompue trouvée", "Interrupted take found"),
                            rec.take_dir
                                .file_name()
                                .unwrap_or_default()
                                .to_string_lossy()
                        );
                        ui.label(phrase(msg, 13.0, t.avert));
                    }

                    // Mode selector + live state clock.
                    ui.label(titre(
                        l("Session de capture", "Capture session"),
                        16.0,
                        t.encre,
                    ));
                    ui.horizontal(|ui| {
                        for (kind, label_fr, label_en) in [
                            (
                                CaptureKind::CameraAndScreen,
                                "Caméra + écran",
                                "Camera + screen",
                            ),
                            (CaptureKind::Screen, "Écran", "Screen"),
                            (CaptureKind::Camera, "Caméra", "Camera"),
                            (CaptureKind::AudioOnly, "Audio", "Audio"),
                        ] {
                            let selected = self.session.kind == kind;
                            if ui
                                .selectable_label(selected, l(label_fr, label_en))
                                .clicked()
                                && self.session.state == CaptureState::Idle
                            {
                                self.session.kind = kind;
                            }
                        }
                    });

                    ui.horizontal(|ui| {
                        let badge = self.status_badge();
                        let col = if self.session.state == CaptureState::Recording {
                            t.mal
                        } else if self.session.state == CaptureState::Completed {
                            t.bien
                        } else {
                            t.doux
                        };
                        ui.label(RichText::new(badge).color(col).strong());
                        ui.add_space(12.0);
                        match self.session.state {
                            CaptureState::Idle
                            | CaptureState::Completed
                            | CaptureState::Recovered => {
                                if bouton(ui, l("Démarrer", "Start"), true, t).clicked() {
                                    self.start_recording();
                                }
                            }
                            CaptureState::Recording => {
                                if bouton(ui, l("Pause", "Pause"), false, t).clicked() {
                                    self.toggle_pause();
                                }
                                if bouton(ui, l("Terminer", "Stop"), true, t).clicked() {
                                    self.stop_recording();
                                }
                                ctx.request_repaint_after(std::time::Duration::from_millis(200));
                            }
                            CaptureState::Paused => {
                                if bouton(ui, l("Reprendre", "Resume"), false, t).clicked() {
                                    self.toggle_pause();
                                }
                                if bouton(ui, l("Terminer", "Stop"), true, t).clicked() {
                                    self.stop_recording();
                                }
                            }
                            CaptureState::Preparing | CaptureState::Finalizing => {}
                        }
                        if bouton(ui, l("Détecter les appareils", "Detect devices"), false, t)
                            .clicked()
                        {
                            self.refresh_devices();
                        }
                    });

                    // FFmpeg command preview for transparency/diagnostics.
                    let os_name = std::env::consts::OS;
                    let args = self.session.ffmpeg_capture_args(os_name);
                    let preview = format!("ffmpeg {}", args.join(" "));
                    ui.label(
                        RichText::new(preview)
                            .monospace()
                            .size(11.0)
                            .color(t.discret),
                    );

                    ui.separator();

                    // Media clip import section.
                    ui.horizontal(|ui| {
                        ui.label(titre(l("Clips importés", "Imported clips"), 16.0, t.encre));
                        if bouton(ui, l("Importer un clip", "Import clip"), false, t).clicked() {
                            pick_import = true;
                        }
                    });
                    if self.imported.is_empty() {
                        ui.label(phrase(
                            l(
                                "Aucun clip importé dans ce dossier.",
                                "No clips imported in this folder yet.",
                            ),
                            13.0,
                            t.doux,
                        ));
                    } else {
                        for item in &self.imported {
                            ui.horizontal(|ui| {
                                let icon = match item.kind.as_str() {
                                    "video" => style::icone::VIDEO,
                                    "audio" => style::icone::SON,
                                    _ => style::icone::IMAGE,
                                };
                                let (r, _) =
                                    ui.allocate_exact_size(vec2(18.0, 18.0), egui::Sense::hover());
                                style::dessin(ui.painter(), r.center(), icon, 14.0, t.doux);
                                ui.label(texte(&item.filename, 13.0, 500.0, t.encre));
                                ui.label(texte(
                                    format!("{} Ko", item.size_bytes / 1024),
                                    11.5,
                                    400.0,
                                    t.discret,
                                ));
                                if item.kind == "video"
                                    && bouton(ui, l("Monter", "Edit"), false, t).clicked()
                                {
                                    chosen_to_edit = Some(item.path.clone());
                                }
                            });
                        }
                    }

                    ui.separator();

                    // Creator profile onboarding fields.
                    ui.label(titre(
                        l("Profil créateur", "Creator profile"),
                        16.0,
                        t.encre,
                    ));
                    ui.horizontal(|ui| {
                        ui.label(l("Nom", "Name"));
                        ui.text_edit_singleline(&mut self.profile.name);
                        ui.label("@");
                        ui.text_edit_singleline(&mut self.profile.handle);
                    });
                    ui.horizontal(|ui| {
                        ui.label(l("Activité", "Activity"));
                        ui.text_edit_singleline(&mut self.profile.activity);
                    });
                    if bouton(ui, l("Enregistrer le profil", "Save profile"), false, t).clicked() {
                        if let Err(e) = self.save_profile() {
                            self.error = Some(e);
                        }
                    }

                    if let Some(msg) = &self.status {
                        ui.label(phrase(msg, 12.5, t.bien));
                    }
                    if let Some(err) = &self.error {
                        ui.label(phrase(err, 12.5, t.mal));
                    }
                });
            });

        self.open = open;

        if pick_import {
            if let Some(path) = rfd::FileDialog::new()
                .add_filter(l("Médias", "Media"), &IMPORT_EXTS)
                .pick_file()
            {
                if let Err(e) = self.import_clip(&path) {
                    self.error = Some(e);
                }
            }
        }

        let _ = (ecris, Color32::TRANSPARENT);
        chosen_to_edit
    }
}

/// Compact summary row rendered in `accueil.rs` when clips have been imported or a take is active.
pub fn render_accueil_status(ui: &mut Ui, cap: &CaptureUi, t: &Teintes) {
    let show = !matches!(cap.session.state, CaptureState::Idle) || !cap.imported.is_empty();
    if !show {
        return;
    }
    ui.add_space(10.0);
    ui.horizontal(|ui| {
        ui.label(texte(
            format!("{} : {}", l("Capture", "Capture"), cap.status_badge()),
            12.5,
            500.0,
            t.doux,
        ));
        if !cap.imported.is_empty() {
            ui.add_space(14.0);
            ui.label(texte(
                format!(
                    "{} {}",
                    cap.imported.len(),
                    l("clip(s) importé(s)", "imported clip(s)")
                ),
                12.5,
                500.0,
                t.doux,
            ));
        }
    });
}

fn format_duration(sec: f64) -> String {
    let total = sec.max(0.0).round() as u64;
    format!("{}:{:02}", total / 60, total % 60)
}

fn first_interrupted_take(captures_root: &Path) -> Option<RecoveredTake> {
    let entries = std::fs::read_dir(captures_root).ok()?;
    for entry in entries.flatten() {
        if let Some(rec) = recover_interrupted_take(&entry.path()) {
            return Some(rec);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(tag: &str) -> PathBuf {
        std::env::temp_dir().join(format!("ms-capture-ui-{tag}-{}", ms_core::new_id()))
    }

    #[test]
    fn capture_ui_transitions_profile_and_import() {
        let root = temp_dir("flow");
        let data = root.join("data");
        let proj = root.join("project");
        let clip = root.join("demo.mp4");
        std::fs::create_dir_all(&proj).unwrap();
        std::fs::write(&clip, b"video-bytes").unwrap();

        let mut ui = CaptureUi::new(data.clone(), proj.clone(), PathBuf::from("ffmpeg"));
        assert!(!ui.open);
        ui.open_panel();
        assert!(ui.open);

        ui.start_recording();
        assert_eq!(ui.session.state, CaptureState::Recording);
        ui.toggle_pause();
        assert_eq!(ui.session.state, CaptureState::Paused);
        ui.stop_recording();
        assert_eq!(ui.session.state, CaptureState::Completed);

        let item = ui.import_clip(&clip).unwrap();
        assert_eq!(ui.imported.len(), 1);
        assert_eq!(ui.imported[0].sha256, item.sha256);

        ui.profile.name = "Moussa".into();
        ui.profile.handle = "moussa".into();
        ui.save_profile().unwrap();
        let reloaded = CreatorProfile::load(&data);
        assert_eq!(reloaded.name, "Moussa");
        assert!(reloaded.onboarded);

        let _ = std::fs::remove_dir_all(root);
    }
}
