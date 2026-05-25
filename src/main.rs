use std::io::{self, Read};
use std::path::PathBuf;
use std::process::ExitCode;

use anyhow::{Context, Result};
use clap::Parser;
use texttools_trim::trim_lines;

#[derive(Parser, Debug)]
#[command(name = "texttools-trim", version, about = "Strip leading/trailing whitespace per line")]
struct Cli {
    /// Path to a text file to trim
    #[arg(value_name = "PATH")]
    path: Option<PathBuf>,

    /// Read text from stdin
    #[arg(long)]
    stdin: bool,
}

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("{e:#}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<()> {
    let cli = Cli::parse();
    if cli.stdin && cli.path.is_some() {
        anyhow::bail!("use either PATH or --stdin, not both");
    }
    if !cli.stdin && cli.path.is_none() {
        anyhow::bail!("PATH is required unless --stdin is set");
    }

    let input = read_input(cli.path.as_deref(), cli.stdin)?;
    print!("{}", trim_lines(&input));
    Ok(())
}

fn read_input(path: Option<&std::path::Path>, stdin: bool) -> Result<String> {
    if stdin {
        let mut buf = String::new();
        io::stdin()
            .read_to_string(&mut buf)
            .context("failed to read stdin")?;
        return Ok(buf);
    }

    let path = path.expect("PATH validated above");
    std::fs::read_to_string(path)
        .with_context(|| format!("failed to read {}", path.display()))
}
