use crate::config::AppConfig;
use crate::events::{AppEvent, AppEventSender};
use crate::state::RequestRecord;
use anyhow::{Context, Result, anyhow, bail};
use mlua::{Lua, Value};
use reqwest::header::{HeaderMap, HeaderName, HeaderValue};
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
    runner: Option<HookRunner>,
}

impl Hooks {
    pub fn init(config: &AppConfig) -> Result<Self> {
        let runner = config
            .hook_script
            .as_ref()
            .map(|script| HookRunner::new(script))
            .transpose()?;
        Ok(Self {
            config: config.clone(),
            runner,
        })
    }

    pub fn apply_request(&self, url: &str, headers: &mut HeaderMap) -> Result<()> {
        let Some(runner) = &self.runner else {
            return Ok(());
        };
        let lua = runner.lua();
        let on_request = lua
            .globals()
            .get::<Value>("on_request")
            .map_err(|err| anyhow!("{err}"))?;
        if matches!(on_request, Value::Nil) {
            return Ok(());
        }

        let table = lua.create_table().map_err(|err| anyhow!("{err}"))?;
        for (name, value) in headers.iter() {
            let value = lua
                .create_string(&value.as_bytes())
                .map_err(|err| anyhow!("{err}"))?;
            table
                .set(name.as_str(), value)
                .map_err(|err| anyhow!("{err}"))?;
        }

        let result = lua
            .globals()
            .get::<mlua::Function>("on_request")
            .map_err(|err| anyhow!("{err}"))?
            .call::<Value>((url, table.clone()))
            .map_err(|err| anyhow!("{err}"))?;
        if let Value::String(error) = result {
            bail!("{}", error.to_string_lossy());
        }

        let mut updated = HeaderMap::new();
        for pair in table.pairs::<Value, Value>() {
            let (name, value) = pair.map_err(|err| anyhow!("{err}"))?;
            let Value::String(name) = name else {
                bail!("on_request header names must be strings");
            };
            let Value::String(value) = value else {
                bail!("on_request header values must be strings");
            };
            let name = HeaderName::from_bytes(&name.as_bytes())?;
            let value = HeaderValue::from_bytes(&value.as_bytes())?;
            updated.insert(name, value);
        }
        *headers = updated;
        Ok(())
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
