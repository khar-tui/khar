use crate::config::AppConfig;
use crate::events::{AppEvent, AppEventSender};
use crate::state::RequestRecord;
use anyhow::Result;

pub struct Hooks {
    config: AppConfig,
}

impl Hooks {
    pub fn init(config: &AppConfig) -> Result<Self> {
        Ok(Self {
            config: config.clone(),
        })
    }

    pub async fn apply_to(
        &self,
        record: &mut RequestRecord,
        event_tx: &AppEventSender,
    ) -> Result<()> {
        let hook_message = if let Some(script) = &self.config.hook_script {
            format!("hook script configured: {}", script)
        } else {
            "no hook configured".to_string()
        };

        record.hook_log.push(hook_message.clone());
        let _ = event_tx.send(AppEvent::HookLog(hook_message)).await;

        Ok(())
    }
}
