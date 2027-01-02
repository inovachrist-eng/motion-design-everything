//! Feeds the journal of the use: what the program measures, what it reports, what the renders become.

use ms_films::types::{LiveMessage, RenderStatus};
use ms_metrics::{ActiveSession, MetricsCollector, Session};
use std::path::Path;
use std::sync::{Arc, OnceLock};
use std::time::{Duration, Instant};
use tokio::sync::broadcast::{error::RecvError, Receiver};
use tracing::field::{Field, Visit};
use tracing::{span, Event, Id, Level, Subscriber};
use tracing_subscriber::layer::Context;
use tracing_subscriber::registry::LookupSpan;

static SESSION: OnceLock<Arc<Session>> = OnceLock::new();
static ACTIVE: OnceLock<Arc<ActiveSession>> = OnceLock::new();

/// Only once the port is taken: a second copy has no use of its own to tell.
pub fn open(data: &Path, version: &str) {
    match ActiveSession::open(&data.join("logs"), version, None) {
        Ok(a) => {
            a.write_log("INFO", "ms_runtime", &format!("session opened v{version}"));
            let _ = ACTIVE.set(a);
        }
        Err(e) => tracing::warn!(error = %e, "The session log folder could not be opened"),
    }
    match Session::open(&data.join("journaux"), version) {
        Ok(s) => {
            let _ = SESSION.set(s);
        }
        Err(e) => tracing::warn!(error = %e, "The journal of this use could not be opened"),
    }
}
pub fn note(what: &str, words: &str) {
    if let Some(a) = ACTIVE.get() {
        a.write_log("INFO", what, words);
    }
    if let Some(s) = SESSION.get() {
        s.note(what, words);
    }
}
pub fn close() {
    if let Some(s) = SESSION.get() {
        s.close();
    }
    if let Some(a) = ACTIVE.get() {
        a.write_log("INFO", "ms_runtime", "session closing cleanly");
        if let Err(e) = a.close() {
            eprintln!("failed to close session log folder: {e}");
        }
    }
}
/// Records the selected GPU backend/adapter in the active session's `session.json`.
pub fn set_gpu_info(backend: &str, adapter_name: Option<String>, device_type: Option<String>) {
    if let Some(a) = ACTIVE.get() {
        a.set_gpu_info(backend, adapter_name, device_type);
    }
}
/// Increments the frame redraw counter on the active session.
pub fn inc_redraw() {
    if let Some(a) = ACTIVE.get() {
        a.inc_redraw();
    }
}
/// The place in the code is enough: the words of a fall can hold a title or a folder.
pub fn fell(at: Option<&std::panic::Location>) {
    if let Some(s) = SESSION.get() {
        let at = at.map_or_else(String::new, |l| {
            let file = l.file().rsplit(['/', '\\']).next().unwrap_or_default();
            format!(" dans {file}, ligne {}", l.line())
        });
        s.fault(true, &format!("panne du programme{at}"));
    }
}

pub fn follow(mut news: Receiver<LiveMessage>, metrics: Arc<MetricsCollector>) {
    if let Some(a) = ACTIVE.get().cloned() {
        // Periodic live flush so `Sessions & Profiling` updates while status is `RUNNING`.
        tokio::spawn(async move {
            let mut live = tokio::time::interval(Duration::from_secs(2));
            live.tick().await;
            loop {
                live.tick().await;
                a.sample_ram();
                if let Ok(Some(vram_mb)) =
                    tokio::task::spawn_blocking(ms_metrics::vram::probe_used_vram_mb).await
                {
                    a.record_gpu_vram_mb(vram_mb);
                }
                a.flush();
            }
        });
    }
    let Some(s) = SESSION.get().cloned() else {
        return;
    };
    metrics.tell(s.clone());
    tokio::spawn(async move {
        let mut minute = tokio::time::interval(Duration::from_secs(60));
        minute.tick().await;
        loop {
            tokio::select! {
                _ = minute.tick() => {
                    let m = metrics.calls();
                    s.sample(m.0, m.1, m.2);
                }
                message = news.recv() => match message {
                    Ok(LiveMessage::Render(r)) => {
                        let end = match r.status {
                            RenderStatus::Done => Some(true),
                            RenderStatus::Failed | RenderStatus::Cancelled => Some(false),
                            _ => None,
                        };
                        s.render(&r.id, &r.profile, &r.step, end);
                    }
                    Ok(LiveMessage::Activity(a)) => {
                        // The name comes from the AI: only what looks like the name of a tool is kept.
                        let plain = |c: char| c.is_ascii_lowercase() || c == '_';
                        let name = if a.tool.chars().all(plain) { a.tool.as_str() } else { "autre" };
                        s.call("OUTILS DE L'IA", name, 0.0, !a.ok);
                    }
                    Err(RecvError::Closed) => break,
                    _ => {}
                }
            }
        }
    });
}

/// Copies warnings and errors in the journal. Their `error` field stays out: it repeats words from elsewhere.
pub struct Faults;

struct SpanTiming {
    started: Instant,
    child_us: u64,
}

#[derive(Default)]
struct Said {
    words: String,
    code: String,
    programme: String,
    numbers: Vec<(&'static str, u64)>,
    kvs: Vec<(String, String)>,
}
impl Said {
    fn push_kv(&mut self, name: &str, value: String) {
        if !matches!(name, "message" | "programme" | "code") {
            let clean = value.replace(['\r', '\n'], " ");
            self.kvs.push((name.to_owned(), clean));
        }
    }
    fn format_for_log(&self) -> String {
        let mut msg = if self.words.is_empty() {
            self.programme.clone()
        } else {
            self.words.trim_matches('"').to_string()
        };
        if !self.code.is_empty() && !msg.contains(&self.code) {
            msg.push_str(&format!(" code={}", self.code));
        }
        for (k, v) in &self.kvs {
            msg.push(' ');
            msg.push_str(k);
            msg.push('=');
            msg.push_str(v);
        }
        msg
    }
}
impl Visit for Said {
    fn record_debug(&mut self, field: &Field, value: &dyn std::fmt::Debug) {
        let raw = format!("{value:?}");
        match field.name() {
            "message" => self.words = raw,
            "programme" => self.programme = raw.trim_matches('"').to_owned(),
            "code" => self.code = raw.trim_matches('"').to_owned(),
            name => self.push_kv(name, raw),
        }
    }
    fn record_u64(&mut self, field: &Field, value: u64) {
        self.numbers.push((field.name(), value));
        self.push_kv(field.name(), value.to_string());
    }
    fn record_i64(&mut self, field: &Field, value: i64) {
        self.push_kv(field.name(), value.to_string());
    }
    fn record_f64(&mut self, field: &Field, value: f64) {
        self.push_kv(field.name(), format!("{value:.3}"));
    }
    fn record_bool(&mut self, field: &Field, value: bool) {
        self.push_kv(field.name(), value.to_string());
    }
    fn record_str(&mut self, field: &Field, value: &str) {
        match field.name() {
            "message" => self.words = value.to_owned(),
            "programme" => self.programme = value.to_owned(),
            "code" => self.code = value.to_owned(),
            name => self.push_kv(name, value.to_owned()),
        }
    }
}
impl<S: Subscriber + for<'a> LookupSpan<'a>> tracing_subscriber::Layer<S> for Faults {
    fn on_new_span(&self, _attrs: &span::Attributes<'_>, id: &Id, ctx: Context<'_, S>) {
        if let Some(span_ref) = ctx.span(id) {
            span_ref.extensions_mut().insert(SpanTiming {
                started: Instant::now(),
                child_us: 0,
            });
        }
    }

    fn on_close(&self, id: Id, ctx: Context<'_, S>) {
        let Some(span_ref) = ctx.span(&id) else {
            return;
        };
        let (total_us, child_us) = match span_ref.extensions().get::<SpanTiming>() {
            Some(t) => (t.started.elapsed().as_micros() as u64, t.child_us),
            None => return,
        };
        // Subtract child duration from parent so flamegraph weights are exclusive (no double counting).
        if let Some(parent) = span_ref.parent() {
            if let Some(pt) = parent.extensions_mut().get_mut::<SpanTiming>() {
                pt.child_us = pt.child_us.saturating_add(total_us);
            }
        }
        let Some(a) = ACTIVE.get() else { return };
        if span_ref.metadata().target() == "ms_app" && span_ref.name() == "frame_ui" {
            a.record_frame_ms(total_us as f64 / 1000.0);
        }
        let exclusive_us = total_us.saturating_sub(child_us);
        if exclusive_us == 0 {
            return;
        }
        let mut names: Vec<String> = span_ref
            .scope()
            .from_root()
            .map(|sp| format!("{}::{}", sp.metadata().target(), sp.name()))
            .collect();
        if names.is_empty() {
            names.push(span_ref.name().to_string());
        }
        a.record_span(&names.join(";"), exclusive_us);
    }

    fn on_event(&self, event: &Event<'_>, _: Context<'_, S>) {
        let level = *event.metadata().level();
        let target = event.metadata().target();
        let mut said = Said::default();
        event.record(&mut said);
        if let Some(a) = ACTIVE.get() {
            let lvl = match level {
                Level::ERROR => "ERROR",
                Level::WARN => "WARN",
                Level::INFO => "INFO",
                Level::DEBUG => "DEBUG",
                Level::TRACE => "TRACE",
            };
            if target.starts_with("sqlx")
                && (level <= Level::WARN || said.words.to_ascii_lowercase().contains("slow"))
            {
                a.inc_slow_sql();
            }
            if target == "mesure" && said.words.trim_matches('"') == "video" {
                a.inc_video_export();
            }
            if level <= Level::INFO || target == "mesure" || target == "recours" {
                a.write_log(lvl, target, &said.format_for_log());
            }
        }
        let Some(s) = SESSION.get() else { return };
        let measure = target == "mesure";
        // An AI wanted to work without the tools of Motion Studio.
        let beside = target == "recours";
        if !measure && !beside && level > Level::WARN {
            return;
        }
        // The libraries speak of what they carry: their words are not ours to keep.
        let ours = target.starts_with("ms_") || target.starts_with("MotionStudio");
        if measure {
            let of = |name| {
                let found = said.numbers.iter().find(|(n, _)| *n == name);
                found.map_or(0, |(_, v)| *v)
            };
            s.video(of("images"), of("drawing_ms"), of("bytes"));
        } else if beside {
            s.note("HORS DES OUTILS", &said.programme);
        } else if ours {
            // What follows a colon comes from elsewhere.
            let words = match said.words.split(": ").next().unwrap_or_default() {
                "API client error" => "demande refusée",
                "API internal error" => "demande en erreur",
                "film queue" => "file de rendu",
                "browser" => "navigateur de rendu",
                "the program stops" => "le programme s'arrête",
                other => other,
            };
            s.fault(
                level == Level::ERROR,
                format!("{words} {}", said.code).trim(),
            );
        } else {
            s.fault(level == Level::ERROR, "signalé par une bibliothèque");
        }
    }
}
