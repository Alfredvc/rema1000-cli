use anyhow::{Context, Result};
use crate::config::{FirebaseTokens, RemaTokens, TokenStore};

const CLIENT_ID: &str = "c886192e-2ac2-11e9-b210-d663bd873d93";
const REDIRECT_URI: &str = "https://ae-appen.appspot.com/redirect/redirect.html";
const TOKEN_URL: &str = "https://id.rema.no/token";
const USER_URL: &str = "https://id.rema.no/user";
const AUTH_URL: &str = "https://id.rema.no/authorization";
const FIREBASE_API_KEY: &str = "AIzaSyBi9PlJsUo5FAqljPHuh0WQCsaOSW4rFQs";
const FIREBASE_TOKEN_URL: &str = "https://securetoken.googleapis.com/v1/token";

pub async fn refresh_firebase_token(
    http: &reqwest::Client,
    refresh_token: &str,
) -> Result<FirebaseTokens> {
    let resp = http
        .post(format!("{}?key={}", FIREBASE_TOKEN_URL, FIREBASE_API_KEY))
        .header("Content-Type", "application/x-www-form-urlencoded")
        .body(format!(
            "grant_type=refresh_token&refresh_token={}",
            refresh_token
        ))
        .send()
        .await
        .context("Failed to refresh Firebase token")?;

    let status = resp.status();
    let body: serde_json::Value = resp.json().await.context("Failed to parse refresh response")?;

    if !status.is_success() {
        anyhow::bail!(
            "Firebase token refresh failed ({}): {}",
            status,
            body
        );
    }

    Ok(FirebaseTokens {
        id_token: body["id_token"]
            .as_str()
            .context("Missing id_token in refresh response")?
            .to_string(),
        refresh_token: body["refresh_token"]
            .as_str()
            .context("Missing refresh_token in refresh response")?
            .to_string(),
        expires_in: body["expires_in"]
            .as_str()
            .and_then(|s| s.parse().ok())
            .unwrap_or(3600),
        local_id: body["user_id"]
            .as_str()
            .unwrap_or("")
            .to_string(),
        phone_number: String::new(), // Not returned by refresh endpoint
    })
}

pub async fn refresh_rema_token(
    http: &reqwest::Client,
    refresh_token: &str,
) -> Result<RemaTokens> {
    let resp = http
        .post(TOKEN_URL)
        .header("Content-Type", "application/x-www-form-urlencoded")
        .body(format!(
            "client_id={}&grant_type=refresh_token&refresh_token={}",
            CLIENT_ID, refresh_token
        ))
        .send()
        .await
        .context("Failed to refresh REMA token")?;

    let status = resp.status();
    let body: serde_json::Value = resp.json().await.context("Failed to parse refresh response")?;

    if !status.is_success() {
        anyhow::bail!(
            "REMA token refresh failed ({}): {}",
            status,
            body
        );
    }

    Ok(RemaTokens {
        access_token: body["access_token"]
            .as_str()
            .context("Missing access_token in refresh response")?
            .to_string(),
        refresh_token: body["refresh_token"]
            .as_str()
            .context("Missing refresh_token in refresh response")?
            .to_string(),
        expires_in: body["expires_in"]
            .as_i64()
            .unwrap_or(3600),
    })
}

pub async fn login() -> Result<TokenStore> {
    todo!("Implemented in Task 5")
}
