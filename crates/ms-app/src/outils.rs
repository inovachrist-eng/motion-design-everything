//! The page of what the AI can use: skills, MCP servers, plugins, and what Motion Studio does by itself.

use crate::mouvement::eveil;
use crate::style::{
    bouton, ecris, etiquette, interrupteur, l, phrase, puce, texte, titre, Teintes,
};
use eframe::egui::{self, pos2, vec2, Color32, Frame, Margin, ScrollArea, Sense, TextEdit, Ui};
use ms_agents::capacites::{Capacites, De};
use ms_agents::{Greffe, Serveur};
use ms_core::dis;
use std::path::PathBuf;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;

#[derive(Clone, Copy, Default, PartialEq)]
enum Onglet {
    #[default]
    Skills,
    Serveurs,
    Plugins,
    Auto,
}
type Vus = Result<Vec<String>, String>;
pub struct PageOutils {
    ici: Onglet,
    /// The text being pasted to add a server.
    neuf: Option<String>,
    faute: Option<String>,
    /// The one the person is about to take away.
    retire: Option<String>,
    /// What each server answered when it was tried. `None`: it is starting.
    essais: Vec<(String, Option<Vus>)>,
    envoi: Sender<(String, Vus)>,
    recu: Receiver<(String, Vus)>,
}
impl Default for PageOutils {
    fn default() -> Self {
        let (envoi, recu) = channel();
        Self {
            ici: Onglet::default(),
            neuf: None,
            faute: None,
            retire: None,
            essais: Vec::new(),
            envoi,
            recu,
        }
    }
}

/// One thing that can be switched on.
struct Chose<'a> {
    quoi: &'static str,
    id: &'a str,
    nom: &'a str,
    dit: &'a str,
    /// Where it comes from, or what it holds.
    dou: String,
    active: bool,
    a_retirer: bool,
}

/// One line, cut at its end rather than squeezed: it is read as a sentence.
fn coupee(p: &egui::Painter, s: &str, teinte: Color32, large: f32) -> Arc<egui::Galley> {
    let mut j = texte(s, 13.0, 430.0, teinte);
    j.wrap = egui::text::TextWrapping::truncate_at_width(large.max(60.0));
    p.layout_job(j)
}
fn dou(de: &De) -> String {
    match de {
        De::MotionStudio => l("fourni avec Motion Studio", "comes with Motion Studio").into(),
        De::Toi => l("ajouté par toi", "added by you").into(),
        De::Plugin(p) => dis!("du plugin {p}", "from the plugin {p}"),
    }
}

impl PageOutils {
    pub fn nomme(&mut self, onglet: &str) {
        self.ici = match onglet {
            "mcp" => Onglet::Serveurs,
            "plugins" => Onglet::Plugins,
            "auto" => Onglet::Auto,
            _ => Onglet::Skills,
        };
    }
    fn essaie(&mut self, g: Greffe, ctx: &egui::Context) {
        self.essais.retain(|e| e.0 != g.nom);
        self.essais.push((g.nom.clone(), None));
        let (envoi, ctx) = (self.envoi.clone(), ctx.clone());
        std::thread::spawn(move || {
            let r = Serveur::ouvre(&g, &std::env::temp_dir());
            let r = r.map(|s| s.outils.iter().map(|o| o.nom.clone()).collect());
            let _ = envoi.send((g.nom, r));
            ctx.request_repaint();
        });
    }

    /// Its name, what it is for, and its switch. Gives the switch when it moves.
    fn ligne(
        &mut self,
        ui: &mut Ui,
        c: &Chose,
        t: &Teintes,
        milieu: impl FnOnce(&mut Self, &mut Ui),
    ) -> (Option<bool>, bool) {
        let (mut change, mut part) = (None, false);
        let cle = format!("{}:{}", c.quoi, c.id);
        let haut = if c.dit.is_empty() { 46.0 } else { 64.0 };
        let (b, rep) = ui.allocate_exact_size(vec2(ui.available_width(), haut), Sense::hover());
        let vu = eveil(ui.ctx(), rep.id.with("vu"), ui.rect_contains_pointer(b));
        ui.painter().rect_filled(
            b.expand2(vec2(14.0, 0.0)),
            12.0,
            t.surface.gamma_multiply(vu),
        );
        let y = if c.dit.is_empty() {
            b.center().y
        } else {
            b.top() + 21.0
        };
        let fort = eveil(ui.ctx(), rep.id.with("fort"), c.active);
        let m = ecris(
            ui.painter(),
            pos2(b.left(), y),
            texte(c.nom, 14.5, 620.0, t.doux.lerp_to_gamma(t.encre, fort)),
        );
        let large = b.width() - 250.0;
        let g = etiquette(
            ui.painter(),
            &c.dou,
            12.5,
            440.0,
            t.doux,
            (large - m.width() - 12.0).max(40.0),
        );
        ui.painter()
            .galley(pos2(m.right() + 10.0, y - g.size().y / 2.0), g, t.doux);
        if !c.dit.is_empty() {
            let g = coupee(ui.painter(), c.dit, t.doux, large);
            let place = pos2(b.left(), b.top() + 43.0 - g.size().y / 2.0);
            let zone = egui::Rect::from_min_size(place, g.size());
            ui.painter().galley(place, g, t.doux);
            // The end of a long one is under the pointer.
            ui.interact(zone, rep.id.with("dit"), Sense::hover())
                .on_hover_text(c.dit);
        }
        rep.widget_info(|| {
            let mots = format!("{}, {}. {}", c.nom, c.dou, c.dit);
            egui::WidgetInfo::labeled(egui::Role::Label, true, mots)
        });
        ui.scope_builder(
            egui::UiBuilder::new()
                .max_rect(b)
                .layout(egui::Layout::right_to_left(egui::Align::Center)),
            |ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                if interrupteur(ui, c.nom, c.active, t).clicked() {
                    change = Some(!c.active);
                }
                ui.add_space(8.0);
                if self.retire.as_ref() == Some(&cle) {
                    if puce(ui, "", l("Garder", "Keep"), false, t).clicked() {
                        self.retire = None;
                    }
                    if puce(ui, "", l("Oui, retirer", "Yes, remove"), true, t).clicked() {
                        (self.retire, part) = (None, true);
                    }
                    return;
                }
                if c.a_retirer && puce(ui, "", l("Retirer", "Remove"), false, t).clicked() {
                    self.retire = Some(cle.clone());
                }
                milieu(self, ui);
            },
        );
        (change, part)
    }

    /// Gives `true` when what the AI can use has changed.
    pub fn page(
        &mut self,
        ui: &mut Ui,
        c: &mut Capacites,
        maison: Option<&Greffe>,
        t: &Teintes,
    ) -> bool {
        while let Ok((nom, r)) = self.recu.try_recv() {
            if let Some(e) = self.essais.iter_mut().find(|e| e.0 == nom) {
                e.1 = Some(r);
            }
        }
        let mut neuf = false;
        ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            ui.set_max_width(ui.available_width().min(900.0));
            ui.spacing_mut().item_spacing.y = 0.0;
            let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 80.0), Sense::hover());
            ecris(
                ui.painter(),
                pos2(r.left(), r.top() + 40.0),
                titre(l("Outils de l’IA", "Tools of the AI"), 32.0, t.encre),
            );
            let onglets = [
                (Onglet::Skills, "Skills", c.skills.iter().filter(|s| s.active).count()),
                (
                    Onglet::Serveurs,
                    l("Serveurs MCP", "MCP servers"),
                    c.serveurs.iter().filter(|s| s.active).count() + usize::from(maison.is_some()),
                ),
                (Onglet::Plugins, "Plugins", c.plugins.iter().filter(|p| p.active).count()),
                (
                    Onglet::Auto,
                    l("Automatismes", "Automatic steps"),
                    [c.auto.controle, c.auto.repare, c.auto.relit].iter().filter(|a| **a).count(),
                ),
            ];
            ui.horizontal_wrapped(|ui| {
                ui.spacing_mut().item_spacing = vec2(4.0, 4.0);
                for (o, nom, n) in onglets {
                    let nom = if n > 0 { format!("{nom}  {n}") } else { nom.to_owned() };
                    if puce(ui, "", &nom, self.ici == o, t).clicked() {
                        (self.ici, self.faute, self.retire, self.neuf) = (o, None, None, None);
                    }
                }
            });
            ui.add_space(18.0);
            let dit = match self.ici {
                Onglet::Skills => l(
                    "Des méthodes que l’IA lit quand ta demande en a besoin, et seulement à ce moment-là.",
                    "Methods the AI reads when what you ask needs them, and only then.",
                ),
                Onglet::Serveurs => l(
                    "Des programmes qui donnent d’autres outils à l’IA. Allumé, un serveur peut servir sans te redemander : ajoute seulement ceux que tu connais.",
                    "Programs that give the AI more tools. Once on, a server can be used without asking you again: add only those you know.",
                ),
                Onglet::Plugins => l(
                    "Un dossier qui apporte ensemble des skills et des serveurs. Ses serveurs restent éteints jusqu’à ce que tu les allumes.",
                    "A folder that brings skills and servers together. Its servers stay off until you switch them on.",
                ),
                Onglet::Auto => l(
                    "Ce que Motion Studio fait tout seul après l’IA. Tu vois chaque étape dans la discussion, et tu peux l’arrêter.",
                    "What Motion Studio does by itself after the AI. You see each step in the conversation, and can stop it.",
                ),
            };
            ui.vertical(|ui| {
                ui.set_max_width(ui.available_width().min(640.0));
                ui.label(phrase(dit, 14.0, t.doux));
            });
            ui.add_space(16.0);
            if let Some(f) = self.faute.clone() {
                crate::ecran::alerte(ui, &f, t);
                ui.add_space(12.0);
            }
            neuf = match self.ici {
                Onglet::Skills => self.skills(ui, c, t),
                Onglet::Serveurs => self.serveurs(ui, c, maison, t),
                Onglet::Plugins => self.plugins(ui, c, t),
                Onglet::Auto => {
                    self.auto(ui, c, t);
                    false
                }
            };
            ui.add_space(40.0);
        });
        neuf
    }

    /// Does what the line asked. `true` when it was done.
    fn fais(
        &mut self,
        c: &mut Capacites,
        quoi: &str,
        id: &str,
        geste: (Option<bool>, bool),
    ) -> bool {
        let r = match geste {
            (_, true) => c.retire(quoi, id),
            (Some(oui), _) => c.allume(quoi, id, oui),
            _ => return false,
        };
        self.faute = r.err();
        self.faute.is_none()
    }

    fn ajoute_dossier(&mut self, ui: &mut Ui, c: &mut Capacites, nom: &str, t: &Teintes) -> bool {
        ui.add_space(12.0);
        if !bouton(ui, nom, true, t).clicked() {
            return false;
        }
        let Some(d): Option<PathBuf> = rfd::FileDialog::new().pick_folder() else {
            return false;
        };
        let plugin = d.join(".claude-plugin/plugin.json").is_file();
        self.faute = c.ajoute_dossier(&d).err();
        if self.faute.is_none() {
            self.ici = if plugin {
                Onglet::Plugins
            } else {
                Onglet::Skills
            };
        }
        self.faute.is_none()
    }

    fn skills(&mut self, ui: &mut Ui, c: &mut Capacites, t: &Teintes) -> bool {
        let mut neuf = false;
        for s in c.skills.clone() {
            let chose = Chose {
                quoi: "skill",
                id: &s.id,
                nom: &s.nom,
                dit: if s.de == De::MotionStudio {
                    l(
                        "La méthode de Motion Studio pour faire une vidéo : récit, image, voix, rythme.",
                        "The method of Motion Studio to make a video: story, picture, voice, rhythm.",
                    )
                } else {
                    &s.dit
                },
                dou: dou(&s.de),
                active: s.active,
                a_retirer: s.de == De::Toi,
            };
            if s.de == De::MotionStudio {
                self.fixe(ui, &chose, t, |_, _| {});
                continue;
            }
            let g = self.ligne(ui, &chose, t, |_, _| {});
            neuf |= self.fais(c, "skill", &s.id, g);
        }
        neuf | self.ajoute_dossier(ui, c, l("Ajouter un skill", "Add a skill"), t)
    }

    /// Part of Motion Studio: nothing to switch.
    fn fixe(
        &mut self,
        ui: &mut Ui,
        c: &Chose,
        t: &Teintes,
        milieu: impl FnOnce(&mut Self, &mut Ui),
    ) {
        let (b, rep) = ui.allocate_exact_size(vec2(ui.available_width(), 64.0), Sense::hover());
        let m = ecris(
            ui.painter(),
            pos2(b.left(), b.top() + 21.0),
            texte(c.nom, 14.5, 620.0, t.encre),
        );
        ecris(
            ui.painter(),
            pos2(m.right() + 10.0, b.top() + 21.0),
            texte(c.dou.as_str(), 12.5, 440.0, t.doux),
        );
        let g = coupee(ui.painter(), c.dit, t.doux, b.width() - 190.0);
        ui.painter()
            .galley(pos2(b.left(), b.top() + 43.0 - g.size().y / 2.0), g, t.doux);
        let toujours = l("Toujours là", "Always on");
        ui.scope_builder(
            egui::UiBuilder::new()
                .max_rect(b)
                .layout(egui::Layout::right_to_left(egui::Align::Center)),
            |ui| {
                ui.label(texte(toujours, 13.0, 560.0, t.doux));
                ui.add_space(4.0);
                milieu(self, ui);
            },
        );
        rep.widget_info(|| {
            let mots = format!("{}, {}. {} {toujours}", c.nom, c.dou, c.dit);
            egui::WidgetInfo::labeled(egui::Role::Label, true, mots)
        });
    }

    fn bouton_essai(&mut self, ui: &mut Ui, g: Greffe, t: &Teintes) {
        if self.essais.iter().any(|e| e.0 == g.nom && e.1.is_none()) {
            ui.label(texte(l("Il démarre", "Starting"), 13.0, 480.0, t.doux));
        } else if puce(ui, "", l("Essayer", "Try"), false, t)
            .on_hover_text(l(
                "Le démarre et lit la liste de ses outils",
                "Starts it and reads the list of its tools",
            ))
            .clicked()
        {
            self.essaie(g, &ui.ctx().clone());
        }
    }
    fn reponse(&self, ui: &mut Ui, nom: &str, t: &Teintes) {
        let Some((_, Some(r))) = self.essais.iter().find(|e| e.0 == nom) else {
            return;
        };
        let (mots, encre) = match r {
            Ok(o) => {
                let mut noms = o.iter().take(8).cloned().collect::<Vec<_>>().join(", ");
                if o.len() > 8 {
                    noms += &dis!(" et {} autres", " and {} more", o.len() - 8);
                }
                let n = o.len();
                let mots = dis!(
                    "Il répond. {n} outils : {noms}.",
                    "It answers. {n} tools: {noms}."
                );
                (mots, t.encre)
            }
            Err(e) => (e.clone(), t.mal),
        };
        ui.vertical(|ui| ui.label(phrase(mots.as_str(), 13.0, encre)));
        ui.add_space(10.0);
    }

    fn serveurs(
        &mut self,
        ui: &mut Ui,
        c: &mut Capacites,
        maison: Option<&Greffe>,
        t: &Teintes,
    ) -> bool {
        let mut neuf = false;
        if let Some(g) = maison {
            let chose = Chose {
                quoi: "mcp",
                id: "",
                nom: "Motion Studio",
                dit: l(
                    "Écrit le film, dessine ses images, lance le rendu, cherche dans l’atelier, écoute le son.",
                    "Writes the film, draws its pictures, starts the render, searches the atelier, listens to the sound.",
                ),
                dou: dou(&De::MotionStudio),
                active: true,
                a_retirer: false,
            };
            self.fixe(ui, &chose, t, |p, ui| p.bouton_essai(ui, g.clone(), t));
            self.reponse(ui, &g.nom, t);
            ui.add_space(8.0);
        }
        for s in c.serveurs.clone() {
            let commande = s.ligne();
            let chose = Chose {
                quoi: "mcp",
                id: &s.nom,
                nom: &s.nom,
                dit: &commande,
                dou: dou(&s.de),
                active: s.active,
                a_retirer: s.de == De::Toi,
            };
            let g = self.ligne(ui, &chose, t, |p, ui| p.bouton_essai(ui, s.greffe(), t));
            self.reponse(ui, &s.nom, t);
            neuf |= self.fais(c, "mcp", &s.nom, g);
        }
        ui.add_space(12.0);
        let Some(mots) = &mut self.neuf else {
            if bouton(ui, l("Ajouter un serveur", "Add a server"), true, t).clicked() {
                self.neuf = Some(String::new());
            }
            return neuf;
        };
        ui.label(texte(
            l(
                "Colle son texte mcp.json, ou sa commande",
                "Paste its mcp.json text, or its command",
            ),
            13.5,
            600.0,
            t.encre,
        ));
        ui.add_space(6.0);
        let id = egui::Id::unique("serveur-neuf");
        Frame::new()
            .fill(t.surface)
            .stroke((1.0, t.filet))
            .corner_radius(10.0)
            .inner_margin(Margin::same(10))
            .show(ui, |ui| {
                let champ = TextEdit::multiline(mots)
                    .id(id)
                    .code_editor()
                    .frame(Frame::new())
                    .background_color(Color32::TRANSPARENT)
                    .hint_text(texte(
                        "npx -y @modelcontextprotocol/server-filesystem C:/Images",
                        13.0,
                        430.0,
                        t.doux,
                    ))
                    .desired_rows(4)
                    .desired_width(ui.available_width().min(620.0));
                let r = ui.add(champ);
                if ui.data_mut(|d| !std::mem::replace(d.get_temp_mut_or_default::<bool>(id), true))
                {
                    r.request_focus();
                }
            });
        ui.add_space(6.0);
        ui.label(phrase(
            l(
                "Ses clés, dans « env », vont dans le coffre de Windows, jamais dans un fichier.",
                "Its keys, in “env”, go to the credential store of Windows, never to a file.",
            ),
            12.5,
            t.doux,
        ));
        ui.add_space(8.0);
        let mut fini = false;
        ui.horizontal(|ui| {
            ui.add_enabled_ui(!mots.trim().is_empty(), |ui| {
                if bouton(ui, l("Ajouter", "Add"), true, t).clicked() {
                    match c.ajoute_serveurs(mots) {
                        Ok(_) => (self.faute, fini, neuf) = (None, true, true),
                        Err(e) => self.faute = Some(e),
                    }
                }
            });
            fini |= bouton(ui, l("Annuler", "Cancel"), false, t).clicked();
        });
        if fini {
            self.neuf = None;
            ui.data_mut(|d| d.remove::<bool>(id));
        }
        neuf
    }

    fn plugins(&mut self, ui: &mut Ui, c: &mut Capacites, t: &Teintes) -> bool {
        let mut neuf = false;
        if c.plugins.is_empty() {
            ui.label(phrase(
                l("Aucun plugin pour l’instant.", "No plugin yet."),
                14.0,
                t.encre,
            ));
        }
        for p in c.plugins.clone() {
            let combien = |n: usize, un: &str| format!("{n} {un}{}", if n > 1 { "s" } else { "" });
            let mut tient = [
                combien(p.skills, "skill"),
                combien(p.serveurs, l("serveur", "server")),
            ]
            .join(", ");
            if p.reste {
                tient += l(
                    ", le reste n’est pas utilisé ici",
                    ", the rest is not used here",
                );
            }
            let chose = Chose {
                quoi: "plugin",
                id: &p.id,
                nom: &p.nom,
                dit: &p.dit,
                dou: tient,
                active: p.active,
                a_retirer: true,
            };
            let g = self.ligne(ui, &chose, t, |_, _| {});
            neuf |= self.fais(c, "plugin", &p.id, g);
        }
        neuf | self.ajoute_dossier(ui, c, l("Ajouter un plugin", "Add a plugin"), t)
    }

    fn auto(&mut self, ui: &mut Ui, c: &mut Capacites, t: &Teintes) {
        let a = c.auto;
        let lignes = [
            (
                l("Contrôler le film", "Check the film"),
                l(
                    "Après chaque changement, le moteur vérifie le film. S’il le refuse, l’IA corrige, deux fois au plus.",
                    "After each change, the engine checks the film. If it refuses it, the AI fixes it, twice at most.",
                ),
                "",
                a.controle,
            ),
            (
                l("Réparer une vidéo ratée", "Repair a failed video"),
                l(
                    "Si le rendu échoue, l’IA reçoit la raison et corrige le film.",
                    "If the render fails, the AI is given the reason and fixes the film.",
                ),
                l("utilise des jetons", "uses tokens"),
                a.repare,
            ),
            (
                l("Regarder avant de livrer", "Look before delivering"),
                l(
                    "L’IA reçoit de vraies images de chaque plan, puis de la vidéo finie. Elle les juge et corrige.",
                    "The AI is given real pictures of each scene, then of the finished video. It judges them and fixes the film.",
                ),
                l("utilise des jetons", "uses tokens"),
                a.relit,
            ),
        ];
        for (i, (nom, dit, dou, active)) in lignes.into_iter().enumerate() {
            let chose = Chose {
                quoi: "auto",
                id: nom,
                nom,
                dit,
                dou: dou.into(),
                active,
                a_retirer: false,
            };
            if let (Some(oui), _) = self.ligne(ui, &chose, t, |_, _| {}) {
                let place = [&mut c.auto.controle, &mut c.auto.repare, &mut c.auto.relit];
                *place.into_iter().nth(i).expect("three lines, three places") = oui;
                self.faute = c.garde().err();
            }
        }
    }
}
