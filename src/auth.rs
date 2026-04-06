use anyhow::{Context, Result};
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use chromiumoxide::browser::{Browser, BrowserConfig};
use chromiumoxide::cdp::browser_protocol::network::{
    EnableParams, EventLoadingFinished, EventRequestWillBeSent, EventResponseReceived,
    GetResponseBodyParams,
};
use futures::StreamExt;
use rand::RngCore;
use sha2::{Digest, Sha256};
use std::sync::Arc;
use tokio::sync::Mutex;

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

fn generate_pkce() -> (String, String) {
    let mut bytes = [0u8; 64];
    rand::rng().fill_bytes(&mut bytes);
    let verifier = URL_SAFE_NO_PAD.encode(bytes);

    let digest = Sha256::digest(verifier.as_bytes());
    let challenge = URL_SAFE_NO_PAD.encode(digest);

    (verifier, challenge)
}

fn generate_state() -> String {
    let mut bytes = [0u8; 16];
    rand::rng().fill_bytes(&mut bytes);
    let encoded = URL_SAFE_NO_PAD.encode(bytes);
    encoded[..22].to_string()
}

pub async fn login() -> Result<TokenStore> {
    let (verifier, challenge) = generate_pkce();
    let state = generate_state();

    let auth_url = format!(
        "{}?response_type=code&client_id={}&code_challenge_method=S256&code_challenge={}&state={}&scope=all&redirect_uri={}",
        AUTH_URL, CLIENT_ID, challenge, state, REDIRECT_URI
    );

    // Launch browser
    let (mut browser, mut handler) = Browser::launch(
        BrowserConfig::builder()
            .with_head()
            .build()
            .map_err(|e| anyhow::anyhow!("Failed to configure browser: {}", e))?,
    )
    .await
    .context("Failed to launch browser. Is Chrome/Chromium installed?")?;

    let handler_handle = tokio::spawn(async move {
        while let Some(h) = handler.next().await {
            if h.is_err() {
                break;
            }
        }
    });

    let page = Arc::new(browser.new_page("about:blank").await?);
    page.execute(EnableParams::default()).await?;

    // Shared state for captured data
    let firebase_data: Arc<Mutex<Option<FirebaseTokens>>> = Arc::new(Mutex::new(None));
    let auth_code: Arc<Mutex<Option<String>>> = Arc::new(Mutex::new(None));

    // Listen for responses — capture Firebase signInWithPhoneNumber
    let mut responses = page.event_listener::<EventResponseReceived>().await?;

    // We need to track request IDs for signInWithPhoneNumber to read body on loading finished
    let phone_sign_in_request_ids: Arc<
        Mutex<Vec<chromiumoxide::cdp::browser_protocol::network::RequestId>>,
    > = Arc::new(Mutex::new(Vec::new()));
    let ids_for_response = phone_sign_in_request_ids.clone();

    tokio::spawn(async move {
        while let Some(event) = responses.next().await {
            if event.response.url.contains("accounts:signInWithPhoneNumber")
                && event.response.status == 200
            {
                ids_for_response.lock().await.push(event.request_id.clone());
            }
        }
    });

    // Listen for loading finished — read body of signInWithPhoneNumber
    let mut loading_finished = page.event_listener::<EventLoadingFinished>().await?;
    let ids_for_loading = phone_sign_in_request_ids.clone();
    let page_for_loading = page.clone();
    let firebase_for_loading = firebase_data.clone();

    tokio::spawn(async move {
        while let Some(event) = loading_finished.next().await {
            let ids = ids_for_loading.lock().await;
            if ids.iter().any(|id| *id == event.request_id) {
                if let Ok(resp) = page_for_loading
                    .execute(GetResponseBodyParams::new(event.request_id.clone()))
                    .await
                {
                    if let Ok(body) =
                        serde_json::from_str::<serde_json::Value>(&resp.result.body)
                    {
                        let tokens = FirebaseTokens {
                            id_token: body["idToken"]
                                .as_str()
                                .unwrap_or("")
                                .to_string(),
                            refresh_token: body["refreshToken"]
                                .as_str()
                                .unwrap_or("")
                                .to_string(),
                            expires_in: body["expiresIn"]
                                .as_str()
                                .and_then(|s| s.parse().ok())
                                .unwrap_or(3600),
                            local_id: body["localId"]
                                .as_str()
                                .unwrap_or("")
                                .to_string(),
                            phone_number: body["phoneNumber"]
                                .as_str()
                                .unwrap_or("")
                                .to_string(),
                        };
                        *firebase_for_loading.lock().await = Some(tokens);
                    }
                }
            }
        }
    });

    // Listen for requests — capture OAuth redirect with auth code
    let mut requests = page.event_listener::<EventRequestWillBeSent>().await?;
    let code_capture = auth_code.clone();
    let expected_state = state.clone();

    tokio::spawn(async move {
        while let Some(event) = requests.next().await {
            if event.request.url.contains("ae-appen.appspot.com/redirect")
                && event.request.url.contains("code=")
            {
                if let Ok(url) = url::Url::parse(&event.request.url) {
                    let params: std::collections::HashMap<_, _> =
                        url.query_pairs().collect();
                    if let Some(code) = params.get("code") {
                        if let Some(returned_state) = params.get("state") {
                            if *returned_state == expected_state {
                                *code_capture.lock().await = Some(code.to_string());
                            }
                        }
                    }
                }
            }
        }
    });

    // Navigate to auth URL
    eprintln!("Opening browser — complete phone authentication to continue.");
    page.goto(&auth_url).await?;

    // Wait for auth code (poll every 500ms, timeout after 5 minutes)
    let timeout = std::time::Duration::from_secs(300);
    let start = std::time::Instant::now();
    loop {
        if start.elapsed() > timeout {
            browser.close().await?;
            handler_handle.abort();
            anyhow::bail!("Login timed out after 5 minutes");
        }
        if auth_code.lock().await.is_some() {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(500)).await;
    }

    browser.close().await?;
    handler_handle.abort();

    // Extract captured data
    let firebase = firebase_data
        .lock()
        .await
        .take()
        .context("Firebase idToken not captured — signInWithPhoneNumber may not have completed")?;

    let code = auth_code
        .lock()
        .await
        .take()
        .context("Auth code not captured")?;

    // Exchange auth code for REMA tokens
    let http = reqwest::Client::new();
    let resp = http
        .post(TOKEN_URL)
        .header("Content-Type", "application/x-www-form-urlencoded")
        .body(format!(
            "client_id={}&code={}&code_verifier={}&grant_type=authorization_code&redirect_uri={}",
            CLIENT_ID, code, verifier, REDIRECT_URI
        ))
        .send()
        .await
        .context("Failed to exchange auth code")?;

    let rema_body: serde_json::Value =
        resp.json().await.context("Failed to parse token response")?;
    let rema = RemaTokens {
        access_token: rema_body["access_token"]
            .as_str()
            .context("Missing access_token")?
            .to_string(),
        refresh_token: rema_body["refresh_token"]
            .as_str()
            .context("Missing refresh_token")?
            .to_string(),
        expires_in: rema_body["expires_in"].as_i64().unwrap_or(3600),
    };

    // Fetch user profile
    let user_resp = http
        .get(USER_URL)
        .header("Authorization", format!("Bearer {}", rema.access_token))
        .send()
        .await
        .context("Failed to fetch user profile")?;

    let user: serde_json::Value = user_resp
        .json()
        .await
        .context("Failed to parse user profile")?;

    let mut store = TokenStore {
        firebase: Some(firebase),
        rema: Some(rema),
        user: Some(user.clone()),
        saved_at: None,
        device_id: Some(uuid::Uuid::new_v4().to_string().to_uppercase()),
    };
    store.update_saved_at();
    store.save()?;

    eprintln!(
        "Logged in as customer {} ({})",
        user["customer_id"].as_str().unwrap_or("unknown"),
        user["profile"]["mobile_number"]
            .as_str()
            .unwrap_or("unknown")
    );

    Ok(store)
}
