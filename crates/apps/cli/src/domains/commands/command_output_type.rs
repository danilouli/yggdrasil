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
