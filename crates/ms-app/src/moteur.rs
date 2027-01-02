//! The program behind the window: the queue of the videos, the atelier, and what changes while the person looks.

use crate::style::l;
use eframe::egui::{ColorImage, Context};
use ms_core::CoreError;
use ms_films::*;
use std::future::Future;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver};
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::{Duration, SystemTime};
use tokio::sync::broadcast::error::RecvError;

/// What the window calls. The same for a trial as for the installed program.
#[derive(Clone)]
pub struct Moteur {
    pub queue: RenderQueue,
    pub atelier: Atelier,
    pub rt: tokio::runtime::Handle,
}
impl Moteur {
    /// The program without its local server: how the window is tried, with its data apart.
    pub async fn seul(places: Places) -> Result<Self, CoreError> {
        std::fs::create_dir_all(&places.data).map_err(|e| CoreError::Internal(e.to_string()))?;
        let db = ms_db::Database::connect(&places.data.join("motion-studio.db")).await?;
        let queue = RenderQueue::open(db, Library::new(Arc::new(places))).await?;
        let atelier = Atelier::new(
            queue.library().places().atelier.clone(),
            queue.library().clone(),
        );
        Ok(Self {
            queue,
            atelier,
            rt: tokio::runtime::Handle::current(),
        })
    }
    pub fn places(&self) -> &Places {
        self.queue.library().places()
    }
}

/// The film on screen, as the disk has it.
#[derive(Clone)]
pub struct Ouvert {
    pub dossier: PathBuf,
    pub id: String,
    pub peut: bool,
    /// The newest video, and when it was made.
    pub video: Option<(PathBuf, SystemTime)>,
    pub retours: Vec<Remark>,
}
#[derive(Default)]
pub struct Etat {
    pub file: Option<QueueState>,
    pub reglages: Option<Preferences>,
    pub charge: Option<Load>,
    pub systeme: Option<SystemState>,
    pub reserve: Option<u64>,
    pub espace: Option<FilmWorkspace>,
    pub ouvert: Option<Ouvert>,
    /// The picture that has just been drawn, not yet shown.
    pub direct: Option<ColorImage>,
    /// A video that was just finished: the id of its film.
    pub finie: Option<String>,
    /// A project an AI wants on screen: its file and its title.
    pub a_ouvrir: Option<(PathBuf, String)>,
    pub faute: Option<String>,
    /// The last files made out of the films, newest first.
    pub exports: Vec<Export>,
}
impl Etat {
    pub fn export(&self, film: &str) -> Option<&Export> {
        self.exports.iter().find(|e| e.film_id == film)
    }
    fn sort(&mut self, x: Export) {
        match self.exports.iter_mut().find(|e| e.id == x.id) {
            Some(e) => *e = x,
            None => self.exports.insert(0, x),
        }
    }
    /// The video of a film being made, or waiting for its turn.
    pub fn rendu(&self, film: &str) -> Option<&Render> {
        self.file.as_ref()?.renders.iter().find(|r| {
            r.film_id == film && matches!(r.status, RenderStatus::Queued | RenderStatus::Running)
        })
    }
    /// The last video asked for, when it could not be made.
    pub fn rate(&self, film: &str) -> Option<&Render> {
        let siens = self.file.as_ref()?.renders.iter();
        siens
            .filter(|r| r.film_id == film)
            .max_by(|a, b| a.created_at.cmp(&b.created_at))
            .filter(|r| r.status == RenderStatus::Failed)
    }
    /// The last video of a film that was finished: its id, and the name of its file.
    pub fn faite(&self, film: &str) -> Option<&Render> {
        let siens = self.file.as_ref()?.renders.iter();
        siens
            .filter(|r| r.film_id == film && r.status == RenderStatus::Done)
            .max_by(|a, b| a.finished_at.cmp(&b.finished_at))
    }
    fn change(&mut self, r: Render) {
        let Some(f) = &mut self.file else { return };
        match f.renders.iter_mut().find(|x| x.id == r.id) {
            Some(x) => *x = r,
            None => f.renders.insert(0, r),
        }
    }
}

pub struct Suivi {
    pub moteur: Moteur,
    etat: Arc<Mutex<Etat>>,
    ctx: Context,
    veille: tokio::task::JoinHandle<()>,
}
impl Drop for Suivi {
    fn drop(&mut self) {
        self.veille.abort();
    }
}

async fn ouvert(m: &Moteur, dossier: &Path) -> Option<Ouvert> {
    let lib = m.queue.library();
    lib.refresh();
    let id = lib.known(&dossier.to_string_lossy()).await?;
    let e = lib.entry(&id).await.ok()?;
    let quand = |v: &PathBuf| Some((v.clone(), v.metadata().ok()?.modified().ok()?));
    Some(Ouvert {
        dossier: dossier.to_owned(),
        id,
        peut: e.film.can_render,
        video: e.videos.first().and_then(quand),
        retours: ms_films::remarks::read(&e.dir),
    })
}

fn lis_image(p: &Path) -> Option<ColorImage> {
    let i = image::ImageReader::open(p)
        .ok()?
        .with_guessed_format()
        .ok()?
        .decode()
        .ok()?
        .to_rgba8();
    Some(ColorImage::from_rgba_unmultiplied(
        [i.width() as usize, i.height() as usize],
        &i,
    ))
}

/// Follows all that happens, whoever asked for it: this window or an AI from outside.
async fn veille(m: Moteur, etat: Arc<Mutex<Etat>>, ctx: Context) {
    let mut nouvelles = m.queue.watch();
    let mut horloge = tokio::time::interval(Duration::from_millis(1200));
    let mut vue: Option<SystemTime> = None;
    let mut entier = true;
    // What an AI writes is seen as soon as it is written.
    let mut ecrit = tokio::time::interval(Duration::from_millis(120));
    ecrit.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
    let mut lu: Option<(PathBuf, SystemTime)> = None;
    loop {
        if std::mem::take(&mut entier) {
            let (f, r) = (m.queue.state().await.ok(), m.queue.preferences().await.ok());
            let mut e = etat.lock().unwrap();
            (e.file, e.reglages) = (f, r);
            e.exports = m.queue.exports();
            ctx.request_repaint();
        }
        let refait = tokio::select! {
            n = nouvelles.recv() => match n {
                Ok(LiveMessage::Render(r)) => {
                    let fin = r.status == RenderStatus::Done;
                    let mut e = etat.lock().unwrap();
                    let ici = e.ouvert.as_ref().filter(|o| o.id == r.film_id).map(|o| o.dossier.clone());
                    if fin {
                        e.finie = Some(r.film_id.clone());
                    }
                    e.change(r);
                    ici.filter(|_| fin)
                }
                Ok(LiveMessage::Queue(q)) => { etat.lock().unwrap().file = Some(q); None }
                Ok(LiveMessage::Metrics(c)) => { etat.lock().unwrap().charge = Some(c); None }
                Ok(LiveMessage::Preferences(p)) => { etat.lock().unwrap().reglages = Some(p); None }
                Ok(LiveMessage::Remarks(id)) => {
                    let e = etat.lock().unwrap();
                    e.ouvert.as_ref().filter(|o| o.id == id).map(|o| o.dossier.clone())
                }
                Ok(LiveMessage::Open(id)) => {
                    if let Ok(x) = m.queue.library().entry(&id).await {
                        etat.lock().unwrap().a_ouvrir = Some((x.dir.join(ms_films::source::FILM), x.film.title));
                    }
                    None
                }
                Ok(LiveMessage::Export(x)) => { etat.lock().unwrap().sort(x); None }
                Ok(LiveMessage::Activity(_)) => None,
                Err(RecvError::Lagged(_)) => { entier = true; None }
                Err(RecvError::Closed) => return,
            },
            _ = ecrit.tick() => {
                let f = etat.lock().unwrap().ouvert.as_ref().map(|o| o.dossier.join(ms_films::source::FILM));
                let vu = f.and_then(|f| { let d = f.metadata().ok()?.modified().ok()?; Some((f, d)) });
                if vu.is_some() && vu != lu {
                    lu = vu;
                    ctx.request_repaint();
                }
                continue;
            }
            _ = horloge.tick() => {
                let id = {
                    let e = etat.lock().unwrap();
                    e.ouvert.as_ref().and_then(|o| e.rendu(&o.id)).map(|r| r.id.clone())
                };
                let fichier = id.and_then(|id| m.queue.live_picture(&id).ok());
                let quand = fichier.as_ref().and_then(|f| f.metadata().ok()?.modified().ok());
                if quand.is_some() && quand != vue {
                    vue = quand;
                    let lue = tokio::task::spawn_blocking(move || lis_image(&fichier?)).await;
                    if let Ok(Some(i)) = lue {
                        etat.lock().unwrap().direct = Some(i);
                        ctx.request_repaint();
                    }
                }
                continue;
            }
        };
        if let Some(d) = refait {
            let o = ouvert(&m, &d).await;
            etat.lock().unwrap().ouvert = o;
        }
        ctx.request_repaint();
    }
}

impl Suivi {
    pub fn new(moteur: Moteur, ctx: &Context) -> Self {
        let etat: Arc<Mutex<Etat>> = Arc::default();
        let veille = moteur
            .rt
            .spawn(veille(moteur.clone(), etat.clone(), ctx.clone()));
        Self {
            moteur,
            etat,
            ctx: ctx.clone(),
            veille,
        }
    }
    /// What is known now. Not to be kept: the rest of the program waits for it.
    pub fn etat(&self) -> MutexGuard<'_, Etat> {
        self.etat.lock().unwrap()
    }
    /// Asks for something, and keeps the answer or what went wrong.
    fn fais<T: Send + 'static>(
        &self,
        quoi: impl Future<Output = Result<T, CoreError>> + Send + 'static,
        puis: impl FnOnce(&mut Etat, T) + Send + 'static,
    ) {
        let (etat, ctx) = (self.etat.clone(), self.ctx.clone());
        self.moteur.rt.spawn(async move {
            let r = quoi.await;
            {
                let mut e = etat.lock().unwrap();
                match r {
                    Ok(v) => {
                        e.faute = None;
                        puis(&mut e, v);
                    }
                    Err(x) => e.faute = Some(x.to_string()),
                }
            }
            ctx.request_repaint();
        });
    }
    /// Draws what an AI must look at: the key moments of a film, or those of its video when one is given.
    pub fn planche(
        &self,
        film: &Path,
        plans: usize,
        video: Option<PathBuf>,
    ) -> Receiver<Result<PathBuf, String>> {
        let (envoi, recu) = channel();
        let (q, film, ctx) = (self.moteur.queue.clone(), film.to_owned(), self.ctx.clone());
        self.moteur.rt.spawn(async move {
            let r = match video {
                Some(v) => q.library().sheet(&v).await,
                None => q.library().look(&film, plans).await,
            };
            let _ = envoi.send(r.map_err(|e| e.to_string()));
            ctx.request_repaint();
        });
        recu
    }
    pub fn regarde(&self, dossier: &Path) {
        let (m, d) = (self.moteur.clone(), dossier.to_owned());
        {
            let mut e = self.etat();
            (e.ouvert, e.direct) = (None, None);
        }
        self.fais(async move { Ok(ouvert(&m, &d).await) }, |e, o| e.ouvert = o);
    }
    pub fn rends(&self, film: &str, qualite: &str) {
        let (q, film) = (self.moteur.queue.clone(), film.to_owned());
        let ask = StartFilmRender {
            profile: Some(qualite.to_owned()),
            priority: None,
        };
        self.fais(async move { q.add(&film, ask).await }, Etat::change);
    }
    pub fn exporte(&self, film: &str, quoi: StartExport) {
        let (q, film) = (self.moteur.queue.clone(), film.to_owned());
        self.fais(async move { q.export(&film, quoi).await }, Etat::sort);
    }
    pub fn arrete_export(&self, id: &str) {
        let _ = self.moteur.queue.stop_export(id);
    }
    /// The small pictures of a video, once no render needs the computer.
    pub fn bobine(&self, video: &Path) -> Receiver<pictures::Reel> {
        let (envoi, recu) = channel();
        let (q, v, ctx) = (
            self.moteur.queue.clone(),
            video.to_owned(),
            self.ctx.clone(),
        );
        self.moteur.rt.spawn(async move {
            while q.is_drawing() {
                tokio::time::sleep(Duration::from_secs(1)).await;
            }
            match q.library().reel(&v).await {
                Ok(b) => drop(envoi.send(b)),
                Err(e) => tracing::warn!(error = %e, "petites images de la vidéo"),
            }
            ctx.request_repaint();
        });
        recu
    }
    pub fn arrete(&self, rendu: &str) {
        let (q, id) = (self.moteur.queue.clone(), rendu.to_owned());
        self.fais(async move { q.cancel(&id).await }, Etat::change);
    }
    pub fn change(&self, c: ChangePreferences) {
        let q = self.moteur.queue.clone();
        self.fais(async move { q.change_preferences(c).await }, |e, p| {
            e.reglages = Some(p)
        });
    }
    pub fn change_file(&self, s: QueueSettings) {
        let q = self.moteur.queue.clone();
        self.fais(async move { q.change(s).await }, |e, f| e.file = Some(f));
    }
    pub fn change_espace(&self, dossier: &Path) {
        let (q, d) = (
            self.moteur.queue.clone(),
            dossier.to_string_lossy().into_owned(),
        );
        self.fais(async move { q.set_workspace(&d).await }, |e, w| {
            e.espace = Some(w)
        });
    }
    /// What the page of the settings shows and that nothing announces.
    pub fn lis_systeme(&self) {
        let m = self.moteur.clone();
        self.fais(
            async move {
                Ok((
                    m.places().system_state().await,
                    m.queue.cache().await.bytes,
                    m.queue.library().workspace(),
                ))
            },
            |e, (s, r, w)| {
                e.systeme = Some(s);
                e.reserve = Some(r);
                e.espace = Some(w);
            },
        );
    }
    pub fn vide_reserve(&self) {
        let q = self.moteur.queue.clone();
        self.fais(async move { q.clear_cache().await }, |e, c| {
            e.reserve = Some(c.bytes)
        });
    }
    pub fn commente(&self, film: &str, r: AddRemark) {
        let (q, film) = (self.moteur.queue.clone(), film.to_owned());
        self.fais(async move { q.add_remark(&film, r).await }, |_, _| ());
    }
    pub fn regle(&self, film: &str, retour: &str) {
        let (q, film, id) = (
            self.moteur.queue.clone(),
            film.to_owned(),
            retour.to_owned(),
        );
        let ask = ChangeRemark {
            done: Some(true),
            answer: None,
        };
        self.fais(
            async move { q.change_remark(&film, &id, ask).await },
            |_, _| (),
        );
    }
}

pub fn qualite(code: &str) -> (&'static str, &'static str) {
    match code {
        "draft" => (
            l("Brouillon", "Draft"),
            l(
                "Très rapide, pour juger le rythme",
                "Very fast, to judge the rhythm",
            ),
        ),
        "production" => (
            l("Finale", "Final"),
            l("La plus belle, pour publier", "The finest one, to publish"),
        ),
        _ => (
            l("Aperçu", "Preview"),
            l("Rapide, pour juger l’image", "Fast, to judge the picture"),
        ),
    }
}
pub const QUALITES: [&str; 3] = ["draft", "preview", "production"];

/// What a render is doing, in the words of the person.
pub fn etape(r: &Render) -> String {
    let scene = if r.scene.is_empty() {
        String::new()
    } else {
        format!(" « {} »", r.scene)
    };
    match r.step.as_str() {
        "attente" => l("attend son tour", "waits for its turn").into(),
        "navigateur" => l(
            "prépare son outil de dessin (130 Mo, une fois)",
            "gets its drawing tool ready (130 MB, once)",
        )
        .into(),
        "preparation" => l("lit le projet", "reads the project").into(),
        "montage" => l("assemble l’image et le son", "joins picture and sound").into(),
        _ => format!("{}{scene}", l("dessine", "draws")),
    }
}
