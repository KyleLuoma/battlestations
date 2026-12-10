use std::{
    fs,
    path::{Path, PathBuf},
    sync::mpsc::{self, Receiver, TryRecvError},
    thread,
};

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout},
    style::Modifier,
    widgets::{Block, Borders, Clear, Paragraph, Wrap},
};

use crate::{
    ai::{self, Draft},
    domain::{Insets, Set},
    ui::safe_area,
};

enum Stage {
    Editing,
    Waiting(Receiver<Result<Draft, String>>),
    Review(Draft),
    FileBrowser(FileBrowser),
}

struct FileBrowser {
    cwd: PathBuf,
    files: Vec<PathBuf>,
    selected: usize,
    target_field: usize,
}

impl FileBrowser {
    fn new(cwd: PathBuf, field: usize) -> Self {
        let files = fs::read_dir(&cwd)
            .ok()
            .and_then(|dir| {
                let mut paths: Vec<_> = dir
                    .filter_map(|e| e.ok())
                    .map(|e| e.path())
                    .filter(|p| {
                        !p.file_name()
                            .map_or(false, |n| n.to_string_lossy().starts_with('.'))
                    })
                    .collect();
                paths.sort();
                Some(paths)
            })
            .unwrap_or_default();
        Self {
            cwd,
            files,
            selected: 0,
            target_field: field,
        }
    }

    fn handle(&mut self, key: KeyEvent) -> Option<PathBuf> {
        match key.code {
            KeyCode::Down => {
                self.selected = (self.selected + 1).min(self.files.len().saturating_sub(1))
            }
            KeyCode::Up => self.selected = self.selected.saturating_sub(1),
            KeyCode::Enter if self.selected < self.files.len() => {
                let selected = self.files[self.selected].clone();
                if selected.is_dir() {
                    *self = Self::new(selected, self.target_field);
                    return None;
                } else {
                    return Some(selected);
                }
            }
            KeyCode::Backspace | KeyCode::Left if self.cwd.parent().is_some() => {
                *self = Self::new(self.cwd.parent().unwrap().to_path_buf(), self.target_field);
            }
            _ => {}
        }
        None
    }

    fn draw(&self, frame: &mut Frame<'_>, area: ratatui::layout::Rect) {
        let entries: Vec<_> = self
            .files
            .iter()
            .take(area.height.saturating_sub(3) as usize)
            .enumerate()
            .map(|(i, path)| {
                let marker = if i == self.selected { "> " } else { "  " };
                let name = path
                    .file_name()
                    .map(|n| n.to_string_lossy())
                    .unwrap_or_default();
                let suffix = if path.is_dir() { "/" } else { "" };
                ratatui::text::Line::from(format!("{marker}{name}{suffix}"))
            })
            .collect();
        frame.render_widget(Paragraph::new(entries).wrap(Wrap { trim: false }), area);
    }
}

pub struct Generation {
    fields: [String; 4],
    field_cursors: [usize; 4],
    selected: usize,
    status: String,
    scroll: u16,
    expected_set: String,
    stage: Stage,
}

impl Generation {
    pub fn new() -> Self {
        Self {
            fields: [
                String::new(),
                String::new(),
                String::new(),
                ".local/reflection.json".into(),
            ],
            field_cursors: [0, 0, 0, 25],
            selected: 0,
            status: String::new(),
            scroll: 0,
            expected_set: String::new(),
            stage: Stage::Editing,
        }
    }

    pub fn update(&mut self) -> bool {
        if let Stage::Waiting(receiver) = &self.stage {
            match receiver.try_recv() {
                Ok(Ok(draft)) => {
                    self.stage = Stage::Review(draft);
                    self.status.clear();
                    return true;
                }
                Ok(Err(error)) => {
                    self.stage = Stage::Editing;
                    self.status = error;
                    return true;
                }
                Err(TryRecvError::Disconnected) => {
                    self.stage = Stage::Editing;
                    self.status = "Generation worker stopped unexpectedly".into();
                    return true;
                }
                Err(TryRecvError::Empty) => {}
            }
        }
        false
    }

    fn start(&mut self, set_path: &Path) {
        if self.fields.iter().any(|field| field.trim().is_empty()) {
            self.status = "All fields are required".into();
            return;
        }
        if let Err(error) = ai::validate_filename(&self.fields[2]) {
            self.status = format!("{error:#}");
            return;
        }
        let parent = set_path
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or_else(|| Path::new("."));
        match parent.join(&self.fields[2]).try_exists() {
            Ok(true) => {
                self.status = "Card filename already exists; choose a new filename".into();
                return;
            }
            Err(error) => {
                self.status = format!("Cannot check card filename: {error}");
                return;
            }
            Ok(false) => {}
        }
        match fs::read_to_string(set_path) {
            Ok(text) => self.expected_set = text,
            Err(error) => {
                self.status = format!("Cannot read current set: {error}");
                return;
            }
        }
        let source = PathBuf::from(&self.fields[0]);
        let context = self.fields[1].clone();
        let config = PathBuf::from(&self.fields[3]);
        let (sender, receiver) = mpsc::channel();
        thread::spawn(move || {
            let result =
                ai::generate(&config, &source, &context).map_err(|error| format!("{error:#}"));
            let _ = sender.send(result);
        });
        self.stage = Stage::Waiting(receiver);
        self.status.clear();
    }

    pub fn handle(&mut self, key: KeyEvent, set_path: &Path) -> Option<Set> {
        match &mut self.stage {
            Stage::Editing => match key.code {
                KeyCode::Tab | KeyCode::Down => {
                    self.selected = (self.selected + 1) % self.fields.len()
                }
                KeyCode::BackTab | KeyCode::Up => {
                    self.selected = (self.selected + self.fields.len() - 1) % self.fields.len()
                }
                KeyCode::Char('l') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                    self.stage =
                        Stage::FileBrowser(FileBrowser::new(PathBuf::from("."), self.selected));
                }
                KeyCode::Enter if self.selected + 1 == self.fields.len() => self.start(set_path),
                KeyCode::Enter => self.selected += 1,
                KeyCode::Backspace => {
                    let pos = self.field_cursors[self.selected];
                    if pos > 0 {
                        self.fields[self.selected].remove(pos - 1);
                        self.field_cursors[self.selected] -= 1;
                    }
                }
                KeyCode::Delete => {
                    let pos = self.field_cursors[self.selected];
                    if pos < self.fields[self.selected].len() {
                        self.fields[self.selected].remove(pos);
                    }
                }
                KeyCode::Left => {
                    self.field_cursors[self.selected] =
                        self.field_cursors[self.selected].saturating_sub(1)
                }
                KeyCode::Right => {
                    self.field_cursors[self.selected] = (self.field_cursors[self.selected] + 1)
                        .min(self.fields[self.selected].len())
                }
                KeyCode::Home => self.field_cursors[self.selected] = 0,
                KeyCode::End => {
                    self.field_cursors[self.selected] = self.fields[self.selected].len()
                }
                KeyCode::Char(c)
                    if !key
                        .modifiers
                        .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT)
                        && !c.is_control() =>
                {
                    let pos = self.field_cursors[self.selected];
                    self.fields[self.selected].insert(pos, c);
                    self.field_cursors[self.selected] += 1;
                }
                _ => {}
            },
            Stage::Waiting(_) => {}
            Stage::Review(draft) => match key.code {
                KeyCode::Up | KeyCode::PageUp => self.scroll = self.scroll.saturating_sub(1),
                KeyCode::Down | KeyCode::PageDown => self.scroll = self.scroll.saturating_add(1),
                KeyCode::Char('s') => {
                    match ai::add_to_set(set_path, &self.expected_set, &self.fields[2], draft) {
                        Ok(set) => return Some(set),
                        Err(error) => self.status = format!("{error:#}"),
                    }
                }
                _ => {}
            },
            Stage::FileBrowser(browser) => {
                if key.code == KeyCode::Esc {
                    self.stage = Stage::Editing;
                } else if let Some(selected) = browser.handle(key) {
                    self.fields[browser.target_field] = selected.to_string_lossy().to_string();
                    self.field_cursors[browser.target_field] =
                        self.fields[browser.target_field].len();
                    self.stage = Stage::Editing;
                }
            }
        }
        None
    }

    pub fn can_close(&self) -> bool {
        !matches!(self.stage, Stage::Waiting(_))
    }

    pub fn draw(&self, frame: &mut Frame<'_>, insets: &Insets) {
        let area = safe_area(frame.area(), insets);
        if area.width < 50 || area.height < 12 {
            frame.render_widget(
                Paragraph::new("Display area too small for generation. Press Esc to return."),
                area,
            );
            return;
        }
        frame.render_widget(Clear, area);
        let block = Block::default()
            .title(" Generate song card ")
            .borders(Borders::ALL);
        let inner = block.inner(area);
        frame.render_widget(block, area);
        match &self.stage {
            Stage::Editing => {
                let layout = Layout::default()
                    .direction(Direction::Vertical)
                    .constraints([
                        Constraint::Length(2),
                        Constraint::Length(5),
                        Constraint::Length(2),
                        Constraint::Min(2),
                    ])
                    .split(inner);
                frame.render_widget(
                    Paragraph::new(
                        "Source text and context are sent to the configured model service.\nCtrl+L: file browser",
                    ),
                    layout[0],
                );
                let labels = [
                    "Source file",
                    "Performance context",
                    "New card filename",
                    "Model config",
                ];
                let lines: Vec<_> = labels
                    .iter()
                    .enumerate()
                    .map(|(i, label)| {
                        let marker = if i == self.selected { "> " } else { "  " };
                        let field = &self.fields[i];
                        let cursor_pos = self.field_cursors[i];
                        let (before, after) = field.split_at(cursor_pos.min(field.len()));
                        let _after_char = after.chars().next().unwrap_or(' ');
                        let after_rest = after.chars().skip(1).collect::<String>();
                        let line = format!("{marker}{label}: {before}\u{2588}{after_rest}");
                        if i == self.selected {
                            ratatui::text::Line::styled(
                                line,
                                ratatui::style::Style::default().add_modifier(Modifier::BOLD),
                            )
                        } else {
                            ratatui::text::Line::from(line)
                        }
                    })
                    .collect();
                frame.render_widget(Paragraph::new(lines), layout[1]);
                frame.render_widget(
                    Paragraph::new("Tab/Up/Down: navigate  Left/Right/Home/End: cursor  Enter on last: send  Esc: cancel"),
                    layout[2],
                );
                frame.render_widget(
                    Paragraph::new(self.status.as_str()).wrap(Wrap { trim: false }),
                    layout[3],
                );
            }
            Stage::Waiting(_) => {
                frame.render_widget(
                    Paragraph::new(
                        "Waiting for model response (up to 90 seconds)...\nCtrl+C quits.",
                    ),
                    inner,
                );
            }
            Stage::Review(draft) => {
                let layout = Layout::default()
                    .direction(Direction::Vertical)
                    .constraints([
                        Constraint::Min(1),
                        Constraint::Length(3),
                        Constraint::Length(3),
                    ])
                    .split(inner);
                frame.render_widget(
                    Paragraph::new(draft.yaml.as_str())
                        .wrap(Wrap { trim: false })
                        .scroll((self.scroll, 0)),
                    layout[0],
                );
                frame.render_widget(
                    Paragraph::new("Review carefully. s: save and add to set  Esc: discard  Up/Down: scroll\nSet comments and formatting will be lost.").wrap(Wrap { trim: false }),
                    layout[1],
                );
                frame.render_widget(
                    Paragraph::new(self.status.as_str()).wrap(Wrap { trim: false }),
                    layout[2],
                );
            }
            Stage::FileBrowser(browser) => {
                let layout = Layout::default()
                    .direction(Direction::Vertical)
                    .constraints([Constraint::Min(1), Constraint::Length(2)])
                    .split(inner);
                frame.render_widget(
                    Paragraph::new(format!(
                        "{}  (Up/Down: navigate  Enter: select  Backspace: up  Esc: cancel)",
                        browser.cwd.display()
                    ))
                    .wrap(Wrap { trim: false }),
                    layout[1],
                );
                browser.draw(frame, layout[0]);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crossterm::event::{KeyEventKind, KeyEventState};

    fn key(code: KeyCode) -> KeyEvent {
        KeyEvent {
            code,
            modifiers: KeyModifiers::NONE,
            kind: KeyEventKind::Press,
            state: KeyEventState::NONE,
        }
    }

    #[test]
    fn form_requires_values_and_valid_filename_before_sending() {
        let mut generation = Generation::new();
        generation.selected = 3;
        generation.handle(key(KeyCode::Enter), Path::new("unused.yaml"));
        assert_eq!(generation.status, "All fields are required");
        generation.fields[0] = "source.txt".into();
        generation.fields[1] = "guitar".into();
        generation.fields[2] = "../other.yaml".into();
        generation.handle(key(KeyCode::Enter), Path::new("unused.yaml"));
        assert!(generation.status.contains("filename"));
        assert!(matches!(generation.stage, Stage::Editing));
    }
}
