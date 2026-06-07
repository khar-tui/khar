use anyhow::Result;
use reqwest::Client;

#[derive(Debug, Clone)]
pub struct RequestRecord {
    pub url: String,
    pub status: u16,
    pub headers: Vec<(String, String)>,
    pub body: String,
}

pub async fn execute_request(url: &str) -> Result<RequestRecord> {
    let client = Client::new();
    let response = client.get(url).send().await?;
    let status = response.status().as_u16();
    let headers = response
        .headers()
        .iter()
        .map(|(name, value)| {
            (
                name.as_str().to_string(),
                value.to_str().unwrap_or_default().to_string(),
            )
        })
        .collect();
    let body = response.text().await?;

    Ok(RequestRecord {
        url: url.to_string(),
        status,
        headers,
        body,
    })
}
