use crate::domain::{Arrangement, Page, Set};

#[derive(Clone, Copy, Debug)]
pub enum Command {
    PreviousSong,
    NextSong,
    PreviousPage,
    NextPage,
    ScrollUp,
    ScrollDown,
    ToggleCard,
}

pub struct Session {
    pub set: Set,
    pub song: usize,
    pub page: usize,
    pub scroll: u16,
    pub card_expanded: bool,
}

impl Session {
    pub fn new(set: Set) -> Self {
        Self {
            set,
            song: 0,
            page: 0,
            scroll: 0,
            card_expanded: false,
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
                self.scroll = 0;
            }
            Command::NextSong if self.song + 1 < self.set.entries.len() => {
                self.song += 1;
                self.page = 0;
                self.scroll = 0;
            }
            Command::PreviousPage if self.page > 0 => {
                self.page -= 1;
                self.scroll = 0;
            }
            Command::NextPage if self.page + 1 < self.arrangement().pages.len() => {
                self.page += 1;
                self.scroll = 0;
            }
            Command::ScrollUp => self.scroll = self.scroll.saturating_sub(1),
            Command::ScrollDown => self.scroll = self.scroll.saturating_add(1),
            Command::ToggleCard => self.card_expanded = !self.card_expanded,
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
    fn navigation_clamps_and_resets_page_and_scroll_on_song_change() {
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
        session.apply(Command::ScrollDown);
        session.apply(Command::PreviousSong);
        assert_eq!((session.song, session.page, session.scroll), (0, 0, 0));
    }
}
