use crate::domain::{Arrangement, Page, Set};
use crate::midi_domain::PatchInfo;
use crate::settings::Settings;
use crate::view_manager::ViewManager;
use std::collections::HashMap;

#[cfg(feature = "midi")]
use crate::midi::MidiOutputPort;

#[derive(Clone, Copy, Debug)]
pub enum Command {
    PreviousSong,
    NextSong,
    PreviousPage,
    NextPage,
    ToggleCard,
    PreviousView,
    NextView,
    OpenSettings,
    CloseSettings,
    ResendProgramChange,
    OpenPatchSelection,
    ClosePatchSelection,
}

/// State for manual patch/program selection interface
#[derive(Clone, Debug)]
pub struct SelectedPatch {
    pub id: String,
    pub info: PatchInfo,
}

#[derive(Clone, Debug)]
pub struct PatchSelectionState {
    /// Is patch selection mode active?
    pub is_active: bool,
    /// Available devices: (device_id, device_name)
    pub available_devices: Vec<(String, String)>,
    /// Current device index in available_devices
    pub current_device_index: usize,
    /// Patches for each device, including their configuration IDs.
    pub device_patches: HashMap<String, Vec<SelectedPatch>>,
    /// Available patches for currently selected device
    pub available_patches: Vec<SelectedPatch>,
    /// Currently highlighted/selected patch index
    pub selected_index: usize,
    /// Numeric input mode (for devices without defined patches)
    pub numeric_input: String,
    pub use_numeric: bool,
}

impl PatchSelectionState {
    pub fn new() -> Self {
        Self {
            is_active: false,
            available_devices: Vec::new(),
            current_device_index: 0,
            device_patches: std::collections::HashMap::new(),
            available_patches: Vec::new(),
            selected_index: 0,
            numeric_input: String::new(),
            use_numeric: false,
        }
    }

    pub fn open_for_devices(
        &mut self,
        devices: Vec<(String, String)>,
        device_patches: HashMap<String, Vec<SelectedPatch>>,
    ) {
        self.is_active = true;
        self.available_devices = devices;
        self.current_device_index = 0;
        self.device_patches = device_patches;
        self.selected_index = 0;
        self.numeric_input.clear();
        self.update_patches_for_current_device();
    }

    pub fn open_for_device(&mut self, device_id: String, patches: Vec<SelectedPatch>) {
        // Legacy single-device mode - convert to multi-device
        let mut device_patches = std::collections::HashMap::new();
        device_patches.insert(device_id.clone(), patches);
        self.open_for_devices(vec![(device_id, "Device".to_string())], device_patches);
    }

    fn update_patches_for_current_device(&mut self) {
        if !self.available_devices.is_empty() {
            let device_id = &self.available_devices[self.current_device_index].0;
            self.available_patches = self
                .device_patches
                .get(device_id)
                .cloned()
                .unwrap_or_default();
            self.selected_index = 0;

            if self.available_patches.is_empty() {
                self.use_numeric = true;
                self.numeric_input.clear();
            } else {
                self.use_numeric = false;
            }
        }
    }

    pub fn next_device(&mut self) {
        if !self.available_devices.is_empty() {
            self.current_device_index =
                (self.current_device_index + 1) % self.available_devices.len();
            self.update_patches_for_current_device();
        }
    }

    pub fn prev_device(&mut self) {
        if !self.available_devices.is_empty() {
            if self.current_device_index == 0 {
                self.current_device_index = self.available_devices.len() - 1;
            } else {
                self.current_device_index -= 1;
            }
            self.update_patches_for_current_device();
        }
    }

    pub fn current_device_id(&self) -> String {
        if !self.available_devices.is_empty() {
            self.available_devices[self.current_device_index].0.clone()
        } else {
            String::new()
        }
    }

    pub fn current_device_name(&self) -> String {
        if !self.available_devices.is_empty() {
            self.available_devices[self.current_device_index].1.clone()
        } else {
            String::new()
        }
    }

    pub fn close(&mut self) {
        self.is_active = false;
        self.numeric_input.clear();
    }

    pub fn selected_patch(&self) -> Option<SelectedPatch> {
        if self.use_numeric {
            None
        } else if self.selected_index < self.available_patches.len() {
            Some(self.available_patches[self.selected_index].clone())
        } else {
            None
        }
    }
}

pub struct Session {
    pub set: Set,
    pub settings: Settings,
    pub song: usize,
    pub page: usize,
    pub display_page_offset: u16, // For scrolling within long pages when card is expanded
    pub card_expanded: bool,
    pub settings_open: bool,
    pub view_manager: ViewManager,
    pub active_device: Option<String>, // Current arrangement's primary device ID
    pub active_device_name: Option<String>,
    pub active_patches: HashMap<String, SelectedPatch>, // Device ID -> last successfully sent patch
    pub midi_error: Option<String>,
    pub active_effects: Vec<(String, u8)>, // Effects last sent to effects devices (device id, preset)
    pub patch_selection: PatchSelectionState, // For manual patch selection
    #[cfg(feature = "midi")]
    pub midi_output: MidiOutputPort, // MIDI output port for sending program changes
}

impl Session {
    pub fn new(set: Set) -> Self {
        Self {
            set,
            settings: Settings::default(),
            song: 0,
            page: 0,
            display_page_offset: 0,
            card_expanded: false,
            settings_open: false,
            view_manager: ViewManager::new(),
            active_device: None,
            active_device_name: None,
            active_patches: HashMap::new(),
            midi_error: None,
            active_effects: Vec::new(),
            patch_selection: PatchSelectionState::new(),
            #[cfg(feature = "midi")]
            midi_output: MidiOutputPort::new(),
        }
    }

    pub fn new_with_settings(set: Set, settings: Settings) -> Self {
        Self {
            set,
            settings,
            song: 0,
            page: 0,
            display_page_offset: 0,
            card_expanded: false,
            settings_open: false,
            view_manager: ViewManager::new(),
            active_device: None,
            active_device_name: None,
            active_patches: HashMap::new(),
            midi_error: None,
            active_effects: Vec::new(),
            patch_selection: PatchSelectionState::new(),
            #[cfg(feature = "midi")]
            midi_output: MidiOutputPort::new(),
        }
    }

    pub fn arrangement(&self) -> &Arrangement {
        let entry = &self.set.entries[self.song];
        &entry.song.arrangements[entry.arrangement]
    }

    pub fn page(&self) -> &Page {
        &self.arrangement().pages[self.page]
    }

    pub fn apply(&mut self, command: Command) {
        match command {
            Command::OpenSettings => {
                self.settings_open = true;
            }
            Command::CloseSettings => {
                self.settings_open = false;
            }
            Command::OpenPatchSelection => {
                // This will be fully handled with device context elsewhere
                self.patch_selection.is_active = true;
            }
            Command::ClosePatchSelection => {
                self.patch_selection.close();
            }
            Command::PreviousSong if self.song > 0 => {
                self.song -= 1;
                self.page = 0;
                self.display_page_offset = 0;
            }
            Command::NextSong if self.song + 1 < self.set.entries.len() => {
                self.song += 1;
                self.page = 0;
                self.display_page_offset = 0;
            }
            Command::PreviousPage => {
                // PreviousPage always navigates arrangement pages (defined in YAML)
                if self.page > 0 {
                    self.page -= 1;
                    self.display_page_offset = 0;
                }
            }
            Command::NextPage => {
                // NextPage always navigates arrangement pages (defined in YAML)
                if self.page + 1 < self.arrangement().pages.len() {
                    self.page += 1;
                    self.display_page_offset = 0;
                }
            }
            Command::ToggleCard => {
                self.card_expanded = !self.card_expanded;
                self.display_page_offset = 0;
            }
            Command::PreviousView => self.view_manager.previous_view(),
            Command::NextView => self.view_manager.next_view(),
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::load_set;
    use std::path::Path;

    #[test]
    fn navigation_clamps_and_resets_page_on_song_change() {
        let set = load_set(Path::new(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/examples/set.yaml"
        )))
        .unwrap();
        let mut session = Session::new(set);
        session.apply(Command::PreviousSong);
        assert_eq!(session.song, 0);
        session.apply(Command::NextSong);
        session.apply(Command::NextPage);
        session.apply(Command::NextPage);
        assert_eq!((session.song, session.page), (1, 1));
        session.apply(Command::PreviousSong);
        assert_eq!((session.song, session.page), (0, 0));
    }
}
