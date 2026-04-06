use crate::cli::StoresCommands;
use crate::client::{ApiGroup, Client};
use crate::output::Output;
use anyhow::Result;

pub async fn run(cmd: &StoresCommands, client: &mut Client, output: &Output) -> Result<()> {
    match cmd {
        StoresCommands::Get { workplace_id } => {
            let path = format!("/v1/bella/workplace/{}", workplace_id);
            let resp = client.get(&path, ApiGroup::Bella).await?;
            output.print_json(&resp)
        }
        StoresCommands::Search { query } => {
            let path = format!("/v1/bella/workplace/search/{}", query);
            let resp = client.get(&path, ApiGroup::Bella).await?;
            let resp = if resp == serde_json::json!({"ok": true}) {
                serde_json::json!([])
            } else {
                resp
            };
            output.print_json(&resp)
        }
        StoresCommands::Hours { store_number } => {
            let path = format!(
                "/v1/storespublic/{}/opening_hours_daily/this_week",
                store_number
            );
            let resp = client.get(&path, ApiGroup::StoresPublic).await?;
            output.print_json(&resp)
        }
    }
}
