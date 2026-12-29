//! Feeds the journal of the use: what the program measures, what it reports, what the renders become.

use ms_films::types::{LiveMessage, RenderStatus};
use ms_metrics::{MetricsCollector, Session};
use std::path::Path;
use std::sync::{Arc, OnceLock};
use std::time::Duration;
use tokio::sync::broadcast::{error::RecvError, Receiver};
use tracing::field::{Field, Visit};
use tracing::{Event, Level, Subscriber};
use tracing_subscriber::layer::Context;

static SESSION: OnceLock<Arc<Session>> = OnceLock::new();

/// Only once the port is taken: a second copy has no use of its own to tell.
pub fn open(data: &Path, version: &str) {
    match Session::open(&data.join("journaux"), version) {
        Ok(s) => {
            let _ = SESSION.set(s);
        }
        Err(e) => tracing::warn!(error = %e, "The journal of this use could not be opened"),
    }
}
pub fn note(what: &str, words: &str) {
    if let Some(s) = SESSION.get() {
        s.note(what, words);
    }
}
pub fn close() {
    if let Some(s) = SESSION.get() {
        s.close();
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

#[derive(Default)]
struct Said {
    words: String,
    code: String,
    programme: String,
    numbers: Vec<(&'static str, u64)>,
}
impl Visit for Said {
    fn record_debug(&mut self, field: &Field, value: &dyn std::fmt::Debug) {
        match field.name() {
            "message" => self.words = format!("{value:?}"),
            "programme" => self.programme = format!("{value:?}").trim_matches('"').to_owned(),
            "code" => self.code = format!("{value:?}").trim_matches('"').to_owned(),
            _ => {}
        }
    }
    fn record_u64(&mut self, field: &Field, value: u64) {
        self.numbers.push((field.name(), value));
    }
}
impl<S: Subscriber> tracing_subscriber::Layer<S> for Faults {
    fn on_event(&self, event: &Event<'_>, _: Context<'_, S>) {
        let Some(s) = SESSION.get() else { return };
        let level = *event.metadata().level();
        let measure = event.metadata().target() == "mesure";
        // An AI wanted to work without the tools of Motion Studio.
        let beside = event.metadata().target() == "recours";
        if !measure && !beside && level > Level::WARN {
            return;
        }
        // The libraries speak of what they carry: their words are not ours to keep.
        let ours = event.metadata().target().starts_with("ms_")
            || event.metadata().target().starts_with("MotionStudio");
        let mut said = Said::default();
        event.record(&mut said);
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
