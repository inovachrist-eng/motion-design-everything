//! The bar at the bottom of every page: where the person says what they want, by hand or by voice, with their files.

use crate::jointes::{self, Jointe};
use crate::marques;
use crate::menus::{self, cadre};
use crate::micro::Ecoute;
use crate::moteur::Moteur;
use crate::mouvement::{arrivee, eveil};
use crate::reliees::Reliees;
use crate::style::{
    bouton_icone, chiffres, dessin, ecris, espace, etiquette, icone, l, miroite, phrase, puce,
    texte, touche, Teintes,
};
use eframe::egui::{
    self, pos2, vec2, Area, Color32, Context, Frame, Id, Key, KeyboardShortcut, Margin, Modifiers,
    Popup, PopupCloseBehavior, Rect, RectAlign, Sense, TextEdit, Ui,
};
use ms_agents::ias::Ia;
use ms_agents::Modele;
use ms_core::dis;
use ms_films::ears;
use std::collections::VecDeque;
use std::sync::mpsc::{channel, Receiver};

pub enum Geste {
    Envoie(String),
    Arrete,
    Choisit(&'static Ia),
    Modeles,
    /// How hard it thinks. `None`: as it does by itself.
    Effort(Option<String>),
}
pub struct Ou<'a> {
    pub place: Rect,
    pub aide: &'a str,
    /// The scene on screen, when the question can be about it alone.
    pub plan: Option<&'a str>,
    /// In montage, the timeline needs the height.
    pub mince: bool,
    /// How hard the AI can think, as it said it, and what was chosen.
    pub efforts: &'a [Modele],
    pub effort: Option<&'a str>,
    pub moteur: &'a Moteur,
}
#[derive(Default)]
pub struct Barre {
    pub saisie: String,
    pub ce_plan: bool,
    pub hauteur: f32,
    pub jointes: Vec<Jointe>,
    /// The files are on their way to the project: nothing leaves before them.
    pub copie: bool,
    /// What went wrong with the microphone or a file.
    pub faute: Option<String>,
    ecoute: Option<Ecoute>,
    /// The strength of the voice, a tenth of a second each.
    niveaux: VecDeque<f32>,
    niveau_a: f64,
    /// The listening program is missing: the person is asked before anything is fetched.
    propose: bool,
    installe: Option<Receiver<Result<(), String>>>,
}

/// The words of an effort, for a person. An AI may have others: they stay as it says them.
pub fn effort(m: &Modele) -> String {
    match m.id.as_str() {
        "none" => l("Aucune", "None"),
        "minimal" => l("Minimale", "Minimal"),
        "low" => l("Légère", "Light"),
        "medium" => l("Moyenne", "Medium"),
        "high" => l("Poussée", "High"),
        "xhigh" => l("Très poussée", "Very high"),
        "max" => l("Maximale", "Maximum"),
        _ => m.nom.as_str(),
    }
    .to_owned()
}

/// How hard the AI thinks, one click away. Only for one that lets it be chosen.
fn reflexion(ui: &mut Ui, ou: &Ou, occupe: bool, serre: bool, t: &Teintes) -> Option<Geste> {
    if ou.efforts.is_empty() {
        return None;
    }
    let mut geste = None;
    let ici = ou.efforts.iter().find(|m| Some(m.id.as_str()) == ou.effort);
    let nom = ici.map_or_else(|| l("Réflexion", "Thinking").to_owned(), effort);
    let rep = ui
        .add_enabled_ui(!occupe, |ui| {
            if serre {
                bouton_icone(ui, icone::EFFORT, &nom, false, t)
            } else {
                puce(ui, icone::EFFORT, &nom, false, t)
            }
        })
        .inner
        .on_hover_text(l(
            "Plus l’IA réfléchit, mieux elle prépare, et plus c’est long et cher",
            "The harder the AI thinks, the better it prepares, and the longer and dearer it is",
        ))
        .on_disabled_hover_text(l(
            "Se change quand l’IA a fini de répondre",
            "Can be changed once the AI has answered",
        ));
    Popup::menu(&rep)
        .align(RectAlign::TOP_START)
        .gap(espace::POPUP_GAP)
        .frame(cadre(t))
        .close_behavior(PopupCloseBehavior::CloseOnClick)
        .show(|ui| {
            ui.set_width(220.0);
            ui.spacing_mut().item_spacing.y = espace::MENU_GAP;
            let coche = |oui| if oui { icone::FAIT } else { "" };
            let defaut = l("Comme elle le fait seule", "As it does by itself");
            if menus::choix(ui, coche(ou.effort.is_none()), defaut, "", true, t) {
                geste = Some(Geste::Effort(None));
            }
            for m in ou.efforts {
                let oui = Some(m.id.as_str()) == ou.effort;
                if menus::choix(ui, coche(oui), &effort(m), "", true, t) {
                    geste = Some(Geste::Effort(Some(m.id.clone())));
                }
            }
        });
    geste
}

fn rond(ui: &mut Ui, quoi: &str, nom: &str, actif: bool, t: &Teintes) -> bool {
    let (r, rep) = ui.allocate_exact_size(
        vec2(34.0, 34.0),
        if actif {
            Sense::click()
        } else {
            Sense::hover()
        },
    );
    let la = eveil(ui.ctx(), rep.id.with("la"), actif);
    let vu = eveil(ui.ctx(), rep.id.with("vu"), actif && rep.hovered());
    let tenu = eveil(
        ui.ctx(),
        rep.id.with("tenu"),
        rep.is_pointer_button_down_on(),
    );
    ui.painter().circle_filled(
        r.center(),
        16.0 + vu - 1.6 * tenu,
        t.creux.lerp_to_gamma(t.encre, la),
    );
    dessin(
        ui.painter(),
        r.center() - vec2(0.0, vu),
        quoi,
        17.0,
        t.doux.lerp_to_gamma(t.surface, la),
    );
    rep.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, actif, nom));
    touche(ui, &rep, nom, false, t);
    let clic = rep.clicked();
    rep.on_hover_text(nom);
    clic
}

fn qui(
    ui: &mut Ui,
    ia: Option<(&'static Ia, Option<&str>)>,
    occupe: bool,
    court: f32,
    r: &Reliees,
    t: &Teintes,
) -> Option<Geste> {
    let mut geste = None;
    let nom = ia.map_or(l("Choisir une IA", "Choose an AI"), |i| i.0.nom);
    let g = ui.painter().layout_job(texte(nom, 13.0, 600.0, t.encre));
    let a_connecter = ia.is_some_and(|i| r.a_connecter(i.0));
    let modele = if a_connecter {
        l("à connecter", "not signed in")
    } else {
        ia.and_then(|i| i.1).unwrap_or_default()
    };
    let m = etiquette(ui.painter(), modele, 13.0, 440.0, t.doux, court);
    let suite = if modele.is_empty() {
        0.0
    } else {
        m.size().x + 7.0
    };
    let marque = if ia.is_some() { 21.0 } else { 0.0 };
    let large = g.size().x + suite + 50.0 + marque;
    let (b, rep) = ui.allocate_exact_size(vec2(large, 32.0), Sense::click());
    if !modele.is_empty() {
        rep.clone().on_hover_text(modele);
    }
    let vu = eveil(ui.ctx(), rep.id.with("vu"), rep.hovered());
    ui.painter()
        .rect_filled(b, 16.0, t.creux.gamma_multiply(0.35 + 0.65 * vu));
    // Blue only while it works.
    ui.painter().circle_filled(
        pos2(b.left() + 15.0, b.center().y),
        3.5,
        if occupe {
            t.vif
        } else if ia.is_some() && !a_connecter {
            t.doux
        } else {
            t.mal
        },
    );
    let y = b.center().y;
    if let Some((i, _)) = ia {
        marques::pose(ui.painter(), pos2(b.left() + 33.0, y), i, 14.0, 1.0, t);
    }
    let debut = b.left() + 25.0 + marque;
    let fin = debut + g.size().x;
    ui.painter()
        .galley(pos2(debut, y - g.size().y / 2.0), g, t.encre);
    ui.painter()
        .galley(pos2(fin + 7.0, y - m.size().y / 2.0), m, t.doux);
    dessin(
        ui.painter(),
        pos2(b.right() - 13.0, b.center().y),
        icone::BAS,
        13.0,
        t.doux,
    );
    touche(
        ui,
        &rep,
        &if modele.is_empty() {
            dis!("IA : {nom}. Changer", "AI: {nom}. Change")
        } else {
            dis!(
                "IA : {nom}, {modele}. Changer",
                "AI: {nom}, {modele}. Change"
            )
        },
        false,
        t,
    );
    Popup::menu(&rep)
        .align(RectAlign::TOP_START)
        .gap(espace::POPUP_GAP)
        .frame(cadre(t))
        .close_behavior(PopupCloseBehavior::CloseOnClick)
        .show(|ui| {
            ui.set_width(250.0);
            ui.spacing_mut().item_spacing.y = espace::MENU_GAP;
            let ligne = |ui: &mut Ui, qui: Option<&Ia>, quoi: &str, nom: &str, dit: &str| {
                let ici = quoi == icone::FAIT;
                let (b, rep) = ui.allocate_exact_size(
                    vec2(ui.available_width(), espace::MENU_ROW + 2.0),
                    Sense::click(),
                );
                let vu = eveil(
                    ui.ctx(),
                    rep.id.with("vu"),
                    rep.hovered() || rep.has_focus(),
                );
                ui.painter()
                    .rect_filled(b, espace::RAYON_MD, t.survol.gamma_multiply(vu));
                let place = pos2(b.left() + 17.0, b.center().y);
                if let Some(i) = qui {
                    marques::pose(ui.painter(), place, i, 15.0, f32::from(u8::from(ici)), t);
                } else {
                    dessin(ui.painter(), place, quoi, 15.0, t.doux);
                }
                ecris(
                    ui.painter(),
                    pos2(b.left() + 33.0, b.center().y),
                    texte(nom, 13.5, 580.0, t.encre),
                );
                if ici {
                    let place = pos2(b.right() - 16.0, b.center().y);
                    dessin(ui.painter(), place, icone::FAIT, 14.0, t.encre);
                } else {
                    let g = ui.painter().layout_job(texte(dit, 12.0, 440.0, t.doux));
                    let x = b.right() - 10.0 - g.size().x;
                    ui.painter()
                        .galley(pos2(x, b.center().y - g.size().y / 2.0), g, t.doux);
                }
                touche(ui, &rep, nom, ici, t);
                rep.clicked()
            };
            for i in r.pretes() {
                let ici = ia.is_some_and(|a| a.0.nom == i.nom);
                let coche = if ici { icone::FAIT } else { "" };
                if ligne(ui, Some(i), coche, i.nom, i.chez()) {
                    geste = Some(Geste::Choisit(i));
                }
            }
            if ia.is_some()
                && ligne(
                    ui,
                    None,
                    icone::MODELES,
                    l("Choisir son modèle", "Choose its model"),
                    "",
                )
            {
                geste = Some(Geste::Modeles);
            }
            if ligne(
                ui,
                None,
                icone::PLUS,
                l("Relier une autre IA", "Connect another AI"),
                "",
            ) {
                geste = Some(Geste::Modeles);
            }
        });
    geste
}

pub fn ombre(force: u8) -> egui::Shadow {
    egui::Shadow {
        offset: [0, 12],
        blur: 36,
        spread: 0,
        color: Color32::from_black_alpha(force),
    }
}

/// Puts the cursor where the person writes to the AI.
pub fn vise(ctx: &Context) {
    let champ = Id::unique("barre").with("champ");
    ctx.memory_mut(|m| m.request_focus(champ));
}

/// A long name leaves its room to the buttons.
fn court_nom(p: &str) -> String {
    let mut c: String = p.chars().take(14).collect();
    if p.chars().count() > 14 {
        c.push('…');
    }
    c
}

/// The bars of a voice, the newest at the right.
fn onde(ui: &mut Ui, niveaux: &VecDeque<f32>, t: &Teintes) {
    let (r, _) = ui.allocate_exact_size(vec2(ONDES as f32 * 5.0, 26.0), Sense::hover());
    for (i, n) in niveaux.iter().enumerate() {
        let x = r.right() - (niveaux.len() - i) as f32 * 5.0 + 2.5;
        let h = (n * 24.0).clamp(3.0, 24.0);
        let b = Rect::from_center_size(pos2(x, r.center().y), vec2(2.5, h));
        ui.painter().rect_filled(b, 1.2, t.encre);
    }
}
const ONDES: usize = 40;

impl Barre {
    /// Of this height until it is drawn.
    pub fn haute(hauteur: f32) -> Self {
        Self {
            hauteur,
            ..Self::default()
        }
    }
    /// The microphone: starts, or ends what the person was saying.
    pub fn dicte(&mut self, m: &Moteur, ctx: &Context) {
        self.faute = None;
        if let Some(e) = &self.ecoute {
            e.finis();
        } else if self.installe.is_none() {
            if ears::ready(m.places()) {
                self.niveaux.clear();
                self.ecoute = Some(Ecoute::commence(m, ctx));
            } else {
                self.propose = !self.propose;
            }
        }
    }
    fn cherche_l_ecoute(&mut self, m: &Moteur, mieux: bool, ctx: &Context) {
        let ((envoi, recu), m2, ctx) = (channel(), m.clone(), ctx.clone());
        m.rt.spawn(async move {
            let _ = envoi.send(ears::install(m2.places(), mieux).await);
            ctx.request_repaint();
        });
        (self.propose, self.installe) = (false, Some(recu));
    }
    /// What the microphone and its program have said since the last picture.
    fn entends(&mut self, m: &Moteur, ctx: &Context) {
        if let Some(r) = self.installe.as_ref().and_then(|r| r.try_recv().ok()) {
            self.installe = None;
            match r {
                Ok(()) => self.dicte(m, ctx),
                Err(e) => self.faute = Some(e),
            }
        }
        let Some(e) = &self.ecoute else { return };
        let maintenant = ctx.input(|i| i.time);
        if !e.comprend() && maintenant - self.niveau_a > 0.1 {
            self.niveau_a = maintenant;
            self.niveaux.push_back(e.niveau());
            if self.niveaux.len() > ONDES {
                self.niveaux.pop_front();
            }
        }
        if let Some(r) = e.recois() {
            self.ecoute = None;
            match r {
                Ok(mots) => {
                    if !self.saisie.is_empty() && !self.saisie.ends_with([' ', '\n']) {
                        self.saisie.push(' ');
                    }
                    self.saisie += &mots;
                    vise(ctx);
                }
                Err(e) => self.faute = Some(e),
            }
        }
    }
    /// Above the words: the files, the voice being heard, and what went wrong.
    fn dessus(&mut self, ui: &mut Ui, m: &Moteur, t: &Teintes) {
        let ctx = ui.ctx().clone();
        let maintenant = ctx.input(|i| i.time);
        if !self.jointes.is_empty() {
            jointes::montre(ui, &mut self.jointes, self.copie, t);
        }
        if self.copie {
            let mots = l(
                "Je copie tes fichiers dans le projet",
                "Copying your files into the project",
            );
            ui.label(miroite(mots, 13.0, maintenant, t));
        }
        if self.propose {
            let [petit, mieux] = ears::WEIGHS;
            ui.label(phrase(l(
                "Pour écrire ta voix, il faut un programme d’écoute, Whisper, à télécharger une seule fois. Ta voix reste sur ce PC.",
                "To write down your voice, a listening program, Whisper, has to be downloaded once. Your voice stays on this PC.",
            ), 13.0, t.encre));
            ui.horizontal_wrapped(|ui| {
                if puce(
                    ui,
                    icone::EXPORTER,
                    &dis!("Télécharger, {petit} Mo", "Download, {petit} MB"),
                    true,
                    t,
                )
                .clicked()
                {
                    self.cherche_l_ecoute(m, false, &ctx);
                }
                if puce(
                    ui,
                    "",
                    &dis!(
                        "Plus précis et plus lent, {mieux} Mo",
                        "More exact and slower, {mieux} MB"
                    ),
                    false,
                    t,
                )
                .clicked()
                {
                    self.cherche_l_ecoute(m, true, &ctx);
                }
                if puce(ui, "", l("Pas maintenant", "Not now"), false, t).clicked() {
                    self.propose = false;
                }
            });
        }
        if self.installe.is_some() {
            let mots = l(
                "Je télécharge le programme d’écoute",
                "Downloading the listening program",
            );
            ui.label(miroite(mots, 13.0, maintenant, t));
        }
        let mut jette = false;
        if let Some(e) = &self.ecoute {
            ui.horizontal(|ui| {
                if e.comprend() {
                    ui.label(miroite(
                        l("J’écris ce que tu as dit", "Writing what you said"),
                        13.0,
                        maintenant,
                        t,
                    ));
                } else {
                    let (r, _) = ui.allocate_exact_size(vec2(16.0, 26.0), Sense::hover());
                    ui.painter().circle_filled(r.center(), 4.0, t.vif);
                    onde(ui, &self.niveaux, t);
                    let s = e.depuis.elapsed().as_secs();
                    ui.label(chiffres(format!("{}:{:02}", s / 60, s % 60), 13.0, t.doux));
                    if puce(ui, icone::FAIT, l("J’ai fini", "I am done"), true, t).clicked() {
                        e.finis();
                    }
                }
                jette = puce(ui, "", l("Annuler", "Cancel"), false, t).clicked()
                    || ctx.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Escape));
            });
        }
        if jette {
            self.ecoute = None;
        }
        let mut lu = false;
        if let Some(f) = &self.faute {
            ui.horizontal_wrapped(|ui| {
                ui.label(phrase(f.as_str(), 13.0, t.mal));
                lu = puce(ui, "", l("Compris", "Got it"), false, t).clicked();
            });
        }
        if lu {
            self.faute = None;
        }
    }

    pub fn montre(
        &mut self,
        ctx: &Context,
        ou: &Ou,
        ia: Option<(&'static Ia, Option<&str>)>,
        occupe: bool,
        r: &Reliees,
        t: &Teintes,
    ) -> Option<Geste> {
        let mut geste = None;
        self.entends(ou.moteur, ctx);
        let (mut micro, mut joint) = (false, false);
        let id = Id::unique("barre");
        let la = arrivee(ctx, id.with("venue"), 0.12);
        let large = (ou.place.width() - 40.0).min(if ou.mince { 660.0 } else { 720.0 });
        // Too narrow for words beside the drawings.
        let serre = ou.mince || large < 640.0;
        // Files held above the window: the bar says it takes them.
        let dessus = ctx.input(|i| !i.raw.hovered_files.is_empty());
        let pied = pos2(
            ou.place.center().x,
            ou.place.bottom() - 16.0 + (1.0 - la) * 24.0,
        );
        let champ = id.with("champ");
        let ecrit = ctx.memory(|m| m.has_focus(champ));
        let eclaire = eveil(ctx, id.with("eclaire"), ecrit);
        let zone = Area::new(id)
            .pivot(egui::Align2::CENTER_BOTTOM)
            .fixed_pos(pied)
            .constrain(false)
            .show(ctx, |ui| {
                ui.multiply_opacity(la);
                let bord = t.filet.lerp_to_gamma(t.doux, eclaire * 0.7);
                let bord = if dessus { t.encre } else { bord };
                let marge = if ou.mince {
                    Margin::symmetric(10, 7)
                } else {
                    Margin {
                        left: 12,
                        right: 10,
                        top: 12,
                        bottom: 9,
                    }
                };
                Frame::new()
                    .fill(t.surface)
                    .corner_radius(if ou.mince { 24.0 } else { 26.0 })
                    .stroke((1.0, bord))
                    .shadow(ombre(if ui.visuals().dark_mode { 150 } else { 50 }))
                    .inner_margin(marge)
                    .show(ui, |ui| {
                        ui.set_width(large - 22.0);
                        ui.spacing_mut().item_spacing = vec2(6.0, 6.0);
                        self.dessus(ui, ou.moteur, t);
                        let vide = self.saisie.trim().is_empty() || self.copie;
                        let ecoute = self.ecoute.is_some();
                        let aide = if dessus {
                            l(
                                "Lâche ici : tes fichiers partent avec ta demande",
                                "Drop here: your files go with your request",
                            )
                        } else {
                            ou.aide
                        };
                        // Enter sends; Shift and Enter start a new line.
                        let ligne = KeyboardShortcut::new(Modifiers::SHIFT, Key::Enter);
                        let envoie = ecrit
                            && !occupe
                            && !vide
                            && ctx.input_mut(|i| i.key_pressed(Key::Enter) && !i.modifiers.shift);
                        let saisie = &mut self.saisie;
                        let mut ecris_ici = |ui: &mut Ui, l: f32| {
                            let rangs = saisie.lines().count().clamp(1, 6);
                            let champ = TextEdit::multiline(saisie)
                                .id(champ)
                                .frame(Frame::new())
                                .background_color(Color32::TRANSPARENT)
                                .margin(Margin::symmetric(8, 5))
                                .hint_text(texte(aide, 15.0, 430.0, t.doux))
                                .font(egui::FontId::proportional(15.0))
                                .return_key(ligne)
                                .desired_rows(rangs)
                                .desired_width(l);
                            egui::ScrollArea::vertical()
                                .id_salt("saisie")
                                .min_scrolled_height(0.0)
                                .max_height(150.0)
                                .show(ui, |ui| ui.add(champ));
                        };
                        let fin = |ui: &mut Ui, geste: &mut Option<Geste>| {
                            if occupe {
                                if rond(
                                    ui,
                                    icone::ARRETER,
                                    l("Arrêter l’IA", "Stop the AI"),
                                    true,
                                    t,
                                ) {
                                    *geste = Some(Geste::Arrete);
                                }
                            } else if rond(ui, icone::ENVOYER, l("Envoyer", "Send"), !vide, t)
                                || envoie
                            {
                                *geste = Some(Geste::Envoie(String::new()));
                            }
                        };
                        let mut mains = |ui: &mut Ui| {
                            let nom = l("Dicter (Ctrl M)", "Dictate (Ctrl M)");
                            micro |= bouton_icone(ui, icone::MICRO, nom, ecoute, t).clicked();
                            let nom = l("Joindre des fichiers", "Attach files");
                            joint |= bouton_icone(ui, icone::JOINDRE, nom, false, t).clicked();
                        };
                        if ou.mince {
                            ui.horizontal(|ui| {
                                geste = qui(ui, ia, occupe, 80.0, r, t);
                                geste = geste.take().or(reflexion(ui, ou, occupe, serre, t));
                                let reste = ui.available_width() - 130.0;
                                ui.scope(|ui| {
                                    ui.set_width(reste);
                                    ecris_ici(ui, reste);
                                });
                                mains(ui);
                                fin(ui, &mut geste);
                            });
                            return;
                        }
                        ecris_ici(ui, large - 34.0);
                        // Every button of the row on the same middle, whatever its height.
                        let rang = vec2(ui.available_width(), 36.0);
                        let milieu = egui::Layout::left_to_right(egui::Align::Center);
                        ui.allocate_ui_with_layout(rang, milieu, |ui| {
                            let court = if serre { 60.0 } else { 120.0 };
                            geste = qui(ui, ia, occupe, court, r, t);
                            geste = geste.take().or(reflexion(ui, ou, occupe, serre, t));
                            if let Some(p) = ou.plan {
                                let nom = if self.ce_plan {
                                    let p = court_nom(p);
                                    dis!("Plan « {p} »", "Scene “{p}”")
                                } else {
                                    l("Tout le film", "The whole film").into()
                                };
                                let quoi = if self.ce_plan {
                                    icone::REGLER
                                } else {
                                    icone::CREATION
                                };
                                let bout = if serre { bouton_icone } else { puce };
                                if bout(ui, quoi, &nom, self.ce_plan, t)
                                .on_hover_text(l(
                                    "Dit à l’IA si ta demande vise ce plan ou tout le film",
                                    "Tells the AI whether you mean this scene or the whole film",
                                ))
                                .clicked()
                                {
                                    self.ce_plan = !self.ce_plan;
                                }
                            }
                            ui.with_layout(
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    fin(ui, &mut geste);
                                    mains(ui);
                                },
                            );
                        });
                    });
            });
        self.hauteur = zone.response.rect.height();
        if micro {
            self.dicte(ou.moteur, ctx);
        }
        if joint && !self.copie {
            jointes::ajoute(&mut self.jointes, jointes::choisis(), ctx);
        }
        if let Some(Geste::Envoie(mots)) = &mut geste {
            *mots = std::mem::take(&mut self.saisie).trim().to_owned();
        }
        geste
    }

    /// Docked composer mode inside the left AI sidebar (VS Code-style).
    pub fn montre_dans(
        &mut self,
        ui: &mut Ui,
        ou: &Ou,
        ia: Option<(&'static Ia, Option<&str>)>,
        occupe: bool,
        r: &Reliees,
        t: &Teintes,
    ) -> Option<Geste> {
        let ctx = ui.ctx().clone();
        let mut geste = None;
        self.entends(ou.moteur, &ctx);
        let (mut micro, mut joint) = (false, false);
        let id = Id::unique("barre");
        let champ = id.with("champ");
        let ecrit = ctx.memory(|m| m.has_focus(champ));
        let eclaire = eveil(&ctx, id.with("eclaire"), ecrit);
        let dessus = ctx.input(|i| !i.raw.hovered_files.is_empty());
        let bord = if dessus {
            t.vif
        } else {
            t.filet.lerp_to_gamma(t.filet_fort, eclaire)
        };
        Frame::new()
            .fill(t.creux)
            .corner_radius(espace::RAYON_MD)
            .stroke((1.0, bord))
            .inner_margin(Margin::symmetric(10, 8))
            .show(ui, |ui| {
                ui.set_width(ui.available_width());
                ui.spacing_mut().item_spacing = vec2(espace::U4, espace::U4);
                self.dessus(ui, ou.moteur, t);
                let vide = self.saisie.trim().is_empty() || self.copie;
                let ecoute = self.ecoute.is_some();
                let aide = if dessus {
                    l(
                        "Lâche ici : tes fichiers partent avec ta demande",
                        "Drop here: your files go with your request",
                    )
                } else {
                    ou.aide
                };
                let ligne = KeyboardShortcut::new(Modifiers::SHIFT, Key::Enter);
                let envoie = ecrit
                    && !occupe
                    && !vide
                    && ctx.input_mut(|i| i.key_pressed(Key::Enter) && !i.modifiers.shift);
                let rangs = self.saisie.lines().count().clamp(2, 6);
                let edit = TextEdit::multiline(&mut self.saisie)
                    .id(champ)
                    .frame(Frame::new())
                    .background_color(Color32::TRANSPARENT)
                    .margin(Margin::symmetric(2, 2))
                    .hint_text(texte(aide, 13.5, 430.0, t.discret))
                    .font(egui::FontId::proportional(13.5))
                    .return_key(ligne)
                    .desired_rows(rangs)
                    .desired_width(f32::INFINITY);
                egui::ScrollArea::vertical()
                    .id_salt("saisie-sidebar")
                    .min_scrolled_height(0.0)
                    .max_height(132.0)
                    .show(ui, |ui| ui.add(edit));
                let rang = vec2(ui.available_width(), 32.0);
                ui.allocate_ui_with_layout(
                    rang,
                    egui::Layout::left_to_right(egui::Align::Center),
                    |ui| {
                        let nom_joint = l("Joindre des fichiers", "Attach files");
                        joint |= bouton_icone(ui, icone::JOINDRE, nom_joint, false, t).clicked();
                        geste = qui(ui, ia, occupe, 64.0, r, t);
                        geste = geste.take().or(reflexion(ui, ou, occupe, true, t));
                        if let Some(p) = ou.plan {
                            let nom = if self.ce_plan {
                                let p = court_nom(p);
                                dis!("Plan « {p} »", "Scene “{p}”")
                            } else {
                                l("Tout le film", "The whole film").into()
                            };
                            let quoi = if self.ce_plan {
                                icone::REGLER
                            } else {
                                icone::CREATION
                            };
                            if bouton_icone(ui, quoi, &nom, self.ce_plan, t)
                                .on_hover_text(l(
                                    "Dit à l’IA si ta demande vise ce plan ou tout le film",
                                    "Tells the AI whether you mean this scene or the whole film",
                                ))
                                .clicked()
                            {
                                self.ce_plan = !self.ce_plan;
                            }
                        }
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if occupe {
                                if rond(
                                    ui,
                                    icone::ARRETER,
                                    l("Arrêter l’IA", "Stop the AI"),
                                    true,
                                    t,
                                ) {
                                    geste = Some(Geste::Arrete);
                                }
                            } else if rond(ui, icone::ENVOYER, l("Envoyer", "Send"), !vide, t)
                                || envoie
                            {
                                geste = Some(Geste::Envoie(String::new()));
                            }
                            let nom = l("Dicter (Ctrl M)", "Dictate (Ctrl M)");
                            micro |= bouton_icone(ui, icone::MICRO, nom, ecoute, t).clicked();
                        });
                    },
                );
            });
        self.hauteur = 0.0;
        if micro {
            self.dicte(ou.moteur, &ctx);
        }
        if joint && !self.copie {
            jointes::ajoute(&mut self.jointes, jointes::choisis(), &ctx);
        }
        if let Some(Geste::Envoie(mots)) = &mut geste {
            *mots = std::mem::take(&mut self.saisie).trim().to_owned();
        }
        geste
    }
}
