//! System-wide shortcuts. They are only listened to: nothing is ever sent to
//! the game.

use tauri::{AppHandle, Manager};
use tauri_plugin_global_shortcut::Shortcut;

use crate::{AppState, overlay};

/// A plain function taking the app: what a shortcut runs.
type Action = fn(&AppHandle);

pub fn register(app: &AppHandle) {
    let state = app.state::<AppState>();
    let settings = state.settings.lock().unwrap().clone();
    let wanted: [(String, Action); 2] = [
        (settings.toggle_shortcut, overlay::toggle_visible),
        (settings.move_shortcut, overlay::toggle_move_mode),
    ];

    let mut shortcuts = Vec::new();
    for (text, action) in wanted {
        // `parse` turns "Ctrl+Shift+F9" into a list of modifiers and a key.
        match text.parse::<Shortcut>() {
            Ok(shortcut) => shortcuts.push((text, shortcut, action)),
            Err(_) => state.shortcut_errors.lock().unwrap().push(text),
        }
    }
    for text in platform::listen(app, shortcuts) {
        state.shortcut_errors.lock().unwrap().push(text);
    }
}

/// Windows: League of Legends blocks the shortcuts that other apps reserve while
/// it has the focus (seen in a real game on 2026-12-24). So we look at the state
/// of the shortcut's own keys instead. This reads nothing else, installs no
/// hook, and only runs while the overlay is open.
#[cfg(target_os = "windows")]
mod platform {
    use std::{thread, time::Duration};

    use tauri::{AppHandle, Manager};
    use tauri_plugin_global_shortcut::{Code, Modifiers, Shortcut};

    use super::Action;
    use crate::overlay;

    /// Short enough not to miss a quick press.
    const POLL_INTERVAL: Duration = Duration::from_millis(25);
    const IDLE_INTERVAL: Duration = Duration::from_millis(500);

    // Windows' numbers for the modifier keys.
    const SHIFT: i32 = 0x10;
    const CONTROL: i32 = 0x11;
    const ALT: i32 = 0x12;

    // Declares a function that already exists in Windows (user32.dll).
    #[link(name = "user32")]
    unsafe extern "system" {
        fn GetAsyncKeyState(key: i32) -> i16;
    }

    fn is_down(key: i32) -> bool {
        // `unsafe` because Rust cannot check foreign functions. This one only
        // takes a number and returns a number. A negative result means "down".
        unsafe { GetAsyncKeyState(key) < 0 }
    }

    /// Returns the shortcuts that cannot be used.
    pub fn listen(app: &AppHandle, wanted: Vec<(String, Shortcut, Action)>) -> Vec<String> {
        let mut errors = Vec::new();
        let mut shortcuts = Vec::new();
        for (text, shortcut, action) in wanted {
            match key_number(shortcut.key) {
                Some(key) => shortcuts.push((shortcut.mods, key, action, false)),
                None => errors.push(text),
            }
        }

        let app = app.clone();
        thread::spawn(move || {
            loop {
                if app.get_webview_window(overlay::LABEL).is_none() {
                    thread::sleep(IDLE_INTERVAL);
                    continue;
                }
                for (modifiers, key, action, was_pressed) in &mut shortcuts {
                    let pressed = is_pressed(*modifiers, *key, is_down);
                    // React once per press, not as long as the keys are held.
                    if pressed && !*was_pressed {
                        action(&app);
                    }
                    *was_pressed = pressed;
                }
                thread::sleep(POLL_INTERVAL);
            }
        });
        errors
    }

    /// The modifiers must match exactly: Ctrl+Alt+Shift+F9 is not Ctrl+Shift+F9.
    fn is_pressed(modifiers: Modifiers, key: i32, is_down: impl Fn(i32) -> bool) -> bool {
        is_down(key)
            && is_down(CONTROL) == modifiers.contains(Modifiers::CONTROL)
            && is_down(SHIFT) == modifiers.contains(Modifiers::SHIFT)
            && is_down(ALT) == modifiers.contains(Modifiers::ALT)
    }

    /// Windows' number for a key. Supported: F1 to F12, letters and digits.
    fn key_number(code: Code) -> Option<i32> {
        let name = code.to_string();
        if let Some(number) = name.strip_prefix('F').and_then(|n| n.parse::<i32>().ok()) {
            return (1..=12).contains(&number).then_some(0x6F + number);
        }
        let character = name
            .strip_prefix("Key")
            .or_else(|| name.strip_prefix("Digit"))?;
        // Windows uses the character's own code for letters and digits.
        character.bytes().next().map(i32::from)
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn finds_key_numbers() {
            assert_eq!(key_number(Code::F9), Some(0x78));
            assert_eq!(key_number(Code::F10), Some(0x79));
            assert_eq!(key_number(Code::KeyA), Some(0x41));
            assert_eq!(key_number(Code::Digit1), Some(0x31));
            assert_eq!(key_number(Code::Space), None);
        }

        #[test]
        fn modifiers_must_match_exactly() {
            let shortcut: Shortcut = "Ctrl+Shift+F9".parse().unwrap();
            let pressed = |down: &[i32]| is_pressed(shortcut.mods, 0x78, |key| down.contains(&key));
            assert!(pressed(&[CONTROL, SHIFT, 0x78]));
            assert!(!pressed(&[CONTROL, 0x78]));
            assert!(!pressed(&[CONTROL, SHIFT]));
            assert!(!pressed(&[CONTROL, SHIFT, ALT, 0x78]));
        }
    }
}

/// Elsewhere: the system's own shortcuts. NOT TESTED YET above the game on macOS.
#[cfg(not(target_os = "windows"))]
mod platform {
    use tauri::AppHandle;
    use tauri_plugin_global_shortcut::{GlobalShortcutExt, Shortcut, ShortcutState};

    use super::Action;

    /// Returns the shortcuts that another app already uses.
    pub fn listen(app: &AppHandle, wanted: Vec<(String, Shortcut, Action)>) -> Vec<String> {
        let mut errors = Vec::new();
        for (text, shortcut, action) in wanted {
            let result = app
                .global_shortcut()
                .on_shortcut(shortcut, move |app, _, event| {
                    // The event fires on press and on release: react once.
                    if event.state == ShortcutState::Pressed {
                        action(app);
                    }
                });
            if result.is_err() {
                errors.push(text);
            }
        }
        errors
    }
}
