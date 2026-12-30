use crate::config::AppConfig;
use crate::events::{AppEvent, AppEventSender};
use crate::state::RequestRecord;
use anyhow::{Context, Result, anyhow, bail};
use log::error;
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

    pub fn reload(&mut self) -> Result<()> {
        let source = match fs::read_to_string(&self.script_path) {
            Ok(source) => source,
            Err(err) => {
                self.lua = Lua::new();
                return Err(anyhow!(
                    "failed to read hook script {}: {err}",
                    self.script_path.display()
                ));
            }
        };
        let lua = Lua::new();
        let result = lua
            .load(&source)
            .set_name(self.script_path.display().to_string())
            .exec();
        if let Err(err) = result {
            self.lua = Lua::new();
            return Err(anyhow!(
                "failed to execute hook script {}: {err}",
                self.script_path.display()
            ));
        }
        self.lua = lua;
        Ok(())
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

    pub fn take_runner(&mut self) -> Option<HookRunner> {
        self.runner.take()
    }

    pub fn replace_runner(&mut self, runner: HookRunner) {
        self.runner = Some(runner);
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

    pub fn apply_response(&self, status_code: u16, body: &str) {
        let Some(runner) = &self.runner else {
            return;
        };
        let lua = runner.lua();
        let on_response = match lua.globals().get::<Value>("on_response") {
            Ok(on_response) => on_response,
            Err(err) => {
                error!("Lua on_response lookup error: {err}");
                return;
            }
        };
        if matches!(on_response, Value::Nil) {
            return;
        }

        let on_response = match lua.globals().get::<mlua::Function>("on_response") {
            Ok(on_response) => on_response,
            Err(err) => {
                error!("Lua on_response lookup error: {err}");
                return;
            }
        };
        if let Err(err) = on_response.call::<Value>((status_code as f64, body)) {
            error!("Lua on_response error: {err}");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::HookRunner;
    use insta::assert_snapshot;
    use mlua::Value;
    use std::fs;
    use std::time::{SystemTime, UNIX_EPOCH};

    const HOOK_SCRIPT: &str = r#"
    function on_request(url, headers)
        local signature = string.format(
            "on_request(%q, {x-original=%q,x-second=%q})",
            url,
            headers["x-original"],
            headers["x-second"]
        )
        headers["x-added"] = "added"
        return signature .. "|output=" .. headers["x-original"] .. ":" .. headers["x-added"]
    end

    function on_response(status, body)
        return string.format(
            "on_response(%s, %q)|output=%s",
            status,
            body,
            body
        )
    end
    "#;

    #[test]
    fn request_hook_snapshot() {
        let script_path = temp_hook_script();
        let runner = HookRunner::new(&script_path).unwrap();
        fs::remove_file(script_path).unwrap();
        let lua = runner.lua();
        let on_request = lua.globals().get::<mlua::Function>("on_request").unwrap();
        let headers = lua.create_table().unwrap();
        headers.set("x-original", "original").unwrap();
        headers.set("x-second", "second").unwrap();

        let output = on_request
            .call::<Value>(("https://example.test/path?q=1", headers.clone()))
            .unwrap();
        let Value::String(output) = output else {
            panic!("on_request should return a string");
        };

        let mut updated_headers = Vec::new();
        for pair in headers.pairs::<Value, Value>() {
            let (name, value) = pair.unwrap();
            let (Value::String(name), Value::String(value)) = (name, value) else {
                panic!("header names and values should be strings");
            };
            updated_headers.push(format!(
                "{}={}",
                name.to_string_lossy(),
                value.to_string_lossy()
            ));
        }
        updated_headers.sort();

        assert_snapshot!(format!(
            "on_request output:\n{}\nmutated headers:\n{}",
            output.to_string_lossy(),
            updated_headers.join("\n")
        ));
    }

    #[test]
    fn response_hook_snapshot() {
        let script_path = temp_hook_script();
        let runner = HookRunner::new(&script_path).unwrap();
        fs::remove_file(script_path).unwrap();
        let lua = runner.lua();
        let on_response = lua.globals().get::<mlua::Function>("on_response").unwrap();

        let output = on_response
            .call::<Value>((202.0_f64, "response body"))
            .unwrap();
        let Value::String(output) = output else {
            panic!("on_response should return a string");
        };

        assert_snapshot!(format!("on_response output:\n{}", output.to_string_lossy()));
    }

    fn temp_hook_script() -> std::path::PathBuf {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path = std::env::temp_dir().join(format!("xar-hook-snapshot-{nonce}.lua"));
        fs::write(&path, HOOK_SCRIPT).unwrap();
        path
    }
}

impl Hooks {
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
