use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout, Rect},
    style::{Modifier, Style},
    text::Line,
    widgets::{Block, BorderType, Borders, List, ListItem, ListState, Paragraph},
};

use crate::{domain::Insets, session::Session};

pub(crate) fn safe_area(area: Rect, insets: &Insets) -> Rect {
    let left = insets.left.min(area.width);
    let top = insets.top.min(area.height);
    Rect {
        x: area.x.saturating_add(left),
        y: area.y.saturating_add(top),
        width: area.width.saturating_sub(left).saturating_sub(insets.right),
        height: area
            .height
            .saturating_sub(top)
            .saturating_sub(insets.bottom),
    }
}

pub fn content_lines(session: &Session, width: u16) -> Vec<Line<'static>> {
    let mut lines = Vec::new();
    for section in &session.page().sections {
        if !session.view_manager.is_visible(section.kind) {
            continue;
        }
        let theme = &session.set.theme;
        let mut title_style = theme.ui.section_title.style();
        let mut content_style = theme.ui.section_content.style();
        if let Some(section_style) = theme.sections.get(&section.kind) {
            title_style = title_style.patch(section_style.title.style());
            content_style = content_style.patch(section_style.content.style());
        }
        lines.push(Line::styled(
            section.title.clone(),
            title_style.add_modifier(Modifier::BOLD),
        ));
        if section.content.is_empty() {
            lines.push(Line::styled("(empty)", content_style));
        } else {
            for content in &section.content {
                for source_line in content.split('\n') {
                    if source_line.is_empty() {
                        lines.push(Line::default());
                    } else {
                        for wrapped in textwrap::wrap(source_line, usize::from(width.max(1))) {
                            lines.push(Line::styled(wrapped.into_owned(), content_style));
                        }
                    }
                }
            }
        }
        lines.push(Line::default());
    }
    if lines.is_empty() {
        lines.push(Line::styled(
            "No sections visible in this view.",
            session.set.theme.ui.section_content.style(),
        ));
    }
    lines
}

/// Find line indices where new sections start (section titles are bold)
pub fn find_section_boundaries(lines: &[Line]) -> Vec<usize> {
    let mut boundaries = vec![0]; // First line is always a boundary
    for (i, line) in lines.iter().enumerate() {
        // Section titles are styled with BOLD modifier
        if i > 0 && line.style.add_modifier.contains(Modifier::BOLD) {
            boundaries.push(i);
        }
    }
    boundaries
}

/// Calculate next scroll position based on section boundaries
/// 
/// display_page_offset is a LINE OFFSET (which line to show at the top),
/// not a page number. This allows smooth scrolling within pages.
pub fn next_section_offset(lines: &[Line], current_offset: usize, page_height: usize) -> usize {
    if lines.is_empty() || page_height == 0 {
        return current_offset;
    }
    
    let boundaries = find_section_boundaries(lines);
    
    // current_offset is already a line number, find the first section boundary after current
    for &boundary in &boundaries {
        if boundary > current_offset && boundary < lines.len() {
            // Clamp so we don't scroll past the end
            return boundary.min(lines.len().saturating_sub(page_height));
        }
    }
    
    // No next section found, already at end
    current_offset
}

/// Calculate previous scroll position based on section boundaries
/// 
/// display_page_offset is a LINE OFFSET (which line to show at the top),
/// not a page number. This allows smooth scrolling within pages.
pub fn prev_section_offset(lines: &[Line], current_offset: usize, page_height: usize) -> usize {
    if lines.is_empty() {
        return 0;
    }
    
    let boundaries = find_section_boundaries(lines);
    
    // current_offset is a line number, find the first section boundary before current
    for &boundary in boundaries.iter().rev() {
        if boundary < current_offset {
            // Clamp to valid range
            return boundary.min(lines.len().saturating_sub(page_height));
        }
    }
    
    0
}

pub fn draw(frame: &mut Frame<'_>, session: &mut Session) {
    let area = safe_area(frame.area(), &session.set.view.insets);
    frame.render_widget(
        Block::default().style(session.set.theme.ui.background.style()),
        area,
    );
    if area.width < 50 || area.height < 12 {
        let warning_area = if area.width == 0 || area.height == 0 {
            frame.area()
        } else {
            area
        };
        frame.render_widget(
            Paragraph::new("Display area too small. Reduce view.insets or enlarge the terminal. Press q to quit.")
                .style(session.set.theme.ui.warning.style()),
            warning_area,
        );
        return;
    }

    let border_type = if session.set.view.ascii_borders {
        BorderType::Plain
    } else {
        BorderType::Rounded
    };
    let theme = &session.set.theme;
    let block = |title: String, title_style: Style| {
        let block = Block::default()
            .title(title)
            .title_style(title_style)
            .borders(Borders::ALL)
            .border_style(theme.ui.border.style());
        if session.set.view.ascii_borders {
            block.border_set(ratatui::symbols::border::Set {
                top_left: "+",
                top_right: "+",
                bottom_left: "+",
                bottom_right: "+",
                vertical_left: "|",
                vertical_right: "|",
                horizontal_top: "-",
                horizontal_bottom: "-",
            })
        } else {
            block.border_type(border_type)
        }
    };
    let vertical = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(6),
            Constraint::Length(2),
        ])
        .split(area);
    frame.render_widget(
        Paragraph::new(format!(
            "{}  |  song {}/{}  |  page {}/{}  |  [{}]",
            session.set.title,
            session.song + 1,
            session.set.entries.len(),
            session.page + 1,
            session.arrangement().pages.len(),
            session.view_manager.current().name
        ))
        .style(theme.ui.header.style())
        .block(block(" Performance ".into(), theme.ui.panel_title.style())),
        vertical[0],
    );

    let card_area = if session.card_expanded {
        vertical[1]
    } else {
        let columns = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Percentage(27), Constraint::Percentage(73)])
            .split(vertical[1]);
        let entries: Vec<_> = session
            .set
            .entries
            .iter()
            .map(|entry| ListItem::new(format!("{} - {}", entry.song.artist, entry.song.title)))
            .collect();
        let mut list_state = ListState::default().with_selected(Some(session.song));
        frame.render_stateful_widget(
            List::new(entries)
                .style(theme.ui.set_item.style())
                .block(block(" Set ".into(), theme.ui.panel_title.style()))
                .highlight_symbol("> ")
                .highlight_style(theme.ui.selected.style().add_modifier(Modifier::BOLD)),
            columns[0],
            &mut list_state,
        );
        columns[1]
    };

    let entry = &session.set.entries[session.song];
    let title = format!(
        " {} - {} | {} | {} ",
        entry.song.artist,
        entry.song.title,
        session.arrangement().role,
        session.page().id
    );
    let card = block(title, theme.ui.card_title.style());
    let inner = card.inner(card_area);
    
    // For expanded card view, use two-column layout if wide enough
    if session.card_expanded && inner.width > 100 {
        // Split into two columns
        let col_width = (inner.width.saturating_sub(1)) / 2;
        let cols = Layout::default()
            .direction(Direction::Horizontal)
            .constraints([Constraint::Length(col_width), Constraint::Min(1)])
            .split(inner);
        
        let lines = content_lines(session, col_width);
        let page_height = inner.height as usize;
        
        // Clamp scroll position
        let max_offset = lines.len().saturating_sub(page_height);
        let clamped_offset = (session.display_page_offset as usize).min(max_offset);
        let start = clamped_offset;
        
        // Left column: lines [start, start + page_height)
        let left_end = (start + page_height).min(lines.len());
        let left_lines: Vec<Line> = lines[start..left_end].to_vec();
        
        // Right column: lines [start + page_height, start + 2*page_height)
        let right_start = left_end;
        let right_end = (right_start + page_height).min(lines.len());
        let right_lines: Vec<Line> = if right_start < lines.len() {
            lines[right_start..right_end].to_vec()
        } else {
            vec![]
        };
        
        // Render left column
        frame.render_widget(
            Paragraph::new(left_lines),
            cols[0],
        );
        
        // Render right column if there's content
        if !right_lines.is_empty() {
            frame.render_widget(
                Paragraph::new(right_lines),
                cols[1],
            );
        }
        
        // Render border around entire card area
        frame.render_widget(card, card_area);
    } else {
        // Single column layout (for narrow terminals or collapsed card)
        let lines = content_lines(session, inner.width);
        
        let display_lines = if session.card_expanded && lines.len() > inner.height as usize {
            let page_height = inner.height as usize;
            
            // display_page_offset is a LINE OFFSET
            // Clamp it to valid range: can scroll up to (lines.len() - page_height)
            let max_offset = lines.len().saturating_sub(page_height);
            let clamped_offset = (session.display_page_offset as usize).min(max_offset);
            let start = clamped_offset;
            let end = (start + page_height).min(lines.len());
            
            let mut paged: Vec<Line> = lines[start..end].to_vec();
            
            // Add page indicator if there are multiple pages
            let total_pages = (lines.len() + page_height - 1) / page_height;
            let current_page = (start / page_height) + 1;
            if total_pages > 1 {
                paged.push(Line::styled(
                    format!("--- page {}/{} ---", current_page, total_pages),
                    session.set.theme.ui.section_content.style(),
                ));
            }
            
            paged
        } else {
            lines
        };
        
        frame.render_widget(
            Paragraph::new(display_lines)
                .block(card),
            card_area,
        );
    }
    frame.render_widget(
        Paragraph::new(
            "Up/Down: song  PgUp/PgDn: page  Left/Right: scroll  Tab: view  g: generate  Enter: toggle set  q: quit",
        )
        .style(theme.ui.footer.style()),
        vertical[2],
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{config::load_set, domain::SectionKind, session::Command};
    use ratatui::{Terminal, backend::TestBackend};
    use std::path::Path;

    #[test]
    fn insets_are_clamped_without_underflow() {
        let rect = Rect::new(0, 0, 170, 48);
        let insets = Insets {
            top: 3,
            right: 6,
            bottom: 3,
            left: 6,
        };
        assert_eq!(safe_area(rect, &insets), Rect::new(6, 3, 158, 42));
        let excessive = Insets {
            top: 100,
            right: 500,
            bottom: 100,
            left: 500,
        };
        assert_eq!(safe_area(rect, &excessive), Rect::new(170, 48, 0, 0));
    }

    #[test]
    fn draws_card_in_safe_area_and_changes_pages() {
        let set = load_set(Path::new(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/examples/set.yaml"
        )))
        .unwrap();
        let mut session = Session::new(set);
        session.apply(Command::NextSong);
        session.apply(Command::NextPage);
        let mut terminal = Terminal::new(TestBackend::new(170, 48)).unwrap();
        terminal.draw(|frame| draw(frame, &mut session)).unwrap();
        let buffer = terminal.backend().buffer();
        assert_eq!(buffer[(6, 3)].symbol(), "+");
        assert_eq!(buffer[(0, 0)].symbol(), " ");
        let text: String = buffer.content().iter().map(|cell| cell.symbol()).collect();
        assert!(text.contains("Patch note"));
        assert!(text.contains("page 2/2"));
    }

    #[test]
    fn card_toggle_hides_and_restores_set_without_losing_navigation() {
        let set = load_set(Path::new(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/examples/set.yaml"
        )))
        .unwrap();
        let mut session = Session::new(set);
        session.apply(Command::NextSong);
        session.apply(Command::NextPage);
        let mut terminal = Terminal::new(TestBackend::new(170, 48)).unwrap();
        terminal.draw(|frame| draw(frame, &mut session)).unwrap();
        let row: String = (6..164)
            .map(|x| terminal.backend().buffer()[(x, 6)].symbol())
            .collect();
        assert!(row.contains(" Set "));
        session.apply(Command::ToggleCard);
        terminal.draw(|frame| draw(frame, &mut session)).unwrap();
        let row: String = (6..164)
            .map(|x| terminal.backend().buffer()[(x, 6)].symbol())
            .collect();
        assert!(!row.contains(" Set "));
        assert!(row.contains("Practice Song"));
        assert_eq!((session.song, session.page), (1, 1));
        assert_eq!(terminal.backend().buffer()[(0, 0)].symbol(), " ");
        session.apply(Command::ToggleCard);
        terminal.draw(|frame| draw(frame, &mut session)).unwrap();
        let row: String = (6..164)
            .map(|x| terminal.backend().buffer()[(x, 6)].symbol())
            .collect();
        assert!(row.contains(" Set "));
        assert_eq!((session.song, session.page), (1, 1));
    }

    #[test]
    fn applies_theme_to_ui_and_section_overrides() {
        let set = load_set(Path::new(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/examples/set.yaml"
        )))
        .unwrap();
        let mut session = Session::new(set);
        session.set.theme =
            serde_yaml_ng::from_str(include_str!("../examples/theme.yaml")).unwrap();
        let mut terminal = Terminal::new(TestBackend::new(170, 48)).unwrap();
        terminal.draw(|frame| draw(frame, &mut session)).unwrap();
        let buffer = terminal.backend().buffer();
        assert_eq!(buffer[(6, 3)].fg, ratatui::style::Color::Cyan);
        assert_eq!(buffer[(8, 7)].fg, ratatui::style::Color::Black);
        assert_eq!(buffer[(8, 7)].bg, ratatui::style::Color::LightCyan);
        assert_eq!(buffer[(160, 44)].bg, ratatui::style::Color::Black);
        assert_eq!(buffer[(0, 0)].bg, ratatui::style::Color::Reset);
        let row: String = (6..164).map(|x| buffer[(x, 7)].symbol()).collect();
        let chords_x = 6 + row.find("Chords").unwrap() as u16;
        assert_eq!(buffer[(chords_x, 7)].fg, ratatui::style::Color::LightYellow);
        assert_eq!(buffer[(chords_x, 8)].fg, ratatui::style::Color::LightGreen);
    }

    #[test]
    fn section_overrides_inherit_unspecified_colors() {
        let set = load_set(Path::new(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/examples/set.yaml"
        )))
        .unwrap();
        let mut session = Session::new(set);
        session.set.theme = serde_yaml_ng::from_str(
            "schema_version: 1\nui:\n  section_title:\n    foreground: red\n    background: blue\n  section_content:\n    foreground: green\n    background: black\nsections:\n  chord_chart:\n    title:\n      foreground: yellow\n    content:\n      background: white\n",
        )
        .unwrap();
        let mut terminal = Terminal::new(TestBackend::new(170, 48)).unwrap();
        terminal.draw(|frame| draw(frame, &mut session)).unwrap();
        let buffer = terminal.backend().buffer();
        let row: String = (6..164).map(|x| buffer[(x, 7)].symbol()).collect();
        let chords_x = 6 + row.find("Chords").unwrap() as u16;
        assert_eq!(buffer[(chords_x, 7)].fg, ratatui::style::Color::Yellow);
        assert_eq!(buffer[(chords_x, 7)].bg, ratatui::style::Color::Blue);
        assert_eq!(buffer[(chords_x, 8)].fg, ratatui::style::Color::Green);
        assert_eq!(buffer[(chords_x, 8)].bg, ratatui::style::Color::White);
        assert_eq!(buffer[(chords_x, 10)].fg, ratatui::style::Color::Red);
        assert_eq!(buffer[(chords_x, 10)].bg, ratatui::style::Color::Blue);
    }

    #[test]
    fn section_aware_scroll_jumps_to_next_section() {
        let set = load_set(Path::new(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/examples/set.yaml"
        )))
        .unwrap();
        let session = Session::new(set);
        let lines = content_lines(&session, 80);
        
        // Find where sections start (should be at line 0 and multiple other positions)
        let boundaries = find_section_boundaries(&lines);
        assert!(!boundaries.is_empty(), "Should have at least one section");
        
        // Page height of 10 lines per page
        let page_height = 10;
        
        // Starting from page 0, next_section_offset should find the next section
        let next_offset_page = next_section_offset(&lines, 0, page_height);
        
        // If there are multiple sections and they don't all fit in the first page,
        // we should move to a later page
        if boundaries.len() > 1 && boundaries[1] >= page_height {
            assert!(next_offset_page > 0, "Should jump forward when next section is outside current page");
        }
        
        // Test backwards navigation if we jumped forward
        if next_offset_page > 0 {
            let prev_offset_page = prev_section_offset(&lines, next_offset_page, page_height);
            assert!(prev_offset_page < next_offset_page, "Previous should go backwards");
        }
    }
}
