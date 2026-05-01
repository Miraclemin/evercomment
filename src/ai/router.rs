use anyhow::Result;
use futures_util::Stream;
use std::pin::Pin;

#[derive(Debug, Clone)]
pub struct AiRequest {
    pub question: String,
    /// 文字模式：选中的文字作为上下文
    pub context_text: Option<String>,
    /// 画框模式：每个框的 base64 PNG
    pub images_b64: Vec<String>,
}

pub type TokenStream = Pin<Box<dyn Stream<Item = Result<String>> + Send>>;

pub struct Router {
    pub backend_name: String,
    pub api_key: String,
    pub model: String,
}

impl Router {
    pub async fn stream(&self, req: AiRequest) -> Result<TokenStream> {
        match self.backend_name.as_str() {
            "claude" => super::claude::stream(req, &self.api_key, &self.model).await,
            "openai" => super::openai::stream(req, &self.api_key, &self.model).await,
            "gemini" => super::gemini::stream(req, &self.api_key, &self.model).await,
            other => anyhow::bail!("unknown backend: {other}"),
        }
    }
}
