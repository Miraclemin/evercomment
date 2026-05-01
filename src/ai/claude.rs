use anyhow::{Context, Result};
use futures_util::StreamExt;
use reqwest::Client;
use serde_json::{json, Value};

use super::router::{AiRequest, TokenStream};

pub async fn stream(req: AiRequest, api_key: &str, model: &str) -> Result<TokenStream> {
    let client = Client::new();

    let mut content: Vec<Value> = vec![];

    if let Some(text) = &req.context_text {
        content.push(json!({
            "type": "text",
            "text": format!("Context:\n{text}")
        }));
    }

    for b64 in &req.images_b64 {
        content.push(json!({
            "type": "image",
            "source": {
                "type": "base64",
                "media_type": "image/png",
                "data": b64
            }
        }));
    }

    content.push(json!({ "type": "text", "text": &req.question }));

    let body = json!({
        "model": model,
        "max_tokens": 1024,
        "stream": true,
        "messages": [{"role": "user", "content": content}]
    });

    let response = client
        .post("https://api.anthropic.com/v1/messages")
        .header("x-api-key", api_key)
        .header("anthropic-version", "2023-06-01")
        .header("content-type", "application/json")
        .json(&body)
        .send()
        .await
        .context("sending request to Anthropic")?;

    if !response.status().is_success() {
        let status = response.status();
        let body = response.text().await.unwrap_or_default();
        anyhow::bail!("Anthropic API error {status}: {body}");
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
                        .get("delta")
                        .and_then(|d| d.get("text"))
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
