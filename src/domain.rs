use serde::{Deserialize, Deserializer, Serialize};

use crate::theme::Theme;
use crate::midi_domain::MidiRouting;

fn deserialize_actions<'de, D>(deserializer: D) -> Result<Vec<NeverAction>, D::Error>
where
    D: Deserializer<'de>,
{
    let actions = Vec::<serde_json::Value>::deserialize(deserializer)?;
    if !actions.is_empty() {
        return Err(serde::de::Error::custom(
            "actions are not supported (placeholder for future feature)",
        ));
    }
    Ok(Vec::new())
}

/// Instrument definition for multi-instrument arrangements
/// Represents a playable instrument within an arrangement, with optional MIDI routing
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Instrument {
    /// Unique identifier for this instrument (e.g., "guitar", "microkorg", "rd700")
    pub id: String,
    /// Human-readable instrument name (e.g., "Guitar", "microKorg Synth", "Roland RD-700")
    pub name: String,
    /// Optional hex color for visual identification (#RRGGBB format)
    /// Used to color-code sections when this instrument is active
    pub color: Option<String>,
    /// Optional MIDI device ID from midi-devices.yaml
    /// If present, enables MIDI control and automatic program changes
    pub midi_device: Option<String>,
}

/// Effects configuration for an arrangement
/// Specifies which effects to activate on USB/MIDI effects devices
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Effect {
    /// Device identifier for the effects unit (e.g., "rp360x")
    pub device: String,
    /// Effect number to activate on this device
    pub auto_effect: u8,
}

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
    #[serde(default, deserialize_with = "deserialize_actions")]
    pub actions: Vec<NeverAction>,
    /// All instruments played in this arrangement
    /// If empty, arrangement uses legacy single-device MIDI routing only
    #[serde(default)]
    pub instruments: Vec<Instrument>,
    /// MIDI routing and device configuration for this arrangement
    #[serde(default)]
    pub midi: MidiRouting,
    /// Effects configuration - activates specified effects on USB/MIDI effects devices
    #[serde(default)]
    pub effects: Vec<Effect>,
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
    /// Instrument IDs active in this section
    /// References Instrument.id from the containing Arrangement
    /// If empty, inherits active instruments from previous section
    /// If specified, overrides for this section onward
    #[serde(default)]
    pub instruments: Vec<String>,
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
