mod api;
mod cli;
mod config;
mod error;
mod interactive;
mod output;
mod tui;

use clap::Parser;
use cli::{Cli, Commands};
use std::process;

#[tokio::main]
async fn main() {
    let cli = Cli::parse();
    let json = cli.json;

    if let Err(e) = run(cli).await {
        if json {
            output::print_json(&serde_json::json!({
                "success": false,
                "error": e.to_string()
            }));
        } else {
            output::print_error(&e.to_string());
        }
        process::exit(e.exit_code());
    }
}

async fn run(cli: Cli) -> Result<(), error::CliError> {
    let json = cli.json;
    let cfg = config::Config::load();

    let command = match cli.command {
        Some(cmd) => cmd,
        None => prompt_command(json, &cfg)?,
    };

    match command {
        Commands::Init => cli::init::handle(),
        Commands::Auth { command } => cli::auth::handle(command, json).await,
        Commands::Config { command } => cli::config_cmd::handle(command, json).await,
        Commands::Tui => {
            let client = make_client(&cli.api_key, &cli.base_url, &cfg)?;
            tui::run(&client).await
        }
        Commands::Completions { shell } => {
            let mut cmd = <Cli as clap::CommandFactory>::command();
            clap_complete::generate(shell, &mut cmd, "qck", &mut std::io::stdout());
            Ok(())
        }
        Commands::Links { command } => {
            let client = make_client(&cli.api_key, &cli.base_url, &cfg)?;
            cli::links::handle(command, &client, json).await
        }
        Commands::Analytics { command } => {
            let client = make_client(&cli.api_key, &cli.base_url, &cfg)?;
            cli::analytics::handle(command, &client, json).await
        }
        Commands::Domains { command } => {
            let client = make_client(&cli.api_key, &cli.base_url, &cfg)?;
            cli::domains::handle(command, &client, json).await
        }
        Commands::Webhooks { command } => {
            let client = make_client(&cli.api_key, &cli.base_url, &cfg)?;
            cli::webhooks::handle(command, &client, json).await
        }
    }
}

fn prompt_command(json: bool, cfg: &config::Config) -> Result<Commands, error::CliError> {
    if json {
        return Err(error::CliError::Validation(
            "No command specified. Use --help to see available commands.".to_string(),
        ));
    }

    if config::resolve_api_key(None, cfg).is_err() {
        eprintln!();
        output::print_error("No API key configured.");
        eprintln!("  Run `qck init` to get started.\n");
        return Ok(Commands::Init);
    }

    let items = &["Links", "Analytics", "Domains", "Webhooks", "Auth", "Config", "Init", "Exit"];
    let choice = interactive::select("What would you like to do?", items)?;

    match choice {
        0 => Ok(Commands::Links { command: None }),
        1 => Ok(Commands::Analytics { command: None }),
        2 => Ok(Commands::Domains { command: None }),
        3 => Ok(Commands::Webhooks { command: None }),
        4 => Ok(Commands::Auth { command: None }),
        5 => Ok(Commands::Config { command: None }),
        6 => Ok(Commands::Init),
        _ => process::exit(0),
    }
}

fn make_client(
    api_key_flag: &Option<String>,
    base_url_flag: &Option<String>,
    cfg: &config::Config,
) -> Result<api::ApiClient, error::CliError> {
    let api_key = config::resolve_api_key(api_key_flag.as_deref(), cfg)?;
    let base_url = config::resolve_base_url(base_url_flag.as_deref(), cfg);
    Ok(api::ApiClient::new(&base_url, &api_key))
}
