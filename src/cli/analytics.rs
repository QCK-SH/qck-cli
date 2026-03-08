use clap::Subcommand;

use crate::api::ApiClient;
use crate::error::CliError;
use crate::interactive;
use crate::output;

#[derive(Subcommand)]
pub enum AnalyticsCommands {
    /// Account-wide analytics summary
    Summary {
        #[arg(long)]
        domain: Option<String>,
    },
    /// Click timeseries data
    Timeseries {
        #[arg(long, default_value = "30")]
        days: u32,
        #[arg(long)]
        start_date: Option<String>,
        #[arg(long)]
        end_date: Option<String>,
        #[arg(long)]
        bot_filter: Option<String>,
        #[arg(long)]
        domain: Option<String>,
    },
    /// Geographic breakdown
    Geo {
        #[arg(long, default_value = "30")]
        days: u32,
        #[arg(long)]
        start_date: Option<String>,
        #[arg(long)]
        end_date: Option<String>,
        #[arg(long)]
        bot_filter: Option<String>,
        #[arg(long)]
        domain: Option<String>,
    },
    /// Device/browser/OS breakdown
    Devices {
        #[arg(long, default_value = "30")]
        days: u32,
        #[arg(long)]
        start_date: Option<String>,
        #[arg(long)]
        end_date: Option<String>,
        #[arg(long)]
        bot_filter: Option<String>,
        #[arg(long)]
        domain: Option<String>,
    },
    /// Top referrers
    Referrers {
        #[arg(long, default_value = "30")]
        days: u32,
        #[arg(long)]
        start_date: Option<String>,
        #[arg(long)]
        end_date: Option<String>,
        #[arg(long)]
        bot_filter: Option<String>,
        #[arg(long)]
        domain: Option<String>,
    },
    /// Hourly click distribution
    Hourly {
        #[arg(long, default_value = "30")]
        days: u32,
        #[arg(long)]
        start_date: Option<String>,
        #[arg(long)]
        end_date: Option<String>,
        #[arg(long)]
        bot_filter: Option<String>,
        #[arg(long)]
        domain: Option<String>,
    },
}

const MENU: &[&str] = &["Summary", "Timeseries", "Geographic", "Devices", "Referrers", "Hourly"];

fn default_with_domain(domain: Option<String>, choice: usize) -> AnalyticsCommands {
    match choice {
        0 => AnalyticsCommands::Summary { domain },
        1 => AnalyticsCommands::Timeseries { days: 30, start_date: None, end_date: None, bot_filter: None, domain },
        2 => AnalyticsCommands::Geo { days: 30, start_date: None, end_date: None, bot_filter: None, domain },
        3 => AnalyticsCommands::Devices { days: 30, start_date: None, end_date: None, bot_filter: None, domain },
        4 => AnalyticsCommands::Referrers { days: 30, start_date: None, end_date: None, bot_filter: None, domain },
        _ => AnalyticsCommands::Hourly { days: 30, start_date: None, end_date: None, bot_filter: None, domain },
    }
}

pub async fn handle(
    command: Option<AnalyticsCommands>,
    client: &ApiClient,
    json: bool,
) -> Result<(), CliError> {
    let command = match command {
        Some(cmd) => cmd,
        None if json => {
            return Err(CliError::Validation("Subcommand required".to_string()));
        }
        None => {
            let choice = interactive::select("Analytics", MENU)?;
            let domain = interactive::input_optional("Filter by domain")?;
            default_with_domain(domain, choice)
        }
    };

    match command {
        AnalyticsCommands::Summary { domain } => summary(client, domain.as_deref(), json).await,
        AnalyticsCommands::Timeseries { days, start_date, end_date, bot_filter, domain } => {
            let result = client.analytics_timeseries(days, start_date.as_deref(), end_date.as_deref(), bot_filter.as_deref(), domain.as_deref()).await?;
            print_analytics_result(&result, "timeseries", json)
        }
        AnalyticsCommands::Geo { days, start_date, end_date, bot_filter, domain } => {
            let result = client.analytics_geo(days, start_date.as_deref(), end_date.as_deref(), bot_filter.as_deref(), domain.as_deref()).await?;
            print_analytics_result(&result, "geo", json)
        }
        AnalyticsCommands::Devices { days, start_date, end_date, bot_filter, domain } => {
            let result = client.analytics_devices(days, start_date.as_deref(), end_date.as_deref(), bot_filter.as_deref(), domain.as_deref()).await?;
            print_analytics_result(&result, "devices", json)
        }
        AnalyticsCommands::Referrers { days, start_date, end_date, bot_filter, domain } => {
            let result = client.analytics_referrers(days, start_date.as_deref(), end_date.as_deref(), bot_filter.as_deref(), domain.as_deref()).await?;
            print_analytics_result(&result, "referrers", json)
        }
        AnalyticsCommands::Hourly { days, start_date, end_date, bot_filter, domain } => {
            let result = client.analytics_hourly(days, start_date.as_deref(), end_date.as_deref(), bot_filter.as_deref(), domain.as_deref()).await?;
            print_analytics_result(&result, "hourly", json)
        }
    }
}

async fn summary(client: &ApiClient, domain: Option<&str>, json_output: bool) -> Result<(), CliError> {
    let result = client.analytics_summary(domain).await?;

    if json_output {
        output::print_json(&result);
        return Ok(());
    }

    let data = result.get("data").unwrap_or(&result);
    let get_u64 = |key: &str| -> u64 { data.get(key).and_then(|v| v.as_u64()).unwrap_or(0) };

    output::print_kv(&[
        ("Total Clicks:", output::format_number(get_u64("total_clicks"))),
        ("Unique Visitors:", output::format_number(get_u64("unique_visitors"))),
        ("Active Links:", get_u64("active_links").to_string()),
        ("Total Links:", get_u64("total_links_count").to_string()),
        ("Links This Month:", get_u64("links_this_month").to_string()),
        ("Clicks This Month:", output::format_number(get_u64("clicks_this_month"))),
    ]);
    Ok(())
}

fn print_analytics_result(result: &serde_json::Value, kind: &str, json_output: bool) -> Result<(), CliError> {
    if json_output {
        output::print_json(result);
        return Ok(());
    }

    let data = result.get("data").unwrap_or(result);

    match kind {
        "timeseries" => {
            if let Some(arr) = data.as_array() {
                let rows = arr.iter().map(|e| vec![
                    e.get("date").and_then(|v| v.as_str()).unwrap_or("-").to_string(),
                    e.get("clicks").and_then(|v| v.as_u64()).unwrap_or(0).to_string(),
                    e.get("unique_visitors").and_then(|v| v.as_u64()).unwrap_or(0).to_string(),
                ]);
                output::print_table(&["Date", "Clicks", "Unique"], rows);
            } else { output::print_json(data); }
        }
        "geo" => {
            if let Some(arr) = data.as_array() {
                let rows = arr.iter().take(20).map(|e| vec![
                    e.get("country").and_then(|v| v.as_str()).unwrap_or("-").to_string(),
                    e.get("clicks").and_then(|v| v.as_u64()).unwrap_or(0).to_string(),
                    e.get("unique_visitors").and_then(|v| v.as_u64()).unwrap_or(0).to_string(),
                ]);
                output::print_table(&["Country", "Clicks", "Unique"], rows);
            } else { output::print_json(data); }
        }
        "devices" => { output::print_json(data); }
        "referrers" => {
            if let Some(arr) = data.as_array() {
                let rows = arr.iter().take(20).map(|e| vec![
                    e.get("referrer").and_then(|v| v.as_str()).unwrap_or("(direct)").to_string(),
                    e.get("clicks").and_then(|v| v.as_u64()).unwrap_or(0).to_string(),
                ]);
                output::print_table(&["Referrer", "Clicks"], rows);
            } else { output::print_json(data); }
        }
        "hourly" => {
            if let Some(arr) = data.as_array() {
                let rows = arr.iter().map(|e| vec![
                    format!("{:02}:00", e.get("hour").and_then(|v| v.as_u64()).unwrap_or(0)),
                    e.get("clicks").and_then(|v| v.as_u64()).unwrap_or(0).to_string(),
                ]);
                output::print_table(&["Hour", "Clicks"], rows);
            } else { output::print_json(data); }
        }
        _ => { output::print_json(data); }
    }
    Ok(())
}
