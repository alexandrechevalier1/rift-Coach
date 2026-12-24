//! Development tool, off by default. Saves snapshots of the Live Client Data API
//! (one JSON object per line) with every player name replaced by an alias.

use std::{
    collections::HashMap,
    fs::{self, File},
    io::Write,
    time::{SystemTime, UNIX_EPOCH},
};

use serde_json::Value;
use tauri::{AppHandle, Manager};

pub struct Recorder {
    file: File,
}

impl Recorder {
    pub fn create(app: &AppHandle) -> Result<Self, String> {
        let folder = app
            .path()
            .app_data_dir()
            .map_err(|e| e.to_string())?
            .join("recordings");
        fs::create_dir_all(&folder).map_err(|e| e.to_string())?;
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|e| e.to_string())?;
        let path = folder.join(format!("{}.jsonl", now.as_secs()));
        let file = File::create(path).map_err(|e| e.to_string())?;
        Ok(Self { file })
    }

    pub fn write(&mut self, mut snapshot: Value) -> Result<(), String> {
        anonymize(&mut snapshot);
        writeln!(self.file, "{snapshot}").map_err(|e| e.to_string())
    }
}

/// Players keep the same alias during a game: the API lists them in a fixed
/// order. To be confirmed on a real recording.
pub fn anonymize(snapshot: &mut Value) {
    let mut aliases = HashMap::new();
    for (index, player) in snapshot["allPlayers"]
        .as_array()
        .into_iter()
        .flatten()
        .enumerate()
    {
        let alias = format!("Player{}", index + 1);
        for key in ["riotIdGameName", "summonerName", "riotId"] {
            if let Some(name) = player[key].as_str().filter(|name| !name.is_empty()) {
                aliases.insert(name.to_owned(), alias.clone());
                // "Name#TAG": events may only contain the part before the "#".
                if let Some((short, _)) = name.split_once('#') {
                    aliases.insert(short.to_owned(), alias.clone());
                }
            }
        }
    }
    replace_names(snapshot, "", &aliases);
}

/// Walks through the whole JSON tree, calling itself on nested values.
fn replace_names(value: &mut Value, key: &str, aliases: &HashMap<String, String>) {
    match value {
        Value::Object(fields) => {
            for (key, field) in fields.iter_mut() {
                replace_names(field, key, aliases);
            }
        }
        Value::Array(items) => {
            for item in items {
                replace_names(item, key, aliases);
            }
        }
        Value::String(text) => match key {
            // A player may be named after their champion: keep the champion.
            "championName" => {}
            "riotIdTagLine" => *text = "ANON".into(),
            _ => {
                if let Some(alias) = aliases.get(text.as_str()) {
                    *text = alias.clone();
                } else if matches!(key, "riotId" | "riotIdGameName" | "summonerName") {
                    // Unknown name in a field that always holds one: hide it too.
                    *text = "Unknown".into();
                }
            }
        },
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn removes_every_player_name() {
        let mut snapshot = json!({
            "activePlayer": { "riotId": "Alice#EUW", "riotIdTagLine": "EUW" },
            "allPlayers": [
                { "championName": "Annie", "riotId": "Alice#EUW", "riotIdGameName": "Alice",
                  "riotIdTagLine": "EUW", "summonerName": "Alice#EUW" },
                { "championName": "Garen", "riotId": "Garen#123", "riotIdGameName": "Garen",
                  "riotIdTagLine": "123", "summonerName": "Garen#123" }
            ],
            "events": { "Events": [
                { "EventName": "ChampionKill", "KillerName": "Alice", "VictimName": "Garen",
                  "Assisters": ["Alice"] },
                { "EventName": "TurretKilled", "KillerName": "Minion_T100" }
            ]}
        });
        anonymize(&mut snapshot);

        let text = snapshot.to_string();
        assert!(!text.contains("Alice") && !text.contains("EUW") && !text.contains("123"));
        assert_eq!(snapshot["activePlayer"]["riotId"], "Player1");
        assert_eq!(snapshot["allPlayers"][1]["championName"], "Garen");
        assert_eq!(snapshot["events"]["Events"][0]["VictimName"], "Player2");
        assert_eq!(snapshot["events"]["Events"][0]["Assisters"][0], "Player1");
        assert_eq!(snapshot["events"]["Events"][1]["KillerName"], "Minion_T100");
    }
}
