use anyhow::Result;
use serde::Deserialize;
use std::collections::HashMap;
use std::env;
use std::fs;
use std::path::Path;

#[derive(Clone, Debug, Deserialize)]
pub struct AppConfig {
    pub base_url: Option<String>,
    pub timeout_secs: u64,
    pub default_headers: HashMap<String, String>,
    pub hook_script: Option<String>,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            base_url: None,
            timeout_secs: 30,
            default_headers: HashMap::new(),
            hook_script: None,
        }
    }
}

impl AppConfig {
    pub fn load(config_path: Option<&Path>) -> Result<Self> {
        dotenvy::dotenv().ok();

        let path = config_path.unwrap_or_else(|| Path::new("config.toml"));
        let mut config = if path.exists() {
            let raw = fs::read_to_string(path)?;
            toml::from_str(&raw)?
        } else if config_path.is_some() {
            return Err(anyhow::anyhow!(
                "configuration file does not exist: {}",
                path.display()
            ));
        } else {
            AppConfig::default()
        };

        if let Ok(base_url) = env::var("BASE_URL") {
            config.base_url = Some(base_url);
        }

        if let Ok(timeout_secs) = env::var("TIMEOUT_SECS") {
            config.timeout_secs = timeout_secs.parse().unwrap_or(config.timeout_secs);
        }

        if let Ok(default_headers) = env::var("DEFAULT_HEADERS") {
            config.default_headers = Self::parse_headers(&default_headers);
        }

        if let Ok(hook_script) = env::var("HOOK_SCRIPT") {
            config.hook_script = Some(hook_script);
        }

        Ok(config)
    }

    fn parse_headers(raw: &str) -> HashMap<String, String> {
        raw.split(';')
            .filter_map(|pair| {
                let mut parts = pair.splitn(2, '=');
                let key = parts.next()?.trim().to_string();
                let value = parts.next()?.trim().to_string();
                if key.is_empty() || value.is_empty() {
                    None
                } else {
                    Some((key, value))
                }
            })
            .collect()
    }
}
