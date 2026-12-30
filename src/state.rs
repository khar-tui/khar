use chrono::{DateTime, Utc};
use serde::Serialize;

#[derive(Clone, Debug, Serialize)]
pub struct RequestRecord {
    pub method: String,
    pub url: String,
    pub status_code: u16,
    #[serde(skip)]
    pub headers: Vec<(String, String)>,
    pub body: String,
    pub duration_ms: u128,
    pub hook_log: Vec<String>,
    pub timestamp: DateTime<Utc>,
}
