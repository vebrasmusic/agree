//! The agree command-line interface.

use std::io;
use std::process::ExitCode;

use agree::cmd;
use agree::cmd::graph::Mode;

use clap::{CommandFactory, Parser, Subcommand};

#[derive(Parser)]
#[command(
    name = "agree",
    about = "Keep the seams of an app in sync by checking for contract drift"
)]
struct Cli {
    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Subcommand)]
enum Command {
    /// Lint agree blocks and check them for contract drift
    Run {
        /// List each file with agree blocks
        #[arg(short, long)]
        verbose: bool,
    },
    /// Show how agree blocks are checked against each other
    Graph {
        /// Output format
        #[arg(long, value_enum, default_value_t)]
        mode: Mode,
        /// Also show which other models each block's fields use
        #[arg(short, long)]
        verbose: bool,
    },
    /// Create an agree.toml in the current directory
    Init,
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    let result = match cli.command {
        None => Cli::command().print_help().map_err(anyhow::Error::from),
        Some(Command::Run { verbose }) => cmd::run::run(&mut io::stdout(), verbose),
        Some(Command::Graph { mode, verbose }) => {
            cmd::graph::graph(&mut io::stdout(), mode, verbose)
        }
        Some(Command::Init) => cmd::init::init(&mut io::stdout()),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(err) => {
            eprintln!("Error: {err:#}");
            ExitCode::FAILURE
        }
    }
}
