//! The icon near the clock.

use crate::bureau::{montre, Bureau, Ordre};
use ms_core::langue::l;

/// The main thread: it waits near the clock, and becomes the window when one is wanted.
pub fn mene(b: &Bureau, recu: &std::sync::mpsc::Receiver<Ordre>, url: &str) {
    use tray_icon::menu::{Menu, MenuEvent, MenuItem};
    use tray_icon::{Icon, MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        DispatchMessageW, GetMessageW, TranslateMessage, MSG,
    };

    let noms = || {
        [
            l("Ouvrir Motion Studio", "Open Motion Studio"),
            l("Ouvrir l’ancien portail", "Open the former portal"),
            l("Quitter", "Quit"),
        ]
    };
    let lignes = noms().map(|n| MenuItem::new(n, true, None));
    let ids = lignes.each_ref().map(|i| i.id().clone());
    let menu = Menu::new();
    for i in &lignes {
        let _ = menu.append(i);
    }
    // The window pumps the messages of this thread while it is open, so the menu answers then too.
    let (bureau, adresse) = (b.clone(), url.to_owned());
    MenuEvent::set_event_handler(Some(move |e: MenuEvent| {
        match ids.iter().position(|i| *i == e.id) {
            Some(0) => bureau.donne(Ordre::Ouvre),
            Some(1) => crate::open_browser(&adresse),
            Some(2) => bureau.donne(Ordre::Quitte),
            _ => {}
        }
    }));
    let bureau = b.clone();
    TrayIconEvent::set_event_handler(Some(move |e: TrayIconEvent| {
        if let TrayIconEvent::Click {
            button: MouseButton::Left,
            button_state: MouseButtonState::Up,
            ..
        } = e
        {
            bureau.donne(Ordre::Ouvre);
        }
    }));

    // The mark of the portal (portail/public/favicon.svg), drawn once in 32 × 32 points.
    let rgba = include_bytes!("icone-32.rgba").to_vec();
    let icon = Icon::from_rgba(rgba, 32, 32).expect("valid tray icon");
    let _tray = TrayIconBuilder::new()
        .with_menu(Box::new(menu))
        .with_menu_on_left_click(false)
        .with_tooltip("Motion Studio")
        .with_icon(icon)
        .build()
        .expect("build Windows tray icon");

    let mut moteur = None;
    loop {
        while let Ok(o) = recu.try_recv() {
            let veut = match o {
                Ordre::Pret { moteur: m, ouvre } => {
                    moteur = Some(*m);
                    ouvre
                }
                Ordre::Ouvre => true,
                Ordre::Quitte => return,
            };
            if let Some(m) = moteur.as_ref().filter(|_| veut) {
                montre(b, m, url);
            }
            // The language may have been chosen in the window.
            for (i, n) in lignes.iter().zip(noms()) {
                i.set_text(n);
            }
        }
        // SAFETY: `msg` is a plain structure, filled by the call that waits for it.
        unsafe {
            let mut msg: MSG = std::mem::zeroed();
            // The end of a window can leave a « quit » behind: only an order ends this thread.
            if GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
    }
}

pub fn ce_fil() -> u32 {
    // SAFETY: it only reads the number of the thread.
    unsafe { windows_sys::Win32::System::Threading::GetCurrentThreadId() }
}
/// Wakes the thread that waits for a message.
pub fn reveille(fil: u32) {
    use windows_sys::Win32::UI::WindowsAndMessaging::{PostThreadMessageW, WM_NULL};
    // SAFETY: an empty message, that nobody has to answer.
    unsafe { PostThreadMessageW(fil, WM_NULL, 0, 0) };
}
/// The installer asks the program to leave through this name, whether a window is open or not: see `ferme` in `ms-colis`.
pub fn ecoute_la_fin(b: Bureau) {
    use windows_sys::Win32::System::Threading::{CreateEventW, WaitForSingleObject, INFINITE};
    let nom: Vec<u16> = format!("Local\\MotionStudio.Quitte.{}\0", std::process::id())
        .encode_utf16()
        .collect();
    std::thread::spawn(move || {
        // SAFETY: the name ends with zero and lives during the call; the handle is kept as long as the program.
        let fin = unsafe {
            let e = CreateEventW(std::ptr::null(), 1, 0, nom.as_ptr());
            !e.is_null() && WaitForSingleObject(e, INFINITE) == 0
        };
        if fin {
            b.donne(Ordre::Quitte);
        }
    });
}
/// The window of the first program may come forward: Windows allows it only to whom the person has just called.
pub fn laisse_passer() {
    use windows_sys::Win32::UI::WindowsAndMessaging::{AllowSetForegroundWindow, ASFW_ANY};
    // SAFETY: no pointer is given.
    unsafe { AllowSetForegroundWindow(ASFW_ANY) };
}

/// The program has no console: what stops it is said in a window.
pub fn say_error(text: &str) {
    use windows_sys::Win32::UI::WindowsAndMessaging::{MessageBoxW, MB_ICONERROR, MB_OK};
    let wide = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<u16>>();
    let (text, title) = (wide(text), wide("Motion Studio"));
    unsafe {
        MessageBoxW(
            std::ptr::null_mut(),
            text.as_ptr(),
            title.as_ptr(),
            MB_OK | MB_ICONERROR,
        );
    }
}
