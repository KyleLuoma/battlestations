use std::{collections::HashSet, fs, path::Path};

use anyhow::{Context, Result, bail, ensure};
use serde::Deserialize;

use crate::{
    domain::{Set, SetEntry, Song, View},
    theme::Theme,
};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct SetFile {
    schema_version: u32,
    id: String,
    title: String,
    #[serde(default)]
    view: View,
    entries: Vec<EntryFile>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct EntryFile {
    song: String,
    arrangement: String,
}

fn read_yaml<T: serde::de::DeserializeOwned>(path: &Path) -> Result<T> {
    let text = fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
    serde_yaml_ng::from_str(&text).with_context(|| format!("parsing {}", path.display()))
}

fn required(value: &str, field: &str) -> Result<()> {
    ensure!(!value.trim().is_empty(), "{field} must not be empty");
    Ok(())
}

fn version(value: u32) -> Result<()> {
    ensure!(value == 1, "unsupported schema_version {value}; expected 1");
    Ok(())
}

fn unique_id(ids: &mut HashSet<String>, value: &str, field: &str) -> Result<()> {
    required(value, field)?;
    ensure!(ids.insert(value.to_owned()), "duplicate {field}: {value}");
    Ok(())
}

pub(crate) fn validate_song(song: &Song) -> Result<()> {
    version(song.schema_version)?;
    required(&song.id, "id")?;
    required(&song.title, "title")?;
    required(&song.artist, "artist")?;
    ensure!(
        !song.arrangements.is_empty(),
        "arrangements must not be empty"
    );
    let mut arrangement_ids = HashSet::new();
    for (i, arrangement) in song.arrangements.iter().enumerate() {
        let prefix = format!("arrangements[{i}]");
        ensure!(
            arrangement.actions.is_empty(),
            "{prefix}.actions are not supported"
        );
        unique_id(
            &mut arrangement_ids,
            &arrangement.id,
            &format!("{prefix}.id"),
        )?;
        required(&arrangement.role, &format!("{prefix}.role"))?;
        ensure!(
            !arrangement.pages.is_empty(),
            "{prefix}.pages must not be empty"
        );
        let mut page_ids = HashSet::new();
        for (j, page) in arrangement.pages.iter().enumerate() {
            let page_prefix = format!("{prefix}.pages[{j}]");
            unique_id(&mut page_ids, &page.id, &format!("{page_prefix}.id"))?;
            for (k, section) in page.sections.iter().enumerate() {
                required(
                    &section.title,
                    &format!("{page_prefix}.sections[{k}].title"),
                )?;
            }
        }
    }
    Ok(())
}

pub fn load_set(path: &Path) -> Result<Set> {
    let file: SetFile = read_yaml(path)?;
    let context = || format!("validating {}", path.display());
    version(file.schema_version).with_context(context)?;
    required(&file.id, "id").with_context(context)?;
    required(&file.title, "title").with_context(context)?;
    ensure!(
        !file.entries.is_empty(),
        "{}: entries must not be empty",
        path.display()
    );

    let parent = path.parent().unwrap_or_else(|| Path::new("."));
    let theme = match &file.view.theme {
        Some(theme_path) => {
            required(theme_path, "view.theme").with_context(context)?;
            let theme_path = parent.join(theme_path);
            let theme: Theme = read_yaml(&theme_path)?;
            version(theme.schema_version)
                .with_context(|| format!("validating {}", theme_path.display()))?;
            theme
        }
        None => Theme::default(),
    };
    let mut entries = Vec::with_capacity(file.entries.len());
    for (index, entry) in file.entries.into_iter().enumerate() {
        required(&entry.song, &format!("entries[{index}].song")).with_context(context)?;
        required(&entry.arrangement, &format!("entries[{index}].arrangement"))
            .with_context(context)?;
        let song_path = parent.join(&entry.song);
        let song: Song = read_yaml(&song_path)?;
        validate_song(&song).with_context(|| format!("validating {}", song_path.display()))?;
        let Some(arrangement) = song
            .arrangements
            .iter()
            .position(|a| a.id == entry.arrangement)
        else {
            bail!(
                "{}: entries[{index}].arrangement {:?} not found in {}",
                path.display(),
                entry.arrangement,
                song_path.display()
            );
        };
        entries.push(SetEntry { song, arrangement });
    }

    Ok(Set {
        title: file.title,
        view: file.view,
        theme,
        entries,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn example_set() -> &'static Path {
        Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/examples/set.yaml"))
    }

    #[test]
    fn loads_example_set_and_resolves_arrangements() {
        let set = load_set(example_set()).unwrap();
        assert_eq!(set.entries.len(), 3);
        assert_eq!(set.entries[0].song.title, "Just Like Heaven");
        assert_eq!(
            set.entries[1].song.arrangements[set.entries[1].arrangement]
                .pages
                .len(),
            2
        );
        assert!(set.view.ascii_borders);
    }

    #[test]
    fn reports_unsupported_version_and_missing_arrangement() {
        let dir = tempfile::tempdir().unwrap();
        let set_path = dir.path().join("set.yaml");
        fs::write(
            &set_path,
            "schema_version: 2\nid: x\ntitle: X\nentries: []\n",
        )
        .unwrap();
        let error = format!("{:#}", load_set(&set_path).unwrap_err());
        assert!(error.contains("set.yaml"));
        assert!(error.contains("unsupported schema_version 2"));

        fs::copy(
            Path::new(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/examples/practice-song.yaml"
            )),
            dir.path().join("song.yaml"),
        )
        .unwrap();
        fs::write(&set_path, "schema_version: 1\nid: x\ntitle: X\nentries:\n  - song: song.yaml\n    arrangement: missing\n").unwrap();
        let error = format!("{:#}", load_set(&set_path).unwrap_err());
        assert!(error.contains("entries[0].arrangement"));
        assert!(error.contains("song.yaml"));
    }

    #[test]
    fn rejects_nonempty_actions_instead_of_ignoring_device_commands() {
        let dir = tempfile::tempdir().unwrap();
        let song = fs::read_to_string(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/examples/song-card.yaml"
        ))
        .unwrap()
        .replace("actions: []", "actions:\n      - program_change");
        fs::write(dir.path().join("song.yaml"), song).unwrap();
        let path = dir.path().join("set.yaml");
        fs::write(&path, "schema_version: 1\nid: x\ntitle: X\nentries:\n  - song: song.yaml\n    arrangement: rhythm-guitar\n").unwrap();
        let error = format!("{:#}", load_set(&path).unwrap_err());
        assert!(error.contains("song.yaml"));
        assert!(error.contains("actions"));
    }

    #[test]
    fn resolves_and_validates_theme_files() {
        let dir = tempfile::tempdir().unwrap();
        let set_path = dir.path().join("set.yaml");
        fs::copy(
            concat!(env!("CARGO_MANIFEST_DIR"), "/examples/practice-song.yaml"),
            dir.path().join("song.yaml"),
        )
        .unwrap();
        fs::write(
            &set_path,
            "schema_version: 1\nid: x\ntitle: X\nview:\n  theme: theme.yaml\nentries:\n  - song: song.yaml\n    arrangement: keys\n",
        )
        .unwrap();
        let theme_path = dir.path().join("theme.yaml");
        let missing = format!("{:#}", load_set(&set_path).unwrap_err());
        assert!(missing.contains("theme.yaml"));

        fs::write(
            &theme_path,
            "schema_version: 1\nui:\n  border:\n    foreground: not_a_color\n",
        )
        .unwrap();
        let invalid = format!("{:#}", load_set(&set_path).unwrap_err());
        assert!(invalid.contains("theme.yaml"));
        assert!(invalid.contains("not_a_color"));

        for invalid_theme in [
            "schema_version: 1\nui:\n  border:\n    foreground: '#12345z'\n",
            "schema_version: 1\nui:\n  typo: {}\n",
            "schema_version: 1\nsections:\n  unknown_section: {}\n",
        ] {
            fs::write(&theme_path, invalid_theme).unwrap();
            assert!(load_set(&set_path).is_err());
        }

        fs::write(&theme_path, "schema_version: 2\n").unwrap();
        let unsupported = format!("{:#}", load_set(&set_path).unwrap_err());
        assert!(unsupported.contains("theme.yaml"));
        assert!(unsupported.contains("unsupported schema_version 2"));

        fs::write(
            &theme_path,
            "schema_version: 1\nui:\n  border:\n    foreground: '#123456'\n",
        )
        .unwrap();
        let set = load_set(&set_path).unwrap();
        assert_eq!(
            set.theme.ui.border.style().fg,
            Some(ratatui::style::Color::Rgb(0x12, 0x34, 0x56))
        );
    }
}
