use anyhow::{Context, Result};
use reqwest::header::{HeaderMap, HeaderValue};
use serde_json::Value;

use crate::auth;
use crate::config::TokenStore;

const API_BASE: &str = "https://api.rema.no";
const SUB_KEY_BELLA: &str = "fb5e24884b504d0bad761098f77e6605";
const SUB_KEY_PAPIRFLY_CAMPAIGN: &str = "e8494ceb23754fc4911c81b166e0a97f";
const SUB_KEY_PAPIRFLY_IMAGES: &str = "409c75b6cc0741fc98d4c1e978ed3a38";
const SUB_KEY_STORES_PUBLIC: &str = "d5badff9cde84923a49b4906bd2f1509";

#[derive(Debug, Clone, Copy)]
pub enum ApiGroup {
    Bella,
    PapirflyCampaign,
    PapirflyImages,
    StoresPublic,
}

impl ApiGroup {
    fn subscription_key(&self) -> &'static str {
        match self {
            ApiGroup::Bella => SUB_KEY_BELLA,
            ApiGroup::PapirflyCampaign => SUB_KEY_PAPIRFLY_CAMPAIGN,
            ApiGroup::PapirflyImages => SUB_KEY_PAPIRFLY_IMAGES,
            ApiGroup::StoresPublic => SUB_KEY_STORES_PUBLIC,
        }
    }
}

pub struct Client {
    pub http: reqwest::Client,
    tokens: Option<TokenStore>,
}

impl Client {
    /// Create an authenticated client. Loads tokens and refreshes if needed.
    pub async fn new() -> Result<Self> {
        let mut tokens =
            TokenStore::load().context("Not logged in. Run `rema auth login` first.")?;
        let http = reqwest::Client::new();

        // Ensure device_id exists
        if tokens.device_id.is_none() {
            tokens.device_id = Some(uuid::Uuid::new_v4().to_string().to_uppercase());
        }

        // Refresh Firebase token if expired
        if tokens.is_firebase_expired() {
            let firebase = tokens
                .firebase
                .as_ref()
                .context("No Firebase tokens. Run `rema auth login` to re-authenticate.")?;
            let new_firebase = auth::refresh_firebase_token(&http, &firebase.refresh_token)
                .await
                .context("Token refresh failed. Run `rema auth login` to re-authenticate.")?;
            // Preserve phone_number from original tokens if refresh doesn't return it
            let phone_number = firebase.phone_number.clone();
            tokens.firebase = Some(crate::config::FirebaseTokens {
                phone_number: if new_firebase.phone_number.is_empty() {
                    phone_number
                } else {
                    new_firebase.phone_number
                },
                ..new_firebase
            });
            tokens.update_saved_at();
            tokens.save()?;
        }

        // Refresh REMA token if expired
        if tokens.is_rema_expired() {
            let rema = tokens
                .rema
                .as_ref()
                .context("No REMA tokens. Run `rema auth login` to re-authenticate.")?;
            let new_rema = auth::refresh_rema_token(&http, &rema.refresh_token)
                .await
                .context("REMA token refresh failed. Run `rema auth login` to re-authenticate.")?;
            tokens.rema = Some(new_rema);
            tokens.update_saved_at();
            tokens.save()?;
        }

        Ok(Client {
            http,
            tokens: Some(tokens),
        })
    }

    /// Create a client that doesn't require authentication (for version check, auth commands).
    pub async fn new_unauthenticated() -> Result<Self> {
        Ok(Client {
            http: reqwest::Client::new(),
            tokens: None,
        })
    }

    fn common_headers(&self, api_group: ApiGroup) -> Result<HeaderMap> {
        let mut headers = HeaderMap::new();
        headers.insert(
            "Ocp-Apim-Subscription-Key",
            HeaderValue::from_static(api_group.subscription_key()),
        );
        headers.insert("X-App", HeaderValue::from_static("Bella"));
        headers.insert("X-Platform", HeaderValue::from_static("CLI"));
        headers.insert("X-App-Version", HeaderValue::from_static("3.13.0.1181"));
        headers.insert("Accept-Language", HeaderValue::from_static("no"));

        if let Some(tokens) = &self.tokens {
            if let Some(firebase) = &tokens.firebase {
                headers.insert(
                    "Authorization",
                    HeaderValue::from_str(&format!("Bearer {}", firebase.id_token))
                        .context("Invalid token")?,
                );
            }
            if let Some(device_id) = &tokens.device_id {
                headers.insert(
                    "X-Device-ID",
                    HeaderValue::from_str(device_id).context("Invalid device ID")?,
                );
            }
        }

        Ok(headers)
    }

    /// Force-refresh the Firebase token, update tokens.json, and rebuild headers.
    async fn force_refresh_firebase(&mut self) -> Result<()> {
        let tokens = self.tokens.as_mut().context("No tokens to refresh")?;
        let firebase = tokens
            .firebase
            .as_ref()
            .context("No Firebase tokens. Run `rema auth login` to re-authenticate.")?;
        let new_firebase = auth::refresh_firebase_token(&self.http, &firebase.refresh_token)
            .await
            .context("Token refresh failed. Run `rema auth login` to re-authenticate.")?;
        let phone_number = firebase.phone_number.clone();
        tokens.firebase = Some(crate::config::FirebaseTokens {
            phone_number: if new_firebase.phone_number.is_empty() {
                phone_number
            } else {
                new_firebase.phone_number
            },
            ..new_firebase
        });
        tokens.update_saved_at();
        tokens.save()?;
        Ok(())
    }

    /// GET request returning JSON. Retries once on 401 after refreshing token.
    pub async fn get(&mut self, path: &str, api_group: ApiGroup) -> Result<Value> {
        let url = format!("{}{}", API_BASE, path);
        let headers = self.common_headers(api_group)?;
        let resp = self
            .http
            .get(&url)
            .headers(headers)
            .send()
            .await
            .with_context(|| format!("Request failed: GET {}", path))?;

        if resp.status() == reqwest::StatusCode::UNAUTHORIZED {
            self.force_refresh_firebase().await?;
            let headers = self.common_headers(api_group)?;
            let resp = self
                .http
                .get(&url)
                .headers(headers)
                .send()
                .await
                .with_context(|| format!("Request failed on retry: GET {}", path))?;
            return self.handle_json_response(resp, path).await;
        }

        self.handle_json_response(resp, path).await
    }

    /// GET request returning raw bytes (for images). Retries once on 401.
    pub async fn get_bytes(&mut self, path: &str, api_group: ApiGroup) -> Result<Vec<u8>> {
        let url = format!("{}{}", API_BASE, path);
        let headers = self.common_headers(api_group)?;
        let resp = self
            .http
            .get(&url)
            .headers(headers)
            .send()
            .await
            .with_context(|| format!("Request failed: GET {}", path))?;

        if resp.status() == reqwest::StatusCode::UNAUTHORIZED {
            self.force_refresh_firebase().await?;
            let headers = self.common_headers(api_group)?;
            let resp = self
                .http
                .get(&url)
                .headers(headers)
                .send()
                .await
                .with_context(|| format!("Request failed on retry: GET {}", path))?;
            let status = resp.status();
            if !status.is_success() {
                let body = resp.text().await.unwrap_or_default();
                anyhow::bail!("GET {} failed ({}): {}", path, status, body);
            }
            return resp
                .bytes()
                .await
                .map(|b| b.to_vec())
                .with_context(|| format!("Failed to read response body: GET {}", path));
        }

        let status = resp.status();
        if !status.is_success() {
            let body = resp.text().await.unwrap_or_default();
            anyhow::bail!("GET {} failed ({}): {}", path, status, body);
        }

        resp.bytes()
            .await
            .map(|b| b.to_vec())
            .with_context(|| format!("Failed to read response body: GET {}", path))
    }

    /// PUT request with JSON body, returning JSON. Retries once on 401.
    pub async fn put_json(
        &mut self,
        path: &str,
        body: &Value,
        api_group: ApiGroup,
    ) -> Result<Value> {
        let url = format!("{}{}", API_BASE, path);
        let headers = self.common_headers(api_group)?;
        let resp = self
            .http
            .put(&url)
            .headers(headers)
            .json(body)
            .send()
            .await
            .with_context(|| format!("Request failed: PUT {}", path))?;

        if resp.status() == reqwest::StatusCode::UNAUTHORIZED {
            self.force_refresh_firebase().await?;
            let headers = self.common_headers(api_group)?;
            let resp = self
                .http
                .put(&url)
                .headers(headers)
                .json(body)
                .send()
                .await
                .with_context(|| format!("Request failed on retry: PUT {}", path))?;
            return self.handle_json_response(resp, path).await;
        }

        self.handle_json_response(resp, path).await
    }

    /// POST request with JSON body, returning JSON. Retries once on 401.
    pub async fn post_json(
        &mut self,
        path: &str,
        body: &Value,
        api_group: ApiGroup,
    ) -> Result<Value> {
        let url = format!("{}{}", API_BASE, path);
        let headers = self.common_headers(api_group)?;
        let resp = self
            .http
            .post(&url)
            .headers(headers)
            .json(body)
            .send()
            .await
            .with_context(|| format!("Request failed: POST {}", path))?;

        if resp.status() == reqwest::StatusCode::UNAUTHORIZED {
            self.force_refresh_firebase().await?;
            let headers = self.common_headers(api_group)?;
            let resp = self
                .http
                .post(&url)
                .headers(headers)
                .json(body)
                .send()
                .await
                .with_context(|| format!("Request failed on retry: POST {}", path))?;
            return self.handle_json_response(resp, path).await;
        }

        self.handle_json_response(resp, path).await
    }

    async fn handle_json_response(&self, resp: reqwest::Response, path: &str) -> Result<Value> {
        let status = resp.status();
        let body_text = resp.text().await.unwrap_or_default();

        if !status.is_success() {
            if let Ok(error_json) = serde_json::from_str::<Value>(&body_text) {
                anyhow::bail!("{} failed ({}): {}", path, status, error_json);
            }
            anyhow::bail!("{} failed ({}): {}", path, status, body_text);
        }

        // Handle empty responses (some PUT endpoints return 200 with no body)
        if body_text.is_empty() {
            return Ok(serde_json::json!({"ok": true}));
        }

        serde_json::from_str(&body_text)
            .with_context(|| format!("Failed to parse response from {}: {}", path, body_text))
    }
}
