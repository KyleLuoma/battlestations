use crate::domain::{Arrangement, Page, Set};
use crate::settings::Settings;
use crate::view_manager::ViewManager;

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
pub struct PatchSelectionState {
    /// Is patch selection mode active?
    pub is_active: bool,
    /// Current device being configured
    pub current_device: String,
    /// Available patches for device: (name, program_number)
    pub available_patches: Vec<(String, u8)>,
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
            current_device: String::new(),
            available_patches: Vec::new(),
            selected_index: 0,
            numeric_input: String::new(),
            use_numeric: false,
        }
    }

    pub fn open_for_device(&mut self, device_name: String, patches: Vec<(String, u8)>) {
        self.is_active = true;
        self.current_device = device_name;
        self.selected_index = 0;
        
        if patches.is_empty() {
            self.use_numeric = true;
            self.numeric_input.clear();
        } else {
            self.use_numeric = false;
            self.available_patches = patches;
        }
    }

    pub fn close(&mut self) {
        self.is_active = false;
        self.numeric_input.clear();
    }

    pub fn selected_patch(&self) -> Option<u8> {
        if self.use_numeric {
            self.numeric_input.parse::<u8>().ok()
        } else if self.selected_index < self.available_patches.len() {
            Some(self.available_patches[self.selected_index].1)
        } else {
            None
        }
    }

    pub fn selected_patch_name(&self) -> Option<String> {
        if self.use_numeric {
            None
        } else if self.selected_index < self.available_patches.len() {
            Some(self.available_patches[self.selected_index].0.clone())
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
    pub display_page_offset: u16,  // For scrolling within long pages when card is expanded
    pub card_expanded: bool,
    pub settings_open: bool,
    pub view_manager: ViewManager,
    pub active_device: Option<String>,  // Currently active MIDI device ID
    pub active_patch: Option<String>,   // Currently active patch name
    pub patch_selection: PatchSelectionState,  // For manual patch selection
    #[cfg(feature = "midi")]
    pub midi_output: MidiOutputPort,    // MIDI output port for sending program changes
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
            active_patch: None,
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
            active_patch: None,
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

    /// Update active device and patch from current arrangement's MIDI routing
    pub fn update_active_device(&mut self) {
        let device = self.arrangement().midi.device.clone();
        let patch = self.arrangement().midi.auto_patch.clone();
        self.active_device = device;
        self.active_patch = patch;
    }

    /// Check if the MIDI device has changed from the previously active device
    pub fn has_device_changed(&self) -> bool {
        let arrangement = self.arrangement();
        arrangement.midi.device != self.active_device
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
