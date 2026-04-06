use anyhow::Result;
use crate::cli::AuthCommands;
use crate::client::Client;
use crate::config::TokenStore;
use crate::output::Output;

pub async fn run(cmd: &AuthCommands, _client: &mut Client, output: &Output) -> Result<()> {
    match cmd {
        AuthCommands::Login => {
            let tokens = crate::auth::login().await?;
            output.print_json(&serde_json::json!({
                "status": "logged_in",
                "customer_id": tokens.user.as_ref().and_then(|u| u["customer_id"].as_str()),
                "phone_number": tokens.firebase.as_ref().map(|f| f.phone_number.as_str()),
            }))?;
            Ok(())
        }
        AuthCommands::Status => {
            match TokenStore::load() {
                Ok(tokens) => {
                    output.print_json(&serde_json::json!({
                        "logged_in": true,
                        "customer_id": tokens.user.as_ref().and_then(|u| u["customer_id"].as_str()),
                        "phone_number": tokens.firebase.as_ref().map(|f| f.phone_number.as_str()),
                        "firebase_expired": tokens.is_firebase_expired(),
                        "rema_expired": tokens.is_rema_expired(),
                        "saved_at": tokens.saved_at,
                    }))?;
                }
                Err(_) => {
                    output.print_json(&serde_json::json!({
                        "logged_in": false,
                    }))?;
                }
            }
            Ok(())
        }
        AuthCommands::Logout => {
            TokenStore::delete()?;
            output.print_json(&serde_json::json!({"status": "logged_out"}))?;
            Ok(())
        }
    }
}
