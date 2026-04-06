use anyhow::Result;
use crate::cli::ItemsCommands;
use crate::client::Client;
use crate::output::Output;

pub async fn run(cmd: &ItemsCommands, _client: &mut Client, _output: &Output) -> Result<()> {
    match cmd {
        ItemsCommands::Add { .. } => todo!(),
        ItemsCommands::Update { .. } => todo!(),
        ItemsCommands::Delete { .. } => todo!(),
        ItemsCommands::Clear { .. } => todo!(),
        ItemsCommands::Activate { .. } => todo!(),
    }
}
