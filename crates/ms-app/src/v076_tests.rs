//! v0.7.6 internal unit tests for adaptive preview LOD and AI sidebar step summary.

use crate::discussion::{tool_group_summary, Bloc};
use crate::lecteur::{taille_pour, ModeApercu, QualiteApercu};

#[test]
fn adaptive_preview_uses_proxy_while_playing_or_scrubbing_and_hd_when_paused() {
    let native = [1920, 1080];

    // Auto + playing -> Proxy <= 640 long edge, even dimensions
    let (q_play, sz_play) = taille_pour(ModeApercu::Auto, true, false, native);
    assert_eq!(q_play, QualiteApercu::Proxy);
    assert!(sz_play[0].max(sz_play[1]) <= 640);
    assert_eq!(sz_play[0] % 2, 0);
    assert_eq!(sz_play[1] % 2, 0);

    // Auto + scrubbing -> Proxy
    let (q_scrub, sz_scrub) = taille_pour(ModeApercu::Auto, false, true, native);
    assert_eq!(q_scrub, QualiteApercu::Proxy);
    assert!(sz_scrub[0].max(sz_scrub[1]) <= 640);

    // Auto + paused/settled -> HD
    let (q_hd, sz_hd) = taille_pour(ModeApercu::Auto, false, false, native);
    assert_eq!(q_hd, QualiteApercu::Hd);
    assert_eq!(sz_hd, [1920, 1080]);

    // Explicit Proxy overrides paused state
    let (q_force_p, _) = taille_pour(ModeApercu::Proxy, false, false, native);
    assert_eq!(q_force_p, QualiteApercu::Proxy);

    // Explicit HD overrides playing state
    let (q_force_h, _) = taille_pour(ModeApercu::Hd, true, true, native);
    assert_eq!(q_force_h, QualiteApercu::Hd);
}

#[test]
fn tool_group_summary_counts_revealed_steps_and_never_says_worked_for_n_seconds() {
    let empty: Vec<Bloc> = vec![];
    let s_empty = tool_group_summary(&empty);
    assert!(!s_empty.to_lowercase().contains("worked for"));

    use ms_agents::{Etat, Genre};
    let steps = vec![
        Bloc::Pas {
            id: "1".into(),
            nom: "run_command".into(),
            genre: Genre::Lancer,
            etat: Etat::Fait,
            sujet: "echo hi".into(),
            rendu: "hi".into(),
            avec: String::new(),
            de: 1.0,
            a: Some(2.0),
            par: None,
        },
        Bloc::Pas {
            id: "2".into(),
            nom: "read_file".into(),
            genre: Genre::Lire,
            etat: Etat::Fait,
            sujet: "a.rs".into(),
            rendu: String::new(),
            avec: String::new(),
            de: 2.0,
            a: Some(2.5),
            par: None,
        },
        Bloc::Pas {
            id: "3".into(),
            nom: "edit_file".into(),
            genre: Genre::Ecrire,
            etat: Etat::Rate,
            sujet: "b.rs".into(),
            rendu: "err".into(),
            avec: String::new(),
            de: 2.5,
            a: Some(3.0),
            par: None,
        },
    ];
    let summary = tool_group_summary(&steps);
    assert!(
        !summary.to_lowercase().contains("worked for"),
        "summary must never say 'Worked for N seconds', got: {summary}"
    );
    assert!(
        summary.contains("1"),
        "summary should reflect step counts: {summary}"
    );
}
