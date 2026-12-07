use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// MIDI device definition with patches and routing information
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MidiDevice {
    /// Device ID (e.g., "roland-rd700", "korg-microkorg")
    pub id: String,
    /// Human-readable device name
    pub name: String,
    /// MIDI channel (0-15, where 0 is channel 1)
    pub channel: u8,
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

/// MIDI routing configuration for a song arrangement
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MidiRouting {
    /// Primary device for this arrangement
    pub device: Option<String>,
    /// Secondary devices for this arrangement
    #[serde(default)]
    pub secondary_devices: Vec<String>,
    /// Whether to enable MIDI through (pass through input notes)
    #[serde(default)]
    pub through_enabled: bool,
    /// Auto-load patch on entering this arrangement
    pub auto_patch: Option<String>,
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
    }

    #[test]
    fn test_arpeggiator_config_default() {
        let config = ArpeggiatorConfig::default();
        assert_eq!(config.pattern, "up");
        assert_eq!(config.bpm, 120);
        assert_eq!(config.duration_divisor, 2);
        assert_eq!(config.octaves, 2);
    }
}
