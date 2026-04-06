use anyhow::Result;
use crate::cli::StoresCommands;
use crate::client::Client;
use crate::output::Output;

pub async fn run(cmd: &StoresCommands, _client: &mut Client, _output: &Output) -> Result<()> {
    match cmd {
        StoresCommands::Get { .. } => todo!(),
        StoresCommands::Search { .. } => todo!(),
        StoresCommands::Hours { .. } => todo!(),
    }
}
