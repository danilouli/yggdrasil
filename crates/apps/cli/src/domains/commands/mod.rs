//! The `ygg` subcommands: arguments, wire JSON, and running them against a workspace.
#![expect(
    dead_code,
    reason = "pending impl: run_command does not reach the formatters and DTOs yet"
)]

mod cli_args_type;
mod command_output_type;
mod format_sessions;
mod format_show;
#[cfg(test)]
mod int_test;
mod run_command;
mod wire_dto_type;

pub use cli_args_type::{CliArgs, Command, HarnessArg};
pub use command_output_type::{CliError, CommandOutput};
pub use format_sessions::format_sessions;
pub use format_show::format_show;
pub use run_command::run_command;
pub use wire_dto_type::{SessionHandleDto, SessionsOutputDto, ShowOutputDto, TurnDto, WarningDto};
