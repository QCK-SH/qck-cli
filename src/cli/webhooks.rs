use clap::Subcommand;

use crate::api::ApiClient;
use crate::error::CliError;
use crate::interactive;
use crate::output;

#[derive(Subcommand)]
pub enum WebhooksCommands {
    /// List webhook endpoints
    List,
    /// Create a new webhook endpoint
    Create {
        /// Webhook delivery URL
        url: Option<String>,
        #[arg(long)]
        events: Option<String>,
    },
    /// Get webhook details
    Get {
        /// Webhook ID (UUID)
        id: Option<String>,
    },
    /// Update a webhook endpoint
    Update {
        /// Webhook ID (UUID)
        id: Option<String>,
        #[arg(long)]
        url: Option<String>,
        #[arg(long)]
        events: Option<String>,
        #[arg(long)]
        active: Option<bool>,
    },
    /// Delete a webhook endpoint
    Delete {
        /// Webhook ID (UUID)
        id: Option<String>,
        #[arg(long)]
        force: bool,
    },
    /// List recent deliveries for a webhook
    Deliveries {
        /// Webhook ID (UUID)
        id: Option<String>,
    },
    /// Send a test event to a webhook
    Test {
        /// Webhook ID (UUID)
        id: Option<String>,
    },
}

const MENU: &[&str] = &[
    "List webhooks",
    "Create a webhook",
    "Get webhook details",
    "Update a webhook",
    "Delete a webhook",
    "View deliveries",
    "Send test event",
];

pub async fn handle(
    command: Option<WebhooksCommands>,
    client: &ApiClient,
    json: bool,
) -> Result<(), CliError> {
    let command = match command {
        Some(cmd) => cmd,
        None if json => {
            return Err(CliError::Validation("Subcommand required".to_string()));
        }
        None => match interactive::select("Webhooks", MENU)? {
            0 => WebhooksCommands::List,
            1 => WebhooksCommands::Create { url: None, events: None },
            2 => WebhooksCommands::Get { id: None },
            3 => WebhooksCommands::Update { id: None, url: None, events: None, active: None },
            4 => WebhooksCommands::Delete { id: None, force: false },
            5 => WebhooksCommands::Deliveries { id: None },
            _ => WebhooksCommands::Test { id: None },
        },
    };

    match command {
        WebhooksCommands::List => list(client, json).await,
        WebhooksCommands::Create { url, events } => {
            let url = interactive::require_or_prompt(url, "Webhook URL", json)?;
            let events = if !json && events.is_none() {
                interactive::input_optional("Events (comma-separated: click,create,update,delete)")?
            } else {
                events
            };
            create(client, &url, events.as_deref(), json).await
        }
        WebhooksCommands::Get { id } => {
            let id = interactive::require_or_prompt(id, "Webhook ID", json)?;
            get(client, &id, json).await
        }
        WebhooksCommands::Update { id, url, events, active } => {
            let id = interactive::require_or_prompt(id, "Webhook ID", json)?;
            let (url, events, active) = if !json && url.is_none() && events.is_none() && active.is_none() {
                let url = interactive::input_optional("New URL")?;
                let events = interactive::input_optional("New events (comma-separated)")?;
                let active_str = interactive::input_optional("Active (true/false)")?;
                let active = active_str.and_then(|s| s.parse::<bool>().ok());
                (url, events, active)
            } else {
                (url, events, active)
            };
            update(client, &id, url, events, active, json).await
        }
        WebhooksCommands::Delete { id, force } => {
            let id = interactive::require_or_prompt(id, "Webhook ID", json)?;
            delete(client, &id, force, json).await
        }
        WebhooksCommands::Deliveries { id } => {
            let id = interactive::require_or_prompt(id, "Webhook ID", json)?;
            deliveries(client, &id, json).await
        }
        WebhooksCommands::Test { id } => {
            let id = interactive::require_or_prompt(id, "Webhook ID", json)?;
            test(client, &id, json).await
        }
    }
}

async fn list(client: &ApiClient, json_output: bool) -> Result<(), CliError> {
    let webhooks = client.list_webhooks().await?;

    if json_output {
        output::print_json(&serde_json::to_value(&webhooks)?);
        return Ok(());
    }

    if webhooks.is_empty() {
        eprintln!("No webhook endpoints configured.");
        return Ok(());
    }

    let rows = webhooks.iter().map(|wh| {
        vec![
            wh.id.to_string()[..8].to_string(),
            output::truncate(&wh.url, 40),
            wh.events.as_ref().map(|e| e.join(", ")).unwrap_or_else(|| "-".to_string()),
            if wh.is_active.unwrap_or(true) { "active" } else { "inactive" }.to_string(),
        ]
    });

    output::print_table(&["ID", "URL", "Events", "Status"], rows);
    Ok(())
}

async fn create(client: &ApiClient, url: &str, events: Option<&str>, json_output: bool) -> Result<(), CliError> {
    use crate::api::types::CreateWebhookRequest;

    if !url.starts_with("http://") && !url.starts_with("https://") {
        return Err(CliError::InvalidUrl { url: url.to_string() });
    }

    let request = CreateWebhookRequest {
        url: url.to_string(),
        events: events.map(|e| e.split(',').map(|s| s.trim().to_string()).collect()),
    };

    let result = client.create_webhook(&request).await?;

    if json_output {
        output::print_json(&serde_json::to_value(&result)?);
    } else {
        output::print_success(&format!("Webhook created: {}", result.id));
    }
    Ok(())
}

async fn get(client: &ApiClient, id: &str, json_output: bool) -> Result<(), CliError> {
    let wh = client.get_webhook(id).await?;

    if json_output {
        output::print_json(&serde_json::to_value(&wh)?);
        return Ok(());
    }

    output::print_kv(&[
        ("ID:", wh.id.to_string()),
        ("URL:", wh.url.clone()),
        ("Events:", wh.events.as_ref().map(|e| e.join(", ")).unwrap_or_else(|| "-".to_string())),
        ("Active:", wh.is_active.unwrap_or(true).to_string()),
        ("Created:", wh.created_at.unwrap_or_else(|| "-".to_string())),
    ]);
    Ok(())
}

async fn update(
    client: &ApiClient, id: &str, url: Option<String>, events: Option<String>,
    active: Option<bool>, json_output: bool,
) -> Result<(), CliError> {
    use crate::api::types::UpdateWebhookRequest;

    let request = UpdateWebhookRequest {
        url,
        events: events.map(|e| e.split(',').map(|s| s.trim().to_string()).collect()),
        is_active: active,
    };

    let result = client.update_webhook(id, &request).await?;

    if json_output {
        output::print_json(&serde_json::to_value(&result)?);
    } else {
        output::print_success("Webhook updated");
    }
    Ok(())
}

async fn delete(client: &ApiClient, id: &str, force: bool, json_output: bool) -> Result<(), CliError> {
    if !force {
        if json_output {
            return Err(CliError::Validation("Use --force to skip confirmation in JSON mode".to_string()));
        }
        if !interactive::confirm(&format!("Delete webhook {}?", id), false)? {
            eprintln!("Cancelled.");
            return Ok(());
        }
    }

    let message = client.delete_webhook(id).await?;

    if json_output {
        output::print_json(&serde_json::json!({ "success": true, "message": message }));
    } else {
        output::print_success(&message);
    }
    Ok(())
}

async fn deliveries(client: &ApiClient, id: &str, json_output: bool) -> Result<(), CliError> {
    let deliveries = client.webhook_deliveries(id).await?;

    if json_output {
        output::print_json(&serde_json::to_value(&deliveries)?);
        return Ok(());
    }

    if deliveries.is_empty() {
        eprintln!("No deliveries found.");
        return Ok(());
    }

    let rows = deliveries.iter().map(|d| {
        vec![
            d.id.to_string()[..8].to_string(),
            d.event_type.clone().unwrap_or_else(|| "-".to_string()),
            d.status_code.map(|c| c.to_string()).unwrap_or_else(|| "-".to_string()),
            if d.success.unwrap_or(false) { "ok" } else { "failed" }.to_string(),
            d.response_time_ms.map(|ms| format!("{}ms", ms)).unwrap_or_else(|| "-".to_string()),
            d.created_at.as_deref().unwrap_or("-").to_string(),
        ]
    });

    output::print_table(&["ID", "Event", "Status", "Result", "Time", "Delivered"], rows);
    Ok(())
}

async fn test(client: &ApiClient, id: &str, json_output: bool) -> Result<(), CliError> {
    let result = client.test_webhook(id).await?;

    if json_output {
        output::print_json(&result);
    } else {
        output::print_success("Test event sent");
    }
    Ok(())
}
