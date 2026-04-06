use anyhow::Result;
use crate::cli::CustomerCommands;
use crate::client::Client;
use crate::output::Output;

pub async fn run(cmd: &CustomerCommands, _client: &mut Client, _output: &Output) -> Result<()> {
    match cmd {
        CustomerCommands::Get => todo!(),
        CustomerCommands::Minimal => todo!(),
        CustomerCommands::Update { .. } => todo!(),
    }
}
