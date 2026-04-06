use anyhow::Result;
use crate::cli::ArticlesCommands;
use crate::client::Client;
use crate::output::Output;

pub async fn run(cmd: &ArticlesCommands, _client: &mut Client, _output: &Output) -> Result<()> {
    match cmd {
        ArticlesCommands::Search { .. } => todo!(),
        ArticlesCommands::Image { .. } => todo!(),
    }
}
