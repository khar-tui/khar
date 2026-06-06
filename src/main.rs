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

    #[test]
    fn run_send_returns_ok() {
        let cli = Cli::try_parse_from(["courier", "send", "--url", "https://example.com"]).unwrap();
        assert!(run(cli).is_ok());
    }

    #[test]
    fn run_inspect_returns_ok() {
        let cli = Cli::try_parse_from(["courier", "inspect", "--item", "env"]).unwrap();
        assert!(run(cli).is_ok());
    }
}
