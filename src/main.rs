mod api;
mod cli;
mod commands;
mod config;
mod display;
mod drafts;
mod error;
mod tui;

use clap::Parser;
use cli::{AuthAction, Commands, DraftAction, PostsAction};
use config::Config;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let cli = cli::Cli::parse();

    // Setup logging
    if cli.verbose {
        tracing_subscriber::fmt()
            .with_env_filter(concat!(env!("CARGO_CRATE_NAME"), "=debug"))
            .init();
    }

    if let Some(dir) = cli.config_dir {
        config::set_config_dir(dir.into())?;
    }

    let mut config = Config::load()?;

    let Some(command) = cli.command else {
        return tui::run(config).await;
    };

    match command {
        Commands::Auth { action } => match action {
            AuthAction::Login => commands::auth::login(&mut config).await?,
            AuthAction::Logout => commands::auth::logout(&mut config).await?,
            AuthAction::Status => commands::auth::status(&config).await?,
        },
        Commands::Publish { file, yes, dry_run } => {
            commands::publish::publish(&config, &file, yes, dry_run).await?
        }
        Commands::Thread { file, yes, dry_run } => {
            commands::thread::thread(&config, &file, yes, dry_run).await?
        }
        Commands::Draft { action } => match action {
            DraftAction::New { title } => commands::draft::new(&config, title.as_deref())?,
            DraftAction::List => commands::draft::list(&config)?,
            DraftAction::Delete { file } => commands::draft::delete(&config, &file)?,
        },
        Commands::Posts { action } => match action {
            PostsAction::List { limit, since } => {
                commands::posts::list(&config, limit, since.as_deref()).await?
            }
            PostsAction::Get { id } => commands::posts::get(&config, &id).await?,
            PostsAction::Replies { id, limit } => {
                commands::posts::replies(&config, &id, limit).await?
            }
        },
        Commands::Profile => commands::profile::profile(&config).await?,
        Commands::Insights { id } => commands::insights::insights(&config, &id).await?,
        Commands::Schedule { file, datetime } => {
            commands::schedule::schedule(&config, &file, &datetime).await?
        }
        Commands::Setup => commands::setup::run_setup()?,
        Commands::Update => commands::update::run().await?,
    }

    Ok(())
}
