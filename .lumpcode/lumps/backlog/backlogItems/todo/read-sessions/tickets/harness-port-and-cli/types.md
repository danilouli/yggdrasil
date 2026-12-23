# Types: Harness port, registry, usages, and agent CLI

Shared core and headless types are in [../../types.md](../../types.md).
This file holds shapes private to `ygg-cli`.

## `ygg-cli`: `commands/cli_args_type.rs` (new)

```rust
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
```

## `ygg-cli`: `commands/wire_dto_type.rs` (new)

```rust
use serde::Serialize;

/// Wire JSON representation of a discovered session handle.
#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct SessionHandleDto {
    pub key: String,
    pub harness: &'static str,
    pub native_id: String,
    pub project: String,
}

/// Wire JSON representation of a non-fatal scan warning.
#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct WarningDto {
    pub harness: &'static str,
    pub path: String,
    pub detail: String,
}

/// Wire JSON output of `ygg sessions --json`.
#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct SessionsOutputDto {
    pub sessions: Vec<SessionHandleDto>,
    pub warnings: Vec<WarningDto>,
}

/// Wire JSON representation of one turn (lossless prompt and reply).
#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct TurnDto {
    pub id: u64,
    pub prompt: String,
    pub reply: String,
}

/// Wire JSON output of `ygg show <key> --json`.
#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct ShowOutputDto {
    pub handle: SessionHandleDto,
    pub session_id: u64,
    pub turns: Vec<TurnDto>,
}
```

## `ygg-cli`: `commands/command_output_type.rs` (new)

```rust
/// Rendered text/JSON output separated into stdout and stderr so commands are unit-testable.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommandOutput {
    pub stdout: String,
    pub stderr: String,
}

/// Why running a CLI command failed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CliError {
    InvalidSessionKey(String),
    Reader(ygg_domain::harness::HarnessReaderError),
}
```

## `ygg-cli`: `commands/run_command/entry.rs` (new)

```rust
use ygg_headless::workspace::Workspace;

use crate::domains::commands::{CliError, Command, CommandOutput};

/// Executes `command` against `workspace`, returning stdout/stderr without touching process I/O.
pub fn run_command(workspace: &mut Workspace, command: Command) -> Result<CommandOutput, CliError>;
```
