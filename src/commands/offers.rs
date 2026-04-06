use crate::cli::OffersCommands;
use crate::client::{ApiGroup, Client};
use crate::output::Output;
use anyhow::Result;

pub async fn run(cmd: &OffersCommands, client: &mut Client, output: &Output) -> Result<()> {
    match cmd {
        OffersCommands::List => {
            let resp = client
                .get("/v1/bella/offers/v2/available-offers", ApiGroup::Bella)
                .await?;
            output.print_json(&resp)
        }
    }
}
