use anyhow::{Context, Result};
use futures_util::StreamExt;
use reqwest::Client;
use serde_json::{json, Value};

use super::router::{AiRequest, TokenStream};

pub async fn stream(req: AiRequest, api_key: &str, model: &str) -> Result<TokenStream> {
    let client = Client::new();

    let mut parts: Vec<Value> = vec![];

    if let Some(text) = &req.context_text {
        parts.push(json!({"type": "text", "text": format!("Context:\n{text}")}));
    }

    for b64 in &req.images_b64 {
        parts.push(json!({
            "type": "image_url",
            "image_url": {"url": format!("data:image/png;base64,{b64}")}
        }));
    }

    parts.push(json!({"type": "text", "text": &req.question}));

    let body = json!({
        "model": model,
        "stream": true,
        "messages": [{"role": "user", "content": parts}]
    });

    let response = client
        .post("https://api.openai.com/v1/chat/completions")
        .bearer_auth(api_key)
        .json(&body)
        .send()
        .await
        .context("sending request to OpenAI")?;

    if !response.status().is_success() {
        let status = response.status();
        let body = response.text().await.unwrap_or_default();
        anyhow::bail!("OpenAI API error {status}: {body}");
    }

    let byte_stream = response.bytes_stream();
    let token_stream = byte_stream.filter_map(|chunk| async move {
        let chunk = chunk.ok()?;
        let text = String::from_utf8(chunk.to_vec()).ok()?;
        for line in text.lines() {
            if let Some(json_str) = line.strip_prefix("data: ") {
                if json_str == "[DONE]" {
                    return None;
                }
                if let Ok(val) = serde_json::from_str::<Value>(json_str) {
                    if let Some(token) = val
                        .pointer("/choices/0/delta/content")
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
