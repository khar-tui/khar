use anyhow::Result;
use clap::{Parser, Subcommand};

#[derive(Parser)]
#[command(author, version, about = "The Courier CLI application", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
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
    let cli = Cli::parse();

    match cli.command {
        Commands::Send { url } => {
            println!("Send command selected with url={}", url);
        }
        Commands::Inspect { item } => {
            println!("Inspect command selected with item={}", item);
        }
    }

    Ok(())
}
