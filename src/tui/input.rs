use crossterm::event::{KeyCode, KeyEvent};
use ratatui::{
    Frame,
    layout::{Constraint, Direction, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span, Text},
    widgets::{Clear, Paragraph},
};

#[derive(Debug, Default)]
pub struct InputState {
    buffer: String,
    command_mode: bool,
    pub help_visible: bool,
    status: String,
}

#[derive(Debug)]
pub enum Action {
    None,
    Quit,
    ToggleFocus,
    HistoryUp,
    HistoryDown,
    DetailUp,
    DetailDown,
    ReloadHooks,
    Submit(String),
}

impl InputState {
    pub fn handle_key(&mut self, key: KeyEvent) -> Action {
        if self.command_mode {
            match key.code {
                KeyCode::Esc => {
                    self.command_mode = false;
                    self.buffer.clear();
                }
                KeyCode::Enter => {
                    self.command_mode = false;
                    let url = std::mem::take(&mut self.buffer);
                    return Action::Submit(url);
                }
                KeyCode::Backspace => {
                    self.buffer.pop();
                }
                KeyCode::Tab => {
                    self.command_mode = false;
                    self.buffer.clear();
                    return Action::ToggleFocus;
                }
                KeyCode::Char(ch) => self.buffer.push(ch),
                _ => {}
            }
            return Action::None;
        }

        match key.code {
            KeyCode::Char(':') => {
                self.command_mode = true;
                self.buffer.clear();
            }
            KeyCode::Char('q') => return Action::Quit,
            KeyCode::Char('j') => return Action::HistoryDown,
            KeyCode::Char('k') => return Action::HistoryUp,
            KeyCode::Char('r') => return Action::ReloadHooks,
            KeyCode::Char('?') => self.help_visible = !self.help_visible,
            KeyCode::Tab => return Action::ToggleFocus,
            KeyCode::Up => return Action::DetailUp,
            KeyCode::Down => return Action::DetailDown,
            _ => {}
        }
        Action::None
    }

    pub fn set_status(&mut self, status: impl Into<String>) {
        self.status = status.into();
    }
}

pub fn render_input(frame: &mut Frame, area: Rect, input: &InputState) {
    let text = if input.command_mode {
        format!(":{}", input.buffer)
    } else {
        ": command".to_string()
    };
    frame.render_widget(Paragraph::new(text), area);
}

pub fn render_status(frame: &mut Frame, area: Rect, input: &InputState) {
    frame.render_widget(Paragraph::new(input.status.as_str()), area);
}

pub fn render_help(frame: &mut Frame) {
    let area = centered_rect(60, 60, frame.area());
    let help = Text::from(vec![
        Line::from(Span::styled(
            "Keybindings",
            Style::default().add_modifier(Modifier::BOLD),
        )),
        Line::from(":  enter command mode"),
        Line::from("URL + Enter  fire request"),
        Line::from("j/k  navigate history"),
        Line::from("Tab  cycle focus"),
        Line::from("Up/Down  scroll detail when focused"),
        Line::from("r  reload Lua hook script"),
        Line::from("?  toggle this overlay"),
        Line::from("q  quit"),
    ]);
    frame.render_widget(Clear, area);
    frame.render_widget(
        Paragraph::new(help).style(Style::default().bg(Color::Black)),
        area,
    );
}

fn centered_rect(percent_x: u16, percent_y: u16, area: Rect) -> Rect {
    let vertical = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage((100 - percent_y) / 2),
            Constraint::Percentage(percent_y),
            Constraint::Percentage((100 - percent_y) / 2),
        ])
        .split(area);
    let horizontal = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - percent_x) / 2),
            Constraint::Percentage(percent_x),
            Constraint::Percentage((100 - percent_x) / 2),
        ])
        .split(vertical[1]);
    horizontal[1]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn key(code: KeyCode) -> KeyEvent {
        KeyEvent::new(code, crossterm::event::KeyModifiers::NONE)
    }

    #[test]
    fn command_mode_collects_url_and_submits() {
        let mut input = InputState::default();
        assert!(matches!(
            input.handle_key(key(KeyCode::Char(':'))),
            Action::None
        ));
        input.handle_key(key(KeyCode::Char('h')));
        input.handle_key(key(KeyCode::Char('t')));
        input.handle_key(key(KeyCode::Char('t')));
        input.handle_key(key(KeyCode::Char('p')));
        assert!(matches!(
            input.handle_key(key(KeyCode::Enter)),
            Action::Submit(url) if url == "http"
        ));
    }

    #[test]
    fn normal_q_quits_but_q_types_in_command_mode() {
        let mut input = InputState::default();
        assert!(matches!(
            input.handle_key(key(KeyCode::Char('q'))),
            Action::Quit
        ));
        input.handle_key(key(KeyCode::Char(':')));
        assert!(matches!(
            input.handle_key(key(KeyCode::Char('q'))),
            Action::None
        ));
    }

    #[test]
    fn tab_cycles_focus_and_cancels_command_mode() {
        let mut input = InputState::default();
        input.handle_key(key(KeyCode::Char(':')));
        input.handle_key(key(KeyCode::Char('x')));
        assert!(matches!(
            input.handle_key(key(KeyCode::Tab)),
            Action::ToggleFocus
        ));
        assert!(matches!(
            input.handle_key(key(KeyCode::Char('q'))),
            Action::Quit
        ));
    }
}
