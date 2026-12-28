#[cfg(target_os = "windows")]
pub fn run_tray(url: String, shutdown_tx: tokio::sync::watch::Sender<bool>) {
    use std::process::Command;
    use tray_icon::menu::{Menu, MenuEvent, MenuItem};
    use tray_icon::{Icon, TrayIconBuilder};
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        DispatchMessageW, GetMessageW, PostQuitMessage, TranslateMessage, MSG,
    };

    let open_item = MenuItem::new("Ouvrir le portail", true, None);
    let quit_item = MenuItem::new("Quitter", true, None);
    let open_id = open_item.id().clone();
    let quit_id = quit_item.id().clone();

    let menu = Menu::new();
    let _ = menu.append(&open_item);
    let _ = menu.append(&quit_item);

    // The mark of the portal (portail/public/favicon.svg), drawn once in 32 × 32 points.
    let rgba = include_bytes!("icone-32.rgba").to_vec();
    let icon = Icon::from_rgba(rgba, 32, 32).expect("valid tray icon");
    let _tray = TrayIconBuilder::new()
        .with_menu(Box::new(menu))
        .with_tooltip("Motion Studio")
        .with_icon(icon)
        .build()
        .expect("build Windows tray icon");

    let menu_rx = MenuEvent::receiver();

    unsafe {
        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, std::ptr::null_mut(), 0, 0) > 0 {
            TranslateMessage(&msg);
            DispatchMessageW(&msg);

            while let Ok(event) = menu_rx.try_recv() {
                if event.id == open_id {
                    let _ = Command::new("explorer").arg(&url).spawn();
                } else if event.id == quit_id {
                    let _ = shutdown_tx.send(true);
                    PostQuitMessage(0);
                }
            }
        }
    }
}

/// The program has no console: what stops it is said in a window.
#[cfg(target_os = "windows")]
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
