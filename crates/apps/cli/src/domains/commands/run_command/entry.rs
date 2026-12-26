use ygg_headless::workspace::Workspace;

use crate::domains::commands::{CliError, Command, CommandOutput};

/// Executes `command` against `workspace`, returning stdout/stderr without touching process I/O.
/// `sessions` keeps the handles of `--harness` and of `--project` (paths compared canonically
/// when they exist, lexically otherwise); `show` splits its key on the first `:`, then imports
/// the discovered session it names.
///
/// # Errors
///
/// [`CliError::InvalidSessionKey`] when a `show` key has no `:` or names an unknown harness, and
/// [`CliError::Reader`] when discovery or import fails, or no discovered session has that key.
pub fn run_command(workspace: &mut Workspace, command: Command) -> Result<CommandOutput, CliError> {
    let pending = (command, workspace.graph());
    todo!("pending impl: {pending:?}")
}
