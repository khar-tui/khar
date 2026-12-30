use anyhow::Result;
use clap::{Parser, Subcommand};
use log::{debug, error, info};
use serde_json::to_string_pretty;
use std::sync::{Arc, Mutex};

mod config;
mod events;
mod hooks;
mod http;
mod state;
mod tui;
use crate::config::AppConfig;
use crate::events::{AppEvent, AppEventSender, channel};
use crate::hooks::Hooks;
use crate::http::execute_request;
use crate::state::RequestRecord;

#[derive(Parser, Debug)]
#[command(author, version, about = "The Courier CLI application", long_about = None)]
struct Cli {
    #[arg(long)]
    headless: bool,

    /// Lua hook script to load for this invocation
    #[arg(long, global = true, value_name = "SCRIPT")]
    hook: Option<String>,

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
    if std::env::args_os().nth(1).is_none() {
        return tui::run();
    }
    let cli = Cli::parse();
    let mut config = AppConfig::load()?;
    if let Some(hook_script) = &cli.hook {
        config.hook_script = Some(hook_script.clone());
    }
    let hooks = Hooks::init(&config)?;
    debug!("Parsed CLI args: {:?}", cli);

    let (event_tx, event_rx) = channel();
    let state = Arc::new(Mutex::new(events::AppState::default()));
    let event_loop = tokio::spawn(events::run_event_loop(event_rx, state));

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
            let mut request_record = execute_request(&url, config, &hooks, &event_tx).await?;
            hooks.apply_to(&mut request_record, &event_tx).await?;
            if cli.headless {
                println!("{}", to_string_pretty(&request_record)?);
            } else {
                display_request_record(&request_record);
            }
        }
        Commands::Inspect { item } => {
            info!("Inspect command selected");
            if cli.headless {
                println!("{{\"inspect\":\"{}\"}}", item);
            } else {
                println!("Inspect command selected with item={}", item);
            }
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
