use serde::{Deserialize, Serialize};

use crate::theme::Theme;
use crate::midi_domain::MidiRouting;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Song {
    pub schema_version: u32,
    pub id: String,
    pub title: String,
    pub artist: String,
    pub arrangements: Vec<Arrangement>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Arrangement {
    pub id: String,
    pub role: String,
    pub pages: Vec<Page>,
    #[serde(default)]
    pub actions: Vec<NeverAction>,
    /// MIDI routing and device configuration for this arrangement
    #[serde(default)]
    pub midi: MidiRouting,
}

// Until device actions have a validated contract, nonempty actions must fail to load.
#[derive(Debug, Deserialize)]
pub enum NeverAction {}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Page {
    pub id: String,
    pub sections: Vec<Section>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Section {
    #[serde(rename = "type")]
    pub kind: SectionKind,
    pub title: String,
    pub content: Vec<String>,
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize, Eq, Hash, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum SectionKind {
    ChordChart,
    Lyrics,
    Melody,
    GuitarEffects,
    SynthPatch,
    Sample,
    Cue,
}

#[derive(Debug)]
pub struct Set {
    pub title: String,
    pub view: View,
    pub theme: Theme,
    pub entries: Vec<SetEntry>,
}

#[derive(Debug)]
pub struct SetEntry {
    pub song: Song,
    pub arrangement: usize,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct View {
    pub insets: Insets,
    pub visible_sections: Option<Vec<SectionKind>>,
    pub ascii_borders: bool,
    pub theme: Option<String>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Insets {
    pub top: u16,
    pub right: u16,
    pub bottom: u16,
    pub left: u16,
}

impl View {
    pub fn shows(&self, kind: SectionKind) -> bool {
        self.visible_sections
            .as_ref()
            .is_none_or(|visible| visible.contains(&kind))
    }
}
