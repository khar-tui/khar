use crate::events::AppState;
use ratatui::{
    Frame,
    layout::{Constraint, Rect},
    style::{Color, Style},
    widgets::{Cell, Row, Table, TableState},
};
use std::sync::{Arc, Mutex};

const MAX_URL_CHARS: usize = 32;

pub fn render_history(
    frame: &mut Frame,
    area: Rect,
    state: Arc<Mutex<AppState>>,
    selected: Option<usize>,
) {
    let state = state.lock().unwrap();
    let rows = state.records.iter().enumerate().map(|(index, record)| {
        Row::new([
            Cell::from((index + 1).to_string()),
            Cell::from(record.method.clone()),
            Cell::from(truncate_url(&record.url)),
            Cell::from(record.status_code.to_string()).style(status_style(record.status_code)),
            Cell::from(record.duration_ms.to_string()),
        ])
    });

    let table = Table::new(
        rows,
        [
            Constraint::Length(4),
            Constraint::Length(8),
            Constraint::Min(10),
            Constraint::Length(8),
            Constraint::Length(10),
        ],
    )
    .header(Row::new(["#", "Method", "URL", "Status", "Time (ms)"]))
    .column_spacing(1)
    .row_highlight_style(Style::default().bg(Color::DarkGray));

    let mut table_state = TableState::default();
    table_state.select(selected);
    frame.render_stateful_widget(table, area, &mut table_state);
}

fn truncate_url(url: &str) -> String {
    if url.chars().count() <= MAX_URL_CHARS {
        return url.to_string();
    }

    let mut truncated = url.chars().take(MAX_URL_CHARS - 3).collect::<String>();
    truncated.push_str("...");
    truncated
}

fn status_style(status: u16) -> Style {
    match status {
        200..=299 => Style::default().fg(Color::Green),
        400..=499 => Style::default().fg(Color::Yellow),
        500..=599 => Style::default().fg(Color::Red),
        _ => Style::default(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn status_colors_follow_response_range() {
        assert_eq!(status_style(204).fg, Some(Color::Green));
        assert_eq!(status_style(404).fg, Some(Color::Yellow));
        assert_eq!(status_style(503).fg, Some(Color::Red));
        assert_eq!(status_style(302).fg, None);
    }

    #[test]
    fn url_truncation_keeps_ellipsis() {
        assert_eq!(truncate_url("short"), "short");
        assert_eq!(
            truncate_url("https://example.com/very/long/request/path"),
            "https://example.com/very/long..."
        );
    }
}
