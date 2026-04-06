use anyhow::Result;
use crate::cli::ListsCommands;
use crate::client::Client;
use crate::output::Output;

pub async fn run(cmd: &ListsCommands, _client: &mut Client, _output: &Output) -> Result<()> {
    match cmd {
        ListsCommands::List => todo!(),
        ListsCommands::Get { .. } => todo!(),
        ListsCommands::Create { .. } => todo!(),
        ListsCommands::Delete { .. } => todo!(),
        ListsCommands::Share { .. } => todo!(),
        ListsCommands::Image { .. } => todo!(),
    }
}
