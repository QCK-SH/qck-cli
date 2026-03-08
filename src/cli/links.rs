use clap::Subcommand;

use crate::api::ApiClient;
use crate::api::types::{CreateLinkRequest, UpdateLinkRequest};
use crate::error::CliError;
use crate::interactive;
use crate::output;

#[derive(Subcommand)]
pub enum LinksCommands {
    /// List your links
    List {
        #[arg(long, default_value = "1")]
        page: u32,
        #[arg(long, default_value = "20")]
        per_page: u32,
        #[arg(long)]
        search: Option<String>,
    },
    /// Create a new short link
    Create {
        /// The URL to shorten
        url: Option<String>,
        #[arg(long)]
        alias: Option<String>,
        #[arg(long)]
        domain_id: Option<String>,
        #[arg(long)]
        expires: Option<String>,
        #[arg(long)]
        password: Option<String>,
        #[arg(long)]
        tags: Option<String>,
    },
    /// Get link details
    Get {
        /// Link ID (UUID)
        id: Option<String>,
    },
    /// Update a link
    Update {
        /// Link ID (UUID)
        id: Option<String>,
        #[arg(long)]
        url: Option<String>,
        #[arg(long)]
        alias: Option<String>,
        #[arg(long)]
        active: Option<bool>,
        #[arg(long)]
        expires: Option<String>,
        #[arg(long)]
        password: Option<String>,
        #[arg(long)]
        tags: Option<String>,
    },
    /// Delete a link
    Delete {
        /// Link ID (UUID)
        id: Option<String>,
        #[arg(long)]
        force: bool,
    },
    /// Bulk create links from a CSV file
    Bulk {
        /// Path to CSV file (columns: url, alias, tags)
        file: Option<String>,
    },
    /// View link statistics
    Stats {
        /// Link ID (UUID)
        id: Option<String>,
    },
}

const MENU: &[&str] = &[
    "List links",
    "Create a link",
    "Get link details",
    "Update a link",
    "Delete a link",
    "Bulk import (CSV)",
    "View link stats",
];

pub async fn handle(
    command: Option<LinksCommands>,
    client: &ApiClient,
    json: bool,
) -> Result<(), CliError> {
    let command = match command {
        Some(cmd) => cmd,
        None if json => {
            return Err(CliError::Validation("Subcommand required".to_string()));
        }
        None => match interactive::select("Links", MENU)? {
            0 => LinksCommands::List { page: 1, per_page: 20, search: None },
            1 => LinksCommands::Create { url: None, alias: None, domain_id: None, expires: None, password: None, tags: None },
            2 => LinksCommands::Get { id: None },
            3 => LinksCommands::Update { id: None, url: None, alias: None, active: None, expires: None, password: None, tags: None },
            4 => LinksCommands::Delete { id: None, force: false },
            5 => LinksCommands::Bulk { file: None },
            _ => LinksCommands::Stats { id: None },
        },
    };

    match command {
        LinksCommands::List { page, per_page, search } => {
            list(client, page, per_page, search.as_deref(), json).await
        }
        LinksCommands::Create { url, alias, domain_id, expires, password, tags } => {
            let url = interactive::require_or_prompt(url, "URL to shorten", json)?;
            let (alias, domain_id, expires, password, tags) =
                if !json && alias.is_none() && domain_id.is_none() && expires.is_none() && password.is_none() && tags.is_none() {
                    (
                        interactive::input_optional("Custom alias")?,
                        interactive::input_optional("Domain ID")?,
                        interactive::input_optional("Expiration (ISO 8601)")?,
                        interactive::input_optional("Password")?,
                        interactive::input_optional("Tags (comma-separated)")?,
                    )
                } else {
                    (alias, domain_id, expires, password, tags)
                };
            create(client, &url, alias.as_deref(), domain_id.as_deref(), expires.as_deref(), password.as_deref(), tags.as_deref(), json).await
        }
        LinksCommands::Get { id } => {
            let id = interactive::require_or_prompt(id, "Link ID", json)?;
            get(client, &id, json).await
        }
        LinksCommands::Update { id, url, alias, active, expires, password, tags } => {
            let id = interactive::require_or_prompt(id, "Link ID", json)?;
            let (url, alias, active, expires, password, tags) =
                if !json && url.is_none() && alias.is_none() && active.is_none() && expires.is_none() && password.is_none() && tags.is_none() {
                    let url = interactive::input_optional("New URL")?;
                    let alias = interactive::input_optional("New alias")?;
                    let active_str = interactive::input_optional("Active (true/false)")?;
                    let active = active_str.and_then(|s| s.parse::<bool>().ok());
                    let expires = interactive::input_optional("New expiration (ISO 8601)")?;
                    let password = interactive::input_optional("New password")?;
                    let tags = interactive::input_optional("New tags (comma-separated)")?;
                    (url, alias, active, expires, password, tags)
                } else {
                    (url, alias, active, expires, password, tags)
                };
            update(client, &id, url, alias, active, expires, password, tags, json).await
        }
        LinksCommands::Delete { id, force } => {
            let id = interactive::require_or_prompt(id, "Link ID", json)?;
            delete(client, &id, force, json).await
        }
        LinksCommands::Bulk { file } => {
            let file = interactive::require_or_prompt(file, "CSV file path", json)?;
            bulk(client, &file, json).await
        }
        LinksCommands::Stats { id } => {
            let id = interactive::require_or_prompt(id, "Link ID", json)?;
            stats(client, &id, json).await
        }
    }
}

async fn list(client: &ApiClient, page: u32, per_page: u32, search: Option<&str>, json: bool) -> Result<(), CliError> {
    let result = client.list_links(page, per_page, search).await?;

    if json {
        output::print_json(&serde_json::to_value(&result.links)?);
        return Ok(());
    }

    if result.links.is_empty() {
        eprintln!("No links found.");
        return Ok(());
    }

    let rows = result.links.iter().map(|link| {
        vec![
            link.id.to_string()[..8].to_string(),
            link.short_code.clone(),
            output::truncate(&link.original_url, 50),
            link.total_clicks.unwrap_or(0).to_string(),
            if link.is_active.unwrap_or(true) { "active" } else { "inactive" }.to_string(),
            link.created_at.as_deref().unwrap_or("-").chars().take(10).collect(),
        ]
    });

    output::print_table(&["ID", "Short Code", "URL", "Clicks", "Status", "Created"], rows);
    eprintln!("\nPage {}/{} ({} links total)", result.page, result.total_pages, result.total);
    Ok(())
}

async fn create(
    client: &ApiClient, url: &str, alias: Option<&str>, domain_id: Option<&str>,
    expires: Option<&str>, password: Option<&str>, tags: Option<&str>, json_output: bool,
) -> Result<(), CliError> {
    if !url.starts_with("http://") && !url.starts_with("https://") {
        return Err(CliError::InvalidUrl { url: url.to_string() });
    }

    let request = CreateLinkRequest {
        original_url: url.to_string(),
        custom_alias: alias.map(|s| s.to_string()),
        domain_id: domain_id.map(|s| s.parse().map_err(|_|
            CliError::Validation(format!("Invalid domain ID '{}': must be a valid UUID", s))
        )).transpose()?,
        expires_at: expires.map(|s| s.to_string()),
        password: password.map(|s| s.to_string()),
        tags: tags.map(|t| t.split(',').map(|s| s.trim().to_string()).collect()),
    };

    let result = client.create_link(&request).await?;

    if json_output {
        output::print_json(&result);
    } else {
        let short_url = result.get("short_url").and_then(|v| v.as_str())
            .or_else(|| result.get("short_code").and_then(|v| v.as_str()))
            .unwrap_or("(unknown)");
        output::print_success(&format!("Link created: {}", short_url));
        if let Some(id) = result.get("id").and_then(|v| v.as_str()) {
            eprintln!("  {}  {}", "ID:", id);
        }
    }
    Ok(())
}

async fn get(client: &ApiClient, id: &str, json: bool) -> Result<(), CliError> {
    let result = client.get_link(id).await?;

    if json {
        output::print_json(&result);
    } else {
        output::print_kv(&[
            ("ID:", result.get("id").and_then(|v| v.as_str()).unwrap_or("-").to_string()),
            ("Short Code:", result.get("short_code").and_then(|v| v.as_str()).unwrap_or("-").to_string()),
            ("URL:", result.get("original_url").and_then(|v| v.as_str()).unwrap_or("-").to_string()),
            ("Clicks:", result.get("total_clicks").and_then(|v| v.as_u64()).unwrap_or(0).to_string()),
            ("Active:", result.get("is_active").and_then(|v| v.as_bool()).unwrap_or(true).to_string()),
            ("Created:", result.get("created_at").and_then(|v| v.as_str()).unwrap_or("-").to_string()),
        ]);
    }
    Ok(())
}

async fn update(
    client: &ApiClient, id: &str, url: Option<String>, alias: Option<String>,
    active: Option<bool>, expires: Option<String>, password: Option<String>,
    tags: Option<String>, json_output: bool,
) -> Result<(), CliError> {
    let request = UpdateLinkRequest {
        original_url: url,
        custom_alias: alias,
        is_active: active,
        expires_at: expires,
        password,
        tags: tags.map(|t| t.split(',').map(|s| s.trim().to_string()).collect()),
    };

    let result = client.update_link(id, &request).await?;

    if json_output {
        output::print_json(&result);
    } else {
        output::print_success("Link updated");
    }
    Ok(())
}

async fn delete(client: &ApiClient, id: &str, force: bool, json: bool) -> Result<(), CliError> {
    if !force {
        if json {
            return Err(CliError::Validation("Use --force to skip confirmation in JSON mode".to_string()));
        }
        if !interactive::confirm(&format!("Delete link {}?", id), false)? {
            eprintln!("Cancelled.");
            return Ok(());
        }
    }

    let message = client.delete_link(id).await?;

    if json {
        output::print_json(&serde_json::json!({ "success": true, "message": message }));
    } else {
        output::print_success(&message);
    }
    Ok(())
}

async fn bulk(client: &ApiClient, file: &str, json_output: bool) -> Result<(), CliError> {
    let mut reader = csv::Reader::from_path(file)?;
    let mut requests = Vec::new();

    for result in reader.records() {
        let record = result?;
        let url = record.get(0).unwrap_or_default().to_string();
        if url.is_empty() { continue; }
        let alias = record.get(1).and_then(|s| { let s = s.trim(); if s.is_empty() { None } else { Some(s.to_string()) } });
        let tags = record.get(2).and_then(|s| { let s = s.trim(); if s.is_empty() { None } else { Some(s.split(',').map(|t| t.trim().to_string()).collect()) } });

        requests.push(CreateLinkRequest {
            original_url: url, custom_alias: alias, domain_id: None,
            expires_at: None, password: None, tags,
        });
    }

    if requests.is_empty() {
        return Err(CliError::Validation("CSV file contains no valid rows".to_string()));
    }

    if !json_output {
        eprintln!("Uploading {} links...", requests.len());
    }

    let result = client.bulk_create_links(&requests).await?;

    if json_output {
        output::print_json(&serde_json::to_value(&result)?);
    } else {
        output::print_success(&format!("Bulk create: {} succeeded, {} failed", result.success_count, result.failure_count));
    }
    Ok(())
}

async fn stats(client: &ApiClient, id: &str, json_output: bool) -> Result<(), CliError> {
    let result = client.get_link_stats(id).await?;

    if json_output {
        output::print_json(&serde_json::to_value(&result)?);
        return Ok(());
    }

    output::print_kv(&[
        ("Short Code:", result.short_code.unwrap_or_else(|| "-".to_string())),
        ("URL:", result.original_url.unwrap_or_else(|| "-".to_string())),
        ("Total Clicks:", output::format_number(result.total_clicks.unwrap_or(0))),
        ("Unique Visitors:", output::format_number(result.unique_visitors.unwrap_or(0))),
        ("Bot Clicks:", output::format_number(result.bot_clicks.unwrap_or(0))),
        ("Human Clicks:", output::format_number(result.human_clicks.unwrap_or(0))),
        ("Days Active:", result.days_active.unwrap_or(0).to_string()),
        ("Avg Clicks/Day:", format!("{:.1}", result.average_clicks_per_day.unwrap_or(0.0))),
        ("Last Accessed:", result.last_accessed_at.unwrap_or_else(|| "never".to_string())),
    ]);
    Ok(())
}
