pub mod analytics;
pub mod auth;
pub mod config_cmd;
pub mod domains;
pub mod init;
pub mod links;
pub mod webhooks;

use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(
    name = "qck",
    about = "QCK Cloud CLI — manage links, analytics, domains, and webhooks",
    version,
    propagate_version = true
)]
pub struct Cli {
    /// API key (overrides QCK_API_KEY env and config file)
    #[arg(long, global = true, env = "QCK_API_KEY", hide_env_values = true)]
    pub api_key: Option<String>,

    /// Output format: table or json
    #[arg(long, global = true)]
    pub json: bool,

    /// API base URL override
    #[arg(long, global = true)]
    pub base_url: Option<String>,

    #[command(subcommand)]
    pub command: Option<Commands>,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Interactive setup wizard
    Init,

    /// Manage authentication
    Auth {
        #[command(subcommand)]
        command: Option<auth::AuthCommands>,
    },

    /// Manage short links
    Links {
        #[command(subcommand)]
        command: Option<links::LinksCommands>,
    },

    /// View analytics data
    Analytics {
        #[command(subcommand)]
        command: Option<analytics::AnalyticsCommands>,
    },

    /// Manage custom domains
    Domains {
        #[command(subcommand)]
        command: Option<domains::DomainsCommands>,
    },

    /// Manage webhook endpoints
    Webhooks {
        #[command(subcommand)]
        command: Option<webhooks::WebhooksCommands>,
    },

    /// Manage CLI configuration
    Config {
        #[command(subcommand)]
        command: Option<config_cmd::ConfigCommands>,
    },

    /// Launch interactive TUI dashboard
    Tui,

    /// Generate shell completions
    Completions {
        /// Shell to generate completions for
        shell: clap_complete::Shell,
    },
}
