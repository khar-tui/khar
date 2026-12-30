use crate::state::RequestRecord;
use std::sync::{Arc, Mutex};
use tokio::sync::mpsc;

pub type AppEventSender = mpsc::Sender<AppEvent>;
pub type AppEventReceiver = mpsc::Receiver<AppEvent>;

pub fn channel() -> (AppEventSender, AppEventReceiver) {
    mpsc::channel(32)
}

#[derive(Debug)]
pub enum AppEvent {
    RequestCompleted(RequestRecord),
    HookLog(String),
    Error(String),
    Quit,
}

#[derive(Debug, Default)]
pub struct AppState {
    pub last_request: Option<RequestRecord>,
    pub records: Vec<RequestRecord>,
    pub hook_logs: Vec<String>,
    pub last_error: Option<String>,
    pub quit: bool,
}

impl AppState {
    pub fn apply(&mut self, event: AppEvent) {
        match event {
            AppEvent::RequestCompleted(record) => {
                self.records.push(record.clone());
                self.last_request = Some(record);
            }
            AppEvent::HookLog(log) => {
                self.hook_logs.push(log);
            }
            AppEvent::Error(err) => {
                self.last_error = Some(err);
            }
            AppEvent::Quit => {
                self.quit = true;
            }
        }
    }
}

pub async fn run_event_loop(mut rx: AppEventReceiver, state: Arc<Mutex<AppState>>) {
    while let Some(event) = rx.recv().await {
        let mut state = state.lock().unwrap();
        state.apply(event);
        if state.quit {
            break;
        }
    }

    log::debug!("event loop completed");
}
