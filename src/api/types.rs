use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Standard API response wrapper
#[derive(Debug, Deserialize)]
pub struct ApiResponse<T> {
    pub success: bool,
    pub data: Option<T>,
    pub error: Option<String>,
    pub message: Option<String>,
}

/// Link
#[derive(Debug, Serialize, Deserialize)]
pub struct Link {
    pub id: Uuid,
    pub short_code: String,
    pub original_url: String,
    pub custom_alias: Option<String>,
    pub domain: Option<String>,
    pub is_active: Option<bool>,
    pub total_clicks: Option<u64>,
    pub created_at: Option<String>,
    pub updated_at: Option<String>,
    pub expires_at: Option<String>,
    pub has_password: Option<bool>,
    pub tags: Option<Vec<String>>,
}

/// Paginated links response
#[derive(Debug, Deserialize)]
pub struct PaginatedLinks {
    pub links: Vec<Link>,
    pub total: u64,
    pub page: u32,
    #[allow(dead_code)]
    pub per_page: u32,
    pub total_pages: u32,
}

/// Create link request
#[derive(Debug, Serialize)]
pub struct CreateLinkRequest {
    pub original_url: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub custom_alias: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domain_id: Option<Uuid>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expires_at: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub password: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<String>>,
}

/// Update link request
#[derive(Debug, Serialize)]
pub struct UpdateLinkRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub original_url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub custom_alias: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_active: Option<bool>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub expires_at: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub password: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tags: Option<Vec<String>>,
}

/// Link stats
#[derive(Debug, Serialize, Deserialize)]
pub struct LinkStats {
    pub short_code: Option<String>,
    pub original_url: Option<String>,
    pub total_clicks: Option<u64>,
    pub unique_visitors: Option<u64>,
    pub bot_clicks: Option<u64>,
    pub human_clicks: Option<u64>,
    pub created_at: Option<String>,
    pub last_accessed_at: Option<String>,
    pub is_active: Option<bool>,
    pub days_active: Option<i64>,
    pub average_clicks_per_day: Option<f64>,
}

/// Bulk create result
#[derive(Debug, Serialize, Deserialize)]
pub struct BulkCreateResult {
    pub success_count: u32,
    pub failure_count: u32,
    pub results: Option<Vec<serde_json::Value>>,
}

/// Domain
#[derive(Debug, Serialize, Deserialize)]
pub struct Domain {
    pub id: Uuid,
    pub domain_name: String,
    pub status: Option<String>,
    pub is_verified: Option<bool>,
    pub created_at: Option<String>,
}

/// Domains list response
#[derive(Debug, Deserialize)]
pub struct DomainsResponse {
    pub domains: Vec<Domain>,
    pub total: usize,
}

/// Webhook endpoint
#[derive(Debug, Serialize, Deserialize)]
pub struct WebhookEndpoint {
    pub id: Uuid,
    pub url: String,
    pub events: Option<Vec<String>>,
    pub is_active: Option<bool>,
    pub created_at: Option<String>,
    pub updated_at: Option<String>,
}

/// Create webhook request
#[derive(Debug, Serialize)]
pub struct CreateWebhookRequest {
    pub url: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub events: Option<Vec<String>>,
}

/// Update webhook request
#[derive(Debug, Serialize)]
pub struct UpdateWebhookRequest {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub events: Option<Vec<String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub is_active: Option<bool>,
}

/// Webhook delivery
#[derive(Debug, Serialize, Deserialize)]
pub struct WebhookDelivery {
    pub id: Uuid,
    pub event_type: Option<String>,
    pub status_code: Option<u16>,
    pub success: Option<bool>,
    pub created_at: Option<String>,
    pub response_time_ms: Option<u64>,
}
