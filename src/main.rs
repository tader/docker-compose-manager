mod cli;
mod commands;
mod compose;
mod config;
mod docker;
mod project;

use anyhow::Result;
use clap::Parser;
use cli::{Cli, Commands};
use config::Config;

#[tokio::main]
async fn main() {
    if let Err(e) = run().await {
        eprintln!("❌ {}", e);
        std::process::exit(1);
    }
}

async fn run() -> Result<()> {
    let cli = Cli::parse();
    let config = Config::new(cli.base_dir);

    match cli.command {
        Commands::List => commands::list::run(&config).await,
        Commands::Start { service } => commands::start::run(&config, service.as_deref()).await,
        Commands::Stop { service } => commands::stop::run(&config, service.as_deref()).await,
        Commands::Restart { service } => commands::restart::run(&config, service.as_deref()).await,
        Commands::Update {
            service,
            concurrency,
        } => commands::update::run(&config, service.as_deref(), concurrency).await,
        Commands::Tail { service } => commands::tail::run(&config, &service).await,
        Commands::Shell { service } => commands::shell::run(&config, &service).await,
        Commands::Status => commands::status::run(&config).await,
        Commands::Clean => commands::clean::run(&config).await,
        Commands::Migrate { service } => commands::migrate::run(&config, &service).await,
        Commands::Disable { service } => commands::disable::run(&config, &service).await,
        Commands::Enable { service } => commands::enable::run(&config, &service).await,
        Commands::Remove { service } => commands::remove::run(&config, &service).await,
    }
}
