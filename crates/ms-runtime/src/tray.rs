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

    // Procedural 16x16 RGBA icon: Black background, Blue frame, Green active core
    let mut rgba = vec![0u8; 16 * 16 * 4];
    for y in 0..16 {
        for x in 0..16 {
            let idx = (y * 16 + x) * 4;
            let (r, g, b, a) = if x == 0 || y == 0 || x == 15 || y == 15 {
                (59, 130, 246, 255) // Blue #3B82F6
            } else if (5..=10).contains(&x) && (5..=10).contains(&y) {
                (16, 185, 129, 255) // Green #10B981
            } else {
                (9, 10, 13, 255) // Black #090A0D
            };
            rgba[idx] = r;
            rgba[idx + 1] = g;
            rgba[idx + 2] = b;
            rgba[idx + 3] = a;
        }
    }

    let icon = Icon::from_rgba(rgba, 16, 16).expect("valid tray icon");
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
