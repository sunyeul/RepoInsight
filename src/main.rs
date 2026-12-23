use std::io::{self, ErrorKind, Write};
use std::path::PathBuf;

use anyhow::{Result, ensure};
use clap::{Parser, Subcommand};
use repoinsight::{render, scan};

#[derive(Parser)]
#[command(version, about)]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Show the functions, classes and methods in a Python codebase
    Tree {
        /// Directory or Python file to read
        #[arg(default_value = ".")]
        path: PathBuf,

        /// Skip paths that match this pattern, in .gitignore syntax (repeatable)
        #[arg(short, long, value_name = "PATTERN")]
        ignore: Vec<String>,
    },
}

fn main() -> Result<()> {
    match Cli::parse().command {
        Command::Tree { path, ignore } => {
            ensure!(path.exists(), "no such path: {}", path.display());
            let files = scan::scan(&path, &ignore)?;
            print(&render::tree(&files))
        }
    }
}

/// Writes to stdout. A closed pipe, as in `repoinsight tree | head`, is fine.
fn print(text: &str) -> Result<()> {
    match io::stdout().write_all(text.as_bytes()) {
        Err(error) if error.kind() != ErrorKind::BrokenPipe => Err(error.into()),
        _ => Ok(()),
    }
}
