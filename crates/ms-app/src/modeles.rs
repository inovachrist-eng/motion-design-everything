//! The page of the models: which AIs are linked, how to link another, and what each one used.

use crate::marques;
use crate::mouvement::{arrivee, eveil, glisse};
use crate::reliees::{Etat, Reliees};
use crate::style::{
    bouton, dessin, ecris, etiquette, icone, l, phrase, puce, texte, titre, Teintes,
};
use crate::trace::nombre;
use eframe::egui::{
    self, pos2, vec2, Color32, CornerRadius, Frame, Margin, Rect, ScrollArea, Sense, TextEdit, Ui,
};
use ms_agents::ias::{self, toutes, Ia, Porte};
use ms_agents::{cles, conso, Avance, Modele};
use ms_core::dis;
use std::path::Path;

const JOUR: u64 = 86_400_000;
const JOURS: usize = 14;

#[derive(Default)]
pub struct PageModeles {
    usages: Vec<conso::Usage>,
    lu: bool,
    /// The AI whose key is being written, and the key. It leaves this place for the store of Windows only.
    cle: Option<(&'static str, String)>,
    faute: Option<(&'static str, String)>,
    /// The service of the person being written.
    neuf: Option<Neuf>,
    /// Those the person asked to try: what they answered stays on screen.
    essayes: Vec<&'static str>,
    tri: Tri,
}
#[derive(Default)]
struct Neuf {
    nom: String,
    base: String,
    cle: String,
    faute: Option<String>,
}
#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum Tri {
    #[default]
    Ia,
    Modele,
    Projet,
}
pub enum Choix {
    Prend(&'static Ia),
    Modele(Option<Modele>),
    /// Leaves an AI: its account, or its key.
    Sors(&'static Ia),
    /// A service the person had added goes, with its key.
    Retire(&'static Ia),
}

struct Somme {
    /// An AI, a model or the id of a film.
    quoi: String,
    ia: String,
    /// All its answers together, in thousandths of a second, and how many said it.
    duree: (u64, u64),
    reponses: usize,
    lus: u64,
    ecrits: u64,
    cout: Option<f64>,
}
fn sommes(u: &[conso::Usage], tri: Tri) -> Vec<Somme> {
    let mut s: Vec<Somme> = Vec::new();
    for u in u {
        let quoi = match tri {
            Tri::Ia => &u.ia,
            Tri::Modele => &u.modele,
            Tri::Projet => &u.film,
        };
        // The same model may be sold by two brands. A project counts once, whoever worked on it.
        let meme = |s: &Somme| s.quoi == *quoi && (tri != Tri::Modele || s.ia == u.ia);
        let i = s.iter().position(meme).unwrap_or_else(|| {
            s.push(Somme {
                quoi: quoi.clone(),
                duree: (0, 0),
                ia: u.ia.clone(),
                reponses: 0,
                lus: 0,
                ecrits: 0,
                cout: None,
            });
            s.len() - 1
        });
        s[i].reponses += 1;
        if u.duree > 0 {
            s[i].duree.0 += u.duree;
            s[i].duree.1 += 1;
        }
        s[i].lus += u.conso.entree + u.conso.cache;
        s[i].ecrits += u.conso.sortie;
        if let Some(c) = u.conso.cout {
            *s[i].cout.get_or_insert(0.0) += c;
        }
    }
    s.sort_by_key(|s| std::cmp::Reverse(s.lus + s.ecrits));
    s
}
/// How long an answer takes on average, for a person.
fn moyenne((ms, n): (u64, u64)) -> Option<String> {
    let s = ms.checked_div(n)? as f64 / 1000.0;
    Some(match s {
        s if s < 10.0 => dis!("{} s", "{} s", virgule(s, 1)),
        s if s < 90.0 => format!("{s:.0} s"),
        s => format!("{:.0} min", s / 60.0),
    })
}
fn virgule(n: f64, apres: usize) -> String {
    let t = format!("{n:.apres$}");
    if crate::style::anglais() {
        t
    } else {
        t.replace('.', ",")
    }
}
/// What was used on each of the last days, today at the end.
fn par_jour(u: &[conso::Usage], maintenant: u64) -> [u64; JOURS] {
    let mut j = [0; JOURS];
    for u in u {
        let age = (maintenant / JOUR).saturating_sub(u.ms / JOUR) as usize;
        if age < JOURS {
            j[JOURS - 1 - age] += u.conso.entree + u.conso.cache + u.conso.sortie;
        }
    }
    j
}

fn etat(i: &Ia, e: &Etat) -> &'static str {
    match (i.porte(), e.prete(i), e.programme.is_some()) {
        (Porte::Compte, true, _) if e.connectee == Some(false) => {
            l("pas connecté", "not signed in")
        }
        (Porte::Compte, true, _) if e.connectee == Some(true) => l("connecté", "signed in"),
        (Porte::Compte, true, _) => l("trouvé sur ce PC", "found on this PC"),
        (Porte::Compte, ..) => "",
        (Porte::Ici, true, _) => l("ouvert", "open"),
        (Porte::Ici, _, true) => l("installé, fermé", "installed, closed"),
        (Porte::Ici, ..) => "",
        (Porte::Cle, true, _) => l("clé gardée par Windows", "key kept by Windows"),
        (Porte::Cle, ..) => "",
    }
}

fn en_cours(a: Avance) -> String {
    let mo = |n: u64| n / 1_000_000;
    match a {
        Avance::Telecharge(0, _) => l(
            "recherche du programme officiel",
            "looking for the official program",
        )
        .into(),
        Avance::Telecharge(a, 0) => dis!("téléchargement, {} Mo", "downloading, {} MB", mo(a)),
        Avance::Telecharge(a, b) if a == b => {
            l("vérification du programme", "checking the program").into()
        }
        Avance::Telecharge(a, b) => dis!(
            "téléchargement, {} sur {} Mo",
            "downloading, {} of {} MB",
            mo(a),
            mo(b)
        ),
        Avance::Demarre => l("ouverture de la connexion", "opening the sign-in").into(),
        Avance::Navigateur => l(
            "connexion à finir dans ton navigateur",
            "finish signing in in your browser",
        )
        .into(),
    }
}

impl PageModeles {
    pub fn echoue(&mut self, nom: &'static str, mots: String) {
        self.faute = Some((nom, mots));
    }
    pub fn entre(&mut self) {
        self.lu = false;
    }

    #[allow(clippy::too_many_arguments)]
    pub fn page(
        &mut self,
        ui: &mut Ui,
        donnees: &Path,
        r: &mut Reliees,
        ici: Option<&'static Ia>,
        modele: Option<&str>,
        titre_de: &dyn Fn(&str) -> Option<String>,
        t: &Teintes,
    ) -> Option<Choix> {
        if !std::mem::replace(&mut self.lu, true) {
            self.usages = conso::lis(donnees);
            r.regarde(ui.ctx());
        }
        let mut choix = None;
        ScrollArea::vertical().auto_shrink(false).show(ui, |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            let (b, _) = ui.allocate_exact_size(vec2(ui.available_width(), 74.0), Sense::hover());
            ecris(
                ui.painter(),
                pos2(b.left(), b.top() + 40.0),
                titre(l("Modèles", "Models"), 32.0, t.encre),
            );
            let large = ui.available_width() - 24.0;
            let deux = large > 900.0;
            let droite = if deux {
                (large * 0.36).min(420.0)
            } else {
                large
            };
            let gauche = if deux { large - droite - 44.0 } else { large };
            if deux {
                ui.horizontal_top(|ui| {
                    ui.vertical(|ui| {
                        self.connexions(ui, gauche, donnees, r, ici, modele, t, &mut choix)
                    });
                    ui.add_space(44.0);
                    ui.vertical(|ui| {
                        ui.set_width(droite);
                        self.consommation(ui, titre_de, t);
                    });
                });
            } else {
                self.connexions(ui, gauche, donnees, r, ici, modele, t, &mut choix);
                self.consommation(ui, titre_de, t);
            }
            ui.add_space(40.0);
        });
        choix
    }

    #[allow(clippy::too_many_arguments)]
    fn connexions(
        &mut self,
        ui: &mut Ui,
        large: f32,
        donnees: &Path,
        r: &mut Reliees,
        ici: Option<&'static Ia>,
        modele: Option<&str>,
        t: &Teintes,
        choix: &mut Option<Choix>,
    ) {
        ui.set_width(large);
        for (porte, nom, aide) in [
            (Porte::Compte, l("Avec ton compte", "With your account"), l("« Se connecter » ouvre ton navigateur. Ton mot de passe reste chez la marque, jamais ici. Ton abonnement Claude passe par Claude Code, à relier dans les Réglages.", "“Sign in” opens your browser. Your password stays with the brand, never here. Your Claude subscription goes through Claude Code, connected from the Settings.")),
            (Porte::Ici, l("Sur ce PC", "On this PC"), l("Gratuit, et rien ne sort de ton ordinateur.", "Free, and nothing leaves your computer.")),
            (Porte::Cle, l("Avec une clé", "With a key"), l("Tu paies la marque selon ce que tu utilises. Windows garde ta clé, chiffrée.", "You pay the brand for what you use. Windows keeps your key, encrypted.")),
        ] {
            ui.label(titre(nom, 17.0, t.encre));
            ui.add_space(3.0);
            ui.label(phrase(aide, 13.0, t.doux));
            ui.add_space(8.0);
            let mut rang = toutes();
            rang.retain(|i| i.porte() == porte);
            rang.sort_by_key(|i| !r.etat(i).prete(i));
            for i in rang {
                self.ligne(ui, i, r, ici, modele, t, choix);
            }
            ui.add_space(28.0);
        }
        self.ailleurs(ui, donnees, r, t);
    }

    #[allow(clippy::too_many_arguments)]
    fn ligne(
        &mut self,
        ui: &mut Ui,
        ia: &'static Ia,
        r: &mut Reliees,
        ici: Option<&'static Ia>,
        modele: Option<&str>,
        t: &Teintes,
        choix: &mut Option<Choix>,
    ) {
        let e = r.etat(ia);
        let (prete, prise) = (e.prete(ia), ici.is_some_and(|a| a.nom == ia.nom));
        let ctx = ui.ctx().clone();
        let ouverte = self.cle.as_ref().is_some_and(|c| c.0 == ia.nom);
        let (b, rep) = ui.allocate_exact_size(vec2(ui.available_width(), 48.0), Sense::hover());
        let la = eveil(&ctx, rep.id.with("la"), prise);
        let vu = eveil(&ctx, rep.id.with("vu"), ui.rect_contains_pointer(b));
        ui.painter().rect_filled(
            b.expand2(vec2(12.0, -1.0)),
            11.0,
            t.surface
                .lerp_to_gamma(t.creux, la)
                .gamma_multiply(la.max(vu)),
        );
        let y = b.center().y;
        let encre = if prete {
            t.encre
        } else {
            t.encre.lerp_to_gamma(t.doux, 0.55)
        };
        let force = if prete { 1.0 } else { 0.3 };
        marques::pose(ui.painter(), pos2(b.left() + 10.0, y), ia, 19.0, force, t);
        let m = ecris(
            ui.painter(),
            pos2(b.left() + 34.0, y),
            texte(ia.nom, 14.5, 600.0, encre),
        );
        let avance = r.avance(ia.nom);
        let dit = avance.map_or_else(|| etat(ia, &e).to_owned(), en_cours);
        let suite = if ia.perso {
            ia.adresse_dite().to_owned()
        } else if dit.is_empty() {
            ia.chez().to_owned()
        } else {
            format!("{}, {}", ia.chez(), dit)
        };
        let g = etiquette(
            ui.painter(),
            &suite,
            13.0,
            440.0,
            t.doux,
            (b.width() - m.width() - if ia.perso { 400.0 } else { 300.0 }).max(40.0),
        );
        ui.painter()
            .galley(pos2(m.right() + 12.0, y - g.size().y / 2.0), g, t.doux);
        rep.widget_info(|| {
            egui::WidgetInfo::labeled(egui::Role::Label, true, format!("{}, {suite}", ia.nom))
        });
        ui.scope_builder(
            egui::UiBuilder::new()
                .max_rect(b)
                .layout(egui::Layout::right_to_left(egui::Align::Center)),
            |ui| {
                if prise {
                    dessin(
                        ui.painter(),
                        pos2(b.right() - 8.0, y),
                        icone::FAIT,
                        16.0,
                        t.encre,
                    );
                    ui.add_space(26.0);
                    ui.label(texte(l("Choisie", "Chosen"), 13.0, 560.0, t.encre));
                }
                if avance.is_some() {
                    if puce(ui, "", l("Annuler", "Cancel"), false, t).clicked() {
                        r.annule(ia.nom);
                    }
                    return;
                }
                let compte = ia.porte() == Porte::Compte;
                if compte && e.connectee != Some(true) && (prete || ia.paquet.is_some()) {
                    let aide = if prete {
                        l("Ouvre ton navigateur", "Opens your browser").to_owned()
                    } else {
                        dis!(
                            "Télécharge le programme officiel de {}, puis ouvre ton navigateur",
                            "Downloads the official program of {}, then opens your browser",
                            ia.chez()
                        )
                    };
                    if puce(ui, "", l("Se connecter", "Sign in"), false, t)
                        .on_hover_text(aide)
                        .clicked()
                    {
                        self.faute = None;
                        r.entre(&ctx, ia);
                    }
                }
                if !prise
                    && prete
                    && e.connectee != Some(false)
                    && puce(ui, "", l("Utiliser", "Use"), false, t).clicked()
                {
                    *choix = Some(Choix::Prend(ia));
                }
                if compte && prete && e.connectee == Some(true) {
                    let aide = l("Le programme de la marque oublie ton compte sur ce PC. Tes discussions restent.", "The program of the brand forgets your account on this PC. Your conversations stay.");
                    if puce(ui, "", l("Se déconnecter", "Sign out"), false, t)
                        .on_hover_text(aide)
                        .clicked()
                    {
                        self.faute = None;
                        *choix = Some(Choix::Sors(ia));
                    }
                }
                if ia.perso && puce(ui, "", l("Retirer", "Remove"), false, t).clicked() {
                    *choix = Some(Choix::Retire(ia));
                }
                if !compte && prete && puce(ui, "", l("Tester", "Test"), false, t).clicked() {
                    self.faute = None;
                    self.essayes.retain(|n| *n != ia.nom);
                    self.essayes.push(ia.nom);
                    r.demande_modeles(&ctx, ia);
                }
                match ia.porte() {
                    Porte::Cle if e.cle => {
                        if puce(ui, "", l("Oublier la clé", "Forget the key"), false, t).clicked()
                        {
                            *choix = Some(Choix::Sors(ia));
                        }
                    }
                    Porte::Cle if !ouverte => {
                        if puce(ui, icone::CLE, l("Ajouter la clé", "Add the key"), false, t)
                            .clicked()
                        {
                            self.cle = Some((ia.nom, String::new()));
                            self.faute = None;
                        }
                    }
                    Porte::Compte | Porte::Ici
                        if !prete && e.programme.is_none() && ia.paquet.is_none() =>
                    {
                        if puce(ui, icone::DEHORS, l("L’installer", "Install it"), false, t)
                            .on_hover_text(ia.page)
                            .clicked()
                        {
                            ctx.open_url(egui::OpenUrl::new_tab(ia.page));
                        }
                    }
                    Porte::Ici
                        if !prete
                            && puce(ui, "", l("Je l’ai ouvert", "I have opened it"), false, t)
                                .clicked() =>
                    {
                        r.regarde(&ctx);
                    }
                    _ => {}
                }
            },
        );
        if ouverte {
            self.champ_cle(ui, ia, r, t);
        }
        if self.essayes.contains(&ia.nom) {
            let (mots, encre) = match r.modeles_de(ia.nom) {
                Some(Some(Ok(o))) => {
                    let n = o.as_ref().map_or(0, |o| o.liste.len());
                    let ms = r.delais.get(ia.nom).copied().unwrap_or(0);
                    let s = virgule(ms as f64 / 1000.0, 1);
                    let modeles = if n > 1 {
                        l("modèles", "models")
                    } else {
                        l("modèle", "model")
                    };
                    (
                        dis!(
                            "La connexion marche : réponse en {s} s, {n} {modeles}.",
                            "The connection works: answer in {s} s, {n} {modeles}."
                        ),
                        t.encre,
                    )
                }
                Some(Some(Err(e))) => (e.clone(), t.mal),
                _ => (dis!("J’appelle {}.", "Calling {}.", ia.nom), t.doux),
            };
            ui.horizontal(|ui| {
                ui.add_space(34.0);
                ui.label(phrase(mots, 13.0, encre));
            });
            ui.add_space(8.0);
        }
        if prise {
            self.modeles(ui, ia, r, modele, t, choix);
        }
        if let Some((_, f)) = self.faute.as_ref().filter(|f| f.0 == ia.nom) {
            ui.label(phrase(f.as_str(), 13.0, t.mal));
            ui.add_space(8.0);
        }
    }

    fn champ_cle(&mut self, ui: &mut Ui, ia: &'static Ia, r: &mut Reliees, t: &Teintes) {
        let Some((_, cle)) = &mut self.cle else {
            return;
        };
        let mut fini = false;
        let id = egui::Id::unique(("cle", ia.nom));
        ui.horizontal(|ui| {
            Frame::new()
                .fill(t.surface)
                .stroke((1.0, t.filet))
                .corner_radius(9.0)
                .inner_margin(Margin::symmetric(10, 7))
                .show(ui, |ui| {
                    let champ = TextEdit::singleline(cle)
                        .id(id)
                        .password(true)
                        .frame(Frame::new())
                        .background_color(Color32::TRANSPARENT)
                        .hint_text(texte(
                            dis!("Colle ta clé {}", "Paste your {} key", ia.chez()),
                            13.5,
                            430.0,
                            t.doux,
                        ))
                        .desired_width(280.0);
                    let c = ui.add(champ);
                    if ui.data_mut(|d| {
                        !std::mem::replace(d.get_temp_mut_or_default::<bool>(id), true)
                    }) {
                        c.request_focus();
                    }
                });
            ui.add_enabled_ui(cle.trim().len() > 7, |ui| {
                if bouton(ui, l("Garder", "Keep"), true, t).clicked() {
                    match cles::garde(ia.nom, cle.trim()) {
                        Ok(()) => {
                            self.faute = None;
                            r.regarde(ui.ctx());
                            r.demande_modeles(ui.ctx(), ia);
                        }
                        Err(e) => self.faute = Some((ia.nom, e)),
                    }
                    fini = true;
                }
            });
            if bouton(ui, l("Annuler", "Cancel"), false, t).clicked() {
                fini = true;
            }
            if puce(
                ui,
                icone::DEHORS,
                l("Où la trouver", "Where to find it"),
                false,
                t,
            )
            .on_hover_text(ia.page)
            .clicked()
            {
                ui.ctx().open_url(egui::OpenUrl::new_tab(ia.page));
            }
        });
        ui.add_space(12.0);
        if fini {
            ui.data_mut(|d| d.remove::<bool>(id));
            self.cle = None;
        }
    }

    /// Any service that speaks as OpenAI does, by its address: at home, or behind a company's door.
    fn ailleurs(&mut self, ui: &mut Ui, donnees: &Path, r: &mut Reliees, t: &Teintes) {
        ui.label(titre(
            l("Une autre adresse", "Another address"),
            17.0,
            t.encre,
        ));
        ui.add_space(3.0);
        ui.label(phrase(l(
            "Tout service qui parle comme OpenAI : llama.cpp, vLLM, Jan, un serveur de ton entreprise.",
            "Any service that speaks as OpenAI does: llama.cpp, vLLM, Jan, a server of your company.",
        ), 13.0, t.doux));
        ui.add_space(10.0);
        let Some(n) = &mut self.neuf else {
            if puce(
                ui,
                icone::PLUS,
                l("Ajouter une adresse", "Add an address"),
                true,
                t,
            )
            .clicked()
            {
                self.neuf = Some(Neuf::default());
            }
            return;
        };
        let champ = |ui: &mut Ui, nom: &str, vide: &str, dans: &mut String, cache: bool| {
            ui.horizontal(|ui| {
                let (b, _) = ui.allocate_exact_size(vec2(110.0, 34.0), Sense::hover());
                ecris(
                    ui.painter(),
                    pos2(b.left(), b.center().y),
                    texte(nom, 13.5, 560.0, t.encre),
                );
                Frame::new()
                    .fill(t.surface)
                    .stroke((1.0, t.filet))
                    .corner_radius(9.0)
                    .inner_margin(Margin::symmetric(10, 7))
                    .show(ui, |ui| {
                        let c = TextEdit::singleline(dans)
                            .id_salt(("ailleurs", nom))
                            .password(cache)
                            .frame(Frame::new())
                            .background_color(Color32::TRANSPARENT)
                            .hint_text(texte(vide, 13.5, 430.0, t.doux))
                            .desired_width((ui.available_width() - 20.0).min(330.0));
                        let r = ui.add(c);
                        r.widget_info(|| {
                            egui::WidgetInfo::labeled(egui::Role::TextInput, true, nom)
                        });
                    });
            });
            ui.add_space(8.0);
        };
        champ(
            ui,
            l("Nom", "Name"),
            l("Mon serveur", "My server"),
            &mut n.nom,
            false,
        );
        champ(
            ui,
            l("Adresse", "Address"),
            "http://localhost:8000/v1",
            &mut n.base,
            false,
        );
        champ(
            ui,
            l("Clé", "Key"),
            l(
                "Seulement si elle en demande une",
                "Only if it asks for one",
            ),
            &mut n.cle,
            true,
        );
        if let Some(f) = &n.faute {
            ui.label(phrase(f.as_str(), 13.0, t.mal));
            ui.add_space(8.0);
        }
        let mut fini = false;
        ui.horizontal(|ui| {
            let plein = !n.nom.trim().is_empty() && !n.base.trim().is_empty();
            let va = ui.add_enabled_ui(plein, |ui| {
                bouton(ui, l("Ajouter et tester", "Add and test"), true, t).clicked()
            });
            if va.inner {
                match ias::ajoute(donnees, &n.nom, &n.base) {
                    Ok(ia) => {
                        let cle = n.cle.trim();
                        if let Err(e) = if cle.is_empty() {
                            Ok(())
                        } else {
                            cles::garde(ia.nom, cle)
                        } {
                            self.faute = Some((ia.nom, e));
                        }
                        self.essayes.push(ia.nom);
                        r.regarde(ui.ctx());
                        r.demande_modeles(ui.ctx(), ia);
                        fini = true;
                    }
                    Err(e) => n.faute = Some(e),
                }
            }
            fini |= bouton(ui, l("Annuler", "Cancel"), false, t).clicked();
        });
        if fini {
            self.neuf = None;
        }
    }

    /// The models of the AI at work. The first choice is the one that answers when nobody chooses.
    fn modeles(
        &mut self,
        ui: &mut Ui,
        ia: &'static Ia,
        r: &mut Reliees,
        modele: Option<&str>,
        t: &Teintes,
        choix: &mut Option<Choix>,
    ) {
        let offre = match r.modeles_de(ia.nom) {
            None => {
                r.demande_modeles(ui.ctx(), ia);
                return;
            }
            Some(None) => {
                ui.label(phrase(
                    l(
                        "Je demande la liste de ses modèles.",
                        "Asking for the list of its models.",
                    ),
                    13.0,
                    t.doux,
                ));
                ui.add_space(8.0);
                return;
            }
            // Said just above when it was asked for.
            Some(Some(Err(_))) if self.essayes.contains(&ia.nom) => return,
            Some(Some(Err(e))) => {
                ui.label(phrase(e.as_str(), 13.0, t.mal));
                ui.add_space(8.0);
                return;
            }
            Some(Some(Ok(None))) => {
                ui.label(phrase(
                    dis!(
                        "Connecte-toi : {} donne la liste de ses modèles juste après.",
                        "Sign in: {} gives the list of its models right after.",
                        ia.nom
                    ),
                    13.0,
                    t.doux,
                ));
                ui.add_space(8.0);
                return;
            }
            Some(Some(Ok(Some(o)))) => o.clone(),
        };
        ui.add_space(4.0);
        let seule = offre.actuel.is_none() && ia.porte() != Porte::Compte;
        if seule && modele.is_none() {
            ui.label(phrase(
                l(
                    "Choisis le modèle qui te répondra.",
                    "Choose the model that will answer you.",
                ),
                13.0,
                t.encre,
            ));
            ui.add_space(4.0);
        }
        ScrollArea::vertical()
            .id_salt(("modeles", ia.nom))
            .max_height(150.0)
            .show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = vec2(4.0, 4.0);
                    if !seule {
                        let nom = offre.actuel.as_ref().map_or_else(
                            || l("Par défaut", "Default").to_owned(),
                            |m| dis!("Par défaut : {}", "Default: {}", m.nom),
                        );
                        if puce(ui, "", &nom, modele.is_none(), t)
                            .on_hover_text(l(
                                "Le modèle qui répond si tu n’en choisis pas",
                                "The model that answers when you do not choose",
                            ))
                            .clicked()
                        {
                            *choix = Some(Choix::Modele(None));
                        }
                    }
                    for m in &offre.liste {
                        if puce(ui, "", &m.nom, modele == Some(m.id.as_str()), t).clicked() {
                            *choix = Some(Choix::Modele(Some(m.clone())));
                        }
                    }
                });
            });
        ui.add_space(12.0);
    }

    fn consommation(
        &mut self,
        ui: &mut Ui,
        titre_de: &dyn Fn(&str) -> Option<String>,
        t: &Teintes,
    ) {
        Frame::new().fill(t.surface).corner_radius(18.0).inner_margin(Margin::same(22)).show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(titre(l("Consommation", "Use"), 17.0, t.encre));
            ui.add_space(6.0);
            let maintenant = conso::maintenant();
            let jours = par_jour(&self.usages, maintenant);
            let recents: Vec<conso::Usage> = self.usages.iter().filter(|u| (maintenant / JOUR).saturating_sub(u.ms / JOUR) < JOURS as u64).cloned().collect();
            if recents.is_empty() {
                let mots = if self.usages.is_empty() { l("Rien pour l’instant. Dès qu’une IA répond ici, ses jetons lus et écrits se comptent, tels qu’elle les annonce.", "Nothing yet. As soon as an AI answers here, the tokens it reads and writes are counted, as it reports them.") } else { l("Rien ces quatorze derniers jours.", "Nothing in the last fourteen days.") };
                ui.label(phrase(mots, 13.5, t.doux));
                return;
            }
            let total: u64 = jours.iter().sum();
            ui.label(titre(nombre(total), 34.0, t.encre));
            ui.label(texte(l("jetons sur 14 jours", "tokens over 14 days"), 13.0, 450.0, t.doux));
            ui.add_space(14.0);
            let tout = recents.iter().fold((0, 0), |d, u| if u.duree > 0 { (d.0 + u.duree, d.1 + 1) } else { d });
            let cout = recents.iter().filter_map(|u| u.conso.cout).reduce(|a, b| a + b);
            let faits = [
                (recents.len().to_string(), if recents.len() > 1 { l("réponses", "answers") } else { l("réponse", "answer") }),
                (moyenne(tout).unwrap_or_else(|| "?".into()), l("par réponse", "per answer")),
                (cout.map_or_else(|| "?".into(), dollars), l("annoncés", "reported")),
            ];
            let (b, _) = ui.allocate_exact_size(vec2(ui.available_width(), 44.0), Sense::hover());
            for (i, (combien, quoi)) in faits.iter().enumerate() {
                let x = b.left() + b.width() / 3.0 * i as f32;
                ecris(ui.painter(), pos2(x, b.top() + 12.0), texte(combien, 17.0, 640.0, t.encre));
                ecris(ui.painter(), pos2(x, b.top() + 33.0), texte(*quoi, 12.5, 450.0, t.doux));
            }
            ui.add_space(14.0);
            barres(ui, &jours, t);
            ui.add_space(16.0);
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing.x = 4.0;
                for (tri, nom) in [(Tri::Ia, l("Par IA", "By AI")), (Tri::Modele, l("Par modèle", "By model")), (Tri::Projet, l("Par projet", "By project"))] {
                    if puce(ui, "", nom, self.tri == tri, t).clicked() {
                        self.tri = tri;
                    }
                }
            });
            ui.add_space(10.0);
            for s in sommes(&recents, self.tri) {
                self.somme(ui, &s, titre_de, t);
            }
        });
    }
    fn somme(
        &self,
        ui: &mut Ui,
        s: &Somme,
        titre_de: &dyn Fn(&str) -> Option<String>,
        t: &Teintes,
    ) {
        let (b, _) = ui.allocate_exact_size(vec2(ui.available_width(), 48.0), Sense::hover());
        let nom = match self.tri {
            Tri::Ia => s.quoi.clone(),
            Tri::Modele if s.quoi.is_empty() => {
                dis!("{}, modèle non dit", "{}, model not said", s.ia)
            }
            Tri::Modele => s.quoi.clone(),
            Tri::Projet => titre_de(&s.quoi).unwrap_or_else(|| {
                l("Projet retiré ou non noté", "Project removed or not noted").to_owned()
            }),
        };
        let mut x = b.left();
        if let Some(ia) = ias::nommee(&s.ia).filter(|_| self.tri != Tri::Projet) {
            marques::pose(
                ui.painter(),
                pos2(x + 9.0, b.top() + 22.0),
                ia,
                18.0,
                1.0,
                t,
            );
            x += 32.0;
        }
        let haut = s
            .cout
            .map_or(l("Prix non annoncé", "Price not given").to_owned(), dollars);
        let n = format!(
            "{} {}",
            s.reponses,
            if s.reponses > 1 {
                l("réponses", "answers")
            } else {
                l("réponse", "answer")
            }
        );
        let n = moyenne(s.duree).map_or(n.clone(), |d| format!("{n}, {d}"));
        let mut droite: f32 = 0.0;
        for (mot, y, encre) in [
            (haut, 13.0, if s.cout.is_some() { t.encre } else { t.doux }),
            (n, 32.0, t.doux),
        ] {
            let g = ui.painter().layout_job(texte(mot, 12.5, 480.0, encre));
            droite = droite.max(g.size().x);
            ui.painter().galley(
                pos2(b.right() - g.size().x, b.top() + y - g.size().y / 2.0),
                g,
                encre,
            );
        }
        let place = b.right() - x - droite - 14.0;
        let jetons = dis!(
            "{} lus, {} écrits",
            "{} read, {} written",
            nombre(s.lus),
            nombre(s.ecrits)
        );
        for (mot, taille, gras, y, encre) in [
            (nom, 14.0, 600.0, 13.0, t.encre),
            (jetons, 12.5, 450.0, 32.0, t.doux),
        ] {
            let g = etiquette(ui.painter(), &mot, taille, gras, encre, place);
            ui.painter()
                .galley(pos2(x, b.top() + y - g.size().y / 2.0), g, encre);
        }
        ui.add_space(6.0);
    }
}
fn dollars(c: f64) -> String {
    format!("{} $", virgule(c, 2))
}

/// One bar for each day; the pointer reads it.
fn barres(ui: &mut Ui, jours: &[u64; JOURS], t: &Teintes) {
    let haut = 84.0;
    let (b, rep) = ui.allocate_exact_size(vec2(ui.available_width(), haut + 20.0), Sense::hover());
    let max = jours.iter().copied().max().unwrap_or(1).max(1) as f32;
    let pas = b.width() / JOURS as f32;
    let vise = rep
        .hover_pos()
        .map(|p| (((p.x - b.left()) / pas) as usize).min(JOURS - 1));
    let venu = arrivee(ui.ctx(), rep.id.with("venu"), 0.1);
    for (i, v) in jours.iter().enumerate() {
        let x = b.left() + i as f32 * pas;
        let h = (*v as f32 / max * haut * venu).max(if *v > 0 { 3.0 } else { 1.0 });
        let la = glisse(
            ui.ctx(),
            rep.id.with(i),
            f32::from(u8::from(
                vise == Some(i) || (vise.is_none() && i == JOURS - 1),
            )),
            0.14,
        );
        let barre = Rect::from_min_max(
            pos2(x + 1.0, b.top() + haut - h),
            pos2(x + pas - 1.0, b.top() + haut),
        );
        let r = if h > 5.0 { 4 } else { 0 };
        ui.painter().rect_filled(
            barre,
            CornerRadius {
                nw: r,
                ne: r,
                sw: 0,
                se: 0,
            },
            t.doux.gamma_multiply(0.45).lerp_to_gamma(t.encre, la),
        );
    }
    let i = vise.unwrap_or(JOURS - 1);
    let quand = match JOURS - 1 - i {
        0 => l("aujourd’hui", "today").into(),
        1 => l("hier", "yesterday").into(),
        n => dis!("il y a {n} jours", "{n} days ago"),
    };
    let mot = format!("{} {quand}", nombre(jours[i]));
    let g = ui.painter().layout_job(texte(&mot, 12.0, 480.0, t.doux));
    let x = (b.left() + (i as f32 + 0.5) * pas - g.size().x / 2.0)
        .clamp(b.left(), b.right() - g.size().x);
    ui.painter()
        .galley(pos2(x, b.top() + haut + 5.0), g, t.doux);
    let tous: Vec<String> = jours.iter().map(|j| nombre(*j)).collect();
    rep.widget_info(|| {
        egui::WidgetInfo::labeled(
            egui::Role::Image,
            true,
            dis!(
                "Jetons des 14 derniers jours : {}",
                "Tokens of the last 14 days: {}",
                tous.join(", ")
            ),
        )
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use ms_agents::Conso;

    #[test]
    fn a_download_is_told_in_plain_words() {
        let dit = |a, b| en_cours(Avance::Telecharge(a, b));
        assert_eq!(dit(34_900_000, 95_000_000), "téléchargement, 34 sur 95 Mo");
        assert_eq!(dit(34_900_000, 0), "téléchargement, 34 Mo");
        assert_eq!(dit(9, 9), "vérification du programme");
    }

    #[test]
    fn days_and_brands_are_added_up() {
        let u = |ia: &str, ms, n, cout| conso::Usage {
            ms,
            ia: ia.into(),
            modele: String::new(),
            duree: 0,
            film: String::new(),
            conso: Conso {
                entree: n,
                sortie: 1,
                cache: 0,
                cout,
            },
        };
        let l = [
            u("A", 100 * JOUR, 9, None),
            u("B", 99 * JOUR, 100, Some(0.5)),
            u("B", 1, 1, None),
        ];
        let j = par_jour(&l, 100 * JOUR + 5);
        assert_eq!((j[13], j[12], j.iter().sum::<u64>()), (10, 101, 111));
        let s = sommes(&l, Tri::Ia);
        assert_eq!(
            (s[0].quoi.as_str(), s[0].reponses, s[0].cout, s[1].cout),
            ("B", 2, Some(0.5), None)
        );
        // Nobody said the model: the two brands stay apart. The project is the same for all.
        assert_eq!(sommes(&l, Tri::Modele).len(), 2);
        let p = sommes(&l, Tri::Projet);
        assert_eq!((p.len(), p[0].reponses, moyenne(p[0].duree)), (1, 3, None));
        assert_eq!(moyenne((4500, 3)).unwrap(), "1,5 s");
    }
}
