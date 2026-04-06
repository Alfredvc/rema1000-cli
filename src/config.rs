use anyhow::{Context, Result};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

#[derive(Debug, Serialize, Deserialize, Default)]
pub struct TokenStore {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub firebase: Option<FirebaseTokens>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rema: Option<RemaTokens>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user: Option<serde_json::Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub saved_at: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub device_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FirebaseTokens {
    pub id_token: String,
    pub refresh_token: String,
    pub expires_in: i64,
    pub local_id: String,
    pub phone_number: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RemaTokens {
    pub access_token: String,
    pub refresh_token: String,
    pub expires_in: i64,
}

const REFRESH_MARGIN_SECS: i64 = 300; // Refresh 5 minutes before expiry

impl TokenStore {
    pub fn tokens_path() -> PathBuf {
        dirs::home_dir()
            .expect("Could not determine home directory")
            .join(".rema1000")
            .join("tokens.json")
    }

    pub fn load() -> Result<Self> {
        Self::load_from(&Self::tokens_path())
    }

    pub fn load_from(path: &Path) -> Result<Self> {
        let data = std::fs::read_to_string(path)
            .with_context(|| format!("Failed to read {}", path.display()))?;
        let store: TokenStore =
            serde_json::from_str(&data).context("Failed to parse tokens.json")?;
        Ok(store)
    }

    pub fn save(&self) -> Result<()> {
        self.save_to(&Self::tokens_path())
    }

    pub fn save_to(&self, path: &Path) -> Result<()> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)
                .with_context(|| format!("Failed to create {}", parent.display()))?;
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                std::fs::set_permissions(parent, std::fs::Permissions::from_mode(0o700))
                    .with_context(|| {
                        format!("Failed to set permissions on {}", parent.display())
                    })?;
            }
        }
        let data = serde_json::to_string_pretty(self).context("Failed to serialize tokens")?;
        std::fs::write(path, &data)
            .with_context(|| format!("Failed to write {}", path.display()))?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600))
                .with_context(|| format!("Failed to set permissions on {}", path.display()))?;
        }
        Ok(())
    }

    pub fn delete() -> Result<()> {
        let path = Self::tokens_path();
        if path.exists() {
            std::fs::remove_file(&path)
                .with_context(|| format!("Failed to delete {}", path.display()))?;
        }
        Ok(())
    }

    fn saved_at_time(&self) -> Option<DateTime<Utc>> {
        self.saved_at
            .as_ref()
            .and_then(|s| DateTime::parse_from_rfc3339(s).ok())
            .map(|dt| dt.with_timezone(&Utc))
    }

    pub fn is_firebase_expired(&self) -> bool {
        let Some(firebase) = &self.firebase else {
            return true;
        };
        let Some(saved_at) = self.saved_at_time() else {
            return true;
        };
        let expires_at =
            saved_at + chrono::Duration::seconds(firebase.expires_in - REFRESH_MARGIN_SECS);
        Utc::now() >= expires_at
    }

    pub fn is_rema_expired(&self) -> bool {
        let Some(rema) = &self.rema else {
            return true;
        };
        let Some(saved_at) = self.saved_at_time() else {
            return true;
        };
        let expires_at =
            saved_at + chrono::Duration::seconds(rema.expires_in - REFRESH_MARGIN_SECS);
        Utc::now() >= expires_at
    }

    pub fn update_saved_at(&mut self) {
        self.saved_at = Some(Utc::now().to_rfc3339());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_roundtrip_save_load() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("tokens.json");
        let store = TokenStore {
            firebase: Some(FirebaseTokens {
                id_token: "fb-token".to_string(),
                refresh_token: "fb-refresh".to_string(),
                expires_in: 3600,
                local_id: "uid123".to_string(),
                phone_number: "+4712345678".to_string(),
            }),
            rema: Some(RemaTokens {
                access_token: "rema-token".to_string(),
                refresh_token: "rema-refresh".to_string(),
                expires_in: 3600,
            }),
            user: Some(serde_json::json!({"customer_id": "123"})),
            saved_at: Some("2026-04-06T15:00:00Z".to_string()),
            device_id: Some("TEST-DEVICE-ID".to_string()),
        };
        store.save_to(&path).unwrap();
        let loaded = TokenStore::load_from(&path).unwrap();
        assert_eq!(loaded.firebase.as_ref().unwrap().id_token, "fb-token");
        assert_eq!(loaded.rema.as_ref().unwrap().access_token, "rema-token");
    }

    #[test]
    fn test_is_firebase_expired_fresh() {
        let store = TokenStore {
            firebase: Some(FirebaseTokens {
                id_token: "tok".to_string(),
                refresh_token: "ref".to_string(),
                expires_in: 3600,
                local_id: "uid".to_string(),
                phone_number: "+47".to_string(),
            }),
            rema: None,
            user: None,
            saved_at: Some(Utc::now().to_rfc3339()),
            device_id: None,
        };
        assert!(!store.is_firebase_expired());
    }

    #[test]
    fn test_is_firebase_expired_old() {
        let store = TokenStore {
            firebase: Some(FirebaseTokens {
                id_token: "tok".to_string(),
                refresh_token: "ref".to_string(),
                expires_in: 3600,
                local_id: "uid".to_string(),
                phone_number: "+47".to_string(),
            }),
            rema: None,
            user: None,
            saved_at: Some("2020-01-01T00:00:00Z".to_string()),
            device_id: None,
        };
        assert!(store.is_firebase_expired());
    }

    #[test]
    fn test_load_missing_file() {
        let result = TokenStore::load_from(Path::new("/nonexistent/tokens.json"));
        assert!(result.is_err());
    }
}
