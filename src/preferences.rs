use std::path::{Path, PathBuf};
use std::sync::Mutex;

use serde::{Deserialize, Serialize};

use crate::schedule::Schedule;

pub const RESUME_AFTER_DEFAULT: u32 = 120;
pub const RESUME_AFTER_MAX: u32 = 99_999;

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct Preferences {
    pub schedule: Schedule,
    pub autostart: bool,
    /// Seconds without user input before activity resumes.
    #[serde(default = "resume_after_default")]
    pub resume_after_seconds: u32,
}

fn resume_after_default() -> u32 {
    RESUME_AFTER_DEFAULT
}

impl Default for Preferences {
    fn default() -> Self {
        Self {
            schedule: Schedule::default(),
            autostart: false,
            resume_after_seconds: RESUME_AFTER_DEFAULT,
        }
    }
}

impl Preferences {
    pub fn validate(&self) -> Result<(), String> {
        self.schedule.validate()?;
        if !(1..=RESUME_AFTER_MAX).contains(&self.resume_after_seconds) {
            return Err(format!(
                "Resume after inactivity must be 1–{RESUME_AFTER_MAX} seconds"
            ));
        }
        Ok(())
    }
}

#[derive(Clone, Copy, Debug, Default, Deserialize, Serialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Theme {
    Light,
    Dark,
    #[default]
    System,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
pub struct Settings {
    #[serde(default)]
    pub preferences: Preferences,
    #[serde(default)]
    pub theme: Theme,
}

pub struct SettingsState {
    pub path: PathBuf,
    pub stored: Mutex<Settings>,
}

impl Settings {
    pub fn load(path: &Path) -> Result<Self, String> {
        let bytes = match std::fs::read(path) {
            Ok(bytes) => bytes,
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
                return Ok(Self::default())
            }
            Err(error) => return Err(format!("Cannot load settings: {error}")),
        };
        let settings: Self =
            serde_json::from_slice(&bytes).map_err(|error| format!("Invalid settings: {error}"))?;
        settings.preferences.validate()?;
        Ok(settings)
    }

    pub fn save(&self, path: &Path) -> Result<(), String> {
        let directory = path.parent().ok_or("Invalid settings path")?;
        std::fs::create_dir_all(directory).map_err(|error| error.to_string())?;
        let temporary = path.with_extension("json.tmp");
        let bytes = serde_json::to_vec_pretty(self).map_err(|error| error.to_string())?;
        std::fs::write(&temporary, bytes)
            .map_err(|error| format!("Cannot save settings: {error}"))?;
        std::fs::rename(temporary, path)
            .map_err(|error| format!("Cannot replace settings: {error}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn obsolete_window_permissions_are_ignored_without_losing_preferences() {
        let stored = r#"{"preferences":{"schedule":{"start":"09:00","finish":"18:00"},"autostart":true},"targets":[{"application":"editor.exe","title":"Notes","context":"reading"}],"practice":true}"#;
        let settings: Settings = serde_json::from_str(stored).unwrap();
        assert_eq!(settings.preferences.schedule.start, "09:00");
        assert_eq!(settings.preferences.schedule.finish, "18:00");
        assert_eq!(settings.preferences.schedule.days, [true; 7]);
        assert!(settings.preferences.autostart);
        assert_eq!(
            settings.preferences.resume_after_seconds,
            RESUME_AFTER_DEFAULT
        );
        let saved = serde_json::to_value(settings).unwrap();
        assert!(saved.get("targets").is_none());
        assert!(saved.get("practice").is_none());
    }

    #[test]
    fn resume_after_defaults_to_two_minutes_and_rejects_out_of_range_values() {
        assert_eq!(Settings::default().preferences.resume_after_seconds, 120);
        let mut preferences = Preferences::default();
        for (seconds, valid) in [(0, false), (1, true), (99_999, true), (100_000, false)] {
            preferences.resume_after_seconds = seconds;
            assert_eq!(preferences.validate().is_ok(), valid, "{seconds}");
        }
    }

    #[test]
    fn theme_defaults_to_system_and_round_trips() {
        let settings: Settings = serde_json::from_str("{}").unwrap();
        assert_eq!(settings.theme, Theme::System);
        for theme in [Theme::Light, Theme::Dark, Theme::System] {
            let saved = serde_json::to_string(&Settings {
                theme,
                ..Settings::default()
            })
            .unwrap();
            assert_eq!(
                serde_json::from_str::<Settings>(&saved).unwrap().theme,
                theme
            );
        }
        assert!(serde_json::from_str::<Settings>(r#"{"theme":"sepia"}"#).is_err());
    }

    #[test]
    fn selected_days_survive_settings_serialization() {
        let mut settings = Settings::default();
        settings.preferences.schedule.days = [true, false, true, false, true, false, false];
        let saved = serde_json::to_vec(&settings).unwrap();
        let loaded: Settings = serde_json::from_slice(&saved).unwrap();
        assert_eq!(loaded.preferences.schedule, settings.preferences.schedule);
        for days in ["[]", "[true]", "[0,0,0,0,0,0,0]"] {
            let schedule = format!(r#"{{"start":"09:00","finish":"17:00","days":{days}}}"#);
            assert!(serde_json::from_str::<Schedule>(&schedule).is_err());
        }
    }
}
