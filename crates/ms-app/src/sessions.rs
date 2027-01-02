//! Dedicated "Sessions & Profiling" page: browse session folders in `logs/`,
//! inspect and search folded flamegraphs, compare two sessions, and copy
//! `log.txt`, `flamegraph.folded` (or diff), or a secret-redacted Markdown AI Pack in one click.

use crate::style::{l, Teintes};
use eframe::egui::{self, Color32, CornerRadius, Frame, Margin, RichText, ScrollArea, Stroke, Ui};
use ms_metrics::{
    build_ai_pack_scoped, diff_sessions, get_or_generate_svg, list_sessions,
    parse_and_aggregate_folded, read_session_folded_scoped, read_session_log, resolve_session_dir,
    AiPack, FoldedEntry, FoldedMode, FoldedScope, SessionMeta,
};
use std::path::Path;
use std::time::{Duration, Instant};

pub struct PageSessions {
    sessions: Vec<SessionMeta>,
    selected_id: Option<String>,
    compare_id: Option<String>,
    status_filter: StatusFilter,
    search: String,
    flame_search: String,
    budget: FoldedMode,
    scope: FoldedScope,
    errors_only: bool,
    show_pack_preview: bool,
    copied_msg: Option<(String, Instant)>,
    error_msg: Option<String>,
    cached_pack: Option<(String, AiPack)>,
    cached_folded: Option<(String, Vec<FoldedEntry>, u64)>,
    loaded: bool,
    last_live_refresh: Option<Instant>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum StatusFilter {
    All,
    Ok,
    Running,
    Crashed,
    WithErrors,
}

impl Default for PageSessions {
    fn default() -> Self {
        Self {
            sessions: Vec::new(),
            selected_id: None,
            compare_id: None,
            status_filter: StatusFilter::All,
            search: String::new(),
            flame_search: String::new(),
            budget: FoldedMode::Top401Pct,
            scope: FoldedScope::App,
            errors_only: true,
            show_pack_preview: false,
            copied_msg: None,
            error_msg: None,
            cached_pack: None,
            cached_folded: None,
            loaded: false,
            last_live_refresh: None,
        }
    }
}

impl PageSessions {
    pub fn refresh(&mut self, logs_dir: &Path) {
        self.sessions = list_sessions(logs_dir);
        if self
            .selected_id
            .as_deref()
            .is_none_or(|id| !self.sessions.iter().any(|s| s.session_id == id))
        {
            self.selected_id = self.sessions.first().map(|s| s.session_id.clone());
        }
        self.cached_pack = None;
        self.cached_folded = None;
        self.loaded = true;
        self.last_live_refresh = Some(Instant::now());
    }

    fn set_copied(&mut self, label: impl Into<String>) {
        self.copied_msg = Some((label.into(), Instant::now()));
        self.error_msg = None;
    }

    fn pack_key(&self, id: &str) -> String {
        format!(
            "{}|{}|{}|{}|{}",
            id,
            self.budget.as_str(),
            self.scope.as_str(),
            self.errors_only,
            self.compare_id.as_deref().unwrap_or("")
        )
    }

    fn filtered_sessions(&self) -> Vec<&SessionMeta> {
        let q = self.search.trim().to_ascii_lowercase();
        self.sessions
            .iter()
            .filter(|s| match self.status_filter {
                StatusFilter::All => true,
                StatusFilter::Ok => s.status == "OK",
                StatusFilter::Running => s.status == "RUNNING",
                StatusFilter::Crashed => s.status == "CRASHED",
                StatusFilter::WithErrors => s.error_count > 0 || s.warn_count > 0,
            })
            .filter(|s| q.is_empty() || s.session_id.to_ascii_lowercase().contains(&q))
            .collect()
    }

    pub fn page(&mut self, ui: &mut Ui, data_dir: &Path, t: &Teintes) {
        let logs_dir = data_dir.join("logs");
        if !self.loaded {
            self.refresh(&logs_dir);
        }
        // Auto-refresh every 2 seconds while a session is actively RUNNING.
        if self.sessions.iter().any(|s| s.status == "RUNNING") {
            let due = self
                .last_live_refresh
                .is_none_or(|t| t.elapsed() >= Duration::from_secs(2));
            if due {
                self.refresh(&logs_dir);
            }
            ui.ctx().request_repaint_after(Duration::from_secs(2));
        }
        if let Some((_, at)) = &self.copied_msg {
            if at.elapsed() > Duration::from_secs(3) {
                self.copied_msg = None;
            }
        }

        // Header
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(l("Sessions et profiling", "Sessions & Profiling"))
                    .size(22.0)
                    .strong()
                    .color(t.encre),
            );
            ui.add_space(12.0);
            if ui.button(l("Actualiser", "Refresh")).clicked() {
                self.refresh(&logs_dir);
            }
            if let Some((msg, _)) = &self.copied_msg {
                ui.label(RichText::new(msg).color(Color32::from_rgb(74, 222, 128)));
            }
            if let Some(err) = &self.error_msg {
                ui.label(RichText::new(err).color(Color32::from_rgb(248, 113, 113)));
            }
        });
        ui.add_space(8.0);

        // Filter bar
        ui.horizontal_wrapped(|ui| {
            ui.add(
                egui::TextEdit::singleline(&mut self.search)
                    .hint_text(l("Filtrer les sessions…", "Filter sessions…"))
                    .desired_width(200.0),
            );
            for (f, label) in [
                (StatusFilter::All, l("Toutes", "All")),
                (StatusFilter::Ok, "OK"),
                (StatusFilter::Running, "RUNNING"),
                (StatusFilter::Crashed, "CRASHED"),
                (StatusFilter::WithErrors, "WARN/ERR"),
            ] {
                if ui
                    .selectable_label(self.status_filter == f, label)
                    .clicked()
                {
                    self.status_filter = f;
                }
            }
        });
        ui.add_space(8.0);

        let avail_h = ui.available_height().max(260.0);
        ui.columns(2, |cols| {
            // Left: session list
            cols[0].set_min_width(260.0);
            ScrollArea::vertical()
                .id_salt("sessions_list")
                .max_height(avail_h)
                .show(&mut cols[0], |ui| {
                    let filtered: Vec<SessionMeta> =
                        self.filtered_sessions().into_iter().cloned().collect();
                    if filtered.is_empty() {
                        ui.label(
                            RichText::new(l(
                                "Aucune session dans logs/.",
                                "No session folders found in logs/.",
                            ))
                            .color(t.doux),
                        );
                        return;
                    }
                    for s in filtered {
                        let is_sel = self.selected_id.as_deref() == Some(&s.session_id);
                        let badge_col = match s.status.as_str() {
                            "OK" => Color32::from_rgb(74, 222, 128),
                            "CRASHED" => Color32::from_rgb(248, 113, 113),
                            _ => Color32::from_rgb(96, 165, 250),
                        };
                        let bg = if is_sel { t.eleve } else { t.surface };
                        let resp = Frame::new()
                            .fill(bg)
                            .corner_radius(CornerRadius::same(8))
                            .stroke(Stroke::new(1.0, if is_sel { t.vif } else { t.filet }))
                            .inner_margin(Margin::same(10))
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    ui.label(
                                        RichText::new(&s.status).small().strong().color(badge_col),
                                    );
                                    ui.label(
                                        RichText::new(&s.session_id)
                                            .monospace()
                                            .small()
                                            .color(t.encre),
                                    );
                                });
                                ui.horizontal(|ui| {
                                    ui.label(
                                        RichText::new(format!(
                                            "{:.1} s",
                                            s.duration_ms as f64 / 1000.0
                                        ))
                                        .small()
                                        .color(t.doux),
                                    );
                                    if s.warn_count > 0 {
                                        ui.label(
                                            RichText::new(format!("W:{}", s.warn_count))
                                                .small()
                                                .color(Color32::from_rgb(250, 204, 21)),
                                        );
                                    }
                                    if s.error_count > 0 {
                                        ui.label(
                                            RichText::new(format!("E:{}", s.error_count))
                                                .small()
                                                .color(Color32::from_rgb(248, 113, 113)),
                                        );
                                    }
                                    ui.label(
                                        RichText::new(format!(
                                            "log {}K · fg {}K",
                                            (s.log_bytes + 511) / 1024,
                                            (s.folded_bytes + 511) / 1024
                                        ))
                                        .small()
                                        .color(t.doux),
                                    );
                                });
                            })
                            .response
                            .interact(egui::Sense::click());
                        if resp.clicked() {
                            self.selected_id = Some(s.session_id.clone());
                            self.cached_pack = None;
                            self.cached_folded = None;
                        }
                        ui.add_space(6.0);
                    }
                });

            // Right: details, flamegraph & 1-click copy
            ScrollArea::vertical()
                .id_salt("session_detail")
                .max_height(avail_h)
                .show(&mut cols[1], |ui| {
                    let Some(sel_id) = self.selected_id.clone() else {
                        ui.label(
                            RichText::new(l("Sélectionnez une session.", "Select a session."))
                                .color(t.doux),
                        );
                        return;
                    };

                    // Live summary metric cards (4 base cards + optional frame percentiles / VRAM peak)
                    if let Some(meta) = self.sessions.iter().find(|s| s.session_id == sel_id) {
                        ui.horizontal_wrapped(|ui| {
                            let gpu = meta.gpu_backend.as_deref().unwrap_or("N/A");
                            let mut cards = vec![
                                (
                                    l("Durée", "Duration"),
                                    format!("{:.1} s", meta.duration_ms as f64 / 1000.0),
                                ),
                                (
                                    l("RAM pic / GPU", "Peak RAM / GPU"),
                                    format!("{} Mo · {gpu}", meta.ram_peak_mb),
                                ),
                                (
                                    l("Warnings / Erreurs", "Warnings / Errors"),
                                    format!("{} / {}", meta.warn_count, meta.error_count),
                                ),
                                (
                                    l("Redraws / Exports", "Redraws / Exports"),
                                    format!(
                                        "{} / {} (SQL:{})",
                                        meta.redraw_count,
                                        meta.video_exports_count,
                                        meta.slow_sql_count
                                    ),
                                ),
                            ];
                            if let Some(value) = format_frame_percentiles(meta) {
                                cards.push((
                                    l("Temps d'image (P50/95/99)", "Frame time (P50/95/99)"),
                                    value,
                                ));
                            }
                            if let Some(value) = format_vram_peak(meta) {
                                cards.push((l("VRAM pic", "Peak VRAM"), value));
                            }
                            for (title, val) in cards {
                                Frame::new()
                                    .fill(t.surface)
                                    .corner_radius(CornerRadius::same(6))
                                    .stroke(Stroke::new(1.0, t.filet))
                                    .inner_margin(Margin::symmetric(10, 6))
                                    .show(ui, |ui| {
                                        ui.label(RichText::new(title).small().color(t.doux));
                                        ui.label(RichText::new(val).strong().color(t.encre));
                                    });
                            }
                        });
                        if meta.status == "RUNNING" && meta.folded_bytes == 0 {
                            ui.add_space(4.0);
                            ui.label(
                                RichText::new(l(
                                    "En attente de données (rafraîchissement automatique)…",
                                    "Waiting for data (auto-refresh)…",
                                ))
                                .small()
                                .color(Color32::from_rgb(96, 165, 250)),
                            );
                        }
                        ui.add_space(6.0);
                    }

                    // Controls: scope (App/System/All), budget, errors-only, compare with
                    ui.horizontal_wrapped(|ui| {
                        ui.label(RichText::new(l("Vue:", "Scope:")).small().color(t.doux));
                        for (sc, label) in [
                            (FoldedScope::App, "App"),
                            (FoldedScope::System, l("Système", "System")),
                            (FoldedScope::All, l("Tout", "All")),
                        ] {
                            if ui.selectable_label(self.scope == sc, label).clicked() {
                                self.scope = sc;
                                self.cached_pack = None;
                                self.cached_folded = None;
                            }
                        }
                        ui.add_space(10.0);
                        ui.label(RichText::new(l("Budget:", "Budget:")).small().color(t.doux));
                        for (m, label) in [
                            (FoldedMode::Full, l("Complet", "Full")),
                            (FoldedMode::Top401Pct, "Top 40 (>=1%)"),
                            (
                                FoldedMode::Top25Compact,
                                l("Compact IA (Top 25)", "AI Compact (Top 25)"),
                            ),
                        ] {
                            if ui.selectable_label(self.budget == m, label).clicked() {
                                self.budget = m;
                                self.cached_pack = None;
                                self.cached_folded = None;
                            }
                        }
                    });
                    ui.horizontal_wrapped(|ui| {
                        if ui
                            .checkbox(
                                &mut self.errors_only,
                                l("Logs WARN/ERROR ±5 lignes", "WARN/ERROR logs ±5 lines"),
                            )
                            .changed()
                        {
                            self.cached_pack = None;
                        }
                        let cmp_label = self
                            .compare_id
                            .clone()
                            .unwrap_or_else(|| l("Comparer avec…", "Compare with…").to_string());
                        egui::ComboBox::from_id_salt("compare_combo")
                            .selected_text(cmp_label)
                            .show_ui(ui, |ui| {
                                if ui
                                    .selectable_label(
                                        self.compare_id.is_none(),
                                        l("Aucune", "None"),
                                    )
                                    .clicked()
                                {
                                    self.compare_id = None;
                                    self.cached_pack = None;
                                }
                                for s in &self.sessions {
                                    if s.session_id == sel_id {
                                        continue;
                                    }
                                    if ui
                                        .selectable_label(
                                            self.compare_id.as_deref() == Some(&s.session_id),
                                            &s.session_id,
                                        )
                                        .clicked()
                                    {
                                        self.compare_id = Some(s.session_id.clone());
                                        self.cached_pack = None;
                                    }
                                }
                            });
                    });
                    ui.add_space(6.0);

                    // 1-click Copy buttons
                    ui.horizontal_wrapped(|ui| {
                        if ui.button(l("Copier log.txt", "Copy log.txt")).clicked() {
                            match read_session_log(&logs_dir, &sel_id, self.errors_only, 512 * 1024)
                            {
                                Ok(txt) => {
                                    ui.ctx().copy_text(txt);
                                    self.set_copied(l("log.txt copié", "log.txt copied"));
                                }
                                Err(e) => self.error_msg = Some(e),
                            }
                        }
                        if ui
                            .button(l("Copier flamegraph.folded", "Copy flamegraph.folded"))
                            .clicked()
                        {
                            let res = if let Some(base_id) = self.compare_id.as_deref() {
                                diff_sessions(&logs_dir, base_id, &sel_id, 40).map(|r| r.text)
                            } else {
                                read_session_folded_scoped(
                                    &logs_dir,
                                    &sel_id,
                                    self.budget,
                                    self.scope,
                                )
                                .map(|(s, _, _)| s)
                            };
                            match res {
                                Ok(txt) => {
                                    ui.ctx().copy_text(txt);
                                    self.set_copied(l("Flamegraph copié", "Flamegraph copied"));
                                }
                                Err(e) => self.error_msg = Some(e),
                            }
                        }
                        if ui.button(l("Copier le Pack IA", "Copy AI Pack")).clicked() {
                            match build_ai_pack_scoped(
                                &logs_dir,
                                &sel_id,
                                self.budget,
                                self.scope,
                                self.errors_only,
                                self.compare_id.as_deref(),
                            ) {
                                Ok(pack) => {
                                    ui.ctx().copy_text(pack.markdown.clone());
                                    self.set_copied(format!(
                                        "{} (~{} tokens)",
                                        l("Pack IA copié", "AI Pack copied"),
                                        pack.estimated_tokens
                                    ));
                                    self.cached_pack = Some((self.pack_key(&sel_id), pack));
                                }
                                Err(e) => self.error_msg = Some(e),
                            }
                        }
                        if ui.button(l("Générer SVG", "Generate SVG")).clicked() {
                            match get_or_generate_svg(&logs_dir, &sel_id) {
                                Ok(_) => {
                                    self.set_copied(l(
                                        "flamegraph.svg enregistré",
                                        "flamegraph.svg saved",
                                    ));
                                }
                                Err(e) => self.error_msg = Some(e),
                            }
                        }
                        if ui.button(l("Ouvrir le dossier", "Open folder")).clicked() {
                            match resolve_session_dir(&logs_dir, &sel_id) {
                                Ok(dir) => {
                                    #[cfg(target_os = "windows")]
                                    let _ =
                                        std::process::Command::new("explorer").arg(&dir).spawn();
                                    #[cfg(target_os = "macos")]
                                    let _ = std::process::Command::new("open").arg(&dir).spawn();
                                    #[cfg(all(
                                        not(target_os = "windows"),
                                        not(target_os = "macos")
                                    ))]
                                    let _ =
                                        std::process::Command::new("xdg-open").arg(&dir).spawn();
                                }
                                Err(e) => self.error_msg = Some(e),
                            }
                        }
                    });
                    ui.add_space(10.0);

                    // Interactive Flamegraph bars
                    ui.horizontal(|ui| {
                        ui.label(
                            RichText::new(l("Flame Graph", "Flame Graph"))
                                .strong()
                                .color(t.encre),
                        );
                        ui.add(
                            egui::TextEdit::singleline(&mut self.flame_search)
                                .hint_text(l("Surligner une fonction…", "Highlight function…"))
                                .desired_width(180.0),
                        );
                    });
                    ui.add_space(4.0);

                    let fkey = format!(
                        "{}|{}|{}",
                        sel_id,
                        self.budget.as_str(),
                        self.scope.as_str()
                    );
                    if self
                        .cached_folded
                        .as_ref()
                        .is_none_or(|(k, _, _)| k != &fkey)
                    {
                        let loaded =
                            read_session_folded_scoped(&logs_dir, &sel_id, self.budget, self.scope)
                                .map(|(txt, _, _)| parse_and_aggregate_folded(&txt))
                                .unwrap_or_else(|_| (Vec::new(), 0));
                        self.cached_folded = Some((fkey, loaded.0, loaded.1));
                    }
                    if let Some((_, entries, total)) = &self.cached_folded {
                        if entries.is_empty() || *total == 0 {
                            ui.label(
                                RichText::new(l(
                                    "Aucun échantillon de profiling dans cette session.",
                                    "No profiling samples recorded in this session.",
                                ))
                                .color(t.doux),
                            );
                        } else {
                            let needle = self.flame_search.trim().to_ascii_lowercase();
                            let max_val = entries.first().map(|e| e.value).unwrap_or(1).max(1);
                            let bar_max_w = (ui.available_width() - 12.0).max(120.0);
                            for e in entries.iter().take(24) {
                                let ratio = e.value as f32 / max_val as f32;
                                let hit = !needle.is_empty()
                                    && e.stack.to_ascii_lowercase().contains(&needle);
                                let fill = if hit {
                                    Color32::from_rgb(79, 141, 255)
                                } else {
                                    Color32::from_rgb(235, 118, 56)
                                };
                                let (rect, _) = ui.allocate_exact_size(
                                    egui::vec2(bar_max_w, 20.0),
                                    egui::Sense::hover(),
                                );
                                ui.painter().rect_filled(rect, 3.0, t.creux);
                                let filled = egui::Rect::from_min_size(
                                    rect.min,
                                    egui::vec2((rect.width() * ratio).max(4.0), rect.height()),
                                );
                                ui.painter().rect_filled(filled, 3.0, fill);
                                let short = e.stack.rsplit(';').next().unwrap_or(&e.stack);
                                ui.painter().text(
                                    rect.left_center() + egui::vec2(6.0, 0.0),
                                    egui::Align2::LEFT_CENTER,
                                    format!(
                                        "{short}  ({:.1} ms · {:.1}%)",
                                        e.value as f64 / 1000.0,
                                        e.pct
                                    ),
                                    egui::FontId::monospace(11.0),
                                    Color32::WHITE,
                                );
                                ui.add_space(2.0);
                            }
                        }
                    }

                    // Collapsible AI Pack preview
                    ui.add_space(10.0);
                    if ui
                        .selectable_label(
                            self.show_pack_preview,
                            l("Aperçu du Pack IA", "AI Pack preview"),
                        )
                        .clicked()
                    {
                        self.show_pack_preview = !self.show_pack_preview;
                    }
                    if self.show_pack_preview {
                        let pk = self.pack_key(&sel_id);
                        if self.cached_pack.as_ref().is_none_or(|(k, _)| k != &pk) {
                            if let Ok(pack) = build_ai_pack_scoped(
                                &logs_dir,
                                &sel_id,
                                self.budget,
                                self.scope,
                                self.errors_only,
                                self.compare_id.as_deref(),
                            ) {
                                self.cached_pack = Some((pk, pack));
                            }
                        }
                        if let Some((_, pack)) = &self.cached_pack {
                            ui.label(
                                RichText::new(format!(
                                    "{} lignes · {:.1} Ko · ~{} tokens",
                                    pack.lines,
                                    pack.bytes as f64 / 1024.0,
                                    pack.estimated_tokens
                                ))
                                .small()
                                .color(t.doux),
                            );
                            let mut text = pack.markdown.clone();
                            ui.add(
                                egui::TextEdit::multiline(&mut text)
                                    .font(egui::TextStyle::Monospace)
                                    .desired_rows(12)
                                    .desired_width(f32::INFINITY),
                            );
                        }
                    }
                });
        });
    }
}

fn format_frame_percentiles(meta: &SessionMeta) -> Option<String> {
    let (p50, p95, p99) = (meta.frame_p50_ms?, meta.frame_p95_ms?, meta.frame_p99_ms?);
    if meta.frames_measured > 0 {
        Some(format!(
            "P50 {p50:.1} · P95 {p95:.1} · P99 {p99:.1} ms ({})",
            meta.frames_measured
        ))
    } else {
        Some(format!("P50 {p50:.1} · P95 {p95:.1} · P99 {p99:.1} ms"))
    }
}

fn format_vram_peak(meta: &SessionMeta) -> Option<String> {
    let vram = meta.gpu_vram_peak_mb?;
    Some(format!("{vram:.0} {}", l("Mo", "MB")))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_meta() -> SessionMeta {
        SessionMeta {
            session_id: "2027-01-01_10-00-00__OK".into(),
            app_version: "0.7.7".into(),
            os: "windows".into(),
            arch: "x86_64".into(),
            started_at: "2027-01-01T10:00:00Z".into(),
            ended_at: Some("2027-01-01T10:01:00Z".into()),
            duration_ms: 60_000,
            status: "OK".into(),
            cpu_threads: 4,
            ram_total_mb: 8192,
            ram_available_start_mb: 4096,
            gpu_backend: Some("Dx12".into()),
            adapter_name: None,
            device_type: None,
            ram_peak_mb: 512,
            ram_available_end_mb: 3584,
            redraw_count: 10,
            video_exports_count: 0,
            slow_sql_count: 0,
            frame_p50_ms: None,
            frame_p95_ms: None,
            frame_p99_ms: None,
            frames_measured: 0,
            gpu_vram_peak_mb: None,
            warn_count: 0,
            error_count: 0,
            log_bytes: 0,
            folded_bytes: 0,
        }
    }

    #[test]
    fn optional_telemetry_cards_omit_missing_values() {
        let mut meta = sample_meta();
        assert_eq!(format_frame_percentiles(&meta), None);
        assert_eq!(format_vram_peak(&meta), None);

        meta.frame_p50_ms = Some(8.2);
        meta.frame_p95_ms = Some(15.4);
        meta.frame_p99_ms = Some(22.1);
        meta.frames_measured = 120;
        meta.gpu_vram_peak_mb = Some(640.4);

        assert_eq!(
            format_frame_percentiles(&meta).as_deref(),
            Some("P50 8.2 · P95 15.4 · P99 22.1 ms (120)")
        );
        assert!(format_vram_peak(&meta).unwrap().starts_with("640 "));
    }
}
