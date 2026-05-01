use evercomment::config::AppConfig;

#[test]
fn default_config_has_claude_as_default() {
    let cfg = AppConfig::default();
    assert_eq!(cfg.ai.default, "claude");
}

#[test]
fn config_serializes_and_deserializes() {
    let cfg = AppConfig::default();
    let toml_str = toml::to_string(&cfg).unwrap();
    let parsed: AppConfig = toml::from_str(&toml_str).unwrap();
    assert_eq!(parsed.hotkey.trigger, cfg.hotkey.trigger);
}
