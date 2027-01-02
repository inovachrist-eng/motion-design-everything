//! Voices: write a line, choose who says it, listen, keep the right one for the film.

use crate::moteur::Moteur;
use crate::mouvement::eveil;
use crate::son::{forme, Son};
use crate::style::{
    self, bouton, dessin, ecris, ecris_au_centre, icone, l, phrase, puce, texte, titre, touche,
    Teintes,
};
use eframe::egui::{
    self, pos2, vec2, Color32, Context, Frame, Margin, Rect, ScrollArea, Sense, TextEdit, Ui,
};
use ms_core::dis;
use ms_core::models::{SynthesizeTtsInput, TtsMode, TtsVoice};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver};

pub enum Suite {
    /// To say to the AI, for the film on screen.
    Utilise(String),
}
/// Words a voice says in a second, at its natural pace.
const ALLURE: f32 = 2.6;
/// The voice of the computer itself: no network, nothing leaves.
const ICI: &str = "local-offline";
const GARDE: usize = 40;

#[derive(Clone, Serialize, Deserialize)]
struct Prise {
    fichier: PathBuf,
    voix: String,
    mots: String,
    secondes: f32,
    onde: Vec<f32>,
}
pub struct PageVoix {
    moteur: Moteur,
    dossier: PathBuf,
    langue: &'static str,
    voix: String,
    debit: i32,
    mots: Option<String>,
    prises: Option<Vec<Prise>>,
    cours: Option<Receiver<Result<Prise, String>>>,
    son: Option<(PathBuf, Son)>,
    faute: Option<String>,
}

const LANGUES: [(&str, &str); 10] = [
    ("fr", "Français"),
    ("en", "English"),
    ("es", "Español"),
    ("de", "Deutsch"),
    ("it", "Italiano"),
    ("pt", "Português"),
    ("nl", "Nederlands"),
    ("ar", "العربية"),
    ("ja", "日本語"),
    ("zh", "中文"),
];
fn exemple(langue: &str) -> &'static str {
    match langue {
        "fr" => "Il y a une heure de la nuit où même la ville retient son souffle.",
        "en" => "There is an hour of the night when even the city holds its breath.",
        "es" => "Hay una hora de la noche en la que hasta la ciudad contiene el aliento.",
        "de" => "Es gibt eine Stunde der Nacht, in der selbst die Stadt den Atem anhält.",
        "it" => "C’è un’ora della notte in cui anche la città trattiene il respiro.",
        "pt" => "Há uma hora da noite em que até a cidade prende a respiração.",
        "nl" => "Er is een uur van de nacht waarin zelfs de stad haar adem inhoudt.",
        _ => "",
    }
}
/// « Henri — Français (Neural Humain) » is « Henri » to a person.
fn court(v: &TtsVoice) -> String {
    if v.provider == ICI {
        return l("Voix de l’ordinateur", "Voice of the computer").into();
    }
    let nom = v.name.split(['—', '(']).next().unwrap_or(&v.name);
    nom.trim().to_owned()
}
fn qui(v: &TtsVoice) -> String {
    if v.provider == ICI {
        return l(
            "Sans internet, plus mécanique",
            "Without internet, more mechanical",
        )
        .into();
    }
    let genre = match v.gender.as_str() {
        "male" => l("Homme", "Man"),
        "female" => l("Femme", "Woman"),
        _ => "",
    };
    let pays = match v.lang.as_str() {
        "fr-CA" => l("Canada", "Canada"),
        "fr-FR" => l("France", "France"),
        "en-US" => l("États-Unis", "United States"),
        "en-GB" => l("Royaume-Uni", "United Kingdom"),
        "es-ES" => l("Espagne", "Spain"),
        "de-DE" => l("Allemagne", "Germany"),
        "it-IT" => l("Italie", "Italy"),
        "pt-BR" => l("Brésil", "Brazil"),
        _ => "",
    };
    let mots: Vec<&str> = [genre, pays]
        .into_iter()
        .filter(|m| !m.is_empty())
        .collect();
    mots.join(", ")
}
fn voix(langue: &str) -> Vec<TtsVoice> {
    let mut v = ms_worker_host::tts::list_voices(Some("local"), None);
    // The computer speaks through Windows, in the language asked for when it knows it.
    v.retain(|v| {
        if v.provider == ICI {
            cfg!(windows)
        } else {
            v.lang.starts_with(langue)
        }
    });
    v
}
/// A name for the file, from what it says.
fn nomme(mots: &str) -> String {
    let n: String = ms_core::slugify(mots).chars().take(28).collect();
    let n = n.trim_matches('-');
    if n.is_empty() {
        "voix".into()
    } else {
        n.into()
    }
}

impl PageVoix {
    pub fn new(moteur: Moteur) -> Self {
        Self {
            dossier: moteur.places().data.join("audio"),
            moteur,
            langue: if style::anglais() { "en" } else { "fr" },
            voix: String::new(),
            debit: 0,
            mots: None,
            prises: None,
            cours: None,
            son: None,
            faute: None,
        }
    }
    pub fn entre(&mut self) {
        if self.prises.is_none() {
            let lu = std::fs::read(self.dossier.join("prises.json")).ok();
            let mut p: Vec<Prise> = lu
                .and_then(|b| serde_json::from_slice(&b).ok())
                .unwrap_or_default();
            p.retain(|p| p.fichier.is_file());
            self.prises = Some(p);
        }
    }
    pub fn sors(&mut self) {
        self.son = None;
    }
    pub fn pret(&self) -> bool {
        self.cours.is_none()
    }
    fn retiens(&self) {
        if let Ok(b) = serde_json::to_vec(&self.prises) {
            let _ = std::fs::write(self.dossier.join("prises.json"), b);
        }
    }
    fn ecoute(&mut self, f: &Path, ctx: &Context) {
        if self.son.take().is_none_or(|s| s.0 != f) {
            let ffmpeg = self.moteur.places().tool("ffmpeg");
            self.son = Some((f.to_owned(), Son::joue(ffmpeg, f.to_owned(), 0.0, ctx)));
        }
    }
    fn dis(&mut self, v: &TtsVoice, mots: &str, ctx: &Context) {
        let (envoi, cours) = channel();
        let demande = SynthesizeTtsInput {
            text: mots.to_owned(),
            lang: Some(if v.provider == ICI {
                self.langue.to_owned()
            } else {
                v.lang.clone()
            }),
            voice: Some(v.id.clone()),
            rate: Some(format!("{:+}%", self.debit)),
            mode: Some(TtsMode::Local),
            provider: Some(v.provider.clone()),
            api_key: None,
        };
        let (m, ctx, nom, mots) = (self.moteur.clone(), ctx.clone(), court(v), mots.to_owned());
        let donnees = m.places().data.clone();
        let ffmpeg = m.places().tool("ffmpeg");
        self.moteur.rt.spawn(async move {
            let fait = ms_worker_host::tts::synthesize_tts(&donnees, demande).await;
            let fait = tokio::task::spawn_blocking(move || {
                let fichier = PathBuf::from(fait.map_err(|e| e.to_string())?.output_path);
                let temps = std::fs::read(format!("{}.timing.json", fichier.display())).ok();
                let temps: serde_json::Value = temps
                    .and_then(|b| serde_json::from_slice(&b).ok())
                    .unwrap_or_default();
                Ok(Prise {
                    secondes: temps["durationSec"].as_f64().unwrap_or(0.0) as f32,
                    onde: forme(&ffmpeg, &fichier, 90).unwrap_or_default(),
                    fichier,
                    voix: nom,
                    mots,
                })
            })
            .await
            .unwrap_or_else(|e| Err(e.to_string()));
            let _ = envoi.send(fait);
            ctx.request_repaint();
        });
        (self.cours, self.faute) = (Some(cours), None);
    }
    fn recois(&mut self, ctx: &Context) {
        if let Some(r) = self.cours.as_ref().and_then(|c| c.try_recv().ok()) {
            self.cours = None;
            match r {
                Ok(p) => {
                    self.son = None;
                    self.ecoute(&p.fichier.clone(), ctx);
                    let prises = self.prises.get_or_insert_default();
                    prises.insert(0, p);
                    // The oldest leave the list; what a film uses was copied into it.
                    for vieux in prises.drain(GARDE.min(prises.len())..) {
                        let _ = std::fs::remove_file(vieux.fichier);
                    }
                    self.retiens();
                }
                Err(e) => {
                    let reseau = ["ENOTFOUND", "ECONN", "ETIMEDOUT", "fetch"];
                    self.faute = Some(if reseau.iter().any(|m| e.contains(m)) {
                        l("Cette voix vient d’internet, et internet ne répond pas. La voix de l’ordinateur marche sans lui.", "This voice comes from the internet, and the internet does not answer. The voice of the computer works without it.").into()
                    } else {
                        let e = e.lines().rfind(|l| !l.trim().is_empty()).unwrap_or(&e);
                        dis!(
                            "La voix n’a pas pu être faite : {e}",
                            "The voice could not be made: {e}"
                        )
                    });
                }
            }
        }
        if self.son.as_ref().is_some_and(|s| s.1.fini()) {
            self.son = None;
        }
    }

    pub fn page(&mut self, ui: &mut Ui, film: Option<&Path>, t: &Teintes) -> Option<Suite> {
        let ctx = ui.ctx().clone();
        self.recois(&ctx);
        let toutes = voix(self.langue);
        let choisie = toutes
            .iter()
            .find(|v| v.id == self.voix)
            .or(toutes.first())
            .cloned();
        let cote = if ui.available_width() < 1000.0 {
            250.0
        } else {
            310.0
        };
        egui::Panel::right("voix")
            .exact_size(cote)
            .resizable(false)
            .show_separator_line(false)
            .frame(Frame::new().fill(t.page).inner_margin(Margin {
                left: 8,
                right: 18,
                top: 14,
                bottom: 0,
            }))
            .show(ui, |ui| self.gens(ui, &toutes, choisie.as_ref(), t));
        egui::CentralPanel::default()
            .frame(Frame::new().fill(t.page).inner_margin(Margin {
                left: 44,
                right: 24,
                top: 14,
                bottom: 0,
            }))
            .show(ui, |ui| self.dit(ui, choisie.as_ref(), film, t))
            .inner
    }
    /// The languages, then who speaks each.
    fn gens(&mut self, ui: &mut Ui, toutes: &[TtsVoice], choisie: Option<&TtsVoice>, t: &Teintes) {
        ui.add_space(24.0);
        let nom = LANGUES
            .iter()
            .find(|x| x.0 == self.langue)
            .map_or("", |x| x.1);
        let rep = puce(ui, icone::BAS, nom, true, t);
        egui::Popup::menu(&rep).show(|ui| {
            ui.set_min_width(150.0);
            for (id, nom) in LANGUES {
                if puce(ui, "", nom, id == self.langue, t).clicked() {
                    self.langue = id;
                    ui.close();
                }
            }
        });
        ui.add_space(12.0);
        ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 2.0;
            for v in toutes {
                let la = choisie.is_some_and(|c| c.id == v.id);
                let (r, rep) =
                    ui.allocate_exact_size(vec2(ui.available_width(), 58.0), Sense::click());
                let vu = eveil(
                    ui.ctx(),
                    rep.id.with("vu"),
                    rep.hovered() || rep.has_focus(),
                );
                let oui = eveil(ui.ctx(), rep.id.with("la"), la);
                ui.painter()
                    .rect_filled(r, 12.0, t.creux.gamma_multiply(oui.max(vu * 0.55)));
                let c = pos2(r.left() + 30.0, r.center().y);
                ui.painter()
                    .circle_filled(c, 18.0, t.surface.lerp_to_gamma(t.encre, oui));
                let encre = t.encre.lerp_to_gamma(t.page, oui);
                let nom = court(v);
                if v.provider == ICI {
                    dessin(ui.painter(), c, icone::MODELES, 16.0, encre);
                } else {
                    ecris_au_centre(
                        ui.painter(),
                        c,
                        texte(nom.chars().take(1).collect::<String>(), 16.0, 640.0, encre),
                    );
                }
                ecris(
                    ui.painter(),
                    pos2(r.left() + 58.0, r.center().y - 9.0),
                    texte(nom.as_str(), 14.0, 620.0, t.encre),
                );
                ecris(
                    ui.painter(),
                    pos2(r.left() + 58.0, r.center().y + 10.0),
                    texte(qui(v), 12.5, 440.0, t.doux),
                );
                touche(ui, &rep, &nom, la, t);
                if rep.clicked() {
                    self.voix = v.id.clone();
                }
            }
        });
    }
    fn dit(
        &mut self,
        ui: &mut Ui,
        choisie: Option<&TtsVoice>,
        film: Option<&Path>,
        t: &Teintes,
    ) -> Option<Suite> {
        let mut suite = None;
        let ctx = ui.ctx().clone();
        ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            ui.set_max_width(ui.available_width().min(820.0));
            ui.spacing_mut().item_spacing.y = 0.0;
            let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 86.0), Sense::hover());
            ecris(ui.painter(), pos2(r.left(), r.top() + 40.0), titre(l("Voix", "Voices"), 32.0, t.encre));
            let mut mots = self.mots.clone().unwrap_or_else(|| exemple(self.langue).to_owned());
            let id = egui::Id::unique("voix-mots");
            let mut o = crate::barre::ombre(34);
            o.offset = [0, 8];
            Frame::new().fill(t.surface).corner_radius(18.0).shadow(o).inner_margin(Margin::same(22)).show(ui, |ui| {
                let champ = TextEdit::multiline(&mut mots)
                    .id(id)
                    .frame(Frame::new())
                    .background_color(Color32::TRANSPARENT)
                    .font(egui::FontId::proportional(22.0))
                    .hint_text(texte(l("Écris ce que la voix doit dire", "Write what the voice must say"), 22.0, 440.0, t.doux))
                    .desired_rows(3)
                    .desired_width(f32::INFINITY);
                if ui.add(champ).changed() {
                    self.mots = Some(mots.clone());
                }
            });
            ui.add_space(16.0);
            let compte = mots.split_whitespace().count();
            let occupe = self.cours.is_some();
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 6.0;
                if let Some(v) = choisie {
                    let nom = court(v);
                    let nom = if occupe {
                        l("La voix se fait", "The voice is being made").to_owned()
                    } else if v.provider == ICI {
                        l("Faire parler l’ordinateur", "Make the computer speak").to_owned()
                    } else {
                        dis!("Faire parler {nom}", "Make {nom} speak")
                    };
                    let vite = ui.input_mut(|i| i.consume_key(egui::Modifiers::COMMAND, egui::Key::Enter));
                    ui.add_enabled_ui(!occupe && compte > 0, |ui| {
                        if bouton(ui, &nom, true, t).on_hover_text("Ctrl + Entrée").clicked() || (vite && ui.is_enabled()) {
                            self.dis(v, mots.trim(), &ctx);
                        }
                    });
                }
                ui.add_space(8.0);
                for (d, nom) in [(-12, l("Lent", "Slow")), (0, l("Naturel", "Natural")), (12, l("Rapide", "Fast"))] {
                    if puce(ui, "", nom, self.debit == d, t).clicked() {
                        self.debit = d;
                    }
                }
                if compte > 0 {
                    let s = (compte as f32 / (ALLURE * (1.0 + self.debit as f32 / 100.0))).round().max(1.0);
                    ui.add_space(8.0);
                    ui.label(texte(dis!("environ {s} s", "about {s} s"), 13.0, 460.0, t.doux));
                }
            });
            if let Some(f) = &self.faute {
                ui.add_space(14.0);
                crate::ecran::alerte(ui, f, t);
            }
            ui.add_space(34.0);
            ui.label(titre(l("Ce que tu as fait dire", "What you had said"), 17.0, t.encre));
            ui.add_space(12.0);
            let prises = self.prises.clone().unwrap_or_default();
            if prises.is_empty() && !occupe {
                ui.label(phrase(l("Rien encore. Chaque essai reste ici, pour comparer deux voix sur la même phrase.", "Nothing yet. Each try stays here, to compare two voices on the same line."), 14.0, t.doux));
            }
            for p in &prises {
                if let Some(s) = self.prise(ui, p, film, t) {
                    suite = Some(s);
                }
            }
            ui.add_space(30.0);
        });
        suite
    }
    fn prise(&mut self, ui: &mut Ui, p: &Prise, film: Option<&Path>, t: &Teintes) -> Option<Suite> {
        let mut suite = None;
        ui.push_id(&p.fichier, |ui| {
            let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 92.0), Sense::hover());
            if !ui.is_rect_visible(r) {
                return;
            }
            let joue = self
                .son
                .as_ref()
                .filter(|s| s.0 == p.fichier)
                .map(|s| s.1.entendu() as f32);
            let c = pos2(r.left() + 24.0, r.top() + 34.0);
            let rond = Rect::from_center_size(c, vec2(48.0, 48.0));
            let rep = ui.interact(rond, ui.scope_id().with("ecoute"), Sense::click());
            let vu = eveil(
                ui.ctx(),
                rep.id.with("vu"),
                rep.hovered() || rep.has_focus(),
            );
            ui.painter().circle_filled(c, 23.0 + vu, t.encre);
            dessin(
                ui.painter(),
                c,
                if joue.is_some() {
                    icone::PAUSE
                } else {
                    icone::LIRE
                },
                19.0,
                t.page,
            );
            touche(
                ui,
                &rep,
                &format!("{} {}", l("Écouter", "Listen to"), p.voix),
                joue.is_some(),
                t,
            );
            if rep.clicked() {
                let ctx = ui.ctx().clone();
                self.ecoute(&p.fichier, &ctx);
            }
            let boutons = Rect::from_min_max(
                pos2(r.right() - 82.0, r.top() + 16.0),
                pos2(r.right(), r.top() + 52.0),
            );
            let o = Rect::from_min_max(
                pos2(r.left() + 64.0, r.top() + 10.0),
                pos2(boutons.left() - 16.0, r.top() + 58.0),
            );
            let n = ((o.width() / 6.0) as usize).clamp(1, p.onde.len().max(1));
            let pas = o.width() / n as f32;
            let part = joue.map_or(0.0, |s| s / p.secondes.max(0.1));
            for i in 0..n {
                let v = p.onde.get(i * p.onde.len() / n).copied().unwrap_or(0.0);
                let x = o.left() + (i as f32 + 0.5) * pas;
                let b = Rect::from_center_size(
                    pos2(x, o.center().y),
                    vec2(3.0, (v * o.height()).max(3.0)),
                );
                let dite = joue.is_some() && i as f32 / (n as f32) < part;
                ui.painter().rect_filled(
                    b,
                    1.5,
                    if dite {
                        t.vif
                    } else {
                        t.encre.gamma_multiply(0.5)
                    },
                );
            }
            if joue.is_some() {
                ui.ctx().request_repaint();
            }
            let mut autre = texte(p.mots.as_str(), 13.0, 440.0, t.doux);
            let mut nom = texte(p.voix.as_str(), 13.0, 640.0, t.encre);
            nom.append(&autre.text, 10.0, autre.sections.remove(0).format);
            nom.wrap = egui::text::TextWrapping::truncate_at_width(r.right() - o.left());
            ecris(ui.painter(), pos2(o.left(), r.top() + 73.0), nom);
            ui.scope_builder(egui::UiBuilder::new().max_rect(boutons), |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 4.0;
                    ui.add_enabled_ui(film.is_some(), |ui| {
                        let b = style::bouton_icone(
                            ui,
                            icone::APPORTER,
                            l("Mettre dans le film ouvert", "Put in the open film"),
                            false,
                            t,
                        )
                        .on_disabled_hover_text(l("Ouvre d’abord un film.", "Open a film first."));
                        if let (true, Some(d)) = (b.clicked(), film) {
                            suite = self.apporte(p, d);
                        }
                    });
                    if style::bouton_icone(
                        ui,
                        icone::EXPORTER,
                        l("Enregistrer sous", "Save as"),
                        false,
                        t,
                    )
                    .clicked()
                    {
                        let nom = format!("{}.mp3", nomme(&p.mots));
                        if let Some(f) = rfd::FileDialog::new().set_file_name(nom).save_file() {
                            if let Err(e) = std::fs::copy(&p.fichier, f) {
                                self.faute = Some(e.to_string());
                            }
                        }
                    }
                });
            });
        });
        suite
    }
    /// Copied into the folder of the film: it stays with it, whatever happens to this list.
    fn apporte(&mut self, p: &Prise, film: &Path) -> Option<Suite> {
        let d = film.join("voix");
        let nom = nomme(&p.mots);
        let libre = (1..)
            .map(|i| {
                if i == 1 {
                    format!("{nom}.mp3")
                } else {
                    format!("{nom}-{i}.mp3")
                }
            })
            .find(|n| !d.join(n).exists())?;
        match std::fs::create_dir_all(&d).and_then(|_| std::fs::copy(&p.fichier, d.join(&libre))) {
            Ok(_) => Some(Suite::Utilise(dis!(
                "Utilise la voix voix/{libre}, qui dit « {} » : ",
                "Use the voice voix/{libre}, which says “{}”: ",
                p.mots
            ))),
            Err(e) => {
                self.faute = Some(e.to_string());
                None
            }
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_file_is_named_after_what_it_says() {
        assert_eq!(
            super::nomme("Été : même la ville, là-bas !"),
            "ete-meme-la-ville-la-bas"
        );
        assert_eq!(super::nomme("日本語"), "voix");
    }
    #[test]
    fn each_language_has_a_voice() {
        for (l, _) in super::LANGUES {
            assert!(super::voix(l).iter().any(|v| v.lang.starts_with(l)), "{l}");
        }
    }
}
