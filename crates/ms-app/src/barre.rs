//! The bar at the bottom of every page: where the person says what they want.

use crate::mouvement::{arrivee, eveil};
use crate::reliees::Reliees;
use crate::style::{dessin, ecris, etiquette, icone, l, puce, texte, touche, Teintes};
use eframe::egui::{
    self, pos2, vec2, Area, Color32, Context, Frame, Id, Key, KeyboardShortcut, Margin, Modifiers,
    Popup, PopupCloseBehavior, Rect, RectAlign, Sense, TextEdit, Ui,
};
use ms_agents::ias::Ia;
use ms_core::dis;

pub enum Geste {
    Envoie(String),
    Arrete,
    Choisit(&'static Ia),
    Modeles,
    Montage(bool),
}
pub struct Ou<'a> {
    pub place: Rect,
    pub aide: &'a str,
    /// The scene on screen, when the question can be about it alone.
    pub plan: Option<&'a str>,
    /// `None` where there is no film to edit.
    pub montage: Option<bool>,
    /// In montage, the timeline needs the height.
    pub mince: bool,
}
#[derive(Default)]
pub struct Barre {
    pub saisie: String,
    pub ce_plan: bool,
    pub hauteur: f32,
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
    let m = etiquette(ui.painter(), modele, 13.0, 440.0, t.doux, 170.0);
    let suite = if modele.is_empty() {
        0.0
    } else {
        m.size().x + 7.0
    };
    let (b, rep) = ui.allocate_exact_size(vec2(g.size().x + suite + 50.0, 32.0), Sense::click());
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
    let fin = b.left() + 25.0 + g.size().x;
    ui.painter()
        .galley(pos2(b.left() + 25.0, y - g.size().y / 2.0), g, t.encre);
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
    let cadre = Frame::new()
        .fill(t.surface)
        .corner_radius(14.0)
        .inner_margin(Margin::same(8))
        .stroke((1.0, t.filet))
        .shadow(ombre(120));
    Popup::menu(&rep)
        .align(RectAlign::TOP_START)
        .gap(8.0)
        .frame(cadre)
        .close_behavior(PopupCloseBehavior::CloseOnClick)
        .show(|ui| {
            ui.set_width(250.0);
            ui.spacing_mut().item_spacing.y = 2.0;
            let ligne = |ui: &mut Ui, quoi: &str, nom: &str, dit: &str, ici: bool| {
                let (b, rep) =
                    ui.allocate_exact_size(vec2(ui.available_width(), 36.0), Sense::click());
                let vu = eveil(
                    ui.ctx(),
                    rep.id.with("vu"),
                    rep.hovered() || rep.has_focus(),
                );
                ui.painter().rect_filled(b, 9.0, t.creux.gamma_multiply(vu));
                if !quoi.is_empty() {
                    dessin(
                        ui.painter(),
                        pos2(b.left() + 17.0, b.center().y),
                        quoi,
                        15.0,
                        t.doux,
                    );
                }
                ecris(
                    ui.painter(),
                    pos2(b.left() + 33.0, b.center().y),
                    texte(nom, 13.5, 580.0, t.encre),
                );
                let g = ui.painter().layout_job(texte(dit, 12.0, 440.0, t.doux));
                ui.painter().galley(
                    pos2(
                        b.right() - 10.0 - g.size().x,
                        b.center().y - g.size().y / 2.0,
                    ),
                    g,
                    t.doux,
                );
                touche(ui, &rep, nom, ici, t);
                rep.clicked()
            };
            for i in r.pretes() {
                let ici = ia.is_some_and(|a| a.0.nom == i.nom);
                if ligne(ui, if ici { icone::FAIT } else { "" }, i.nom, i.chez(), ici) {
                    geste = Some(Geste::Choisit(i));
                }
            }
            if ia.is_some()
                && ligne(
                    ui,
                    icone::MODELES,
                    l("Choisir son modèle", "Choose its model"),
                    "",
                    false,
                )
            {
                geste = Some(Geste::Modeles);
            }
            if ligne(
                ui,
                icone::PLUS,
                l("Relier une autre IA", "Connect another AI"),
                "",
                false,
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

impl Barre {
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
        let id = Id::unique("barre");
        let la = arrivee(ctx, id.with("venue"), 0.12);
        let large = (ou.place.width() - 40.0).min(if ou.mince { 620.0 } else { 720.0 });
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
                        let vide = self.saisie.trim().is_empty();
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
                                .hint_text(texte(ou.aide, 15.0, 430.0, t.doux))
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
                        if ou.mince {
                            ui.horizontal(|ui| {
                                geste = qui(ui, ia, occupe, r, t);
                                let reste = ui.available_width() - 46.0;
                                ui.scope(|ui| {
                                    ui.set_width(reste);
                                    ecris_ici(ui, reste);
                                });
                                fin(ui, &mut geste);
                            });
                            return;
                        }
                        ecris_ici(ui, large - 34.0);
                        ui.horizontal(|ui| {
                            geste = qui(ui, ia, occupe, r, t);
                            if let Some(p) = ou.plan {
                                let nom = if self.ce_plan {
                                    dis!("Plan « {p} »", "Scene “{p}”")
                                } else {
                                    l("Tout le film", "The whole film").into()
                                };
                                if puce(
                                    ui,
                                    if self.ce_plan {
                                        icone::REGLER
                                    } else {
                                        icone::CREATION
                                    },
                                    &nom,
                                    self.ce_plan,
                                    t,
                                )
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
                                    if let Some(m) = ou.montage {
                                        if puce(ui, icone::MONTAGE, l("Montage", "Editing"), m, t)
                                            .on_hover_text(l(
                                                "Ouvrir la frise et les réglages (M)",
                                                "Open the timeline and the settings (M)",
                                            ))
                                            .clicked()
                                        {
                                            geste = Some(Geste::Montage(!m));
                                        }
                                    }
                                },
                            );
                        });
                    });
            });
        self.hauteur = zone.response.rect.height();
        if let Some(Geste::Envoie(mots)) = &mut geste {
            *mots = std::mem::take(&mut self.saisie).trim().to_owned();
        }
        geste
    }
}

/// « Do you want to edit it yourself? », just above the bar. True or false once answered.
pub fn propose_montage(ctx: &Context, place: Rect, hauteur: f32, t: &Teintes) -> Option<bool> {
    let mut dit = None;
    let id = Id::unique("propose-montage");
    let la = arrivee(ctx, id.with("venue"), 0.5);
    let pied = pos2(
        place.center().x,
        place.bottom() - 98.0 - hauteur + (1.0 - la) * 12.0,
    );
    Area::new(id)
        .pivot(egui::Align2::CENTER_BOTTOM)
        .fixed_pos(pied)
        .constrain(false)
        .show(ctx, |ui| {
            ui.multiply_opacity(la);
            Frame::new()
                .fill(t.encre)
                .corner_radius(24.0)
                .shadow(ombre(110))
                .inner_margin(Margin {
                    left: 20,
                    right: 7,
                    top: 6,
                    bottom: 6,
                })
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        let g = ui.painter().layout_job(texte(
                            l("Veux-tu passer en montage ?", "Switch to editing?"),
                            13.5,
                            580.0,
                            t.surface,
                        ));
                        let (r, rep) =
                            ui.allocate_exact_size(vec2(g.size().x, 32.0), Sense::hover());
                        rep.widget_info(|| {
                            egui::WidgetInfo::labeled(
                                egui::Role::Label,
                                true,
                                l("Veux-tu passer en montage ?", "Switch to editing?"),
                            )
                        });
                        ui.painter().galley(
                            pos2(r.left(), r.center().y - g.size().y / 2.0),
                            g,
                            t.surface,
                        );
                        ui.add_space(6.0);
                        // On a ground turned the other way, so are the buttons.
                        let envers = Teintes {
                            creux: t.encre.lerp_to_gamma(t.surface, 0.18),
                            encre: t.surface,
                            doux: t.surface.lerp_to_gamma(t.encre, 0.25),
                            page: t.encre,
                            filet: t.encre.lerp_to_gamma(t.surface, 0.3),
                            ..*t
                        };
                        if puce(ui, icone::MONTAGE, l("Montage", "Editing"), true, &envers)
                            .clicked()
                        {
                            dit = Some(true);
                        }
                        if puce(ui, "", l("Plus tard", "Later"), false, &envers).clicked() {
                            dit = Some(false);
                        }
                    });
                });
        });
    dit
}
