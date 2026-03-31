use agent_email_types::config::Config;
use std::fs;

pub fn load_config(path: &str) -> anyhow::Result<Config> {
    let contents = fs::read_to_string(path)
        .map_err(|e| anyhow::anyhow!("Failed to read config file '{}': {}", path, e))?;
    let config: Config = toml::from_str(&contents)?;
    Ok(config)
}
