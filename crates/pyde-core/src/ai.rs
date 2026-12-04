//! The optional local tutor.
//!
//! The tutor talks to Ollama on the computer itself. The code never leaves the
//! machine, and only a model that is installed locally can be used.

use std::time::Duration;

use serde::Deserialize;

const DEFAULT_URL: &str = "http://127.0.0.1:11434";

/// What the tutor can do right now.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LocalModelStatus {
    pub available: bool,
    pub models: Vec<String>,
    pub error: Option<String>,
}

/// The address of the local model server.
pub fn base_url() -> Result<String, String> {
    let url = std::env::var("PYDE_OLLAMA_URL")
        .ok()
        .filter(|url| !url.trim().is_empty())
        .unwrap_or_else(|| DEFAULT_URL.into());
    local_url(&url)
}

/// Check that an address really points at this computer.
///
/// Only plain `http` to a loopback address is allowed, so a redirect or a
/// hosts-file trick cannot send the learner's code somewhere else.
pub fn local_url(url: &str) -> Result<String, String> {
    let invalid = || "Use a local Ollama address, such as http://127.0.0.1:11434.".to_string();
    let trimmed = url.trim();
    let rest = trimmed
        .strip_prefix("http://")
        .ok_or_else(invalid)?
        .split('/')
        .next()
        .unwrap_or("");
    if rest.contains('?') || rest.contains('@') {
        return Err(invalid());
    }
    let (host, port) = match rest.rsplit_once(':') {
        Some((host, port)) => (host, Some(port)),
        None => (rest, None),
    };
    let host = host.trim_matches(['[', ']']);
    let ip: std::net::IpAddr = if host.eq_ignore_ascii_case("localhost") {
        // A literal address, so a hosts-file entry cannot send the code away.
        std::net::IpAddr::V4(std::net::Ipv4Addr::LOCALHOST)
    } else {
        host.parse().map_err(|_| invalid())?
    };
    if !ip.is_loopback() {
        return Err(invalid());
    }
    let host = match ip {
        std::net::IpAddr::V4(ip) => ip.to_string(),
        std::net::IpAddr::V6(ip) => format!("[{ip}]"),
    };
    let port = match port {
        Some(port) => format!(":{port}"),
        None => String::new(),
    };
    Ok(format!("http://{host}{port}"))
}

/// An agent that never uses a proxy and never follows a redirect.
fn agent(timeout: Duration) -> ureq::Agent {
    ureq::Agent::config_builder()
        .timeout_global(Some(timeout))
        .proxy(None)
        .max_redirects(0)
        .build()
        .into()
}

#[derive(Deserialize)]
struct TagsResponse {
    #[serde(default)]
    models: Vec<ModelEntry>,
}

#[derive(Deserialize)]
struct ModelEntry {
    name: String,
    #[serde(default)]
    remote_host: String,
    #[serde(default)]
    remote_model: String,
}

/// The models that are installed on this computer.
fn local_models(base: &str) -> Result<Vec<String>, String> {
    let url = format!("{base}/api/tags");
    agent(Duration::from_millis(1500))
        .get(&url)
        .call()
        .and_then(|mut response| response.body_mut().read_json::<TagsResponse>())
        .map(|tags| {
            tags.models
                .into_iter()
                .filter(|model| model.remote_host.is_empty() && model.remote_model.is_empty())
                .map(|model| model.name)
                .collect()
        })
        .map_err(|error| error.to_string())
}

/// Look for the local model server.
pub fn status() -> LocalModelStatus {
    let base = match base_url() {
        Ok(base) => base,
        Err(error) => {
            return LocalModelStatus {
                available: false,
                models: Vec::new(),
                error: Some(error),
            };
        }
    };
    match local_models(&base) {
        Ok(models) => LocalModelStatus {
            available: true,
            models,
            error: None,
        },
        Err(error) => LocalModelStatus {
            available: false,
            models: Vec::new(),
            error: Some(error),
        },
    }
}

#[derive(Deserialize)]
struct GenerateResponse {
    #[serde(default)]
    response: String,
}

/// Ask a local model a question.
pub fn generate(model: &str, prompt: &str) -> Result<String, String> {
    let base = base_url()?;
    if !local_models(&base)?.iter().any(|name| name == model) {
        return Err(
            "Choose a model saved on this computer. Models that run on the internet cannot be \
             used here."
                .into(),
        );
    }
    let url = format!("{base}/api/generate");
    let body = serde_json::json!({
        "model": model,
        "prompt": prompt,
        "stream": false,
        "options": { "temperature": 0.2 },
    });
    agent(Duration::from_secs(180))
        .post(&url)
        .send_json(&body)
        .and_then(|mut response| response.body_mut().read_json::<GenerateResponse>())
        .map(|answer| answer.response.trim().to_string())
        .map_err(|error| format!("The local model did not answer: {error}"))
}

/// The question the tutor is asked.
///
/// The tutor is asked for an explanation and one hint, never for the whole
/// corrected program.
pub fn prompt(code: &str, error_type: &str, message: &str, line: Option<u32>) -> String {
    let focus = match line {
        Some(line) => format!("The error is on line {line}."),
        None => String::new(),
    };
    let code = code.lines().take(120).collect::<Vec<_>>().join("\n");
    format!(
        "You are a patient Python tutor helping a beginner.\n\
         Answer in simple English, in under 150 words.\n\
         Explain what the error means and why it happened in THIS program, then give one hint for \
         fixing it.\n\
         Do not rewrite the whole program and do not give the complete corrected code.\n\n\
         The program:\n```python\n{code}\n```\n\n\
         The error: {error_type}: {message}\n{focus}"
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_a_loopback_address() {
        assert_eq!(
            local_url("http://127.0.0.1:11434").expect("accepts"),
            "http://127.0.0.1:11434"
        );
        assert_eq!(
            local_url("http://localhost:11434/").expect("accepts"),
            "http://127.0.0.1:11434"
        );
        assert_eq!(
            local_url("http://[::1]:11434").expect("accepts"),
            "http://[::1]:11434"
        );
    }

    #[test]
    fn refuses_an_address_that_is_not_local() {
        for url in [
            "http://example.com",
            "http://192.168.1.2:11434",
            "https://127.0.0.1",
            "http://user@127.0.0.1",
            "http://127.0.0.1?remote=x",
            "not a url",
        ] {
            assert!(local_url(url).is_err(), "{url} should be refused");
        }
    }

    #[test]
    fn the_prompt_asks_for_a_hint_and_not_the_answer() {
        let text = prompt(
            "print(1)\n",
            "NameError",
            "name 'x' is not defined",
            Some(1),
        );
        assert!(text.contains("one hint"), "{text}");
        assert!(text.contains("NameError"), "{text}");
        assert!(
            text.contains("do not give the complete corrected code"),
            "{text}"
        );
        assert!(text.contains("print(1)"), "the code is in the prompt");
    }
}
