//! `ygg`: the agent-facing CLI of Yggdrasil. Structured, progressive and lossless: `ygg sessions`
//! discovers sessions across harnesses and projects, `ygg show` prints one in full.

mod domains {
    pub mod commands;
}

use clap::Parser;
use domains::commands::{CliArgs, CliError, run_command};
use ygg_headless::workspace::Workspace;

fn main() -> Result<(), CliError> {
    let args = CliArgs::parse();
    let mut workspace = Workspace::default();
    let output = run_command(&mut workspace, args.command)?;
    print!("{}", output.stdout);
    eprint!("{}", output.stderr);
    Ok(())
}
