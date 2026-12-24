// Release builds on Windows: do not open a console next to the app.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod game_watcher;
mod hotkeys;
mod live_client;
mod overlay;
mod recorder;
mod settings;
mod windows;

use std::sync::Mutex;
use std::sync::atomic::AtomicBool;

use serde::Serialize;
use tauri::{AppHandle, Manager, RunEvent, State};

use game_watcher::GameStatus;
use settings::{Settings, SettingsPatch};

/// Data shared by every thread. `Mutex` guarantees that only one thread at a
/// time touches the value: `.lock().unwrap()` waits for its turn.
pub struct AppState {
    pub settings: Mutex<Settings>,
    pub status: Mutex<GameStatus>,
    pub shortcut_errors: Mutex<Vec<String>>,
    /// The player hid the overlay with the shortcut.
    pub overlay_hidden: AtomicBool,
    /// The overlay is being moved: it catches clicks.
    pub overlay_moving: AtomicBool,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct StateForUi {
    settings: Settings,
    status: GameStatus,
    shortcut_errors: Vec<String>,
}

/// `#[tauri::command]` makes a function callable from TypeScript with `invoke`.
#[tauri::command]
fn get_state(state: State<AppState>) -> StateForUi {
    StateForUi {
        settings: state.settings.lock().unwrap().clone(),
        status: state.status.lock().unwrap().clone(),
        shortcut_errors: state.shortcut_errors.lock().unwrap().clone(),
    }
}

/// Returning `Err(text)` rejects the promise on the TypeScript side.
#[tauri::command]
fn update_settings(
    app: AppHandle,
    state: State<AppState>,
    patch: SettingsPatch,
) -> Result<Settings, String> {
    let mut settings = state.settings.lock().unwrap();
    let mut next = settings.clone();
    next.apply(patch);
    next.save(&app)?;
    *settings = next.clone();
    Ok(next)
}

fn main() {
    tauri::Builder::default()
        // Must stay the first plugin. When the app is started a second time, the
        // new copy exits and this code runs in the copy that is already open.
        .plugin(tauri_plugin_single_instance::init(|app, _args, _folder| {
            let app = app.clone();
            // Windows does not allow creating a web page while it is delivering
            // this kind of message, hence the separate thread.
            std::thread::spawn(move || {
                let _ = windows::open_main(&app, true);
            });
        }))
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .invoke_handler(tauri::generate_handler![get_state, update_settings])
        .setup(|app| {
            let handle = app.handle().clone();
            app.manage(AppState {
                settings: Mutex::new(Settings::load(&handle)),
                status: Mutex::new(GameStatus::Waiting),
                shortcut_errors: Mutex::new(Vec::new()),
                overlay_hidden: AtomicBool::new(false),
                overlay_moving: AtomicBool::new(false),
            });
            hotkeys::register(&handle);
            windows::create_tray(&handle)?;
            windows::open_main(&handle, true)?;
            // The watcher has its own thread: a slow request never blocks the UI.
            std::thread::spawn(move || game_watcher::run(handle));
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("failed to start the app")
        .run(|_app, event| {
            // `code: None` means "the last window was closed". The app must stay
            // in the tray. The Quit menu calls `exit(0)`, which sets a code.
            if let RunEvent::ExitRequested {
                code: None, api, ..
            } = event
            {
                api.prevent_exit();
            }
        });
}
