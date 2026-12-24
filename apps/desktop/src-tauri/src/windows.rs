//! Main window and tray icon.

use serde_json::Value;
use tauri::{
    AppHandle, Manager, WebviewUrl, WebviewWindowBuilder,
    menu::{Menu, MenuItem},
    tray::TrayIconBuilder,
};

pub const MAIN: &str = "main";

pub fn open_main(app: &AppHandle, focused: bool) -> tauri::Result<()> {
    if let Some(window) = app.get_webview_window(MAIN) {
        window.unminimize()?;
        window.show()?;
        return window.set_focus();
    }
    WebviewWindowBuilder::new(app, MAIN, WebviewUrl::App("index.html".into()))
        .title("Rift Coach")
        .inner_size(720.0, 760.0)
        .focused(focused)
        .build()?;
    Ok(())
}

/// Destroys the window to free its memory. Returns whether it was open.
pub fn close_main(app: &AppHandle) -> bool {
    match app.get_webview_window(MAIN) {
        Some(window) => window.destroy().is_ok(),
        None => false,
    }
}

/// macOS: hides the Dock icon during a game so the app cannot take the focus.
#[cfg(target_os = "macos")]
pub fn set_background_mode(app: &AppHandle, background: bool) {
    let policy = if background {
        tauri::ActivationPolicy::Accessory
    } else {
        tauri::ActivationPolicy::Regular
    };
    let _ = app.set_activation_policy(policy);
}

#[cfg(not(target_os = "macos"))]
pub fn set_background_mode(_app: &AppHandle, _background: bool) {}

/// The tray menu lives outside the web pages, so it reads the same translation
/// file directly. `include_str!` embeds it at build time.
fn translate(key: &str) -> String {
    let texts: Value = serde_json::from_str(include_str!("../../src/i18n/fr.json"))
        .expect("fr.json is checked by the tests");
    texts[key].as_str().unwrap_or(key).to_owned()
}

pub fn create_tray(app: &AppHandle) -> tauri::Result<()> {
    let open = MenuItem::with_id(app, "open", translate("tray.open"), true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", translate("tray.quit"), true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&open, &quit])?;

    let mut tray = TrayIconBuilder::new()
        .tooltip("Rift Coach")
        .menu(&menu)
        .on_menu_event(|app, event| match event.id.as_ref() {
            "open" => {
                let _ = open_main(app, true);
            }
            "quit" => app.exit(0),
            _ => {}
        });
    if let Some(icon) = app.default_window_icon() {
        tray = tray.icon(icon.clone());
    }
    tray.build(app)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tray_texts_exist() {
        assert_eq!(translate("tray.open"), "Ouvrir");
        assert_eq!(translate("tray.quit"), "Quitter");
    }
}
