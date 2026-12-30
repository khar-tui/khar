use anyhow::Result;
use crossterm::{
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use ratatui::{Terminal, backend::CrosstermBackend};
use std::{
    io,
    sync::{Arc, Mutex},
    time::Duration,
};

pub mod detail;
pub mod history;
pub mod layout;
use crate::events::AppState;
use crossterm::event::{KeyCode, KeyEventKind, poll, read};

pub fn run() -> Result<()> {
    install_panic_hook();
    let _guard = TerminalGuard;

    enable_raw_mode()?;
    execute!(io::stdout(), EnterAlternateScreen)?;

    let backend = CrosstermBackend::new(io::stdout());
    let mut terminal = Terminal::new(backend)?;
    let state = Arc::new(Mutex::new(AppState::default()));
    let mut selected = 0usize;
    let mut detail_offset = 0u16;
    let mut focus = Focus::History;

    loop {
        terminal.draw(|frame| {
            let areas = layout::layout_areas(frame.area());
            history::render_history(frame, areas.history, state.clone(), Some(selected));
            let record = state.lock().unwrap().records.get(selected).cloned();
            detail::render_detail(frame, areas.response, record.as_ref(), detail_offset);
        })?;

        if poll(Duration::from_millis(100))? {
            if let crossterm::event::Event::Key(key) = read()? {
                if key.kind != KeyEventKind::Press {
                    continue;
                }
                match key.code {
                    KeyCode::Char('q') => break,
                    KeyCode::Tab => {
                        focus = match focus {
                            Focus::History => Focus::Detail,
                            Focus::Detail => Focus::History,
                        };
                    }
                    KeyCode::Up => match focus {
                        Focus::History => {
                            selected = selected.saturating_sub(1);
                            detail_offset = 0;
                        }
                        Focus::Detail => detail_offset = detail_offset.saturating_sub(1),
                    },
                    KeyCode::Down => match focus {
                        Focus::History => {
                            let count = state.lock().unwrap().records.len();
                            selected = selected.saturating_add(1).min(count.saturating_sub(1));
                            detail_offset = 0;
                        }
                        Focus::Detail => detail_offset = detail_offset.saturating_add(1),
                    },
                    _ => {}
                }
            }
        }
    }

    Ok(())
}

#[derive(Clone, Copy)]
enum Focus {
    History,
    Detail,
}

fn install_panic_hook() {
    let original_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |panic_info| {
        restore_terminal();
        original_hook(panic_info);
    }));
}

fn restore_terminal() {
    let _ = disable_raw_mode();
    let _ = execute!(io::stdout(), LeaveAlternateScreen);
}

struct TerminalGuard;

impl Drop for TerminalGuard {
    fn drop(&mut self) {
        restore_terminal();
    }
}
