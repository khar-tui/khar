use crate::config::AppConfig;
use crate::events::{AppEvent, AppEventSender};
use crate::state::RequestRecord;
use anyhow::{Context, Result, anyhow};
use mlua::Lua;
use std::fs;
use std::path::{Path, PathBuf};

pub struct HookRunner {
    lua: Lua,
    script_path: PathBuf,
}

impl HookRunner {
    pub fn new(script_path: impl AsRef<Path>) -> Result<Self> {
        let script_path = script_path.as_ref().to_path_buf();
        let source = fs::read_to_string(&script_path)
            .with_context(|| format!("failed to read hook script {}", script_path.display()))?;
        let lua = Lua::new();
        lua.load(&source)
            .set_name(script_path.display().to_string())
            .exec()
            .map_err(|err| {
                anyhow!(
                    "failed to execute hook script {}: {err}",
                    script_path.display()
                )
            })?;

        Ok(Self { lua, script_path })
    }

    pub fn lua(&self) -> &Lua {
        &self.lua
    }

    pub fn script_path(&self) -> &Path {
        &self.script_path
    }
}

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
