use std::fmt::Write;

use ansi_to_tui::IntoText;
use ratatui::Frame;
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::widgets::{Block, Borders, Clear, Padding, Paragraph, Wrap};

use crate::app::state::State;
use crate::ui::theme;

/// Returns the visual character length of a string, ignoring ANSI escape sequences.
fn visual_length(s: &str) -> usize {
    let mut len = 0;
    let mut chars = s.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\x1b' {
            if chars.peek() == Some(&'[') {
                chars.next(); // consume '['
                while let Some(&next) = chars.peek() {
                    chars.next();
                    if next.is_ascii_alphabetic() {
                        break;
                    }
                }
            }
        } else {
            len += 1;
        }
    }
    len
}

/// Calculates the vertical scroll offset needed to show the bottom of the preview text,
/// accounting for line wrapping at the given width.
fn calculate_preview_scroll(text: &str, width: u16, height: u16) -> u16 {
    if height == 0 {
        return 0;
    }

    let mut total_lines: u16 = 0;
    for line in text.lines() {
        let line_len = visual_length(line) as u16;
        let wrapped = if width == 0 || line_len == 0 {
            1
        } else {
            (line_len + width - 1) / width
        };
        total_lines = total_lines.saturating_add(wrapped);
    }

    total_lines.saturating_sub(height)
}

pub fn render(frame: &mut Frame, area: Rect, state: &State) {
    let focused = state.focus_label() == "details";
    let sections = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(6), Constraint::Min(5)])
        .split(area);

    let body = if let Some(session) = state.selected_session_ref() {
        let mut details = String::new();
        let _ = writeln!(details, "Session: {}", session.name);
        let _ = writeln!(details, "Path: {}", session.work_dir);
        let _ = writeln!(details, "Windows: {}", session.windows.len());

        if let Some(window) = state.selected_window_ref() {
            let _ = writeln!(details, "Window: [{}] {}", window.index, window.name);
        }

        details
    } else {
        String::from("No selection")
    };

    let details_widget = Paragraph::new(body).wrap(Wrap { trim: false }).block(
        Block::default()
            .borders(Borders::ALL)
            .border_style(theme::panel_border(focused))
            .title("Details")
            .title_style(theme::panel_title(focused))
            .padding(Padding::new(1, 1, 0, 0)),
    );

    let preview_title = if focused { "Preview (live, 1s)" } else { "Preview" };
    let preview_style = if state.preview_is_error { theme::error_status() } else { theme::info_text() };

    // let preview_text = state.preview.lines().map(|l| l.trim_end()).collect::<Vec<_>>().join("\n");
    let preview_text = state.preview.clone();

    let preview_content = if state.preview_is_error {
        ratatui::text::Text::raw(preview_text.as_str())
    } else {
        match preview_text.into_text() {
            Ok(text) => text,
            Err(e) => ratatui::text::Text::raw(format!("ANSI parse error: {e}\n{}", preview_text.as_str())),
        }
    };

    let preview_width = sections[1].width.saturating_sub(3);
    let preview_height = sections[1].height.saturating_sub(3);
    let scroll_offset = calculate_preview_scroll(&preview_text, preview_width, preview_height);

    let preview_widget = Paragraph::new(preview_content)
        .wrap(Wrap { trim: true })
        .style(preview_style)
        .scroll((scroll_offset, 0))
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(theme::panel_border(focused))
                .title(preview_title)
                .title_style(theme::panel_title(focused))
                .padding(Padding::new(1, 1, 0, 0)),
        );

    frame.render_widget(Clear, sections[0]);
    frame.render_widget(details_widget, sections[0]);
    frame.render_widget(Clear, sections[1]);
    frame.render_widget(preview_widget, sections[1]);
}
