use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct MidiDeviceFile {
    pub schema_version: u32,
    pub devices: Vec<MidiDevice>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct PatchBankFile {
    pub schema_version: u32,
    pub bank_info: PatchBankInfo,
    pub patch_groups: HashMap<String, PatchGroup>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct PatchBankInfo {
    pub device_id: String,
    pub bank_name: String,
    pub bank_msb: u8,
    pub bank_lsb: u8,
    #[serde(default)]
    pub description: String,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct PatchGroup {
    pub group_name: String,
    pub program_base: u8,
    pub bank_msb: u8,
    pub bank_lsb: u8,
    pub patch_count: usize,
    pub patches: Vec<BankPatch>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct BankPatch {
    pub id: String,
    pub name: String,
    pub program: u8,
}

/// MIDI device definition with patches and routing information
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MidiDevice {
    /// Device ID (e.g., "roland-rd700", "korg-microkorg")
    pub id: String,
    /// Human-readable device name
    pub name: String,
    /// YAML MIDI channel (1-16); converted to protocol 0-15 by MidiDeviceService
    pub channel: u8,
    /// Optional config-root-relative patch bank imported into this device's patch map
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub patch_bank_file: Option<String>,
    /// Patch/program definitions for this device
    #[serde(default)]
    pub patches: HashMap<String, PatchInfo>,
    /// Bank settings (optional)
    #[serde(default)]
    pub banks: HashMap<String, BankInfo>,
}

/// Information about a single patch on a device
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PatchInfo {
    /// User-friendly patch name
    pub name: String,
    /// MIDI program change number (0-127)
    pub program: u8,
    /// Optional bank select MSB (CC 0)
    pub bank_msb: Option<u8>,
    /// Optional bank select LSB (CC 32)
    pub bank_lsb: Option<u8>,
    /// Optional description
    #[serde(default)]
    pub description: String,
}

/// Bank information for devices with multiple banks
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BankInfo {
    /// Bank name
    pub name: String,
    /// Bank select MSB value (CC 0)
    pub msb: u8,
    /// Bank select LSB value (CC 32) - optional
    pub lsb: Option<u8>,
}

/// Per-instrument MIDI device and patch configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InstrumentPatchMapping {
    /// Instrument ID from arrangements[].instruments[]
    pub instrument_id: String,
    /// Device ID from midi-devices.yaml
    pub device: String,
    /// Case-sensitive key in the device's patches map
    pub auto_patch: String,
}

/// MIDI routing configuration for a song arrangement
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MidiRouting {
    /// Primary device for this arrangement (legacy, single-device support)
    pub device: Option<String>,
    /// Secondary devices for this arrangement
    #[serde(default)]
    pub secondary_devices: Vec<String>,
    /// Whether to enable MIDI through (pass through input notes)
    #[serde(default)]
    pub through_enabled: bool,
    /// Case-sensitive patch key to load for the primary device
    pub auto_patch: Option<String>,
    /// Per-instrument MIDI device and patch configuration
    /// Each entry loads a patch on a specific device when arrangement loads
    #[serde(default)]
    pub instrument_patches: Vec<InstrumentPatchMapping>,
    /// Enable arpeggiator
    #[serde(default)]
    pub arpeggiator_enabled: bool,
    /// Arpeggiator configuration
    pub arpeggiator: Option<ArpeggiatorConfig>,
}

/// Arpeggiator configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ArpeggiatorConfig {
    /// Pattern type: "up", "down", "updown", "random"
    #[serde(default = "default_pattern")]
    pub pattern: String,
    /// BPM of arpeggio
    #[serde(default = "default_bpm")]
    pub bpm: u16,
    /// Note duration as fraction of beat (1 = full beat, 2 = half beat, etc)
    #[serde(default = "default_duration")]
    pub duration_divisor: u8,
    /// Octave range: 1-4 (default 2)
    #[serde(default = "default_octaves")]
    pub octaves: u8,
}

fn default_pattern() -> String {
    "up".to_string()
}

fn default_bpm() -> u16 {
    120
}

fn default_duration() -> u8 {
    2
}

fn default_octaves() -> u8 {
    2
}

impl Default for ArpeggiatorConfig {
    fn default() -> Self {
        Self {
            pattern: default_pattern(),
            bpm: default_bpm(),
            duration_divisor: default_duration(),
            octaves: default_octaves(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_midi_device_creation() {
        let device = MidiDevice {
            id: "test-device".to_string(),
            name: "Test Device".to_string(),
            channel: 0,
            patch_bank_file: None,
            patches: HashMap::new(),
            banks: HashMap::new(),
        };
        assert_eq!(device.id, "test-device");
        assert_eq!(device.channel, 0);
    }

    #[test]
    fn test_midi_routing_default() {
        let routing = MidiRouting::default();
        assert_eq!(routing.device, None);
        assert!(!routing.through_enabled);
        assert!(routing.instrument_patches.is_empty());
    }

    #[test]
    fn test_arpeggiator_config_default() {
        let config = ArpeggiatorConfig::default();
        assert_eq!(config.pattern, "up");
        assert_eq!(config.bpm, 120);
        assert_eq!(config.duration_divisor, 2);
        assert_eq!(config.octaves, 2);
    }

    #[test]
    fn test_instrument_patch_mapping_creation() {
        let mapping = InstrumentPatchMapping {
            instrument_id: "keyboard".to_string(),
            device: "roland-rd700".to_string(),
            auto_patch: "Strings".to_string(),
        };
        assert_eq!(mapping.instrument_id, "keyboard");
        assert_eq!(mapping.device, "roland-rd700");
        assert_eq!(mapping.auto_patch, "Strings");
    }

    #[test]
    fn test_midi_routing_with_multiple_instruments() {
        let mut routing = MidiRouting::default();
        routing.instrument_patches = vec![
            InstrumentPatchMapping {
                instrument_id: "synth".to_string(),
                device: "korg-microkorg".to_string(),
                auto_patch: "Pad".to_string(),
            },
            InstrumentPatchMapping {
                instrument_id: "keyboard".to_string(),
                device: "roland-rd700".to_string(),
                auto_patch: "Strings".to_string(),
            },
        ];

        assert_eq!(routing.instrument_patches.len(), 2);
        assert_eq!(routing.instrument_patches[0].instrument_id, "synth");
        assert_eq!(routing.instrument_patches[1].instrument_id, "keyboard");
    }

    #[test]
    fn test_backward_compatibility_legacy_device() {
        let routing = MidiRouting {
            device: Some("roland-rd700".to_string()),
            auto_patch: Some("Strings".to_string()),
            instrument_patches: Vec::new(),
            ..Default::default()
        };

        assert_eq!(routing.device, Some("roland-rd700".to_string()));
        assert_eq!(routing.auto_patch, Some("Strings".to_string()));
        assert!(routing.instrument_patches.is_empty());
    }

    #[test]
    fn test_mixed_legacy_and_per_instrument_config() {
        let routing = MidiRouting {
            device: Some("roland-rd700".to_string()),
            auto_patch: Some("Strings".to_string()),
            instrument_patches: vec![InstrumentPatchMapping {
                instrument_id: "synth".to_string(),
                device: "korg-microkorg".to_string(),
                auto_patch: "Pad".to_string(),
            }],
            ..Default::default()
        };

        // Both configurations present
        assert!(routing.device.is_some());
        assert!(!routing.instrument_patches.is_empty());
    }
}
