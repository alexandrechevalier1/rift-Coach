//! User settings, stored as JSON in the app's configuration folder.

use std::{fs, path::PathBuf};

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Manager};

/// `serde(default)`: a field missing from an older file gets its default value,
/// so adding a setting never breaks an existing installation.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    pub borderless_notice_seen: bool,
    pub test_mode: bool,
    pub recorder: bool,
    pub toggle_shortcut: String,
    pub move_shortcut: String,
    /// Top-left corner of the overlay, in physical pixels.
    pub overlay_position: Option<(i32, i32)>,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            borderless_notice_seen: false,
            test_mode: false,
            recorder: false,
            toggle_shortcut: "Ctrl+Shift+F9".into(),
            move_shortcut: "Ctrl+Shift+F10".into(),
            overlay_position: None,
        }
    }
}

/// What the main window may change. `None` means "leave as is".
#[derive(Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SettingsPatch {
    borderless_notice_seen: Option<bool>,
    test_mode: Option<bool>,
    recorder: Option<bool>,
}

impl Settings {
    pub fn apply(&mut self, patch: SettingsPatch) {
        if let Some(value) = patch.borderless_notice_seen {
            self.borderless_notice_seen = value;
        }
        if let Some(value) = patch.test_mode {
            self.test_mode = value;
        }
        if let Some(value) = patch.recorder {
            self.recorder = value;
        }
    }

    fn path(app: &AppHandle) -> Result<PathBuf, String> {
        let folder = app.path().app_config_dir().map_err(|e| e.to_string())?;
        Ok(folder.join("settings.json"))
    }

    /// A missing or damaged file falls back to the defaults.
    pub fn load(app: &AppHandle) -> Self {
        Self::path(app)
            .ok()
            .and_then(|path| fs::read_to_string(path).ok())
            .and_then(|text| serde_json::from_str(&text).ok())
            .unwrap_or_default()
    }

    /// Writes a temporary file, then renames it: a crash in the middle of the
    /// write cannot leave a half-written settings file.
    /// The `?` operator returns early with the error, if there is one.
    pub fn save(&self, app: &AppHandle) -> Result<(), String> {
        let path = Self::path(app)?;
        let temporary = path.with_extension("json.tmp");
        let text = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        if let Some(folder) = path.parent() {
            fs::create_dir_all(folder).map_err(|e| e.to_string())?;
        }
        fs::write(&temporary, text).map_err(|e| e.to_string())?;
        fs::rename(&temporary, &path).map_err(|e| e.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn older_file_gets_defaults_for_missing_fields() {
        let settings: Settings = serde_json::from_str(r#"{"testMode": true}"#).unwrap();
        assert!(settings.test_mode);
        assert_eq!(settings.toggle_shortcut, "Ctrl+Shift+F9");
    }

    #[test]
    fn patch_only_changes_given_fields() {
        let mut settings = Settings {
            test_mode: true,
            ..Settings::default()
        };
        settings.apply(serde_json::from_str(r#"{"recorder": true}"#).unwrap());
        assert!(settings.test_mode && settings.recorder);
    }
}
