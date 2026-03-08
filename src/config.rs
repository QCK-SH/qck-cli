use crate::error::CliError;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Serialize, Deserialize, Default)]
pub struct Config {
    #[serde(default)]
    pub auth: AuthConfig,
    #[serde(default)]
    pub defaults: DefaultsConfig,
}

#[derive(Debug, Serialize, Deserialize, Default)]
pub struct AuthConfig {
    pub api_key: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct DefaultsConfig {
    #[serde(default = "default_output")]
    pub output: String,
    #[serde(default = "default_base_url")]
    pub base_url: String,
}

impl Default for DefaultsConfig {
    fn default() -> Self {
        Self {
            output: default_output(),
            base_url: default_base_url(),
        }
    }
}

fn default_output() -> String {
    "table".to_string()
}

// Base URLs per environment:
// Local:      http://localhost:10110/public-api/v1
// Dev:        http://localhost:10110/public-api/v1
// Staging:    https://s.qck.sh/public-api/v1
// Production: https://qck.sh/public-api/v1
fn default_base_url() -> String {
    "https://qck.sh/public-api/v1".to_string()
}

impl Config {
    pub fn path() -> PathBuf {
        dirs::config_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("qck")
            .join("config.toml")
    }

    pub fn load() -> Self {
        let path = Self::path();
        if path.exists() {
            let content = std::fs::read_to_string(&path).unwrap_or_default();
            toml::from_str(&content).unwrap_or_default()
        } else {
            Self::default()
        }
    }

    pub fn save(&self) -> Result<(), CliError> {
        let path = Self::path();
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let content =
            toml::to_string_pretty(self).map_err(|e| CliError::Config(e.to_string()))?;
        std::fs::write(&path, content)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600))?;
        }
        Ok(())
    }

    pub fn get_api_key(&self) -> Option<&str> {
        self.auth.api_key.as_deref()
    }

    pub fn set(&mut self, key: &str, value: &str) -> Result<(), CliError> {
        match key {
            "auth.api_key" => self.auth.api_key = Some(value.to_string()),
            "defaults.output" => {
                if value != "table" && value != "json" {
                    return Err(CliError::Validation(
                        "output must be 'table' or 'json'".to_string(),
                    ));
                }
                self.defaults.output = value.to_string();
            }
            "defaults.base_url" => self.defaults.base_url = value.to_string(),
            _ => {
                return Err(CliError::Config(format!("Unknown config key: {}", key)));
            }
        }
        Ok(())
    }

    pub fn get(&self, key: &str) -> Result<String, CliError> {
        match key {
            "auth.api_key" => Ok(self
                .auth
                .api_key
                .clone()
                .unwrap_or_else(|| "(not set)".to_string())),
            "defaults.output" => Ok(self.defaults.output.clone()),
            "defaults.base_url" => Ok(self.defaults.base_url.clone()),
            _ => Err(CliError::Config(format!("Unknown config key: {}", key))),
        }
    }
}

/// Resolve the API key from: --api-key flag > QCK_API_KEY env > config file
pub fn resolve_api_key(flag: Option<&str>, config: &Config) -> Result<String, CliError> {
    if let Some(key) = flag {
        return Ok(key.to_string());
    }
    if let Ok(key) = std::env::var("QCK_API_KEY") {
        if !key.is_empty() {
            return Ok(key);
        }
    }
    config
        .get_api_key()
        .map(|s| s.to_string())
        .ok_or(CliError::NotAuthenticated)
}

/// Resolve the base URL from: --base-url flag > QCK_BASE_URL env > config file
pub fn resolve_base_url(flag: Option<&str>, config: &Config) -> String {
    if let Some(url) = flag {
        return url.to_string();
    }
    if let Ok(url) = std::env::var("QCK_BASE_URL") {
        if !url.is_empty() {
            return url;
        }
    }
    config.defaults.base_url.clone()
}
