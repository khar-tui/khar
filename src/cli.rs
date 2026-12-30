use clap::{Parser, Subcommand};
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(author, version, about = "khar CLI application", long_about = None)]
pub struct Cli {
    #[arg(long)]
    pub headless: bool,

    /// Lua hook script to load for this invocation
    #[arg(long, global = true, value_name = "PATH")]
    pub hook: Option<String>,

    /// Configuration file to load for this invocation
    #[arg(long, global = true, value_name = "PATH")]
    pub config: Option<PathBuf>,

    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Subcommand, Debug)]
pub enum Commands {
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
