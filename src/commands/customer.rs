use anyhow::Result;
use crate::cli::CustomerCommands;
use crate::client::{ApiGroup, Client};
use crate::output::Output;

pub async fn run(cmd: &CustomerCommands, client: &mut Client, output: &Output) -> Result<()> {
    match cmd {
        CustomerCommands::Get => {
            let resp = client.get("/bella/v2/customers", ApiGroup::Bella).await?;
            output.print_json(&resp)
        }
        CustomerCommands::Minimal => {
            let resp = client
                .get("/v1/bella/customers/v2/minimal", ApiGroup::Bella)
                .await?;
            output.print_json(&resp)
        }
        CustomerCommands::Update { home_store } => {
            let body = serde_json::json!({"homeworkplace": home_store});
            let resp = client
                .put_json("/v1/bella/customer", &body, ApiGroup::Bella)
                .await?;
            output.print_json(&resp)
        }
    }
}
