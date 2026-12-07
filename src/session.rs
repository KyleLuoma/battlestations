use crate::domain::{Arrangement, Page, Set};
use crate::view_manager::ViewManager;

#[derive(Clone, Copy, Debug)]
pub enum Command {
    PreviousSong,
    NextSong,
    PreviousPage,
    NextPage,
    ToggleCard,
    PreviousView,
    NextView,
}

pub struct Session {
    pub set: Set,
    pub song: usize,
    pub page: usize,
    pub display_page_offset: u16,  // For scrolling within long pages when card is expanded
    pub card_expanded: bool,
    pub view_manager: ViewManager,
}

impl Session {
    pub fn new(set: Set) -> Self {
        Self {
            set,
            song: 0,
            page: 0,
            display_page_offset: 0,
            card_expanded: false,
            view_manager: ViewManager::new(),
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
                if self.card_expanded && self.display_page_offset > 0 {
                    // When expanded, navigate through display pages (content of one page)
                    self.display_page_offset = self.display_page_offset.saturating_sub(1);
                } else if !self.card_expanded && self.page > 0 {
                    // When not expanded, navigate through arrangement pages
                    self.page -= 1;
                    self.display_page_offset = 0;
                }
            }
            Command::NextPage => {
                if self.card_expanded {
                    // When expanded, navigate through display pages
                    self.display_page_offset = self.display_page_offset.saturating_add(1);
                } else if self.page + 1 < self.arrangement().pages.len() {
                    // When not expanded, navigate through arrangement pages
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
