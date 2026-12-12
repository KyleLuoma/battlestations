use serde::{Deserialize, Deserializer, Serialize};

use crate::midi_domain::MidiRouting;
use crate::theme::Theme;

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
    /// Effect preset to activate, as shown on the device display (1-based)
    pub auto_effect: u8,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Song {
    pub schema_version: u32,
    pub id: String,
    pub title: String,
    pub artist: String,
    pub arrangements: Vec<Arrangement>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Arrangement {
    pub id: String,
    pub role: String,
    pub pages: Vec<Page>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub unassigned_sections: Vec<Section>,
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
#[derive(Clone, Debug, Deserialize, Serialize)]
pub enum NeverAction {}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Page {
    pub id: String,
    pub sections: Vec<Section>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum Section {
    LyricCues {
        title: String,
        #[serde(default)]
        instruments: Vec<String>,
        lines: Vec<LyricLine>,
    },
    Melody {
        title: String,
        #[serde(default)]
        instruments: Vec<String>,
        content: Vec<String>,
    },
    GuitarEffects {
        title: String,
        #[serde(default)]
        instruments: Vec<String>,
        content: Vec<String>,
    },
    SynthPatch {
        title: String,
        #[serde(default)]
        instruments: Vec<String>,
        content: Vec<String>,
    },
    Sample {
        title: String,
        #[serde(default)]
        instruments: Vec<String>,
        content: Vec<String>,
    },
    Cue {
        title: String,
        #[serde(default)]
        instruments: Vec<String>,
        content: Vec<String>,
    },
}

#[derive(Clone, Copy, Debug, Deserialize, Serialize, Eq, Hash, PartialEq)]
#[serde(rename_all = "snake_case")]
pub enum SectionKind {
    LyricCues,
    Melody,
    GuitarEffects,
    SynthPatch,
    Sample,
    Cue,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct LyricLine {
    pub segments: Vec<LyricSegment>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct LyricSegment {
    #[serde(default)]
    pub events: Vec<LyricEvent>,
    pub lyrics: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
pub enum LyricEvent {
    Chord { value: String },
    Sample { value: String },
    MidiPatch { device: String, patch: String },
    Effect { device: String, preset: u8 },
    Cue { value: String },
}

impl Section {
    pub fn kind(&self) -> SectionKind {
        match self {
            Self::LyricCues { .. } => SectionKind::LyricCues,
            Self::Melody { .. } => SectionKind::Melody,
            Self::GuitarEffects { .. } => SectionKind::GuitarEffects,
            Self::SynthPatch { .. } => SectionKind::SynthPatch,
            Self::Sample { .. } => SectionKind::Sample,
            Self::Cue { .. } => SectionKind::Cue,
        }
    }

    pub fn title(&self) -> &str {
        match self {
            Self::LyricCues { title, .. }
            | Self::Melody { title, .. }
            | Self::GuitarEffects { title, .. }
            | Self::SynthPatch { title, .. }
            | Self::Sample { title, .. }
            | Self::Cue { title, .. } => title,
        }
    }

    pub fn instruments(&self) -> &[String] {
        match self {
            Self::LyricCues { instruments, .. }
            | Self::Melody { instruments, .. }
            | Self::GuitarEffects { instruments, .. }
            | Self::SynthPatch { instruments, .. }
            | Self::Sample { instruments, .. }
            | Self::Cue { instruments, .. } => instruments,
        }
    }

    pub fn is_empty(&self) -> bool {
        match self {
            Self::LyricCues { lines, .. } => lines.is_empty(),
            Self::Melody { content, .. }
            | Self::GuitarEffects { content, .. }
            | Self::SynthPatch { content, .. }
            | Self::Sample { content, .. }
            | Self::Cue { content, .. } => content.is_empty(),
        }
    }

    pub fn display_lines(&self) -> Vec<&str> {
        match self {
            Self::Melody { content, .. }
            | Self::GuitarEffects { content, .. }
            | Self::SynthPatch { content, .. }
            | Self::Sample { content, .. }
            | Self::Cue { content, .. } => content.iter().map(String::as_str).collect(),
            Self::LyricCues { .. } => Vec::new(),
        }
    }

    pub fn text_values(&self) -> Vec<&str> {
        match self {
            Self::LyricCues { title, lines, .. } => {
                let mut values = vec![title.as_str()];
                for line in lines {
                    for segment in &line.segments {
                        values.push(segment.lyrics.as_str());
                        for event in &segment.events {
                            values.extend(event.text_values());
                        }
                    }
                }
                values
            }
            Self::Melody { title, content, .. }
            | Self::GuitarEffects { title, content, .. }
            | Self::SynthPatch { title, content, .. }
            | Self::Sample { title, content, .. }
            | Self::Cue { title, content, .. } => std::iter::once(title.as_str())
                .chain(content.iter().map(String::as_str))
                .collect(),
        }
    }
}

impl LyricEvent {
    pub fn label(&self) -> String {
        match self {
            Self::Chord { value } => value.clone(),
            Self::Sample { value } => format!("sample: {value}"),
            Self::MidiPatch { device, patch } => format!("patch: {device}/{patch}"),
            Self::Effect { device, preset } => format!("effect: {device}/{preset}"),
            Self::Cue { value } => format!("cue: {value}"),
        }
    }

    fn text_values(&self) -> Vec<&str> {
        match self {
            Self::Chord { value } | Self::Sample { value } | Self::Cue { value } => {
                vec![value]
            }
            Self::MidiPatch { device, patch } => vec![device, patch],
            Self::Effect { device, .. } => vec![device],
        }
    }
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

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
#[serde(default, deny_unknown_fields)]
pub struct View {
    pub insets: Insets,
    pub visible_sections: Option<Vec<SectionKind>>,
    pub ascii_borders: bool,
    pub theme: Option<String>,
}

#[derive(Clone, Debug, Default, Deserialize, Serialize)]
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
