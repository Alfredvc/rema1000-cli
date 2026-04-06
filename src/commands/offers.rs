use anyhow::Result;
use crate::cli::OffersCommands;
use crate::client::Client;
use crate::output::Output;

pub async fn run(cmd: &OffersCommands, _client: &mut Client, _output: &Output) -> Result<()> {
    match cmd {
        OffersCommands::List => todo!(),
    }
}
