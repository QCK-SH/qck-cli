use colored::Colorize;

use crate::config::Config;
use crate::error::CliError;
use crate::interactive;
use crate::output;

pub fn handle() -> Result<(), CliError> {
    eprintln!();
    eprintln!("{}", "QCK CLI Setup".bold());
    eprintln!();

    // Step 1: Environment / Base URL
    let envs = &[
        "Production  (qck.sh)",
        "Staging     (s.qck.sh)",
        "Local       (localhost:10110)",
        "Custom URL",
    ];
    let env_choice = interactive::select("Select environment", envs)?;

    let base_url = match env_choice {
        0 => "https://qck.sh/public-api/v1".to_string(),
        1 => "https://s.qck.sh/public-api/v1".to_string(),
        2 => "http://localhost:10110/public-api/v1".to_string(),
        3 => interactive::input("Enter base URL")?,
        _ => unreachable!(),
    };

    // Step 2: API Key
    let api_key = interactive::password("Enter your API key")?;
    let api_key = api_key.trim().to_string();
    if api_key.is_empty() {
        return Err(CliError::Validation("API key cannot be empty".to_string()));
    }

    // Step 3: Default output format
    let formats = &["table", "json"];
    let format_choice = interactive::select("Default output format", formats)?;
    let output_format = formats[format_choice].to_string();

    // Save config
    let mut config = Config::load();
    config.auth.api_key = Some(api_key.clone());
    config.defaults.base_url = base_url.clone();
    config.defaults.output = output_format.clone();
    config.save()?;

    let masked = output::mask_key(&api_key);

    eprintln!();
    output::print_success("Configuration saved!");
    eprintln!();
    output::print_kv(&[
        ("Config:", Config::path().to_string_lossy().to_string()),
        ("Base URL:", base_url),
        ("API Key:", masked),
        ("Output:", output_format),
    ]);
    eprintln!();
    eprintln!(
        "  Run {} or just {} to get started.",
        "qck links list".bold(),
        "qck".bold()
    );
    eprintln!();

    Ok(())
}
