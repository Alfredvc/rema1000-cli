use anyhow::Result;
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize, Default)]
pub struct TokenStore {
    pub firebase: Option<FirebaseTokens>,
    pub rema: Option<RemaTokens>,
    pub user: Option<serde_json::Value>,
    pub saved_at: Option<String>,
    pub device_id: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct FirebaseTokens {
    pub id_token: String,
    pub refresh_token: String,
    pub expires_in: i64,
    pub local_id: String,
    pub phone_number: String,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct RemaTokens {
    pub access_token: String,
    pub refresh_token: String,
    pub expires_in: i64,
}

impl TokenStore {
    pub fn load() -> Result<Self> {
        todo!()
    }

    pub fn save(&self) -> Result<()> {
        todo!()
    }

    pub fn tokens_path() -> std::path::PathBuf {
        dirs::home_dir().unwrap().join(".rema1000").join("tokens.json")
    }

    pub fn delete() -> Result<()> {
        todo!()
    }
}
