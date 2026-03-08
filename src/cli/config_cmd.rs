use clap::Subcommand;

use crate::config::Config;
use crate::error::CliError;
use crate::interactive;
use crate::output;

#[derive(Subcommand)]
pub enum ConfigCommands {
    /// Set a config value
    Set {
        /// Config key (e.g., defaults.output, defaults.base_url)
        key: Option<String>,
        /// Value to set
        value: Option<String>,
    },
    /// Get a config value
    Get {
        /// Config key
        key: Option<String>,
    },
    /// Print config file path
    Path,
}

const MENU: &[&str] = &["Set a value", "Get a value", "Show config path"];
const CONFIG_KEYS: &[&str] = &["defaults.output", "defaults.base_url", "auth.api_key"];

pub async fn handle(command: Option<ConfigCommands>, json: bool) -> Result<(), CliError> {
    let command = match command {
        Some(cmd) => cmd,
        None if json => {
            return Err(CliError::Validation("Subcommand required".to_string()));
        }
        None => match interactive::select("Config", MENU)? {
            0 => ConfigCommands::Set { key: None, value: None },
            1 => ConfigCommands::Get { key: None },
            _ => ConfigCommands::Path,
        },
    };

    match command {
        ConfigCommands::Set { key, value } => {
            let key = match key {
                Some(k) => k,
                None if json => return Err(CliError::Validation("Key is required".to_string())),
                None => {
                    let idx = interactive::select("Which key?", CONFIG_KEYS)?;
                    CONFIG_KEYS[idx].to_string()
                }
            };
            let value = interactive::require_or_prompt(value, &format!("Value for {}", key), json)?;

            let mut config = Config::load();
            config.set(&key, &value)?;
            config.save()?;

            if json {
                output::print_json(&serde_json::json!({ "success": true, "key": key, "value": value }));
            } else {
                output::print_success(&format!("{} = {}", key, value));
            }
            Ok(())
        }
        ConfigCommands::Get { key } => {
            let key = match key {
                Some(k) => k,
                None if json => return Err(CliError::Validation("Key is required".to_string())),
                None => {
                    let idx = interactive::select("Which key?", CONFIG_KEYS)?;
                    CONFIG_KEYS[idx].to_string()
                }
            };

            let config = Config::load();
            let value = config.get(&key)?;

            if json {
                output::print_json(&serde_json::json!({ "key": key, "value": value }));
            } else {
                println!("{}", value);
            }
            Ok(())
        }
        ConfigCommands::Path => {
            let path = Config::path();
            if json {
                output::print_json(&serde_json::json!({ "path": path.to_string_lossy() }));
            } else {
                println!("{}", path.display());
            }
            Ok(())
        }
    }
}
