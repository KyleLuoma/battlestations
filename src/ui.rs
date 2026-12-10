use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, List, ListItem, ListState, Paragraph},
};

use crate::{domain::Insets, session::Session};

/// Parse hex color string (#RRGGBB) to ratatui Color
fn parse_hex_color(hex: &str) -> Option<Color> {
    if let Some(hex) = hex.strip_prefix('#')
        && hex.len() == 6
        && hex.bytes().all(|c| c.is_ascii_hexdigit())
    {
        if let Ok(rgb) = u32::from_str_radix(hex, 16) {
            return Some(Color::Rgb((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8));
        }
    }
    None
}

/// Generate instrument color legend for display in header
/// Returns a Vec<Span> with colored instrument names
fn instrument_legend(session: &Session) -> Vec<Span<'static>> {
    let arrangement = session.arrangement();
    if arrangement.instruments.is_empty() {
        return vec![];
    }

    let mut legend = vec![Span::raw("  [")];

    for (idx, instrument) in arrangement.instruments.iter().enumerate() {
        if idx > 0 {
            legend.push(Span::raw(" | "));
        }

        let name = instrument.name.clone();
        if let Some(ref color_hex) = instrument.color {
            if let Some(color) = parse_hex_color(color_hex) {
                legend.push(Span::styled(name, Style::default().fg(color)));
            } else {
                legend.push(Span::raw(name));
            }
        } else {
            legend.push(Span::raw(name));
        }
    }

    legend.push(Span::raw("]"));
    legend
}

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

fn push_styled_text(
    output: &mut Vec<Line<'static>>,
    text: &str,
    style: Style,
    width: usize,
    current: &mut Vec<Span<'static>>,
    current_width: &mut usize,
) {
    let mut chunk = String::new();
    for ch in text.chars() {
        if *current_width == width && !current.is_empty() {
            if !chunk.is_empty() {
                current.push(Span::styled(std::mem::take(&mut chunk), style));
            }
            output.push(Line::from(std::mem::take(current)));
            *current_width = 0;
        }
        chunk.push(ch);
        *current_width += 1;
        if *current_width == width {
            current.push(Span::styled(std::mem::take(&mut chunk), style));
        }
    }
    if !chunk.is_empty() {
        current.push(Span::styled(chunk, style));
    }
}

pub fn content_lines(session: &Session, width: u16) -> Vec<Line<'static>> {
    let mut lines = Vec::new();
    let arrangement = session.arrangement();

    for section in &session.page().sections {
        let kind = section.kind();
        if !session.view_manager.is_visible(kind) {
            continue;
        }
        let theme = &session.set.theme;
        let mut title_style = theme.ui.section_title.style();
        let mut content_style = theme.ui.section_content.style();
        let mut event_style = Style::default().fg(Color::White);
        if let Some(section_style) = theme.sections.get(&kind) {
            title_style = title_style.patch(section_style.title.style());
            content_style = content_style.patch(section_style.content.style());
            event_style = event_style.patch(section_style.events.style());
        }

        // Apply instrument color if section has instruments
        if !section.instruments().is_empty() {
            if let Some(first_instrument_id) = section.instruments().first() {
                if let Some(instrument) = arrangement
                    .instruments
                    .iter()
                    .find(|i| &i.id == first_instrument_id)
                {
                    if let Some(ref color_hex) = instrument.color {
                        if let Some(color) = parse_hex_color(color_hex) {
                            content_style = content_style.fg(color);
                        }
                    }
                }
            }
        }

        lines.push(Line::styled(
            section.title().to_owned(),
            title_style.add_modifier(Modifier::BOLD),
        ));
        if section.is_empty() {
            lines.push(Line::styled("(empty)", content_style));
        } else {
            if let crate::domain::Section::LyricCues {
                lines: lyric_lines, ..
            } = section
            {
                let width = usize::from(width.max(1));
                for lyric_line in lyric_lines {
                    let mut rendered = Vec::new();
                    let mut rendered_width = 0;
                    for segment in &lyric_line.segments {
                        for event in &segment.events {
                            push_styled_text(
                                &mut lines,
                                &format!("[{}] ", event.label()),
                                event_style,
                                width,
                                &mut rendered,
                                &mut rendered_width,
                            );
                        }
                        push_styled_text(
                            &mut lines,
                            &segment.lyrics,
                            content_style,
                            width,
                            &mut rendered,
                            &mut rendered_width,
                        );
                    }
                    if !rendered.is_empty() {
                        lines.push(Line::from(rendered));
                    }
                }
                lines.push(Line::default());
                continue;
            }
            for content in section.display_lines() {
                for source_line in content.split('\n') {
                    if source_line.is_empty() {
                        lines.push(Line::default());
                    } else {
                        for wrapped in textwrap::wrap(source_line, usize::from(width.max(1))) {
                            lines.push(Line::from(Span::styled(
                                wrapped.into_owned(),
                                content_style,
                            )));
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

    // If settings is open, render full-page settings view instead of normal view
    if session.settings_open {
        draw_settings_fullpage(frame, session, area);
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

    // Build header with instrument legend and MIDI device info
    let mut header_spans = vec![Span::raw(format!(
        "{}  |  song {}/{}  |  page {}/{}  |  [{}]",
        session.set.title,
        session.song + 1,
        session.set.entries.len(),
        session.page + 1,
        session.arrangement().pages.len(),
        session.view_manager.current().name
    ))];

    // Add active MIDI device/patch display if available
    if let Some(ref device) = session.active_device {
        let device_display = session.active_device_name.as_deref().unwrap_or(device);
        let patch_display = session
            .active_patches
            .get(device)
            .map(|patch| patch.info.name.as_str())
            .unwrap_or("?");
        header_spans.push(Span::raw("  |  "));
        header_spans.push(Span::styled(
            format!("[{}: {}]", device_display, patch_display),
            theme.ui.selected.style(),
        ));
    }

    // Add instrument legend if there are instruments
    let legend = instrument_legend(session);
    if !legend.is_empty() {
        header_spans.push(Span::raw("\n"));
        header_spans.extend(legend);
    }

    frame.render_widget(
        Paragraph::new(Line::from(header_spans))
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
        frame.render_widget(Paragraph::new(left_lines), cols[0]);

        // Render right column if there's content
        if !right_lines.is_empty() {
            frame.render_widget(Paragraph::new(right_lines), cols[1]);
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

        frame.render_widget(Paragraph::new(display_lines).block(card), card_area);
    }

    let footer = session.midi_error.as_ref().map(|error| {
        format!("MIDI error: {error} (see MIDI log for details)")
    }).unwrap_or_else(|| {
        "Up/Down: song  PgUp/PgDn: page  Left/Right: scroll  Tab: view  g: generate  Enter: toggle set  p: resend MIDI  s: settings  q: quit".to_string()
    });
    frame.render_widget(
        Paragraph::new(footer).style(theme.ui.footer.style()),
        vertical[2],
    );
}

fn draw_settings_fullpage(frame: &mut Frame<'_>, session: &Session, area: Rect) {
    let theme = &session.set.theme;

    let border_type = if session.set.view.ascii_borders {
        BorderType::Plain
    } else {
        BorderType::Rounded
    };

    let block = |title: String, title_style: Style| {
        let mut b = Block::default()
            .title(title)
            .title_style(title_style)
            .borders(Borders::ALL)
            .border_style(theme.ui.border.style());
        if session.set.view.ascii_borders {
            b = b.border_set(ratatui::symbols::border::Set {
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
            b = b.border_type(border_type)
        }
        b
    };

    let vertical = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(6),
            Constraint::Length(2),
        ])
        .split(area);

    // Header
    frame.render_widget(
        Paragraph::new("SETTINGS")
            .style(theme.ui.header.style())
            .block(block(
                " Battlestations ".into(),
                theme.ui.panel_title.style(),
            )),
        vertical[0],
    );

    // Settings content
    let content = vec![
        Line::from(""),
        Line::from(Span::styled(
            "MIDI Options",
            Style::default().add_modifier(Modifier::BOLD),
        )),
        Line::from(""),
        Line::from(format!(
            "Auto Program Change on Song Load: {}",
            if session.settings.midi.auto_program_change_on_load {
                "[ON]"
            } else {
                "[OFF]"
            }
        )),
        Line::from(""),
        Line::from(Span::styled(
            "  Press Space to toggle the setting above",
            Style::default().add_modifier(Modifier::DIM),
        )),
    ];

    frame.render_widget(
        Paragraph::new(content)
            .style(theme.ui.section_content.style())
            .block(block(" Options ".into(), theme.ui.card_title.style())),
        vertical[1],
    );

    // Footer with instructions
    frame.render_widget(
        Paragraph::new("[Space] Toggle   [Esc] Close   [q] Quit").style(theme.ui.footer.style()),
        vertical[2],
    );
}

/// Render the patch selection overlay UI
pub fn draw_patch_selection(frame: &mut Frame<'_>, session: &Session) {
    let area = frame.area();

    // Create centered popup (60% width, 60% height)
    let popup_width = (area.width * 3 / 5).max(50).min(area.width - 4);
    let popup_height = (area.height * 3 / 5).max(12).min(area.height - 4);
    let popup_x = (area.width.saturating_sub(popup_width)) / 2;
    let popup_y = (area.height.saturating_sub(popup_height)) / 2;
    let popup_area = Rect {
        x: popup_x,
        y: popup_y,
        width: popup_width,
        height: popup_height,
    };

    let theme = &session.set.theme;
    let patch = &session.patch_selection;

    // Build title with device info
    let title = if patch.use_numeric {
        "Enter Program Number (0-127)".to_string()
    } else {
        format!("Select Patch - Device: {}", patch.current_device_name())
    };

    // Build device selector line (show all devices, highlight current)
    let device_line = if patch.available_devices.len() > 1 {
        let devices_str = patch
            .available_devices
            .iter()
            .enumerate()
            .map(|(i, (_, name))| {
                if i == patch.current_device_index {
                    format!("[{}]", name)
                } else {
                    format!(" {} ", name)
                }
            })
            .collect::<Vec<_>>()
            .join(" | ");

        format!("< {} >", devices_str)
    } else {
        format!("Device: {}", patch.current_device_name())
    };

    // Build list items or numeric display
    let mut items: Vec<ListItem> = if patch.use_numeric {
        vec![ListItem::new(format!(
            "Program: {}",
            patch.numeric_input.clone()
        ))]
    } else {
        patch
            .available_patches
            .iter()
            .enumerate()
            .map(|(i, patch_info)| {
                let prefix = if i == patch.selected_index { ">" } else { " " };
                ListItem::new(format!(
                    "{} {} (PC: {})",
                    prefix, patch_info.info.name, patch_info.info.program
                ))
            })
            .collect()
    };

    // Insert device selector at top
    if patch.available_devices.len() > 1 {
        items.insert(
            0,
            ListItem::new(Line::from(vec![Span::styled(
                device_line.clone(),
                theme.ui.selected.style().add_modifier(Modifier::BOLD),
            )])),
        );
    }

    let mut block = Block::default()
        .borders(Borders::ALL)
        .title(title)
        .title_style(theme.ui.panel_title.style())
        .style(theme.ui.background.style())
        .border_style(theme.ui.border.style());

    if session.set.view.ascii_borders {
        block = block.border_set(ratatui::symbols::border::Set {
            top_left: "+",
            top_right: "+",
            bottom_left: "+",
            bottom_right: "+",
            vertical_left: "|",
            vertical_right: "|",
            horizontal_top: "-",
            horizontal_bottom: "-",
        });
    }

    let list = List::new(items)
        .block(block)
        .style(theme.ui.set_item.style());

    // Highlight the selected item
    let list = if patch.use_numeric {
        list
    } else {
        list.highlight_style(theme.ui.selected.style().add_modifier(Modifier::BOLD))
            .highlight_symbol("> ")
    };

    // Render list with highlight state
    if patch.use_numeric {
        frame.render_widget(list, popup_area);
    } else {
        let highlight_index = if patch.available_devices.len() > 1 {
            Some(patch.selected_index + 1)
        } else {
            Some(patch.selected_index)
        };

        let mut list_state = ListState::default().with_selected(highlight_index);
        frame.render_stateful_widget(list, popup_area, &mut list_state);
    }

    // Render help text at bottom
    let help_text = if patch.use_numeric {
        "0-9: Input | Enter: Send | Esc: Cancel"
    } else if patch.available_devices.len() > 1 {
        "<>: Device | ^v: Patch | Enter: Select | 1-9: Quick Select | Esc: Cancel"
    } else {
        "^v: Navigate | Enter: Select | 1-9: Quick Select | Esc: Cancel"
    };

    let help_area = Rect {
        x: popup_x,
        y: popup_y + popup_height,
        width: popup_width,
        height: 1,
    };

    frame.render_widget(
        Paragraph::new(help_text).style(theme.ui.border.style()),
        help_area,
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{config::load_set, session::Command};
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
    fn midi_errors_are_visible_in_the_footer() {
        let set = load_set(Path::new(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/examples/set.yaml"
        )))
        .unwrap();
        let mut session = Session::new(set);
        session.midi_error = Some("patch ID 'Strings' not found".into());
        let mut terminal = Terminal::new(TestBackend::new(170, 48)).unwrap();
        terminal.draw(|frame| draw(frame, &mut session)).unwrap();
        let rendered = terminal
            .backend()
            .buffer()
            .content()
            .iter()
            .map(|cell| cell.symbol())
            .collect::<String>();
        assert!(rendered.contains("MIDI error: patch ID 'Strings' not found"));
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
            assert!(
                next_offset_page > 0,
                "Should jump forward when next section is outside current page"
            );
        }

        // Test backwards navigation if we jumped forward
        if next_offset_page > 0 {
            let prev_offset_page = prev_section_offset(&lines, next_offset_page, page_height);
            assert!(
                prev_offset_page < next_offset_page,
                "Previous should go backwards"
            );
        }
    }

    #[test]
    fn instrument_colors_are_applied_to_section_content() {
        let set = load_set(Path::new(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/examples/set.yaml"
        )))
        .unwrap();
        let mut session = Session::new(set);

        // Navigate to the when-you-were-young-multi song (should be at index 3)
        session.song = 3;

        // The arrangement should have instruments with colors
        let arrangement = session.arrangement();
        assert!(
            !arrangement.instruments.is_empty(),
            "Arrangement should have instruments"
        );

        // Find an instrument with a color
        let colored_instrument = arrangement
            .instruments
            .iter()
            .find(|i| i.color.is_some())
            .expect("Should have at least one colored instrument");

        let lines = content_lines(&session, 80);
        assert!(!lines.is_empty(), "Should generate content lines");

        // Check if any section has instruments
        let has_section_with_instruments = session
            .page()
            .sections
            .iter()
            .any(|s| !s.instruments().is_empty());

        if has_section_with_instruments {
            // Verify at least one line has the instrument's color applied
            let has_colored_line = lines.iter().any(|line| {
                line.spans.iter().any(|span| {
                    if let Some(ref hex) = colored_instrument.color {
                        if let Some(parsed_color) = parse_hex_color(hex) {
                            return span.style.fg == Some(parsed_color);
                        }
                    }
                    false
                })
            });
            assert!(
                has_colored_line,
                "Should have at least one line with instrument color when section specifies instruments"
            );
        }
    }

    #[test]
    fn lyric_cues_render_events_inline_with_lyrics() {
        let set = load_set(Path::new(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/examples/set.yaml"
        )))
        .unwrap();
        let mut session = Session::new(set);
        session.song = 3;

        let rendered = content_lines(&session, 120)
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join("\n");

        assert!(rendered.contains("[Em] You sit there [Am] in your heartache"));
    }

    #[test]
    fn lyric_events_default_to_white_without_overriding_lyric_color() {
        let set = load_set(Path::new(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/examples/set.yaml"
        )))
        .unwrap();
        let mut session = Session::new(set);
        session.song = 3;
        if let Some(style) = session
            .set
            .theme
            .sections
            .get_mut(&crate::domain::SectionKind::LyricCues)
        {
            style.events = Default::default();
        }

        let line = content_lines(&session, 120)
            .into_iter()
            .find(|line| line.to_string().contains("[Em] You sit"))
            .expect("expected lyric cue line");
        assert_eq!(line.spans[0].style.fg, Some(Color::White));
        assert_ne!(line.spans[1].style.fg, Some(Color::White));
    }

    #[test]
    fn lyric_events_use_configured_theme_color() {
        let set = load_set(Path::new(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/examples/set.yaml"
        )))
        .unwrap();
        let mut session = Session::new(set);
        session.song = 3;
        session.set.theme = serde_yaml_ng::from_str(
            r#"
schema_version: 1
sections:
  lyric_cues:
    events:
      foreground: red
"#,
        )
        .unwrap();

        let line = content_lines(&session, 120)
            .into_iter()
            .find(|line| line.to_string().contains("[Em] You sit"))
            .expect("expected lyric cue line");
        assert_eq!(line.spans[0].style.fg, Some(Color::Red));
    }
}
