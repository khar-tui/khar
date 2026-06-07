use anyhow::Result;
use clap::{Parser, Subcommand};
use log::{debug, error, info};

mod config;
mod events;
mod hooks;
mod http;
mod state;
use crate::config::AppConfig;
use crate::events::{channel, AppEvent, AppEventSender};
use crate::hooks::Hooks;
use crate::http::execute_request;
use crate::state::RequestRecord;

#[derive(Parser, Debug)]
#[command(author, version, about = "The Courier CLI application", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand, Debug)]
enum Commands {
    /// Send an HTTP request or delivery action
    Send {
        /// Target URL for the send command
        #[arg(short, long)]
        url: String,
    },
    /// Inspect a resource or environment value
    Inspect {
        /// Name of the item to inspect
        #[arg(short, long)]
        item: String,
    },
}

#[tokio::main]
async fn main() -> Result<()> {
    env_logger::init();
    let config = AppConfig::load()?;
    let hooks = Hooks::init(&config)?;
    let cli = Cli::parse();
    debug!("Parsed CLI args: {:?}", cli);

    let (event_tx, event_rx) = channel();
    let event_loop = tokio::spawn(events::run_event_loop(event_rx));

    if let Err(err) = run(cli, &config, &hooks, event_tx.clone()).await {
        error!("Application error: {}", err);
        let _ = event_tx.send(AppEvent::Error(err.to_string())).await;
        let _ = event_tx.send(AppEvent::Quit).await;
        return Err(err);
    }

    let _ = event_tx.send(AppEvent::Quit).await;
    let _ = event_loop.await;

    Ok(())
}

async fn run(cli: Cli, config: &AppConfig, hooks: &Hooks, event_tx: AppEventSender) -> Result<()> {
    info!("Starting Courier CLI");
    debug!("CLI command: {:?}", cli.command);

    match cli.command {
        Commands::Send { url } => {
            info!("Send command selected");
            let mut request_record = execute_request(&url, config, &event_tx).await?;
            hooks.apply_to(&mut request_record, &event_tx).await?;
            display_request_record(&request_record);
        }
        Commands::Inspect { item } => {
            info!("Inspect command selected");
            println!("Inspect command selected with item={}", item);
        }
    }

    Ok(())
}

fn display_request_record(record: &RequestRecord) {
    println!("Request method: {}", record.method);
    println!("Request URL: {}", record.url);
    println!("Status code: {}", record.status_code);
    println!("Duration ms: {}", record.duration_ms);
    println!("Timestamp: {}", record.timestamp);
    println!("Hook log:");
    for entry in &record.hook_log {
        println!("  - {}", entry);
    }
    println!("\nBody:\n{}", record.body);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_send_subcommand() {
        let cli = Cli::try_parse_from(["courier", "send", "--url", "https://example.com"]).unwrap();

        match cli.command {
            Commands::Send { url } => assert_eq!(url, "https://example.com"),
            _ => panic!("Expected send command"),
        }
    }

    #[test]
    fn parse_inspect_subcommand() {
        let cli = Cli::try_parse_from(["courier", "inspect", "--item", "env"]).unwrap();

        match cli.command {
            Commands::Inspect { item } => assert_eq!(item, "env"),
            _ => panic!("Expected inspect command"),
        }
    }

    #[test]
    fn parse_missing_subcommand_errors() {
        assert!(Cli::try_parse_from(["courier"]).is_err());
    }

    #[test]
    fn parse_invalid_subcommand_errors() {
        assert!(Cli::try_parse_from(["courier", "invalid"]).is_err());
    }

    #[tokio::test]
    async fn run_send_returns_ok() {
        let cli = Cli::try_parse_from(["courier", "send", "--url", "https://example.com"]).unwrap();
        let config = AppConfig::default();
        let hooks = Hooks::init(&config).unwrap();
        let (event_tx, _event_rx) = channel();
        assert!(run(cli, &config, &hooks, event_tx).await.is_ok());
    }

    #[tokio::test]
    async fn run_inspect_returns_ok() {
        let cli = Cli::try_parse_from(["courier", "inspect", "--item", "env"]).unwrap();
        let config = AppConfig::default();
        let hooks = Hooks::init(&config).unwrap();
        let (event_tx, _event_rx) = channel();
        assert!(run(cli, &config, &hooks, event_tx).await.is_ok());
    }
}
