use clap::Subcommand;
use colored::Colorize;

use crate::config::{self, Config};
use crate::error::CliError;
use crate::interactive;
use crate::output;

#[derive(Subcommand)]
pub enum AuthCommands {
    /// Configure your API key
    Login,
    /// Show current authentication status
    Status,
    /// Remove stored API key
    Logout,
}

const MENU: &[&str] = &["Login (set API key)", "Status", "Logout"];

pub async fn handle(command: Option<AuthCommands>, json: bool) -> Result<(), CliError> {
    let command = match command {
        Some(cmd) => cmd,
        None if json => {
            return Err(CliError::Validation("Subcommand required".to_string()));
        }
        None => match interactive::select("Auth", MENU)? {
            0 => AuthCommands::Login,
            1 => AuthCommands::Status,
            _ => AuthCommands::Logout,
        },
    };

    match command {
        AuthCommands::Login => login(json),
        AuthCommands::Status => status(json),
        AuthCommands::Logout => logout(json),
    }
}

fn login(json: bool) -> Result<(), CliError> {
    let api_key = interactive::password("Enter your API key")?;
    let api_key = api_key.trim().to_string();
    if api_key.is_empty() {
        return Err(CliError::Validation("API key cannot be empty".to_string()));
    }

    let mut config = Config::load();
    config.auth.api_key = Some(api_key.clone());
    config.save()?;

    let masked = output::mask_key(&api_key);

    if json {
        output::print_json(&serde_json::json!({
            "success": true,
            "message": "API key saved",
            "key_prefix": masked
        }));
    } else {
        output::print_success(&format!("API key saved to {}", Config::path().display()));
        eprintln!("  {}  {}", "Key:".dimmed(), masked);
    }
    Ok(())
}

fn status(json: bool) -> Result<(), CliError> {
    let config = Config::load();
    let has_env = std::env::var("QCK_API_KEY")
        .map(|v| !v.is_empty())
        .unwrap_or(false);
    let has_config = config.get_api_key().is_some();

    let source = if has_env {
        "environment variable (QCK_API_KEY)"
    } else if has_config {
        "config file"
    } else {
        "not configured"
    };

    let key_preview = if has_env {
        let key = std::env::var("QCK_API_KEY").unwrap_or_default();
        output::mask_key(&key)
    } else if let Some(key) = config.get_api_key() {
        output::mask_key(key)
    } else {
        "(none)".to_string()
    };

    let resolved_url = config::resolve_base_url(None, &config);

    if json {
        output::print_json(&serde_json::json!({
            "authenticated": has_env || has_config,
            "source": source,
            "key_preview": key_preview,
            "config_path": Config::path().to_string_lossy(),
            "base_url": resolved_url,
        }));
    } else {
        output::print_kv(&[
            ("Authenticated:", (has_env || has_config).to_string()),
            ("Source:", source.to_string()),
            ("Key:", key_preview),
            ("Config:", Config::path().to_string_lossy().to_string()),
            ("Base URL:", resolved_url),
        ]);
    }
    Ok(())
}

fn logout(json: bool) -> Result<(), CliError> {
    let mut config = Config::load();
    config.auth.api_key = None;
    config.save()?;

    if json {
        output::print_json(&serde_json::json!({
            "success": true,
            "message": "API key removed"
        }));
    } else {
        output::print_success("API key removed from config");
    }
    Ok(())
}
