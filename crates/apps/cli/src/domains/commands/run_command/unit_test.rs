use clap::Parser;
use ygg_domain::graph::Harness;
use ygg_domain::harness::{
    DiscoveredSessions, HarnessReader, HarnessReaderError, HarnessSession, SessionHandle,
};
use ygg_headless::workspace::Workspace;
use ygg_utils::harness::HarnessReaders;

use crate::domains::commands::{CliArgs, CliError, Command};

use super::entry::run_command;

/// A harness listing its sessions (or failing to), and reading any it lists, with no turn.
struct FakeReader(Harness, Result<Vec<SessionHandle>, HarnessReaderError>);

impl HarnessReader for FakeReader {
    fn harness(&self) -> Harness {
        self.0
    }
    fn list_sessions(&self) -> Result<DiscoveredSessions, HarnessReaderError> {
        let sessions = self.1.clone()?;
        let warnings = Vec::new();
        Ok(DiscoveredSessions { sessions, warnings })
    }
    fn read_session(&self, handle: &SessionHandle) -> Result<HarnessSession, HarnessReaderError> {
        let (handle, turns) = (handle.clone(), Vec::new());
        Ok(HarnessSession { handle, turns })
    }
}

fn handle(harness: Harness, native_id: &str, project: &str) -> SessionHandle {
    SessionHandle {
        harness,
        native_id: native_id.to_owned(),
        project: project.into(),
    }
}

/// Claude Code holds `c1` in `/x/a` and `a:b` in this crate's folder written with a detour,
/// unless its discovery fails with `error`; dsh holds `d1` in `/x/b`.
fn workspace(error: Option<HarnessReaderError>) -> Workspace {
    let detour = concat!(env!("CARGO_MANIFEST_DIR"), "/src/..");
    let c1 = handle(Harness::ClaudeCode, "c1", "/x/a");
    let colon = handle(Harness::ClaudeCode, "a:b", detour);
    let listed = error.map_or(Ok(vec![c1, colon]), Err);
    let claude = FakeReader(Harness::ClaudeCode, listed);
    let d1 = handle(Harness::Dsh, "d1", "/x/b");
    let dsh = FakeReader(Harness::Dsh, Ok(vec![d1]));
    let mut readers = HarnessReaders::default();
    readers.register(claude).unwrap();
    readers.register(dsh).unwrap();
    Workspace::with_readers(readers)
}

fn command(args: &[&str]) -> Command {
    CliArgs::try_parse_from(args).unwrap().command
}

fn listed(filters: &[&str]) -> Vec<String> {
    let args = [&["ygg", "sessions"][..], filters].concat();
    let output = run_command(&mut workspace(None), command(&args));
    let stdout = output.unwrap().stdout;
    let keys = stdout.lines().map(|line| line.split(' ').next());
    keys.map(|key| key.unwrap().to_owned()).collect()
}

fn shown(key: &str) -> Result<String, CliError> {
    let show = command(&["ygg", "show", key]);
    let output = run_command(&mut workspace(None), show)?;
    Ok(output.stdout.lines().next().unwrap_or_default().to_owned())
}

#[test]
#[ignore = "pending impl"]
fn sessions_filters_by_harness_and_project() {
    assert_eq!(listed(&[]), ["claude:c1", "claude:a:b", "dsh:d1"]);
    assert_eq!(listed(&["--harness", "dsh"]), ["dsh:d1"]);
    assert_eq!(listed(&["--project", "/x/a"]), ["claude:c1"]);
    let none = listed(&["--project", "/x/b", "--harness", "claude"]);
    assert!(none.is_empty());
    let here = listed(&["--project", env!("CARGO_MANIFEST_DIR")]);
    assert_eq!(here, ["claude:a:b"]);
}

#[test]
#[ignore = "pending impl"]
fn sessions_passes_on_a_discovery_error() {
    let error = HarnessReaderError::NoReader(Harness::ClaudeCode);
    let mut workspace = workspace(Some(error.clone()));
    let result = run_command(&mut workspace, command(&["ygg", "sessions", "--json"]));
    assert_eq!(result, Err(CliError::Reader(error)));
}

#[test]
#[ignore = "pending impl"]
fn show_imports_the_session_its_key_names_splitting_on_the_first_colon() {
    let colon = shown("claude:a:b").unwrap();
    assert!(colon.starts_with("session claude:a:b (Claude Code, "));
    assert_eq!(shown("dsh:d1").unwrap(), "session dsh:d1 (dsh, /x/b)");
}

#[test]
#[ignore = "pending impl"]
fn show_refuses_a_key_without_colon_or_with_an_unknown_harness() {
    let invalid = |key: &str| CliError::InvalidSessionKey(key.to_owned());
    assert_eq!(shown("c1"), Err(invalid("c1")));
    assert_eq!(shown("cursor:c1"), Err(invalid("cursor:c1")));
}

#[test]
#[ignore = "pending impl"]
fn show_refuses_a_session_no_harness_lists() {
    let missing = HarnessReaderError::NotFound {
        harness: Harness::Dsh,
        native_id: "c1".to_owned(),
    };
    assert_eq!(shown("dsh:c1"), Err(CliError::Reader(missing)));
}
