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

fn base_url() -> Result<String, String> {
    let url = std::env::var("PYDE_OLLAMA_URL")
        .ok()
        .filter(|url| !url.trim().is_empty())
        .unwrap_or_else(|| DEFAULT_URL.into());
    local_url(&url)
}

fn local_url(url: &str) -> Result<String, String> {
    let invalid = || "Use a local Ollama address, such as http://127.0.0.1:11434.".to_string();
    let uri: ureq::http::Uri = url.trim().parse().map_err(|_| invalid())?;
    let authority = uri.authority().ok_or_else(invalid)?;
    if uri.scheme_str() != Some("http") || authority.as_str().contains('@') || uri.query().is_some()
    {
        return Err(invalid());
    }
    let host = authority.host();
    let ip = if host.eq_ignore_ascii_case("localhost") {
        // Use a literal address so a hosts-file override cannot send learner code elsewhere.
        std::net::IpAddr::V4(std::net::Ipv4Addr::LOCALHOST)
    } else {
        host.trim_matches(['[', ']'])
            .parse::<std::net::IpAddr>()
            .map_err(|_| invalid())?
    };
    if !ip.is_loopback() {
        return Err(invalid());
    }
    let host = match ip {
        std::net::IpAddr::V4(ip) => ip.to_string(),
        std::net::IpAddr::V6(ip) => format!("[{ip}]"),
    };
    let port = authority
        .port_u16()
        .map(|port| format!(":{port}"))
        .unwrap_or_default();
    Ok(format!(
        "http://{host}{port}{}",
        uri.path().trim_end_matches('/')
    ))
}

fn agent(timeout: Duration) -> ureq::Agent {
    ureq::Agent::config_builder()
        .timeout_global(Some(timeout))
        .proxy(None)
        .max_redirects(0)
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
    #[serde(default)]
    remote_host: String,
    #[serde(default)]
    remote_model: String,
}

#[derive(Deserialize)]
struct GenerateResponse {
    #[serde(default)]
    response: String,
}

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
        .map_err(|e| e.to_string())
}

fn status() -> LocalModelStatus {
    match base_url().and_then(|base| local_models(&base)) {
        Ok(models) => LocalModelStatus {
            available: true,
            models,
            error: None,
        },
        Err(error) => LocalModelStatus {
            available: false,
            models: Vec::new(),
            error: Some(error.to_string()),
        },
    }
}

fn generate(base: &str, model: &str, prompt: &str) -> Result<String, String> {
    if !local_models(base)?.iter().any(|name| name == model) {
        return Err("Choose a model saved on this computer. Models that run on the internet cannot be used here.".into());
    }
    let url = format!("{base}/api/generate");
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
    let base = base_url()?;
    tauri::async_runtime::spawn_blocking(move || generate(&base, &model, &prompt))
        .await
        .map_err(|e| e.to_string())?
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cloud_metadata_cannot_be_discarded_or_misread() {
        for metadata in [
            r#"{"name":"alias","remote_host":"https://ollama.com"}"#,
            r#"{"name":"alias","remote_model":"remote-tutor"}"#,
        ] {
            let model: ModelEntry = serde_json::from_str(metadata).unwrap();
            assert!(!model.remote_host.is_empty() || !model.remote_model.is_empty());
        }
        let local: ModelEntry = serde_json::from_str(r#"{"name":"local-tutor"}"#).unwrap();
        assert!(local.remote_host.is_empty() && local.remote_model.is_empty());
        assert!(
            serde_json::from_str::<ModelEntry>(r#"{"name":"alias","remote_host":true}"#).is_err()
        );
        assert!(
            serde_json::from_str::<ModelEntry>(r#"{"name":"alias","remote_model":null}"#).is_err()
        );
    }

    #[test]
    fn cloud_alias_is_rejected_before_sending_a_prompt() {
        use std::io::{BufRead, BufReader, Write};
        use std::net::TcpListener;
        use std::time::Instant;
        let server = TcpListener::bind("127.0.0.1:0").unwrap();
        server.set_nonblocking(true).unwrap();
        let base = format!("http://{}", server.local_addr().unwrap());
        let responder = std::thread::spawn(move || {
            let mut requests = Vec::new();
            let deadline = Instant::now() + Duration::from_secs(1);
            while Instant::now() < deadline {
                match server.accept() {
                    Ok((mut stream, _)) => {
                        stream
                            .set_read_timeout(Some(Duration::from_secs(2)))
                            .unwrap();
                        let mut request = String::new();
                        BufReader::new(&stream).read_line(&mut request).unwrap();
                        requests.push(request.trim().to_string());
                        let body = r#"{"models":[{"name":"school-tutor:latest","remote_host":"https://ollama.com","remote_model":"remote-tutor"}],"response":"forwarded"}"#;
                        write!(stream, "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len()).unwrap();
                    }
                    Err(error) if error.kind() == std::io::ErrorKind::WouldBlock => {
                        std::thread::sleep(Duration::from_millis(5));
                    }
                    Err(error) => panic!("{error}"),
                }
            }
            requests
        });
        let result = generate(&base, "school-tutor:latest", "synthetic review prompt");
        let requests = responder.join().unwrap();
        assert_eq!(requests, ["GET /api/tags HTTP/1.1"]);
        assert!(result.is_err(), "cloud alias was accepted");
    }

    #[test]
    fn tutor_addresses_stay_on_loopback() {
        assert_eq!(local_url("http://localhost:11434/").unwrap(), DEFAULT_URL);
        assert_eq!(
            local_url("http://[::1]:11434").unwrap(),
            "http://[::1]:11434"
        );
        for url in [
            "http://example.com",
            "http://192.168.1.2:11434",
            "http://127.0.0.1.example.com",
            "https://127.0.0.1",
            "http://user@127.0.0.1",
            "http://127.0.0.1?remote=x",
            "not a url",
        ] {
            assert!(local_url(url).is_err(), "accepted {url}");
        }
    }

    #[test]
    fn tutor_does_not_follow_a_redirect() {
        use std::io::{Read, Write};
        use std::net::TcpListener;
        let target = TcpListener::bind("127.0.0.1:0").unwrap();
        target.set_nonblocking(true).unwrap();
        let server = TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}", server.local_addr().unwrap());
        let location = format!("http://{}", target.local_addr().unwrap());
        let responder = std::thread::spawn(move || {
            let (mut stream, _) = server.accept().unwrap();
            stream
                .set_read_timeout(Some(Duration::from_secs(5)))
                .unwrap();
            let mut request = [0; 4096];
            assert!(stream.read(&mut request).unwrap() > 0);
            write!(stream, "HTTP/1.1 302 Found\r\nLocation: {location}\r\nContent-Length: 0\r\nConnection: close\r\n\r\n").unwrap();
        });
        let response = agent(Duration::from_secs(5)).get(&url).call().unwrap();
        responder.join().unwrap();
        assert_eq!(response.status(), 302);
        assert_eq!(
            target.accept().unwrap_err().kind(),
            std::io::ErrorKind::WouldBlock
        );
    }
}
