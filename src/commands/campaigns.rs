use anyhow::Result;
use crate::cli::CampaignsCommands;
use crate::client::Client;
use crate::output::Output;

pub async fn run(cmd: &CampaignsCommands, _client: &mut Client, _output: &Output) -> Result<()> {
    match cmd {
        CampaignsCommands::List { .. } => todo!(),
    }
}
