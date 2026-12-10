use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Settings {
    pub schema_version: u32,
    pub midi: MidiSettings,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MidiSettings {
    /// Auto program change on song load
    #[serde(default)]
    pub auto_program_change_on_load: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            schema_version: 1,
            midi: MidiSettings {
                auto_program_change_on_load: false,
            },
        }
    }
}

impl Settings {
    pub fn load_or_default(path: &Path) -> anyhow::Result<Self> {
        if path.exists() {
            let content = std::fs::read_to_string(path)?;
            Ok(serde_yaml_ng::from_str(&content)?)
        } else {
            Ok(Self::default())
        }
    }

    pub fn save(&self, path: &Path) -> anyhow::Result<()> {
        std::fs::create_dir_all(path.parent().unwrap())?;
        let content = serde_yaml_ng::to_string(self)?;
        std::fs::write(path, content)?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn default_settings_disables_auto_program_change() {
        let settings = Settings::default();
        assert!(!settings.midi.auto_program_change_on_load);
    }

    #[test]
    fn settings_persist_to_yaml() {
        let dir = TempDir::new().unwrap();
        let path = dir.path().join("settings.yaml");

        let mut settings = Settings::default();
        settings.midi.auto_program_change_on_load = true;
        settings.save(&path).unwrap();

        let loaded = Settings::load_or_default(&path).unwrap();
        assert!(loaded.midi.auto_program_change_on_load);
    }

    #[test]
    fn missing_settings_file_returns_defaults() {
        let dir = TempDir::new().unwrap();
        let path = dir.path().join("nonexistent.yaml");

        let settings = Settings::load_or_default(&path).unwrap();
        assert!(!settings.midi.auto_program_change_on_load);
    }
}
