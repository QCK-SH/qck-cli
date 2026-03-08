pub mod types;

use crate::error::CliError;
use reqwest::{Client, RequestBuilder, Response};
use serde::de::DeserializeOwned;
use types::ApiResponse;

pub struct ApiClient {
    client: Client,
    base_url: String,
    api_key: String,
}

impl ApiClient {
    pub fn new(base_url: &str, api_key: &str) -> Self {
        Self {
            client: Client::builder()
                .timeout(std::time::Duration::from_secs(30))
                .connect_timeout(std::time::Duration::from_secs(10))
                .user_agent(format!("qck-cli/{}", env!("CARGO_PKG_VERSION")))
                .build()
                .expect("Failed to build HTTP client"),
            base_url: base_url.trim_end_matches('/').to_string(),
            api_key: api_key.to_string(),
        }
    }

    fn url(&self, path: &str) -> String {
        format!("{}{}", self.base_url, path)
    }

    fn auth(&self, req: RequestBuilder) -> RequestBuilder {
        req.header("X-API-Key", &self.api_key)
    }

    async fn handle_response<T: DeserializeOwned>(
        &self,
        response: Response,
    ) -> Result<T, CliError> {
        let status = response.status();
        if status.is_success() {
            let api_resp: ApiResponse<T> = response.json().await?;
            if api_resp.success {
                api_resp.data.ok_or_else(|| CliError::Api {
                    status: status.as_u16(),
                    message: "No data in response".to_string(),
                })
            } else {
                Err(CliError::Api {
                    status: status.as_u16(),
                    message: api_resp
                        .message
                        .or(api_resp.error)
                        .unwrap_or_else(|| "Unknown error".to_string()),
                })
            }
        } else {
            let body: serde_json::Value = response.json().await.unwrap_or_default();
            let message = body
                .get("message")
                .and_then(|v| v.as_str())
                .or_else(|| body.get("error").and_then(|v| v.as_str()))
                .unwrap_or("Request failed")
                .to_string();
            Err(CliError::Api {
                status: status.as_u16(),
                message,
            })
        }
    }

    /// Handle response that returns a message instead of data (e.g., delete)
    async fn handle_message_response(&self, response: Response) -> Result<String, CliError> {
        let status = response.status();
        let body: serde_json::Value = response.json().await.unwrap_or_default();

        if status.is_success() {
            let message = body
                .get("message")
                .and_then(|v| v.as_str())
                .unwrap_or("Success")
                .to_string();
            Ok(message)
        } else {
            let message = body
                .get("message")
                .and_then(|v| v.as_str())
                .or_else(|| body.get("error").and_then(|v| v.as_str()))
                .unwrap_or("Request failed")
                .to_string();
            Err(CliError::Api {
                status: status.as_u16(),
                message,
            })
        }
    }

    /// Handle response returning raw JSON (for analytics endpoints with usage metadata)
    async fn handle_raw_response(
        &self,
        response: Response,
    ) -> Result<serde_json::Value, CliError> {
        let status = response.status();
        let body: serde_json::Value = response.json().await.unwrap_or_default();

        if status.is_success() {
            Ok(body)
        } else {
            let message = body
                .get("message")
                .and_then(|v| v.as_str())
                .or_else(|| body.get("error").and_then(|v| v.as_str()))
                .unwrap_or("Request failed")
                .to_string();
            Err(CliError::Api {
                status: status.as_u16(),
                message,
            })
        }
    }

    // ── Links ──────────────────────────────────────────────

    pub async fn list_links(
        &self,
        page: u32,
        per_page: u32,
        search: Option<&str>,
    ) -> Result<types::PaginatedLinks, CliError> {
        let mut url = format!("/links?page={}&per_page={}", page, per_page);
        if let Some(s) = search {
            url.push_str(&format!(
                "&search={}",
                urlencoding::encode(s)
            ));
        }
        let resp = self.auth(self.client.get(self.url(&url))).send().await?;
        self.handle_response(resp).await
    }

    pub async fn create_link(
        &self,
        request: &types::CreateLinkRequest,
    ) -> Result<serde_json::Value, CliError> {
        let resp = self
            .auth(self.client.post(self.url("/links")))
            .json(request)
            .send()
            .await?;
        self.handle_response(resp).await
    }

    pub async fn get_link(&self, id: &str) -> Result<serde_json::Value, CliError> {
        let resp = self
            .auth(self.client.get(self.url(&format!("/links/{}", id))))
            .send()
            .await?;
        self.handle_response(resp).await
    }

    pub async fn update_link(
        &self,
        id: &str,
        request: &types::UpdateLinkRequest,
    ) -> Result<serde_json::Value, CliError> {
        let resp = self
            .auth(self.client.patch(self.url(&format!("/links/{}", id))))
            .json(request)
            .send()
            .await?;
        self.handle_response(resp).await
    }

    pub async fn delete_link(&self, id: &str) -> Result<String, CliError> {
        let resp = self
            .auth(self.client.delete(self.url(&format!("/links/{}", id))))
            .send()
            .await?;
        self.handle_message_response(resp).await
    }

    pub async fn bulk_create_links(
        &self,
        requests: &[types::CreateLinkRequest],
    ) -> Result<types::BulkCreateResult, CliError> {
        let resp = self
            .auth(self.client.post(self.url("/links/bulk")))
            .json(requests)
            .send()
            .await?;
        self.handle_response(resp).await
    }

    pub async fn get_link_stats(&self, id: &str) -> Result<types::LinkStats, CliError> {
        let resp = self
            .auth(
                self.client
                    .get(self.url(&format!("/links/{}/stats", id))),
            )
            .send()
            .await?;
        self.handle_response(resp).await
    }

    // ── Analytics ──────────────────────────────────────────

    pub async fn analytics_summary(
        &self,
        domain: Option<&str>,
    ) -> Result<serde_json::Value, CliError> {
        let mut url = "/analytics/summary".to_string();
        if let Some(d) = domain {
            url.push_str(&format!("?domain_name={}", urlencoding::encode(d)));
        }
        let resp = self.auth(self.client.get(self.url(&url))).send().await?;
        self.handle_raw_response(resp).await
    }

    pub async fn analytics_timeseries(
        &self,
        days: u32,
        start_date: Option<&str>,
        end_date: Option<&str>,
        bot_filter: Option<&str>,
        domain: Option<&str>,
    ) -> Result<serde_json::Value, CliError> {
        let url = self.build_analytics_url("/analytics/timeseries", days, start_date, end_date, bot_filter, domain);
        let resp = self.auth(self.client.get(self.url(&url))).send().await?;
        self.handle_raw_response(resp).await
    }

    pub async fn analytics_geo(
        &self,
        days: u32,
        start_date: Option<&str>,
        end_date: Option<&str>,
        bot_filter: Option<&str>,
        domain: Option<&str>,
    ) -> Result<serde_json::Value, CliError> {
        let url = self.build_analytics_url("/analytics/geo", days, start_date, end_date, bot_filter, domain);
        let resp = self.auth(self.client.get(self.url(&url))).send().await?;
        self.handle_raw_response(resp).await
    }

    pub async fn analytics_devices(
        &self,
        days: u32,
        start_date: Option<&str>,
        end_date: Option<&str>,
        bot_filter: Option<&str>,
        domain: Option<&str>,
    ) -> Result<serde_json::Value, CliError> {
        let url = self.build_analytics_url("/analytics/devices", days, start_date, end_date, bot_filter, domain);
        let resp = self.auth(self.client.get(self.url(&url))).send().await?;
        self.handle_raw_response(resp).await
    }

    pub async fn analytics_referrers(
        &self,
        days: u32,
        start_date: Option<&str>,
        end_date: Option<&str>,
        bot_filter: Option<&str>,
        domain: Option<&str>,
    ) -> Result<serde_json::Value, CliError> {
        let url = self.build_analytics_url("/analytics/referrers", days, start_date, end_date, bot_filter, domain);
        let resp = self.auth(self.client.get(self.url(&url))).send().await?;
        self.handle_raw_response(resp).await
    }

    pub async fn analytics_hourly(
        &self,
        days: u32,
        start_date: Option<&str>,
        end_date: Option<&str>,
        bot_filter: Option<&str>,
        domain: Option<&str>,
    ) -> Result<serde_json::Value, CliError> {
        let url = self.build_analytics_url("/analytics/hourly", days, start_date, end_date, bot_filter, domain);
        let resp = self.auth(self.client.get(self.url(&url))).send().await?;
        self.handle_raw_response(resp).await
    }

    fn build_analytics_url(
        &self,
        path: &str,
        days: u32,
        start_date: Option<&str>,
        end_date: Option<&str>,
        bot_filter: Option<&str>,
        domain: Option<&str>,
    ) -> String {
        let mut params = vec![];
        if let (Some(start), Some(end)) = (start_date, end_date) {
            params.push(format!("start_date={}", urlencoding::encode(start)));
            params.push(format!("end_date={}", urlencoding::encode(end)));
        } else {
            params.push(format!("days={}", days));
        }
        if let Some(bf) = bot_filter {
            params.push(format!("bot_filter={}", urlencoding::encode(bf)));
        }
        if let Some(d) = domain {
            params.push(format!("domain_name={}", urlencoding::encode(d)));
        }
        format!("{}?{}", path, params.join("&"))
    }

    // ── Domains ────────────────────────────────────────────

    pub async fn list_domains(
        &self,
        organization_id: &str,
    ) -> Result<types::DomainsResponse, CliError> {
        let url = format!("/domains?organizationId={}", urlencoding::encode(organization_id));
        let resp = self.auth(self.client.get(self.url(&url))).send().await?;
        self.handle_response(resp).await
    }

    // ── Webhooks ───────────────────────────────────────────

    pub async fn list_webhooks(&self) -> Result<Vec<types::WebhookEndpoint>, CliError> {
        let resp = self
            .auth(self.client.get(self.url("/webhooks")))
            .send()
            .await?;
        self.handle_response(resp).await
    }

    pub async fn create_webhook(
        &self,
        request: &types::CreateWebhookRequest,
    ) -> Result<types::WebhookEndpoint, CliError> {
        let resp = self
            .auth(self.client.post(self.url("/webhooks")))
            .json(request)
            .send()
            .await?;
        self.handle_response(resp).await
    }

    pub async fn get_webhook(&self, id: &str) -> Result<types::WebhookEndpoint, CliError> {
        let resp = self
            .auth(
                self.client
                    .get(self.url(&format!("/webhooks/{}", id))),
            )
            .send()
            .await?;
        self.handle_response(resp).await
    }

    pub async fn update_webhook(
        &self,
        id: &str,
        request: &types::UpdateWebhookRequest,
    ) -> Result<types::WebhookEndpoint, CliError> {
        let resp = self
            .auth(
                self.client
                    .patch(self.url(&format!("/webhooks/{}", id))),
            )
            .json(request)
            .send()
            .await?;
        self.handle_response(resp).await
    }

    pub async fn delete_webhook(&self, id: &str) -> Result<String, CliError> {
        let resp = self
            .auth(
                self.client
                    .delete(self.url(&format!("/webhooks/{}", id))),
            )
            .send()
            .await?;
        self.handle_message_response(resp).await
    }

    pub async fn webhook_deliveries(
        &self,
        id: &str,
    ) -> Result<Vec<types::WebhookDelivery>, CliError> {
        let resp = self
            .auth(
                self.client
                    .get(self.url(&format!("/webhooks/{}/deliveries", id))),
            )
            .send()
            .await?;
        self.handle_response(resp).await
    }

    pub async fn test_webhook(&self, id: &str) -> Result<serde_json::Value, CliError> {
        let resp = self
            .auth(
                self.client
                    .post(self.url(&format!("/webhooks/{}/test", id))),
            )
            .send()
            .await?;
        self.handle_raw_response(resp).await
    }
}
