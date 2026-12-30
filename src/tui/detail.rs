use crate::state::RequestRecord;
use ratatui::{
    Frame,
    layout::Rect,
    style::{Color, Style},
    text::{Line, Text},
    widgets::Paragraph,
};

pub fn render_detail(frame: &mut Frame, area: Rect, record: Option<&RequestRecord>, offset: u16) {
    let text = match record {
        Some(record) => detail_text(record),
        None => Text::from("No request selected"),
    };

    frame.render_widget(
        Paragraph::new(text)
            .style(Style::default())
            .scroll((offset, 0)),
        area,
    );
}

fn detail_text(record: &RequestRecord) -> Text<'static> {
    let mut lines = vec![Line::from(format!("Status: {}", record.status_code))];

    for (name, value) in &record.headers {
        lines.push(Line::from(format!("{name}: {value}")));
    }

    lines.push(Line::from(""));
    lines.push(Line::from("Body:"));
    lines.extend(record.body.lines().map(|line| Line::from(line.to_string())));

    for entry in &record.hook_log {
        lines.push(Line::from(format!("[hook] {entry}")).style(Style::default().fg(Color::Yellow)));
    }

    Text::from(lines)
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::Utc;

    fn record() -> RequestRecord {
        RequestRecord {
            method: "GET".to_string(),
            url: "https://example.com".to_string(),
            status_code: 200,
            headers: vec![("content-type".to_string(), "text/plain".to_string())],
            body: "line 1\nline 2".to_string(),
            duration_ms: 12,
            hook_log: vec!["request sent".to_string()],
            timestamp: Utc::now(),
        }
    }

    #[test]
    fn detail_contains_status_headers_body_and_hook_log() {
        let text = detail_text(&record()).to_string();
        assert!(text.contains("Status: 200"));
        assert!(text.contains("content-type: text/plain"));
        assert!(text.contains("line 1\nline 2"));
        assert!(text.contains("[hook] request sent"));
    }
}
