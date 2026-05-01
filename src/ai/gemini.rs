use anyhow::{Context, Result};
use futures_util::StreamExt;
use reqwest::Client;
use serde_json::{json, Value};

use super::router::{AiRequest, TokenStream};

pub async fn stream(req: AiRequest, api_key: &str, model: &str) -> Result<TokenStream> {
    let client = Client::new();
    let url = format!(
        "https://generativelanguage.googleapis.com/v1beta/models/{model}:streamGenerateContent?key={api_key}&alt=sse"
    );

    let mut parts: Vec<Value> = vec![];

    if let Some(text) = &req.context_text {
        parts.push(json!({"text": format!("Context:\n{text}")}));
    }

    for b64 in &req.images_b64 {
        parts.push(json!({
            "inline_data": {"mime_type": "image/png", "data": b64}
        }));
    }

    parts.push(json!({"text": &req.question}));

    let body = json!({"contents": [{"parts": parts}]});

    let response = client
        .post(&url)
        .json(&body)
        .send()
        .await
        .context("sending request to Gemini")?;

    if !response.status().is_success() {
        let status = response.status();
        let body = response.text().await.unwrap_or_default();
        anyhow::bail!("Gemini API error {status}: {body}");
    }

    let byte_stream = response.bytes_stream();
    let token_stream = byte_stream.filter_map(|chunk| async move {
        let chunk = chunk.ok()?;
        let text = String::from_utf8(chunk.to_vec()).ok()?;
        for line in text.lines() {
            if let Some(json_str) = line.strip_prefix("data: ") {
                if let Ok(val) = serde_json::from_str::<Value>(json_str) {
                    if let Some(token) = val
                        .pointer("/candidates/0/content/parts/0/text")
                        .and_then(|t| t.as_str())
                    {
                        return Some(Ok(token.to_string()));
                    }
                }
            }
        }
        None
    });

    Ok(Box::pin(token_stream))
}
