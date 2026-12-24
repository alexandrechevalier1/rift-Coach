//! Follows the game: waiting → in game → over, and drives the windows.

use std::{
    thread,
    time::{Duration, Instant},
};

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};

use crate::{
    AppState,
    live_client::{GameStats, LiveClient, LiveError},
    overlay,
    recorder::Recorder,
    windows,
};

const IDLE_INTERVAL: Duration = Duration::from_secs(5);
const GAME_INTERVAL: Duration = Duration::from_secs(1);
const RECORD_INTERVAL: Duration = Duration::from_secs(10);
/// One failed request can be a hiccup. Three in a row mean the game is over.
const FAILURES_BEFORE_END: u32 = 3;
const SUMMONERS_RIFT: u32 = 11;

/// Sent to TypeScript as `{ kind: "inGame" }`, `{ kind: "error", message }`…
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum GameStatus {
    Waiting,
    InGame,
    Unsupported,
    Error { message: String },
}

struct Session {
    main_was_open: bool,
    failures: u32,
    recorder: Option<Recorder>,
    last_record: Option<Instant>,
}

pub fn run(app: AppHandle) {
    let client = match LiveClient::new() {
        Ok(client) => client,
        Err(message) => return set_status(&app, GameStatus::Error { message }),
    };
    let mut session: Option<Session> = None;

    loop {
        let started = Instant::now();
        let interval = match fetch(&app, &client, session.as_mut()) {
            Ok(stats) => on_stats(&app, &mut session, &stats),
            Err(error) => on_failure(&app, &mut session, error),
        };
        // Measured from the start of the request, so its duration is not added.
        thread::sleep(interval.saturating_sub(started.elapsed()));
    }
}

/// One request per call, never two: when a recording is due, the full snapshot
/// replaces the small one.
fn fetch(
    app: &AppHandle,
    client: &LiveClient,
    session: Option<&mut Session>,
) -> Result<GameStats, LiveError> {
    let state = app.state::<AppState>();
    let recording = state.settings.lock().unwrap().recorder
        && *state.status.lock().unwrap() == GameStatus::InGame;
    let Some(session) = session.filter(|_| recording) else {
        return client.game_stats();
    };
    if session
        .last_record
        .is_some_and(|at| at.elapsed() < RECORD_INTERVAL)
    {
        return client.game_stats();
    }

    let snapshot = client.all_game_data()?;
    session.last_record = Some(Instant::now());
    let stats = serde_json::from_value(snapshot["gameData"].clone())
        .map_err(|e| LiveError::Failed(e.to_string()))?;
    if session.recorder.is_none() {
        session.recorder = Recorder::create(app).map_err(log_error).ok();
    }
    if let Some(recorder) = &mut session.recorder {
        let _ = recorder.write(snapshot).map_err(log_error);
    }
    Ok(stats)
}

fn on_stats(app: &AppHandle, session: &mut Option<Session>, stats: &GameStats) -> Duration {
    match session {
        Some(current) => current.failures = 0,
        None => {
            *session = Some(Session {
                main_was_open: windows::close_main(app),
                failures: 0,
                recorder: None,
                last_record: None,
            });
            windows::set_background_mode(app, true);
        }
    }

    let test_mode = app.state::<AppState>().settings.lock().unwrap().test_mode;
    if !is_supported(stats, test_mode) {
        overlay::close(app);
        set_status(app, GameStatus::Unsupported);
        return IDLE_INTERVAL;
    }
    let _ = overlay::open(app).map_err(log_error);
    set_status(app, GameStatus::InGame);
    let _ = app.emit_to(overlay::LABEL, "game-tick", stats.game_time);
    next_poll(stats.game_time)
}

fn on_failure(app: &AppHandle, session: &mut Option<Session>, error: LiveError) -> Duration {
    if let Some(current) = session {
        current.failures += 1;
        if current.failures < FAILURES_BEFORE_END {
            return GAME_INTERVAL;
        }
        overlay::close(app);
        windows::set_background_mode(app, false);
        if current.main_was_open {
            let _ = windows::open_main(app, false).map_err(log_error);
        }
        *session = None;
    }
    set_status(
        app,
        match error {
            LiveError::NotRunning => GameStatus::Waiting,
            LiveError::Failed(message) => GameStatus::Error { message },
        },
    );
    IDLE_INTERVAL
}

/// Test mode accepts any mode on Summoner's Rift, Practice Tool included.
fn is_supported(stats: &GameStats, test_mode: bool) -> bool {
    stats.map_number == SUMMONERS_RIFT && (test_mode || stats.game_mode == "CLASSIC")
}

/// Delay between two requests: one second, never less.
///
/// The clock only shows whole seconds. Reading it right when the second changes
/// would sometimes skip or repeat one. So when we are too close to that moment,
/// we wait a little longer once, to land about 0.3 s after it.
fn next_poll(game_time: f64) -> Duration {
    let phase = game_time.rem_euclid(1.0);
    if (0.1..=0.6).contains(&phase) {
        GAME_INTERVAL
    } else {
        GAME_INTERVAL + Duration::from_secs_f64((1.3 - phase).rem_euclid(1.0))
    }
}

fn set_status(app: &AppHandle, next: GameStatus) {
    let state = app.state::<AppState>();
    let mut status = state.status.lock().unwrap();
    if *status == next {
        return;
    }
    *status = next;
    // Release the lock first: the window reads the status when it gets the event.
    drop(status);
    let _ = app.emit_to(windows::MAIN, "game-status", ());
}

fn log_error(error: impl std::fmt::Display) {
    eprintln!("{error}");
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stats(mode: &str, map: u32) -> GameStats {
        GameStats {
            game_mode: mode.into(),
            game_time: 0.0,
            map_number: map,
        }
    }

    #[test]
    fn only_summoners_rift_classic_is_supported() {
        assert!(is_supported(&stats("CLASSIC", 11), false));
        assert!(!is_supported(&stats("PRACTICETOOL", 11), false));
        assert!(!is_supported(&stats("ARAM", 12), false));
    }

    #[test]
    fn test_mode_accepts_other_modes_but_not_other_maps() {
        assert!(is_supported(&stats("PRACTICETOOL", 11), true));
        assert!(!is_supported(&stats("ARAM", 12), true));
    }

    #[test]
    fn polls_at_most_once_per_second_and_aligns_after_the_tick() {
        for step in 0..1000 {
            let game_time = 100.0 + f64::from(step) / 1000.0;
            let delay = next_poll(game_time);
            assert!(delay >= GAME_INTERVAL);
            let landing = (game_time + delay.as_secs_f64()).rem_euclid(1.0);
            assert!(
                (0.09..=0.61).contains(&landing),
                "{game_time} lands at {landing}"
            );
        }
    }

    #[test]
    fn status_matches_the_typescript_type() {
        let json = serde_json::to_string(&GameStatus::InGame).unwrap();
        assert_eq!(json, r#"{"kind":"inGame"}"#);
        let json = serde_json::to_string(&GameStatus::Error {
            message: "x".into(),
        })
        .unwrap();
        assert_eq!(json, r#"{"kind":"error","message":"x"}"#);
    }
}
