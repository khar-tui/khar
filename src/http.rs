use anyhow::Result;
use chrono::Utc;
use reqwest::{
    Client,
    header::{HeaderName, HeaderValue},
};
use std::time::{Duration, Instant};

use crate::config::AppConfig;
use crate::events::{AppEvent, AppEventSender};
use crate::hooks::Hooks;
use crate::state::RequestRecord;

pub async fn execute_request(
    url: &str,
    config: &AppConfig,
    hooks: &Hooks,
    event_tx: &AppEventSender,
) -> Result<RequestRecord> {
    let method = "GET".to_string();
    let start = Instant::now();
    let client = Client::new();

    let target_url = if url.starts_with("http://") || url.starts_with("https://") {
        url.to_string()
    } else if let Some(base) = &config.base_url {
        format!(
            "{}/{}",
            base.trim_end_matches('/'),
            url.trim_start_matches('/')
        )
    } else {
        url.to_string()
    };

    let mut headers = reqwest::header::HeaderMap::new();
    for (name, value) in &config.default_headers {
        headers.insert(name.parse::<HeaderName>()?, value.parse::<HeaderValue>()?);
    }
    hooks.apply_request(&target_url, &mut headers)?;

    let mut request = client
        .get(&target_url)
        .timeout(Duration::from_secs(config.timeout_secs));
    for (name, value) in &headers {
        request = request.header(name, value);
    }

    let response = request.send().await?;
    let status_code = response.status().as_u16();
    let headers = response
        .headers()
        .iter()
        .map(|(name, value)| {
            (
                name.as_str().to_string(),
                value.to_str().unwrap_or("").to_string(),
            )
        })
        .collect();
    let body = response.text().await?;
    hooks.apply_response(status_code, &body);
    let duration_ms = start.elapsed().as_millis();

    let request_record = RequestRecord {
        method,
        url: target_url.clone(),
        status_code,
        headers,
        body,
        duration_ms,
        hook_log: vec![format!("request sent to {}", target_url)],
        timestamp: Utc::now(),
    };

    let _ = event_tx
        .send(AppEvent::RequestCompleted(request_record.clone()))
        .await;
    Ok(request_record)
}
