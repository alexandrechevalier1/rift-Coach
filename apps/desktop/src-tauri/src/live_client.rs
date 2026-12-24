//! HTTPS client for Riot's Live Client Data API, which only exists on this
//! computer while a game is running.

use std::{error::Error, io, time::Duration};

use reqwest::{Certificate, blocking::Client};
use serde::Deserialize;
use serde_json::Value;

const BASE_URL: &str = "https://127.0.0.1:2999/liveclientdata";
/// Riot's public root certificate, embedded in the binary at build time.
const RIOT_ROOT: &[u8] = include_bytes!("../certs/riotgames.pem");

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GameStats {
    pub game_mode: String,
    pub game_time: f64,
    pub map_number: u32,
}

#[derive(Debug)]
pub enum LiveError {
    /// No game, or a game that is still loading.
    NotRunning,
    /// The game answered but something is wrong (TLS, unexpected format…).
    Failed(String),
}

pub struct LiveClient {
    http: Client,
}

impl LiveClient {
    pub fn new() -> Result<Self, String> {
        let root = Certificate::from_pem(RIOT_ROOT).map_err(|e| describe(&e))?;
        let http = Client::builder()
            // Trust Riot's certificate and nothing else. TLS checks stay on.
            .tls_certs_only([root])
            .https_only(true)
            // Never leave this computer, whatever the system proxy says.
            .no_proxy()
            .redirect(reqwest::redirect::Policy::none())
            .timeout(Duration::from_secs(3))
            .build()
            .map_err(|e| describe(&e))?;
        Ok(Self { http })
    }

    pub fn game_stats(&self) -> Result<GameStats, LiveError> {
        parse(&self.get("gamestats")?)
    }

    /// Full snapshot, used by the recorder only (about 100 times larger).
    pub fn all_game_data(&self) -> Result<Value, LiveError> {
        parse(&self.get("allgamedata")?)
    }

    fn get(&self, endpoint: &str) -> Result<String, LiveError> {
        let response = self
            .http
            .get(format!("{BASE_URL}/{endpoint}"))
            .send()
            .map_err(classify)?;
        // Error statuses are expected while the game is loading.
        if !response.status().is_success() {
            return Err(LiveError::NotRunning);
        }
        response.text().map_err(classify)
    }
}

fn parse<T: serde::de::DeserializeOwned>(text: &str) -> Result<T, LiveError> {
    serde_json::from_str(text).map_err(|e| LiveError::Failed(e.to_string()))
}

/// Tells "nobody is listening" apart from real problems. A refused TLS
/// certificate must be reported, not silently shown as "no game".
fn classify(error: reqwest::Error) -> LiveError {
    if error.is_timeout() || has_closed_connection(&error) {
        LiveError::NotRunning
    } else {
        LiveError::Failed(describe(&error))
    }
}

/// Rust errors are chained: each one may have a `source`, its deeper cause.
fn causes<'a>(error: &'a (dyn Error + 'static)) -> impl Iterator<Item = &'a (dyn Error + 'static)> {
    std::iter::successors(Some(error), |&current| current.source())
}

fn has_closed_connection(error: &(dyn Error + 'static)) -> bool {
    causes(error)
        .filter_map(|cause| cause.downcast_ref::<io::Error>())
        .any(|cause| {
            matches!(
                cause.kind(),
                io::ErrorKind::ConnectionRefused
                    | io::ErrorKind::ConnectionReset
                    | io::ErrorKind::ConnectionAborted
            )
        })
}

fn describe(error: &(dyn Error + 'static)) -> String {
    causes(error)
        .map(ToString::to_string)
        .collect::<Vec<_>>()
        .join(" → ")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_riot_root_certificate() {
        LiveClient::new().unwrap();
    }

    /// Extract of Riot's official sample (liveclientdata_sample.json).
    #[test]
    fn parses_official_sample() {
        let stats: GameStats = parse(
            r#"{"gameMode":"CLASSIC","gameTime":0.000000000,"mapName":"Map11","mapNumber":11,"mapTerrain":"Default"}"#,
        )
        .unwrap();
        assert_eq!(stats.game_mode, "CLASSIC");
        assert_eq!(stats.map_number, 11);
    }

    #[test]
    fn unexpected_format_is_reported() {
        assert!(matches!(
            parse::<GameStats>("{}"),
            Err(LiveError::Failed(_))
        ));
    }
}
