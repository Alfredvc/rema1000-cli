use anyhow::Result;
use crate::cli::TransactionsCommands;
use crate::client::Client;
use crate::output::Output;

pub async fn run(cmd: &TransactionsCommands, _client: &mut Client, _output: &Output) -> Result<()> {
    match cmd {
        TransactionsCommands::List => todo!(),
    }
}
