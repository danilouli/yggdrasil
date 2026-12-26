use std::path::PathBuf;

use clap::{Parser, Subcommand, ValueEnum};

/// Agent-facing CLI for Yggdrasil.
#[derive(Debug, Parser)]
#[command(name = "ygg", about = "Inspect and manage Yggdrasil agent sessions")]
pub struct CliArgs {
    #[command(subcommand)]
    pub command: Command,
}

/// CLI harness selector (`claude` or `dsh`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub enum HarnessArg {
    Claude,
    Dsh,
}

/// Top-level `ygg` subcommands.
#[derive(Debug, Subcommand)]
pub enum Command {
    /// Discover top-level sessions across registered harnesses.
    Sessions {
        /// Restrict output to sessions for this project folder.
        #[arg(long)]
        project: Option<PathBuf>,
        /// Restrict output to one harness.
        #[arg(long, value_enum)]
        harness: Option<HarnessArg>,
        /// Emit structured JSON on stdout.
        #[arg(long)]
        json: bool,
    },
    /// Show every turn (full prompt and reply) of one session (`<harness>:<native-id>`).
    Show {
        /// Session key as `claude:<native-id>` or `dsh:<native-id>`.
        session: String,
        /// Emit structured JSON on stdout.
        #[arg(long)]
        json: bool,
    },
}
