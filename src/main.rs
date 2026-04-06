mod auth;
mod cli;
mod client;
mod commands;
mod config;
mod output;

use anyhow::Result;
use clap::Parser;
use cli::{Cli, Commands};
use client::Client;
use output::Output;

#[tokio::main]
async fn main() {
    if let Err(e) = run().await {
        let error_json = serde_json::json!({"error": e.to_string()});
        eprintln!("{}", serde_json::to_string(&error_json).unwrap());
        std::process::exit(1);
    }
}

async fn run() -> Result<()> {
    let cli = Cli::parse();
    let output = Output::new(cli.json, cli.fields);

    match &cli.command {
        Commands::Auth { command } => {
            let mut client = Client::new_unauthenticated().await?;
            commands::auth::run(command, &mut client, &output).await
        }
        Commands::Version => {
            let mut client = Client::new_unauthenticated().await?;
            commands::version::run(&mut client, &output).await
        }
        Commands::Customer { command } => {
            let mut client = Client::new().await?;
            commands::customer::run(command, &mut client, &output).await
        }
        Commands::Offers { command } => {
            let mut client = Client::new().await?;
            commands::offers::run(command, &mut client, &output).await
        }
        Commands::Campaigns { command } => {
            let mut client = Client::new().await?;
            commands::campaigns::run(command, &mut client, &output).await
        }
        Commands::Articles { command } => {
            let mut client = Client::new().await?;
            commands::articles::run(command, &mut client, &output).await
        }
        Commands::Stores { command } => {
            let mut client = Client::new().await?;
            commands::stores::run(command, &mut client, &output).await
        }
        Commands::Transactions { command } => {
            let mut client = Client::new().await?;
            commands::transactions::run(command, &mut client, &output).await
        }
        Commands::Lists { command } => {
            let mut client = Client::new().await?;
            commands::lists::run(command, &mut client, &output).await
        }
        Commands::Items { command } => {
            let mut client = Client::new().await?;
            commands::items::run(command, &mut client, &output).await
        }
    }
}
