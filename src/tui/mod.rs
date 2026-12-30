use crate::{
    config::AppConfig,
    events::{AppEvent, channel},
    hooks::{HookRunner, Hooks},
    http::execute_request,
};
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
pub mod input;
pub mod layout;
use crate::events::AppState;
use crossterm::event::{KeyEventKind, poll, read};

pub async fn run() -> Result<()> {
    install_panic_hook();
    let _guard = TerminalGuard;

    enable_raw_mode()?;
    execute!(io::stdout(), EnterAlternateScreen)?;

    let backend = CrosstermBackend::new(io::stdout());
    let mut terminal = Terminal::new(backend)?;
    let state = Arc::new(Mutex::new(AppState::default()));
    let (event_tx, event_rx) = channel();
    let event_loop = tokio::spawn(crate::events::run_event_loop(event_rx, state.clone()));
    let config = AppConfig::load()?;
    let mut hooks = Hooks::init(&config)?;
    let mut selected = 0usize;
    let mut detail_offset = 0u16;
    let mut focus = Focus::History;
    let mut input = input::InputState::default();
    let mut reload_task: Option<tokio::task::JoinHandle<(HookRunner, Result<()>)>> = None;

    loop {
        terminal.draw(|frame| {
            let areas = layout::layout_areas(frame.area());
            history::render_history(frame, areas.history, state.clone(), Some(selected));
            let record = state.lock().unwrap().records.get(selected).cloned();
            detail::render_detail(frame, areas.response, record.as_ref(), detail_offset);
            input::render_input(frame, areas.command, &input);
            input::render_status(frame, areas.status, &input);
            if input.help_visible {
                input::render_help(frame);
            }
        })?;

        if poll(Duration::from_millis(100))? {
            if let crossterm::event::Event::Key(key) = read()? {
                if key.kind != KeyEventKind::Press {
                    continue;
                }
                match input.handle_key(key) {
                    input::Action::Quit => break,
                    input::Action::ToggleFocus => {
                        focus = match focus {
                            Focus::History => Focus::Detail,
                            Focus::Detail => Focus::Input,
                            Focus::Input => Focus::History,
                        };
                    }
                    input::Action::HistoryUp => {
                        selected = selected.saturating_sub(1);
                        detail_offset = 0;
                    }
                    input::Action::HistoryDown => {
                        let count = state.lock().unwrap().records.len();
                        selected = selected.saturating_add(1).min(count.saturating_sub(1));
                        detail_offset = 0;
                    }
                    input::Action::DetailUp if matches!(focus, Focus::Detail) => {
                        detail_offset = detail_offset.saturating_sub(1);
                    }
                    input::Action::DetailDown if matches!(focus, Focus::Detail) => {
                        detail_offset = detail_offset.saturating_add(1);
                    }
                    input::Action::ReloadHooks => {
                        if reload_task.is_some() {
                            input.set_status("[hook error: reload already in progress]");
                        } else if let Some(runner) = hooks.take_runner() {
                            reload_task = Some(tokio::task::spawn_blocking(move || {
                                let mut runner = runner;
                                let result = runner.reload();
                                (runner, result)
                            }));
                        } else {
                            input.set_status("[hook error: no Lua hook script configured]");
                        }
                    }
                    input::Action::Submit(url) => {
                        match execute_request(&url, &config, &hooks, &event_tx).await {
                            Ok(mut record) => {
                                if let Err(err) = hooks.apply_to(&mut record, &event_tx).await {
                                    input.set_status(format!("Hook apply failed: {err}"));
                                } else {
                                    input.set_status(format!("Request completed: {}", record.url));
                                }

                                if reload_task.as_ref().is_some_and(|task| task.is_finished()) {
                                    let task = reload_task.take().unwrap();
                                    match task.await {
                                        Ok((runner, Ok(()))) => {
                                            hooks.replace_runner(runner);
                                            input.set_status("[hook reloaded]");
                                        }
                                        Ok((runner, Err(err))) => {
                                            hooks.replace_runner(runner);
                                            input.set_status(format!("[hook error: {err}]"));
                                        }
                                        Err(err) => {
                                            input.set_status(format!("[hook error: {err}]"))
                                        }
                                    }
                                }
                            }
                            Err(err) => {
                                let _ = event_tx.send(AppEvent::Error(err.to_string())).await;
                                input.set_status(format!("Request failed: {err}"));
                            }
                        }
                    }
                    input::Action::None | input::Action::DetailUp | input::Action::DetailDown => {}
                }
            }
        }
    }

    let _ = event_tx.send(AppEvent::Quit).await;
    let _ = event_loop.await;
    Ok(())
}

#[derive(Clone, Copy)]
enum Focus {
    History,
    Detail,
    Input,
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
