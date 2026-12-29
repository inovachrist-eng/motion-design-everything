//! The settings: what a person decides once, and what the program found on this computer.

use crate::atelier::ouvre_dossier;
use crate::moteur::{qualite, Suivi, QUALITES};
use crate::style::{
    self, bouton, bouton_icone, ecris, icone, l, phrase, puce, texte, titre, Teintes,
};
use eframe::egui::{self, pos2, vec2, ScrollArea, Sense, Ui};
use ms_films::{ChangePreferences, Power, QueueSettings};

/// What belongs to the window, not to the program.
#[derive(Clone, Copy, PartialEq)]
pub struct Vue {
    pub sombre: bool,
    /// Said by the person; else the computer decides.
    pub calme: Option<bool>,
}

fn change() -> ChangePreferences {
    ChangePreferences {
        language: None,
        power: None,
        profile: None,
        cache_gb: None,
        open_portal: None,
        ai_saving: None,
    }
}
fn go(o: u64) -> String {
    let v = o as f64 / 1e9;
    if style::anglais() {
        format!("{v:.1} GB")
    } else {
        format!("{v:.1} Go").replace('.', ",")
    }
}

/// What is decided on the left, how on the right. In a narrow window, one under the other.
fn ligne(ui: &mut Ui, nom: &str, dit: &str, t: &Teintes, droite: impl FnOnce(&mut Ui)) {
    let large = ui.available_width();
    let mots = |ui: &mut Ui| {
        ui.label(texte(nom, 14.5, 620.0, t.encre));
        if !dit.is_empty() {
            ui.label(phrase(dit, 13.0, t.doux));
        }
    };
    if large > 760.0 {
        ui.horizontal_top(|ui| {
            ui.vertical(|ui| {
                ui.set_width(300.0);
                ui.spacing_mut().item_spacing.y = 1.0;
                mots(ui);
            });
            ui.add_space(26.0);
            ui.vertical(|ui| ui.horizontal_wrapped(droite));
        });
    } else {
        ui.vertical(|ui| {
            mots(ui);
            ui.add_space(4.0);
            ui.horizontal_wrapped(droite);
        });
    }
    ui.add_space(24.0);
}
fn choisis<T: PartialEq + Copy>(
    ui: &mut Ui,
    ici: T,
    choix: &[(T, &str)],
    t: &Teintes,
) -> Option<T> {
    ui.spacing_mut().item_spacing = vec2(4.0, 4.0);
    let mut fait = None;
    for (v, nom) in choix {
        if puce(ui, "", nom, ici == *v, t).clicked() && ici != *v {
            fait = Some(*v);
        }
    }
    fait
}
/// A number with its two buttons.
fn compte(
    ui: &mut Ui,
    v: u32,
    bornes: (u32, u32),
    unite: &str,
    noms: [&str; 2],
    t: &Teintes,
) -> Option<u32> {
    let mut fait = None;
    ui.spacing_mut().item_spacing.x = 4.0;
    ui.add_enabled_ui(v > bornes.0, |ui| {
        if bouton_icone(ui, icone::MOINS, noms[0], false, t).clicked() {
            fait = Some(v - 1);
        }
    });
    let g = ui
        .painter()
        .layout_job(texte(format!("{v}{unite}"), 14.5, 620.0, t.encre));
    let (r, _) = ui.allocate_exact_size(vec2(g.size().x.max(26.0), 36.0), Sense::hover());
    ui.painter().galley(r.center() - g.size() / 2.0, g, t.encre);
    ui.add_enabled_ui(v < bornes.1, |ui| {
        if bouton_icone(ui, icone::PLUS, noms[1], false, t).clicked() {
            fait = Some(v + 1);
        }
    });
    fait
}

pub fn page(ui: &mut Ui, s: &Suivi, vue: &mut Vue, portail: Option<&str>, t: &Teintes) {
    let ctx = ui.ctx().clone();
    let (prefs, file, systeme, reserve, espace, charge, faute) = {
        let e = s.etat();
        (
            e.reglages.clone(),
            e.file
                .as_ref()
                .map(|f| (f.paused, f.max_renders, f.advised_renders)),
            e.systeme.clone(),
            e.reserve,
            e.espace.clone(),
            e.charge.clone(),
            e.faute.clone(),
        )
    };
    ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
        ui.set_max_width(980.0);
        ui.spacing_mut().item_spacing.y = 0.0;
        let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 86.0), Sense::hover());
        ecris(ui.painter(), pos2(r.left(), r.top() + 40.0), titre(l("Réglages", "Settings"), 32.0, t.encre));
        if let Some(f) = faute {
            crate::ecran::alerte(ui, &f, t);
            ui.add_space(16.0);
        }
        let Some(p) = prefs else {
            ui.label(phrase(l("Je lis tes réglages.", "Reading your settings."), 14.0, t.doux));
            return;
        };
        ligne(ui, l("Langue", "Language"), "", t, |ui| {
            let langues = [("fr", "Français"), ("en", "English")];
            if let Some(n) = choisis(ui, p.language.as_str(), &langues, t) {
                s.change(ChangePreferences { language: Some(n.into()), ..change() });
            }
        });
        ligne(ui, l("Apparence", "Appearance"), "", t, |ui| {
            let choix = [(false, l("Clair", "Light")), (true, l("Sombre", "Dark"))];
            if let Some(n) = choisis(ui, vue.sombre, &choix, t) {
                vue.sombre = n;
            }
        });
        ligne(
            ui,
            l("Mouvements de l’interface", "Movement of the interface"),
            l("Tes films ne changent pas.", "Your films do not change."),
            t,
            |ui| {
                let choix = [
                    (None, l("Comme l’ordinateur", "Like the computer")),
                    (Some(false), l("Avec", "On")),
                    (Some(true), l("Sans", "Off")),
                ];
                if let Some(n) = choisis(ui, vue.calme, &choix, t) {
                    vue.calme = n;
                }
            },
        );
        ligne(
            ui,
            l("Force donnée au rendu", "Power given to the render"),
            match p.power {
                Power::Discret => l("Tu peux travailler à côté sans rien sentir.", "You can work beside it and feel nothing."),
                Power::Normal => l("Rapide, et l’ordinateur répond encore.", "Fast, and the computer still answers."),
                Power::Maximum => l("Le plus vite possible. À lancer quand tu t’en vas.", "As fast as it can. For when you leave."),
            },
            t,
            |ui| {
                let choix = [
                    (Power::Discret as u8, l("Discret", "Quiet")),
                    (Power::Normal as u8, l("Normal", "Normal")),
                    (Power::Maximum as u8, l("Maximum", "Full")),
                ];
                if let Some(n) = choisis(ui, p.power as u8, &choix, t) {
                    let power = [Power::Discret, Power::Normal, Power::Maximum][n as usize];
                    s.change(ChangePreferences { power: Some(power), ..change() });
                }
            },
        );
        ligne(ui, l("Qualité habituelle", "Usual quality"), qualite(&p.profile).1, t, |ui| {
            let choix = QUALITES.map(|q| (q, qualite(q).0));
            if let Some(n) = choisis(ui, p.profile.as_str(), &choix, t) {
                s.change(ChangePreferences { profile: Some(n.into()), ..change() });
            }
        });
        if let Some((pause, max, conseil)) = file {
            let dit = if style::anglais() {
                format!("{conseil} suits this computer.")
            } else {
                format!("{conseil} convient à cet ordinateur.")
            };
            ligne(ui, l("Vidéos dessinées en même temps", "Videos drawn at the same time"), &dit, t, |ui| {
                let noms = [l("Une de moins", "One less"), l("Une de plus", "One more")];
                if let Some(n) = compte(ui, max.into(), (1, 4), "", noms, t) {
                    s.change_file(QueueSettings { paused: None, max_renders: Some(n as u8) });
                }
                ui.add_space(12.0);
                let nom = if pause { l("Reprendre la file", "Resume the queue") } else { l("Mettre la file en pause", "Pause the queue") };
                if puce(ui, if pause { icone::LIRE } else { icone::PAUSE }, nom, pause, t).clicked() {
                    s.change_file(QueueSettings { paused: Some(!pause), max_renders: None });
                }
            });
        }
        ligne(
            ui,
            l("IA économe", "Sparing AI"),
            l("Elle regarde des images plus petites et groupe ses corrections.", "It looks at smaller pictures and groups its corrections."),
            t,
            |ui| {
                let choix = [(false, l("Non", "No")), (true, l("Oui", "Yes"))];
                if let Some(n) = choisis(ui, p.ai_saving, &choix, t) {
                    s.change(ChangePreferences { ai_saving: Some(n), ..change() });
                }
            },
        );
        let occupe = reserve.map_or_else(String::new, |r| {
            format!("{} {}.", l("Une scène déjà dessinée ne l’est pas deux fois. Occupé :", "A scene already drawn is not drawn twice. Used:"), go(r))
        });
        ligne(ui, l("Place pour les scènes déjà dessinées", "Room for the scenes already drawn"), &occupe, t, |ui| {
            let noms = [l("Moins de place", "Less room"), l("Plus de place", "More room")];
            if let Some(n) = compte(ui, p.cache_gb, (1, 50), l(" Go", " GB"), noms, t) {
                s.change(ChangePreferences { cache_gb: Some(n), ..change() });
            }
            ui.add_space(12.0);
            ui.add_enabled_ui(reserve.is_some_and(|r| r > 0), |ui| {
                if puce(ui, icone::RETIRER, l("Vider", "Empty"), false, t)
                    .on_hover_text(l("Tes films restent. Le prochain rendu redessine tout.", "Your films stay. The next render draws everything again."))
                    .clicked()
                {
                    s.vide_reserve();
                }
            });
        });
        let chemin = espace.map(|e| e.path).unwrap_or_default();
        ligne(ui, l("Dossier de tes films", "Folder of your films"), &chemin, t, |ui| {
            if bouton(ui, l("Choisir un autre dossier", "Choose another folder"), false, t).clicked() {
                if let Some(d) = rfd::FileDialog::new().set_directory(&chemin).pick_folder() {
                    s.change_espace(&d);
                }
            }
            if puce(ui, icone::DOSSIER, l("Ouvrir", "Open"), false, t).clicked() {
                ouvre_dossier(&chemin);
            }
        });
        ligne(
            ui,
            l("Au démarrage du programme", "When the program starts"),
            l("Sans la fenêtre, il attend près de l’horloge.", "Without the window, it waits near the clock."),
            t,
            |ui| {
                let choix = [(true, l("Ouvrir la fenêtre", "Open the window")), (false, l("Rester discret", "Stay quiet"))];
                if let Some(n) = choisis(ui, p.open_portal, &choix, t) {
                    s.change(ChangePreferences { open_portal: Some(n), ..change() });
                }
            },
        );
        if let Some(url) = portail {
            ligne(
                ui,
                l("Voix, mises en page, IA de l’extérieur", "Voices, layouts, AIs from outside"),
                l("Ces trois pages sont encore dans l’ancien portail, qui s’ouvre dans ton navigateur.", "These three pages are still in the former portal, which opens in your browser."),
                t,
                |ui| {
                    if bouton(ui, l("Ouvrir l’ancien portail", "Open the former portal"), false, t).clicked() {
                        ctx.open_url(egui::OpenUrl::new_tab(url));
                    }
                },
            );
        }
        if let Some(x) = systeme {
            let outils: Vec<String> = x
                .tools
                .iter()
                .map(|o| {
                    let v = o.version.as_deref().unwrap_or(l("absent", "missing"));
                    format!("{} {v}", if o.name == "navigateur" { l("dessin", "drawing") } else { &o.name })
                })
                .collect();
            let mut dit = format!("{}\n{}", outils.join(", "), x.data_folder);
            if let Some(c) = charge {
                let (a, b) = (c.ram_used_mb as f64 / 1024.0, c.ram_total_mb as f64 / 1024.0);
                dit += &if style::anglais() {
                    format!("\nProcessor {:.0}%, memory {a:.1} of {b:.1} GB", c.cpu_pct)
                } else {
                    format!("\nProcesseur {:.0} %, mémoire {a:.1} sur {b:.1} Go", c.cpu_pct).replace('.', ",")
                };
            }
            ligne(ui, &format!("Motion Studio {}", x.version), &dit, t, |ui| {
                if puce(ui, icone::DOSSIER, l("Dossier des données", "Data folder"), false, t).clicked() {
                    ouvre_dossier(&x.data_folder);
                }
            });
        }
        ui.add_space(40.0);
    });
}
