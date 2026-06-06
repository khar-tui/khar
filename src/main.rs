use anyhow::Result;
use clap::{Parser, Subcommand};
use log::{debug, error, info};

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

fn main() -> Result<()> {
    env_logger::init();
    let cli = Cli::parse();
    debug!("Parsed CLI args: {:?}", cli);

    if let Err(err) = run(cli) {
        error!("Application error: {}", err);
        return Err(err);
    }

    Ok(())
}

fn run(cli: Cli) -> Result<()> {
    info!("Starting Courier CLI");
    debug!("CLI command: {:?}", cli.command);

    match cli.command {
        Commands::Send { url } => {
            info!("Send command selected");
            println!("Send command selected with url={}", url);
        }
        Commands::Inspect { item } => {
            info!("Inspect command selected");
            println!("Inspect command selected with item={}", item);
        }
    }

    Ok(())
}
