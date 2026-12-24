//! The overlay: a normal transparent window placed above the game. It does not
//! touch the game process in any way.

use std::sync::atomic::Ordering;

use tauri::{
    AppHandle, Emitter, Manager, PhysicalPosition, WebviewUrl, WebviewWindow, WebviewWindowBuilder,
};

use crate::AppState;

pub const LABEL: &str = "overlay";
const WIDTH: f64 = 140.0;
const HEIGHT: f64 = 56.0;

/// Does nothing if the overlay is already open.
pub fn open(app: &AppHandle) -> tauri::Result<()> {
    if app.get_webview_window(LABEL).is_some() {
        return Ok(());
    }
    let state = app.state::<AppState>();
    state.overlay_moving.store(false, Ordering::Relaxed);

    let window = WebviewWindowBuilder::new(app, LABEL, WebviewUrl::App("overlay.html".into()))
        .title("Rift Coach overlay")
        .inner_size(WIDTH, HEIGHT)
        .position(24.0, 24.0)
        .transparent(true)
        .decorations(false)
        .shadow(false)
        .resizable(false)
        .maximizable(false)
        .always_on_top(true)
        .visible_on_all_workspaces(true)
        .skip_taskbar(true)
        // The game must keep the keyboard focus.
        .focused(false)
        .focusable(false)
        // Shown below, once clicks go through it and it is in the right place.
        .visible(false)
        .build()?;

    window.set_ignore_cursor_events(true)?;
    let saved = state.settings.lock().unwrap().overlay_position;
    if let Some((x, y)) = saved
        && is_on_a_screen(&window, x, y)
    {
        window.set_position(PhysicalPosition::new(x, y))?;
    }
    #[cfg(target_os = "macos")]
    float_above_fullscreen(&window)?;

    if !state.overlay_hidden.load(Ordering::Relaxed) {
        window.show()?;
    }
    Ok(())
}

pub fn close(app: &AppHandle) {
    if let Some(window) = app.get_webview_window(LABEL) {
        save_position_if_moving(app, &window);
        let _ = window.destroy();
    }
}

pub fn toggle_visible(app: &AppHandle) {
    let Some(window) = app.get_webview_window(LABEL) else {
        return;
    };
    // `fetch_xor(true)` flips the flag and returns its previous value.
    let was_hidden = app
        .state::<AppState>()
        .overlay_hidden
        .fetch_xor(true, Ordering::Relaxed);
    let _ = if was_hidden {
        window.show()
    } else {
        window.hide()
    };
}

/// In move mode the overlay catches clicks and can be dragged with the mouse.
pub fn toggle_move_mode(app: &AppHandle) {
    let Some(window) = app.get_webview_window(LABEL) else {
        return;
    };
    save_position_if_moving(app, &window);
    let moving = !app
        .state::<AppState>()
        .overlay_moving
        .fetch_xor(true, Ordering::Relaxed);
    let _ = window.set_ignore_cursor_events(!moving);
    let _ = app.emit_to(LABEL, "move-mode", moving);
}

fn save_position_if_moving(app: &AppHandle, window: &WebviewWindow) {
    let state = app.state::<AppState>();
    if !state.overlay_moving.load(Ordering::Relaxed) {
        return;
    }
    let Ok(position) = window.outer_position() else {
        return;
    };
    let mut settings = state.settings.lock().unwrap();
    settings.overlay_position = Some((position.x, position.y));
    if let Err(error) = settings.save(app) {
        eprintln!("{error}");
    }
}

/// A saved position may belong to a screen that is no longer plugged in.
fn is_on_a_screen(window: &WebviewWindow, x: i32, y: i32) -> bool {
    window
        .available_monitors()
        .unwrap_or_default()
        .iter()
        .any(|monitor| {
            let (origin, size) = (monitor.position(), monitor.size());
            let inside = |value: i32, start: i32, length: u32| {
                value >= start && i64::from(value) < i64::from(start) + i64::from(length)
            };
            inside(x, origin.x, size.width) && inside(y, origin.y, size.height)
        })
}

/// macOS gives a full-screen game its own desktop ("Space"). Two native settings
/// are needed to appear there, and Tauri does not expose them both.
/// NOT TESTED YET: must be checked on the MacBook M1.
#[cfg(target_os = "macos")]
fn float_above_fullscreen(window: &WebviewWindow) -> tauri::Result<()> {
    use objc2_app_kit::{NSScreenSaverWindowLevel, NSWindow, NSWindowCollectionBehavior};

    let target = window.clone();
    // macOS only allows window changes from the main thread.
    window.run_on_main_thread(move || {
        let Ok(pointer) = target.ns_window() else {
            return;
        };
        // `unsafe`: the compiler cannot check this raw pointer. Tauri guarantees
        // that it is the NSWindow of `target`, which is alive in this closure.
        let native = unsafe { &*pointer.cast::<NSWindow>() };
        native.setLevel(unsafe { NSScreenSaverWindowLevel });
        native.setCollectionBehavior(
            NSWindowCollectionBehavior::CanJoinAllSpaces
                | NSWindowCollectionBehavior::FullScreenAuxiliary
                | NSWindowCollectionBehavior::Stationary
                | NSWindowCollectionBehavior::IgnoresCycle,
        );
    })
}
