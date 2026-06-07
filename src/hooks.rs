use anyhow::Result;
use crate::config::AppConfig;
use crate::state::RequestRecord;

pub struct Hooks {
    config: AppConfig,
}

impl Hooks {
    pub fn init(config: &AppConfig) -> Result<Self> {
        Ok(Self {
            config: config.clone(),
        })
    }

    pub fn apply_to(&self, record: &mut RequestRecord) -> Result<()> {
        if let Some(script) = &self.config.hook_script {
            record.hook_log.push(format!("hook script configured: {}", script));
        } else {
            record.hook_log.push("no hook configured".to_string());
        }

        Ok(())
    }
}
