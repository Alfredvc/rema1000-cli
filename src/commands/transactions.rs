use crate::cli::TransactionsCommands;
use crate::client::{ApiGroup, Client};
use crate::output::Output;
use anyhow::Result;

pub async fn run(cmd: &TransactionsCommands, client: &mut Client, output: &Output) -> Result<()> {
    match cmd {
        TransactionsCommands::List => {
            let resp = client
                .get("/v1/bella/transaction/v2/heads", ApiGroup::Bella)
                .await?;
            output.print_json(&resp)
        }
    }
}
