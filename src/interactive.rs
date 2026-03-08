use dialoguer::{Confirm, Input, Select};

use crate::error::CliError;

/// Prompt user to select from a list. Returns the index.
pub fn select(prompt: &str, items: &[&str]) -> Result<usize, CliError> {
    Select::new()
        .with_prompt(prompt)
        .items(items)
        .default(0)
        .interact()
        .map_err(|e| CliError::Config(e.to_string()))
}

/// Prompt for a required text input.
pub fn input(prompt: &str) -> Result<String, CliError> {
    Input::new()
        .with_prompt(prompt)
        .interact_text()
        .map_err(|e| CliError::Config(e.to_string()))
}

/// Prompt for an optional text input. Returns None if empty.
pub fn input_optional(prompt: &str) -> Result<Option<String>, CliError> {
    let val: String = Input::new()
        .with_prompt(format!("{} (optional, enter to skip)", prompt))
        .allow_empty(true)
        .interact_text()
        .map_err(|e| CliError::Config(e.to_string()))?;
    if val.trim().is_empty() {
        Ok(None)
    } else {
        Ok(Some(val))
    }
}

/// Prompt for confirmation.
pub fn confirm(prompt: &str, default: bool) -> Result<bool, CliError> {
    Confirm::new()
        .with_prompt(prompt)
        .default(default)
        .interact()
        .map_err(|e| CliError::Config(e.to_string()))
}

/// Prompt for a password (hidden input).
pub fn password(prompt: &str) -> Result<String, CliError> {
    dialoguer::Password::new()
        .with_prompt(prompt)
        .interact()
        .map_err(|e| CliError::Config(e.to_string()))
}

/// Use value if provided, otherwise prompt interactively.
/// In json mode, return an error instead of prompting.
pub fn require_or_prompt(value: Option<String>, prompt: &str, json: bool) -> Result<String, CliError> {
    if let Some(v) = value {
        return Ok(v);
    }
    if json {
        return Err(CliError::Validation(format!("{} is required", prompt)));
    }
    input(prompt)
}
