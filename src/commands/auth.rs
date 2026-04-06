use anyhow::Result;
use crate::cli::AuthCommands;
use crate::client::Client;
use crate::output::Output;

pub async fn run(cmd: &AuthCommands, _client: &mut Client, _output: &Output) -> Result<()> {
    match cmd {
        AuthCommands::Login => todo!(),
        AuthCommands::Status => todo!(),
        AuthCommands::Logout => todo!(),
    }
}
