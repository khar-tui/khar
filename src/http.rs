use anyhow::Result;
use chrono::Utc;
use reqwest::Client;
use std::time::Instant;

use crate::state::RequestRecord;

pub async fn execute_request(url: &str) -> Result<RequestRecord> {
    let method = "GET".to_string();
    let start = Instant::now();
    let client = Client::new();
    let response = client.get(url).send().await?;
    let duration_ms = start.elapsed().as_millis();
    let status_code = response.status().as_u16();
    let body = response.text().await?;

    let hook_log = vec![format!("Executed {} {}", method, url)];

    Ok(RequestRecord {
        method,
        url: url.to_string(),
        status_code,
        body,
        duration_ms,
        hook_log,
        timestamp: Utc::now(),
    })
}
