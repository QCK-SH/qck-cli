use clap::Subcommand;

use crate::api::ApiClient;
use crate::error::CliError;
use crate::interactive;
use crate::output;

#[derive(Subcommand)]
pub enum DomainsCommands {
    /// List custom domains
    List {
        /// Organization ID (UUID)
        #[arg(long)]
        org_id: Option<String>,
    },
}

const MENU: &[&str] = &["List domains"];

pub async fn handle(
    command: Option<DomainsCommands>,
    client: &ApiClient,
    json: bool,
) -> Result<(), CliError> {
    let command = match command {
        Some(cmd) => cmd,
        None if json => {
            return Err(CliError::Validation("Subcommand required".to_string()));
        }
        None => match interactive::select("Domains", MENU)? {
            _ => DomainsCommands::List { org_id: None },
        },
    };

    match command {
        DomainsCommands::List { org_id } => {
            let org_id = interactive::require_or_prompt(org_id, "Organization ID", json)?;
            list(client, &org_id, json).await
        }
    }
}

async fn list(client: &ApiClient, org_id: &str, json_output: bool) -> Result<(), CliError> {
    let result = client.list_domains(org_id).await?;

    if json_output {
        output::print_json(&serde_json::to_value(&result.domains)?);
        return Ok(());
    }

    if result.domains.is_empty() {
        eprintln!("No custom domains configured.");
        return Ok(());
    }

    let rows = result.domains.iter().map(|domain| {
        vec![
            domain.id.to_string()[..8].to_string(),
            domain.domain_name.clone(),
            domain.status.clone().unwrap_or_else(|| "-".to_string()),
            if domain.is_verified.unwrap_or(false) { "yes" } else { "no" }.to_string(),
            domain.created_at.as_deref().unwrap_or("-").chars().take(10).collect(),
        ]
    });

    output::print_table(&["ID", "Domain", "Status", "Verified", "Created"], rows);
    eprintln!("\n{} domain(s)", result.total);
    Ok(())
}
