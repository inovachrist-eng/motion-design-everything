//! All the words of the installer, French and English side by side.

use std::sync::atomic::{AtomicBool, Ordering};

static ANGLAIS: AtomicBool = AtomicBool::new(false);
pub fn en_anglais(oui: bool) {
    ANGLAIS.store(oui, Ordering::Relaxed);
}

#[derive(Clone, Copy)]
pub struct Mot(&'static str, &'static str);
impl Mot {
    pub fn dit(self) -> &'static str {
        if ANGLAIS.load(Ordering::Relaxed) {
            self.1
        } else {
            self.0
        }
    }
    /// The same words, with what they speak of in the place of `{}`.
    pub fn avec(self, quoi: impl std::fmt::Display) -> String {
        self.dit().replacen("{}", &quoi.to_string(), 1)
    }
}
macro_rules! mots {
    ($($nom:ident : $fr:literal, $en:literal;)*) => {
        $(pub const $nom: Mot = Mot($fr, $en);)*
        #[cfg(test)]
        const TOUS: &[Mot] = &[$($nom),*];
    };
}
mots! {
    TITRE: "Installation de Motion Studio", "Motion Studio Setup";
    FERMER: "Fermer", "Close";
    REDUIRE: "Réduire", "Minimize";
    ANIMER: "Animer la page", "Animate the page";
    POSER: "Arrêter l'animation", "Stop the animation";

    NEUF: "Installer Motion Studio", "Install Motion Studio";
    NEUF_DIT: "Le logiciel qui fait des vidéos avec ton IA. Version {}.", "The program that makes videos with your AI. Version {}.";
    MAJ: "Mettre à jour Motion Studio", "Update Motion Studio";
    MAJ_DIT: "La version {} est déjà là. Tes films, ta mémoire et tes réglages restent.", "Version {} is already here. Your films, memory and settings stay.";
    MAJ_VERS: "Passer à la {}", "Update to {}";
    PAREIL: "Motion Studio est à jour", "Motion Studio is up to date";
    PAREIL_DIT: "La version {} est installée. La réparer remet ses fichiers en place, sans toucher à tes films.", "Version {} is installed. Repairing it puts its files back, without touching your films.";
    RECUL: "Revenir à la version {}", "Go back to version {}";
    RECUL_DIT: "Ton ordinateur a la version {}, plus récente que celle-ci.", "Your computer has version {}, newer than this one.";
    INSTALLER: "Installer", "Install";
    REPARER: "Réparer", "Repair";
    REVENIR: "Revenir à cette version", "Go back to this version";
    DESINSTALLER: "Désinstaller", "Uninstall";
    DOSSIER: "Dossier", "Folder";
    CHANGER: "Changer", "Change";
    BUREAU: "Raccourci sur le Bureau", "Desktop shortcut";
    TAILLE: "{} une fois installé", "{} once installed";
    OUVERT: "Motion Studio est ouvert : il sera fermé au moment de l'échange.", "Motion Studio is open: it will be closed for the switch.";
    RENDU: "Un rendu est en cours : il sera arrêté, puis reprendra depuis son début à la prochaine ouverture.", "A render is running: it will stop, then start over the next time you open the program.";
    OUTILS: "Une IA se sert des outils de Motion Studio : ils seront fermés.", "An AI is using the tools of Motion Studio: they will be closed.";

    COPIE: "Copie des fichiers", "Copying files";
    FERMETURE: "Fermeture de Motion Studio", "Closing Motion Studio";
    ECHANGE: "Mise en place", "Putting it in place";
    EFFACE: "Retrait des fichiers", "Removing files";
    ANNULER: "Annuler", "Cancel";
    POURCENT: "{} %", "{}%";

    PRET: "Motion Studio est prêt", "Motion Studio is ready";
    PRET_DIT: "Retrouve-le dans le menu Démarrer. La première fois, il télécharge le navigateur qui dessine les films : 130 Mo.", "Find it in the Start menu. The first time, it downloads the browser that draws the films: 130 MB.";
    PRET_MAJ: "La version {} est en place. Tes films, ta mémoire et tes réglages n'ont pas bougé.", "Version {} is in place. Your films, memory and settings have not moved.";
    OUVRIR: "Ouvrir Motion Studio", "Open Motion Studio";
    GARDES: "Tes propres fichiers sont gardés dans « fichiers-gardes », dans le dossier du programme : {}.", "Your own files are kept in “fichiers-gardes”, in the program folder: {}.";
    ARRETE: "Rien n'a été installé", "Nothing was installed";
    ARRETE_DIT: "Tu as annulé. Ton ordinateur est comme avant.", "You cancelled. Your computer is as it was.";
    RATE: "L'installation n'a pas abouti", "The installation did not finish";
    RATE_RETRAIT: "La désinstallation n'a pas abouti", "The removal did not finish";
    REESSAYER: "Réessayer", "Try again";
    RETOUR: "Retour", "Back";

    RETIRER: "Désinstaller Motion Studio", "Uninstall Motion Studio";
    RETIRER_DIT: "Tes films et ta mémoire restent dans Vidéos et Documents.", "Your films and memory stay in Videos and Documents.";
    TOUT: "Effacer aussi les réglages, les clés d'IA et les journaux", "Also erase the settings, AI keys and logs";
    TOUT_DIT: "Cela ne se rattrape pas.", "This cannot be undone.";
    RETIRE: "Motion Studio est désinstallé", "Motion Studio is uninstalled";
    RETIRE_DIT: "Tes films et ta mémoire sont toujours dans Vidéos et Documents.", "Your films and memory are still in Videos and Documents.";
    RESTE: "Tes propres fichiers sont restés dans son dossier : {}.", "Your own files stayed in its folder: {}.";

    PLEIN: "Il manque de la place sur ce disque : il faut {}.", "This disk is too full: {} are needed.";
    REFUSE: "Windows refuse d'écrire dans ce dossier. Choisis-en un autre.", "Windows does not allow writing in this folder. Choose another one.";
    OCCUPE: "Un fichier est utilisé par un autre programme. Ferme-le, puis réessaie.", "A file is used by another program. Close it, then try again.";
    NE_FERME_PAS: "Motion Studio ne se ferme pas. Clique sur « Quitter » dans son icône, près de l'heure, puis réessaie.", "Motion Studio does not close. Click “Quitter” in its icon, near the clock, then try again.";
    SANS_COLIS: "Ce fichier ne contient pas Motion Studio : télécharge-le de nouveau.", "This file does not contain Motion Studio: download it again.";
    SANS_FENETRE: "La page d'installation ne s'ouvre pas sur cet ordinateur. Lance ce fichier avec --silencieux pour installer sans elle.", "The setup page does not open on this computer. Run this file with --silencieux to install without it.";
    ABIME: "Le fichier d'installation est abîmé : télécharge-le de nouveau.", "The setup file is damaged: download it again.";
    RIEN_A_APPLIQUER: "Aucune mise à jour n'est prête dans ce dossier : Motion Studio reste comme il était.", "No update is ready in this folder: Motion Studio stays as it was.";
}

/// « 512 Mo », « 1,4 Go ».
pub fn poids(octets: u64) -> String {
    let anglais = ANGLAIS.load(Ordering::Relaxed);
    if octets >= 1_000_000_000 {
        let g = format!("{:.1}", octets as f64 / 1e9);
        if anglais {
            format!("{g} GB")
        } else {
            format!("{} Go", g.replace('.', ","))
        }
    } else {
        let unite = if anglais { "MB" } else { "Mo" };
        format!("{} {unite}", octets.div_ceil(1_000_000))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn both_languages_say_the_same_thing() {
        for Mot(fr, en) in TOUS {
            assert!(!fr.is_empty() && !en.is_empty());
            assert_eq!(fr.contains("{}"), en.contains("{}"), "{fr}");
            assert!(!fr.contains('\u{2014}') && !en.contains('\u{2014}'), "{fr}");
        }
    }
}
