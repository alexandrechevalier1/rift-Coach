//! System-wide shortcuts. They are only listened to: nothing is ever sent to
//! the game.

use tauri::{AppHandle, Manager};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};

use crate::{AppState, overlay};

/// A plain function taking the app: what a shortcut runs.
type Action = fn(&AppHandle);

pub fn register(app: &AppHandle) {
    let state = app.state::<AppState>();
    let settings = state.settings.lock().unwrap().clone();
    let shortcuts: [(String, Action); 2] = [
        (settings.toggle_shortcut, overlay::toggle_visible),
        (settings.move_shortcut, overlay::toggle_move_mode),
    ];
    for (keys, action) in shortcuts {
        let result = app
            .global_shortcut()
            .on_shortcut(keys.as_str(), move |app, _, event| {
                // The event fires on press and on release: react once.
                if event.state == ShortcutState::Pressed {
                    action(app);
                }
            });
        if result.is_err() {
            state.shortcut_errors.lock().unwrap().push(keys);
        }
    }
}
