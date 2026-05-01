use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::{collections::HashMap, fs, path::PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub hotkey: HotkeyConfig,
    pub ai: AiGlobalConfig,
    #[serde(default)]
    pub providers: HashMap<String, ProviderConfig>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HotkeyConfig {
    pub trigger: String,
    pub box_mode_key: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AiGlobalConfig {
    pub default: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProviderConfig {
    pub api_key: String,
    pub model: String,
}

impl Default for AppConfig {
    fn default() -> Self {
        let mut providers = HashMap::new();
        providers.insert(
            "claude".into(),
            ProviderConfig {
                api_key: String::new(),
                model: "claude-opus-4-7".into(),
            },
        );
        providers.insert(
            "openai".into(),
            ProviderConfig {
                api_key: String::new(),
                model: "gpt-4o".into(),
            },
        );
        providers.insert(
            "gemini".into(),
            ProviderConfig {
                api_key: String::new(),
                model: "gemini-2.0-flash".into(),
            },
        );
        Self {
            hotkey: HotkeyConfig {
                trigger: "CmdOrCtrl+Shift+C".into(),
                box_mode_key: "b".into(),
            },
            ai: AiGlobalConfig {
                default: "claude".into(),
            },
            providers,
        }
    }
}

pub fn config_path() -> PathBuf {
    dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("evercomment")
        .join("config.toml")
}

pub fn load() -> Result<AppConfig> {
    let path = config_path();
    if !path.exists() {
        return Ok(AppConfig::default());
    }
    let content = fs::read_to_string(&path)
        .with_context(|| format!("reading {}", path.display()))?;
    toml::from_str(&content).context("parsing config.toml")
}

pub fn save(cfg: &AppConfig) -> Result<()> {
    let path = config_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let content = toml::to_string_pretty(cfg)?;
    fs::write(&path, content).context("writing config.toml")
}
