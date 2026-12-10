use anyhow::{Context, Result, anyhow};
use std::collections::HashMap;
use std::fs;
use std::path::Path;

use crate::midi_domain::{MidiDevice, MidiDeviceFile, PatchInfo};

/// Service for managing MIDI device configurations
pub struct MidiDeviceService {
    devices: HashMap<String, MidiDevice>,
}

impl MidiDeviceService {
    /// Load MIDI device definitions from a YAML file
    pub fn from_file(path: &Path) -> Result<Self> {
        let content = fs::read_to_string(path)
            .with_context(|| format!("reading MIDI devices from {}", path.display()))?;

        let file: MidiDeviceFile = serde_yaml_ng::from_str(&content)
            .with_context(|| format!("parsing MIDI devices from {}", path.display()))?;

        if file.schema_version != 1 {
            return Err(anyhow!(
                "unsupported schema_version {}; expected 1",
                file.schema_version
            ));
        }

        let mut devices = HashMap::new();
        for mut device in file.devices {
            // Convert YAML channel (1-16) to MIDI protocol channel (0-15)
            if device.channel > 0 {
                device.channel = device.channel - 1;
            }
            if devices.insert(device.id.clone(), device).is_some() {
                return Err(anyhow!("duplicate device id"));
            }
        }

        Ok(Self { devices })
    }

    /// Create an empty device service (useful for testing)
    pub fn empty() -> Self {
        Self {
            devices: HashMap::new(),
        }
    }

    /// Create a new device service, loading from default location if available
    pub fn new() -> Self {
        // Try loading from multiple locations in priority order
        let paths = vec![
            // 1. Project config directory (for development)
            std::path::PathBuf::from(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/config/midi-devices.yaml"
            )),
            // 2. User config directory
            dirs::config_dir()
                .unwrap_or_else(|| std::path::PathBuf::from("."))
                .join("battlestations/midi-devices.yaml"),
            // 3. Current directory config
            std::path::PathBuf::from("config/midi-devices.yaml"),
        ];

        for path in paths {
            if let Ok(service) = Self::from_file(&path) {
                return service;
            }
        }

        Self::empty()
    }

    /// Get a device by ID
    pub fn get_device(&self, id: &str) -> Option<&MidiDevice> {
        self.devices.get(id)
    }

    /// Get all devices
    pub fn devices(&self) -> impl Iterator<Item = &MidiDevice> {
        self.devices.values()
    }

    /// Get a patch by its case-sensitive configuration ID, not its display name.
    pub fn get_patch(&self, device_id: &str, patch_id: &str) -> Option<&PatchInfo> {
        self.devices.get(device_id)?.patches.get(patch_id)
    }

    /// Get patch information by device ID and patch ID.
    pub fn find_patch(&self, device_id: &str, patch_id: &str) -> Result<&PatchInfo> {
        let device = self
            .get_device(device_id)
            .ok_or_else(|| anyhow!("device '{}' not found", device_id))?;

        device.patches.get(patch_id).ok_or_else(|| {
            anyhow!(
                "patch ID '{}' not found on device '{}'",
                patch_id,
                device_id
            )
        })
    }

    /// Get all patch IDs for a device.
    pub fn list_patches(&self, device_id: &str) -> Result<Vec<String>> {
        let device = self
            .get_device(device_id)
            .ok_or_else(|| anyhow!("device '{}' not found", device_id))?;

        Ok(device.patches.keys().cloned().collect())
    }

    /// Add a device to the service
    pub fn add_device(&mut self, device: MidiDevice) -> Result<()> {
        if self.devices.insert(device.id.clone(), device).is_some() {
            return Err(anyhow!("device already exists"));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::midi_domain::PatchInfo;
    use std::collections::HashMap;

    #[test]
    fn test_device_service_empty() {
        let service = MidiDeviceService::empty();
        assert_eq!(service.devices.len(), 0);
        assert!(service.get_device("test").is_none());
    }

    #[test]
    fn test_device_service_add() {
        let mut service = MidiDeviceService::empty();
        let device = MidiDevice {
            id: "test".to_string(),
            name: "Test Device".to_string(),
            channel: 0,
            patches: HashMap::new(),
            banks: HashMap::new(),
        };
        service.add_device(device).unwrap();
        assert!(service.get_device("test").is_some());
    }

    #[test]
    fn test_device_service_duplicate() {
        let mut service = MidiDeviceService::empty();
        let device = MidiDevice {
            id: "test".to_string(),
            name: "Test Device".to_string(),
            channel: 0,
            patches: HashMap::new(),
            banks: HashMap::new(),
        };
        service.add_device(device.clone()).unwrap();
        assert!(service.add_device(device).is_err());
    }

    #[test]
    fn test_patch_lookup() {
        let mut service = MidiDeviceService::empty();
        let mut patches = HashMap::new();
        patches.insert(
            "piano".to_string(),
            PatchInfo {
                name: "Piano".to_string(),
                program: 0,
                bank_msb: None,
                bank_lsb: None,
                description: "Grand piano".to_string(),
            },
        );

        let device = MidiDevice {
            id: "test".to_string(),
            name: "Test Device".to_string(),
            channel: 0,
            patches,
            banks: HashMap::new(),
        };
        service.add_device(device).unwrap();

        let patch = service.get_patch("test", "piano");
        assert!(patch.is_some());
        assert_eq!(patch.unwrap().program, 0);
    }

    #[test]
    fn test_list_patches() {
        let mut service = MidiDeviceService::empty();
        let mut patches = HashMap::new();
        patches.insert(
            "piano".to_string(),
            PatchInfo {
                name: "Piano".to_string(),
                program: 0,
                bank_msb: None,
                bank_lsb: None,
                description: "".to_string(),
            },
        );
        patches.insert(
            "organ".to_string(),
            PatchInfo {
                name: "Organ".to_string(),
                program: 16,
                bank_msb: None,
                bank_lsb: None,
                description: "".to_string(),
            },
        );

        let device = MidiDevice {
            id: "test".to_string(),
            name: "Test Device".to_string(),
            channel: 0,
            patches,
            banks: HashMap::new(),
        };
        service.add_device(device).unwrap();

        let patches = service.list_patches("test").unwrap();
        assert_eq!(patches.len(), 2);
        assert!(patches.contains(&"piano".to_string()));
        assert!(patches.contains(&"organ".to_string()));
    }
}
