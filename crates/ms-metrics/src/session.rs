//! The journal of one use of the program: a text file named by the day it was opened and the day it was closed.
//!
//! Measures only. No name, no title, no folder, no word of the person: what comes from elsewhere goes through
//! [`without_names`], and a render is a number.

use chrono::{DateTime, Local};
use std::collections::{BTreeMap, HashMap};
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Instant;
use sysinfo::{Disks, Pid, ProcessesToUpdate, System};

const OPEN: &str = "en cours";
/// Journals kept; the oldest go first.
const KEPT: usize = 200;

fn stamp(t: &DateTime<Local>) -> String {
    t.format("%Y-%m-%d %Hh%Mm%S").to_string()
}
fn file_name(open: &str, close: &str) -> String {
    format!("[{open}][{close}].txt")
}

/// `text` without what could tell who the person is or what they make: folders, addresses, words between quotes.
pub fn without_names(text: &str) -> String {
    let mut out = String::new();
    let mut quote = None;
    for c in text.chars() {
        match quote {
            Some(end) if c == end => quote = None,
            Some(_) => {}
            None => match c {
                '«' => quote = Some('»'),
                '“' => quote = Some('”'),
                '"' | '`' => quote = Some(c),
                _ => {
                    out.push(c);
                    continue;
                }
            },
        }
        if quote.is_none() {
            out.push_str("[…]");
        }
    }
    let mut kept: Vec<&str> = Vec::new();
    for word in out.split_whitespace() {
        let drive = word
            .as_bytes()
            .windows(3)
            .any(|w| w[0].is_ascii_alphabetic() && w[1] == b':' && matches!(w[2], b'\\' | b'/'));
        if drive || word.contains(['/', '\\', '@']) {
            if kept.last() != Some(&"[…]") {
                kept.push("[…]");
            }
            // A folder can hold spaces: nothing says where it ends.
            if drive || word.contains('\\') {
                break;
            }
        } else {
            kept.push(word);
        }
    }
    kept.join(" ")
}

pub fn duration(secs: f64) -> String {
    let s = secs.round() as u64;
    match s {
        0..=9 => format!("{secs:.1} s").replace('.', ","),
        10..=59 => format!("{s} s"),
        60..=3599 => format!("{} min {:02} s", s / 60, s % 60),
        _ => format!("{} h {:02} min", s / 3600, s % 3600 / 60),
    }
}
/// The codes of the queue, in words.
fn step_words(code: &str) -> &str {
    match code {
        "preparation" => "préparation",
        "navigateur" => "téléchargement du navigateur",
        other => other,
    }
}
fn decimal(v: f64) -> String {
    format!("{v:.1}").replace('.', ",")
}

/// A render as the journal follows it.
struct Drawing {
    number: usize,
    since: Instant,
    step: String,
    step_since: Instant,
}
#[derive(Default)]
struct Totals {
    samples: u64,
    ram_mb: u64,
    ram_max_mb: u64,
    cpu: f64,
    cpu_max: f64,
    pc_free_min_mb: Option<u64>,
    engine_max_mb: u64,
    warnings: u64,
    errors: u64,
    renders: usize,
    done: usize,
    failed: usize,
    cancelled: usize,
    drawing_secs: f64,
    images: u64,
    api: (u64, u64),
    /// What was called, by the name the program gave it: how many times, milliseconds, the longest, errors.
    calls: BTreeMap<(&'static str, String), Calls>,
}
const MAX_ROUTE_SAMPLES: usize = 512;

#[derive(Default, Clone)]
struct Calls {
    n: u64,
    ms: f64,
    longest: f64,
    wrong: u64,
    samples: Vec<f64>,
    next_idx: usize,
}

impl Calls {
    fn record(&mut self, ms: f64, wrong: bool) {
        self.n += 1;
        self.ms += ms;
        self.longest = self.longest.max(ms);
        self.wrong += wrong as u64;
        if self.samples.len() < MAX_ROUTE_SAMPLES {
            self.samples.push(ms);
        } else {
            self.samples[self.next_idx] = ms;
            self.next_idx = (self.next_idx + 1) % MAX_ROUTE_SAMPLES;
        }
    }

    fn percentile(&self, p: f64) -> f64 {
        if self.samples.is_empty() {
            return 0.0;
        }
        let mut sorted = self.samples.clone();
        sorted.sort_by(|a, b| a.total_cmp(b));
        let idx = ((sorted.len() - 1) as f64 * p).round() as usize;
        sorted[idx.min(sorted.len() - 1)]
    }

    pub fn p95_ms(&self) -> f64 {
        self.percentile(0.95)
    }

    pub fn p99_ms(&self) -> f64 {
        self.percentile(0.99)
    }
}
struct State {
    file: File,
    totals: Totals,
    drawings: HashMap<String, Drawing>,
    system: Option<System>,
    minutes: u64,
    closed: bool,
}
pub struct Session {
    path: PathBuf,
    opened: DateTime<Local>,
    since: Instant,
    state: Mutex<State>,
}

/// A journal that nobody closed: the computer stopped, or the program was. Its last line gives the date.
fn close_left(dir: &Path) {
    for e in fs::read_dir(dir).into_iter().flatten().flatten() {
        let name = e.file_name().to_string_lossy().into_owned();
        let Some(open) = name
            .strip_prefix('[')
            .and_then(|n| n.strip_suffix(&format!("][{OPEN}].txt")))
        else {
            continue;
        };
        let last = e
            .metadata()
            .and_then(|m| m.modified())
            .map_or_else(|_| Local::now(), DateTime::from);
        if let Ok(mut f) = File::options().append(true).open(e.path()) {
            let _ = writeln!(f, "\r\nARRÊT NON PRÉVU\r\nLe programme n'a pas pu fermer ce journal : PC éteint, ou programme arrêté de force.\r");
        }
        let _ = fs::rename(e.path(), dir.join(file_name(open, &stamp(&last))));
    }
}
fn drop_oldest(dir: &Path) {
    let mut all: Vec<PathBuf> = fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        // Only what has the name of a journal.
        .filter(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.starts_with("[2") && n.contains("][") && n.ends_with("].txt"))
        })
        .collect();
    all.sort();
    for p in all.iter().take(all.len().saturating_sub(KEPT)) {
        let _ = fs::remove_file(p);
    }
}

impl Session {
    pub fn open(dir: &Path, version: &str) -> io::Result<Arc<Self>> {
        fs::create_dir_all(dir)?;
        close_left(dir);
        drop_oldest(dir);
        let opened = Local::now();
        let path = dir.join(file_name(&stamp(&opened), OPEN));
        let mut file = File::options().create_new(true).append(true).open(&path)?;
        // Windows opens it in its own notepad: its line ends, and the mark of UTF-8.
        write!(
            file,
            "\u{feff}MOTION STUDIO, JOURNAL D'UTILISATION\r\n\r\n{:<16}{}\r\n{:<16}{version}\r\n\r\n",
            "Ouvert le",
            opened.format("%d/%m/%Y à %H:%M:%S"),
            "Version",
        )?;
        write!(file, "Ce journal ne contient que des mesures : ni nom, ni titre, ni dossier, ni texte.\r\n\r\n")?;
        let s = Arc::new(Self {
            path,
            opened,
            since: Instant::now(),
            state: Mutex::new(State {
                file,
                totals: Totals::default(),
                drawings: HashMap::new(),
                system: None,
                minutes: 0,
                closed: false,
            }),
        });
        // Asking Windows about the computer takes half a second: the start does not wait for it.
        let later = s.clone();
        std::thread::spawn(move || later.describe());
        Ok(s)
    }
    fn describe(&self) {
        let mut system = System::new();
        system.refresh_memory();
        system.refresh_cpu_all();
        let cpu = system
            .cpus()
            .first()
            .map_or("inconnu", |c| c.brand().trim());
        let place = Disks::new_with_refreshed_list()
            .iter()
            .filter(|d| self.path.starts_with(d.mount_point()))
            .max_by_key(|d| d.mount_point().as_os_str().len())
            .map_or(0.0, |d| d.available_space() as f64 / 1e9);
        let lines = [
            System::long_os_version().unwrap_or_else(|| "système inconnu".into()),
            format!(
                "{cpu}, {} cœurs, {} fils",
                system.physical_core_count().unwrap_or(0),
                system.cpus().len()
            ),
            format!(
                "{} Go de mémoire, {} Go libres sur le disque",
                decimal(system.total_memory() as f64 / 1_073_741_824.0),
                decimal(place)
            ),
        ];
        self.with(|s| {
            for l in &lines {
                Self::line(s, "machine", l);
            }
            s.system = Some(system);
        });
    }
    pub fn folder(&self) -> &Path {
        self.path.parent().unwrap_or(&self.path)
    }

    fn line(s: &mut State, what: &str, words: &str) {
        if !s.closed {
            let now = Local::now().format("%H:%M:%S%.3f");
            let _ = write!(s.file, "{now}  {what:<12}{words}\r\n");
        }
    }
    fn with<R>(&self, f: impl FnOnce(&mut State) -> R) -> R {
        // A thread that fell while writing does not silence the others.
        f(&mut self.state.lock().unwrap_or_else(|e| e.into_inner()))
    }
    pub fn note(&self, what: &str, words: &str) {
        self.with(|s| Self::line(s, what, &without_names(words)));
    }
    pub fn fault(&self, serious: bool, words: &str) {
        self.with(|s| {
            let (n, what) = if serious {
                (&mut s.totals.errors, "ERREUR")
            } else {
                (&mut s.totals.warnings, "attention")
            };
            *n += 1;
            Self::line(s, what, &without_names(words));
        });
    }

    /// One call of an address of the program (its pattern, never the value) or of a tool of the AI.
    pub fn call(&self, table: &'static str, name: &str, ms: f64, wrong: bool) {
        self.with(|s| {
            let c = s.totals.calls.entry((table, name.to_owned())).or_default();
            c.record(ms, wrong);
        });
    }

    /// Once a minute. Quiet minutes are written one time in five, but all of them count in the end.
    pub fn sample(&self, requests: u64, wrong: u64, latency_ms: f64) {
        let me = Pid::from_u32(std::process::id());
        self.with(|s| {
            let drawing = !s.drawings.is_empty();
            // The first measure needs a moment before it: the description gave it.
            let Some(system) = s.system.as_mut() else {
                return;
            };
            system.refresh_memory();
            system.refresh_cpu_usage();
            let only = [me];
            system.refresh_processes(
                if drawing {
                    ProcessesToUpdate::All
                } else {
                    ProcessesToUpdate::Some(&only)
                },
                true,
            );
            let threads = system.cpus().len().max(1) as f64;
            let mo = |b: u64| b / 1_048_576;
            let (ram, cpu) = system.process(me).map_or((0, 0.0), |p| {
                (mo(p.memory()), p.cpu_usage() as f64 / threads)
            });
            let engine = if drawing {
                mo(memory_below(system, me))
            } else {
                0
            };
            let (pc, free) = (
                system.global_cpu_usage() as f64,
                mo(system.available_memory()),
            );
            // A computer that goes off leaves the hour of the last measure.
            let _ = s.file.set_modified(std::time::SystemTime::now());
            let quiet = !drawing && s.minutes % 5 != 0 && requests == s.totals.api.0;
            s.minutes += 1;
            let t = &mut s.totals;
            t.samples += 1;
            t.ram_mb += ram;
            t.ram_max_mb = t.ram_max_mb.max(ram);
            t.cpu += cpu;
            t.cpu_max = t.cpu_max.max(cpu);
            t.pc_free_min_mb = Some(t.pc_free_min_mb.map_or(free, |m| m.min(free)));
            t.engine_max_mb = t.engine_max_mb.max(engine);
            let new = requests.saturating_sub(t.api.0);
            t.api = (requests, wrong);
            if quiet {
                return;
            }
            let mut words = format!(
                "programme {ram} Mo, {} % du processeur   PC {} % du processeur, {free} Mo libres",
                decimal(cpu),
                decimal(pc)
            );
            if drawing {
                words += &format!("   moteur de rendu {engine} Mo");
            }
            if new > 0 {
                words += &format!("   {new} demandes, {} ms en moyenne", decimal(latency_ms));
            }
            Self::line(s, "mesure", &words);
        });
    }

    /// A render moved: `step` is its code, `end` how it finished when it did.
    pub fn render(&self, id: &str, profile: &str, step: &str, end: Option<bool>) {
        let now = Instant::now();
        self.with(|s| {
            if !s.drawings.contains_key(id) {
                // Already over when the journal opened, or waiting for its turn.
                if end.is_some() || step == "attente" {
                    return;
                }
                s.totals.renders += 1;
                let number = s.totals.renders;
                s.drawings.insert(
                    id.into(),
                    Drawing {
                        number,
                        since: now,
                        step: step.into(),
                        step_since: now,
                    },
                );
                Self::line(
                    s,
                    "rendu",
                    &format!("n° {number} commence, qualité {profile}"),
                );
                return;
            }
            let Some(d) = s.drawings.get_mut(id) else {
                return;
            };
            let (number, total) = (d.number, now.duration_since(d.since).as_secs_f64());
            if d.step != step || end.is_some() {
                let took = duration(now.duration_since(d.step_since).as_secs_f64());
                let words = format!("n° {number} étape {} : {took}", step_words(&d.step));
                (d.step, d.step_since) = (step.into(), now);
                Self::line(s, "rendu", &words);
            }
            if let Some(well) = end {
                s.drawings.remove(id);
                let t = &mut s.totals;
                t.drawing_secs += total;
                let how = match (well, step) {
                    (true, _) => {
                        t.done += 1;
                        "terminé"
                    }
                    (_, "annule") => {
                        t.cancelled += 1;
                        "annulé"
                    }
                    _ => {
                        t.failed += 1;
                        "échoué"
                    }
                };
                Self::line(
                    s,
                    "rendu",
                    &format!("n° {number} {how} en {}", duration(total)),
                );
            }
        });
    }
    /// What a finished video holds.
    pub fn video(&self, images: u64, drawing_ms: u64, bytes: u64) {
        self.with(|s| {
            s.totals.images += images;
            let mut words = format!("vidéo de {} Mo", decimal(bytes as f64 / 1e6));
            if images > 0 {
                let each = decimal(drawing_ms as f64 / images as f64);
                words = format!("{images} images, {each} ms par image, {words}");
            }
            Self::line(s, "rendu", &words);
        });
    }

    /// Writes the sum of the use, then gives the file its last name.
    pub fn close(&self) {
        let (requests, wrong) = self.with(|s| s.totals.api);
        self.sample(requests, wrong, 0.0);
        let done = self.with(|s| {
            if s.closed {
                return false;
            }
            let t = std::mem::take(&mut s.totals);
            let n = t.samples.max(1);
            let cut = s.drawings.len();
            let mut l = vec![
                (
                    "Fermé le",
                    Local::now().format("%d/%m/%Y à %H:%M:%S").to_string(),
                ),
                ("Durée", duration(self.since.elapsed().as_secs_f64())),
                (
                    "Mémoire",
                    format!(
                        "{} Mo en moyenne, {} Mo au plus",
                        t.ram_mb / n,
                        t.ram_max_mb
                    ),
                ),
                (
                    "Processeur",
                    format!(
                        "{} % en moyenne, {} % au plus",
                        decimal(t.cpu / n as f64),
                        decimal(t.cpu_max)
                    ),
                ),
                (
                    "PC",
                    format!("{} Mo libres au plus bas", t.pc_free_min_mb.unwrap_or(0)),
                ),
                (
                    "Demandes",
                    format!("{}, dont {} refusées ou en erreur", t.api.0, t.api.1),
                ),
                (
                    "Rendus",
                    format!(
                        "{} : {} terminés, {} échoués, {} annulés, {cut} interrompus",
                        t.renders, t.done, t.failed, t.cancelled
                    ),
                ),
            ];
            if t.renders > 0 {
                l.push((
                    "Temps de rendu",
                    format!(
                        "{}, {} images, moteur à {} Mo au plus",
                        duration(t.drawing_secs),
                        t.images,
                        t.engine_max_mb
                    ),
                ));
            }
            l.push((
                "Signalements",
                format!("{} erreurs, {} avertissements", t.errors, t.warnings),
            ));
            let _ = write!(s.file, "\r\nRÉSUMÉ\r\n");
            for (what, value) in l {
                let _ = write!(s.file, "{what:<16}{value}\r\n");
            }
            let mut table = "";
            for ((title, name), c) in &t.calls {
                if *title != table {
                    let _ = write!(
                        s.file,
                        "\r\n{title}\r\n{:<44}{:>8}{:>12}{:>12}{:>9}{:>12}{:>12}\r\n",
                        "", "fois", "moyenne", "au plus", "erreurs", "p95", "p99"
                    );
                    table = title;
                }
                // Zero: nobody measured it.
                let ms = |v: f64| {
                    if v > 0.0 {
                        format!("{} ms", decimal(v))
                    } else {
                        "-".into()
                    }
                };
                let (mean, longest) = (ms(c.ms / c.n as f64), ms(c.longest));
                let (p95, p99) = (ms(c.p95_ms()), ms(c.p99_ms()));
                let _ = write!(
                    s.file,
                    "{name:<44}{:>8}{mean:>12}{longest:>12}{:>9}{p95:>12}{p99:>12}\r\n",
                    c.n, c.wrong
                );
            }
            let _ = s.file.flush();
            s.closed = true;
            true
        });
        if done {
            let name = file_name(&stamp(&self.opened), &stamp(&Local::now()));
            let _ = fs::rename(&self.path, self.folder().join(name));
        }
    }
}

/// Memory of all that `root` started, and of what those started.
fn memory_below(system: &System, root: Pid) -> u64 {
    let all = system.processes();
    all.values()
        .filter(|p| {
            let mut up = p.parent();
            // Windows gives numbers again: a chain that turns in circles ends here.
            for _ in 0..12 {
                match up {
                    Some(q) if q == root => return true,
                    Some(q) => up = all.get(&q).and_then(|p| p.parent()),
                    None => return false,
                }
            }
            false
        })
        .map(|p| p.memory())
        .sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dir(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("ms-session-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&d);
        d
    }
    fn names(d: &Path) -> Vec<String> {
        let mut n: Vec<String> = fs::read_dir(d)
            .unwrap()
            .map(|e| e.unwrap().file_name().into_string().unwrap())
            .collect();
        n.sort();
        n
    }

    #[test]
    fn nothing_personal_goes_through() {
        for (said, kept) in [
            (
                r"film C:\Users\Marie Curie\Vidéos\Mon film\film.json illisible",
                "film […]",
            ),
            ("ouvre /home/marie/film.json puis lit", "ouvre […] puis lit"),
            ("le plan « Marie au lac » manque", "le plan […] manque"),
            (
                "titre \"Marie\" de marie@exemple.fr refusé",
                "titre […] de […] refusé",
            ),
            (r"\\serveur\Marie Curie perdu", "[…]"),
            ("reste ouvert \"Marie", "reste ouvert"),
            (
                "SQLITE_BUSY code 5 (3 essais)",
                "SQLITE_BUSY code 5 (3 essais)",
            ),
        ] {
            assert_eq!(without_names(said), kept);
            assert!(!without_names(said).contains("Curie"));
        }
    }

    #[test]
    fn a_use_is_told_from_its_opening_to_its_close() {
        let d = dir("use");
        let s = Session::open(&d, "1.2.3").unwrap();
        assert!(names(&d)[0].ends_with("][en cours].txt"));
        s.note("départ", "base ouverte, 12 ms");
        s.render("a", "standard", "attente", None);
        s.render("a", "standard", "preparation", None);
        s.render("a", "standard", "images", None);
        s.render("a", "standard", "images", None);
        s.video(120, 6000, 2_500_000);
        s.render("a", "standard", "termine", Some(true));
        s.render("b", "standard", "preparation", None);
        s.render("b", "standard", "echec", Some(false));
        s.fault(true, r"écriture de C:\Users\Marie\x refusée");
        s.describe();
        s.sample(4, 1, 2.0);
        s.call("DEMANDES", "GET /api/films/{id}", 2.0, false);
        s.call("DEMANDES", "GET /api/films/{id}", 4.0, true);
        s.close();
        s.close();
        s.note("trop tard", "x");
        let n = names(&d);
        assert_eq!(n.len(), 1);
        assert!(n[0].starts_with("[20") && !n[0].contains(OPEN), "{n:?}");
        let text = fs::read_to_string(d.join(&n[0])).unwrap();
        for part in [
            "Version         1.2.3",
            "n° 1 commence, qualité standard",
            "n° 1 étape préparation",
            "120 images, 50,0 ms par image, vidéo de 2,5 Mo",
            "n° 1 terminé en",
            "n° 2 échoué en",
            "Rendus          2 : 1 terminés, 1 échoués, 0 annulés, 0 interrompus",
            "Demandes        4, dont 1",
            "1 erreurs, 0 avertissements",
            "GET /api/films/{id}                                2      3,0 ms      4,0 ms        1",
        ] {
            assert!(text.contains(part), "{part}\n{text}");
        }
        assert!(!text.contains("Marie") && !text.contains("trop tard"));
        fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn a_journal_left_open_is_closed_at_the_next_start_and_the_rest_is_kept() {
        let d = dir("left");
        fs::create_dir_all(&d).unwrap();
        fs::write(d.join("[2026-12-01 08h00m00][en cours].txt"), "x").unwrap();
        fs::write(d.join("mes notes.txt"), "x").unwrap();
        for i in 0..KEPT + 3 {
            fs::write(
                d.join(format!(
                    "[2020-01-01 00h00m{i:04}][2020-01-02 00h00m00].txt"
                )),
                "",
            )
            .unwrap();
        }
        let s = Session::open(&d, "1").unwrap();
        s.close();
        let n = names(&d);
        assert_eq!(n.len(), KEPT + 2);
        assert!(n.contains(&"mes notes.txt".to_owned()));
        let left = n
            .iter()
            .find(|n| n.starts_with("[2026-12-01 08h00m00]["))
            .unwrap();
        assert!(!left.contains(OPEN));
        assert!(fs::read_to_string(d.join(left))
            .unwrap()
            .contains("ARRÊT NON PRÉVU"));
        fs::remove_dir_all(d).unwrap();
    }
}
