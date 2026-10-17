//! Optional explanations from a local model served by Ollama (https://ollama.com).
//!
//! Everything stays on the learner's computer: requests go only to the local
//! Ollama server (default `http://127.0.0.1:11434`, override with `PYDE_OLLAMA_URL`).
//! Requests are made from Rust rather than the web view so Ollama's CORS rules
//! do not apply and the UI keeps a strict CSP.

use std::time::Duration;

use serde::{Deserialize, Serialize};
use serde_json::json;

const DEFAULT_URL: &str = "http://127.0.0.1:11434";

fn base_url() -> String {
    std::env::var("PYDE_OLLAMA_URL")
        .ok()
        .filter(|url| !url.trim().is_empty())
        .unwrap_or_else(|| DEFAULT_URL.into())
        .trim_end_matches('/')
        .to_string()
}

fn agent(timeout: Duration) -> ureq::Agent {
    ureq::Agent::config_builder()
        .timeout_global(Some(timeout))
        .build()
        .into()
}

#[derive(Serialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct LocalModelStatus {
    pub available: bool,
    pub models: Vec<String>,
    pub error: Option<String>,
}

#[derive(Deserialize)]
struct TagsResponse {
    #[serde(default)]
    models: Vec<ModelEntry>,
}

#[derive(Deserialize)]
struct ModelEntry {
    name: String,
}

#[derive(Deserialize)]
struct GenerateResponse {
    #[serde(default)]
    response: String,
}

fn status() -> LocalModelStatus {
    let url = format!("{}/api/tags", base_url());
    match agent(Duration::from_millis(1500))
        .get(&url)
        .call()
        .and_then(|mut response| response.body_mut().read_json::<TagsResponse>())
    {
        Ok(tags) => LocalModelStatus {
            available: true,
            models: tags.models.into_iter().map(|m| m.name).collect(),
            error: None,
        },
        Err(error) => LocalModelStatus {
            available: false,
            models: Vec::new(),
            error: Some(error.to_string()),
        },
    }
}

fn generate(model: &str, prompt: &str) -> Result<String, String> {
    let url = format!("{}/api/generate", base_url());
    let body = json!({
        "model": model,
        "prompt": prompt,
        "stream": false,
        "options": { "temperature": 0.2 },
    });
    agent(Duration::from_secs(180))
        .post(&url)
        .send_json(&body)
        .and_then(|mut response| response.body_mut().read_json::<GenerateResponse>())
        .map(|r| r.response.trim().to_string())
        .map_err(|e| format!("The local model did not answer: {e}"))
}

#[tauri::command]
pub async fn local_model_status() -> LocalModelStatus {
    tauri::async_runtime::spawn_blocking(status)
        .await
        .unwrap_or_else(|e| LocalModelStatus {
            available: false,
            models: Vec::new(),
            error: Some(e.to_string()),
        })
}

#[tauri::command]
pub async fn local_model_generate(model: String, prompt: String) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || generate(&model, &prompt))
        .await
        .map_err(|e| e.to_string())?
}
