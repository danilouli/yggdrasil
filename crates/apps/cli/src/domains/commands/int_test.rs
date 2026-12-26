use clap::Parser;
use serde_json::{Value, json};
use ygg_domain::graph::{Harness, Prompt, Reply};
use ygg_domain::harness::{
    DiscoveredSessions, HarnessReader, HarnessReaderError, HarnessReaderWarning, HarnessSession,
    HarnessTurn, SessionHandle,
};
use ygg_headless::workspace::Workspace;
use ygg_utils::harness::HarnessReaders;

use super::{CliArgs, Command, CommandOutput, HarnessArg, run_command};

/// A harness holding one session of two turns, and warning about the files in `warnings`.
struct FakeReader {
    session: HarnessSession,
    warnings: Vec<HarnessReaderWarning>,
}

impl HarnessReader for FakeReader {
    fn harness(&self) -> Harness {
        self.session.handle.harness
    }
    fn list_sessions(&self) -> Result<DiscoveredSessions, HarnessReaderError> {
        let sessions = vec![self.session.handle.clone()];
        let warnings = self.warnings.clone();
        Ok(DiscoveredSessions { sessions, warnings })
    }
    fn read_session(&self, _handle: &SessionHandle) -> Result<HarnessSession, HarnessReaderError> {
        Ok(self.session.clone())
    }
}

fn turn(prompt: String, reply: String) -> HarnessTurn {
    let prompt = Prompt { content: prompt };
    let reply = Reply { content: reply };
    HarnessTurn { prompt, reply }
}

/// The long reply of the Claude Code session's first turn: 3000 lines, none to be cut.
fn long_reply() -> String {
    let lines: Vec<String> = (1..=3000).map(|line| format!("line {line}")).collect();
    lines.join("\n")
}

fn reader(harness: Harness, native_id: &str, warnings: Vec<HarnessReaderWarning>) -> FakeReader {
    let handle = SessionHandle {
        harness,
        native_id: native_id.to_owned(),
        project: "/p/ygg".into(),
    };
    let first = turn("fix\nthe build".to_owned(), long_reply());
    let turns = vec![first, turn("thanks".to_owned(), String::new())];
    let session = HarnessSession { handle, turns };
    FakeReader { session, warnings }
}

fn workspace() -> Workspace {
    let warning = HarnessReaderWarning {
        harness: Harness::Dsh,
        path: "/dsh/old".into(),
        detail: "unsupported format v2".to_owned(),
    };
    let mut readers = HarnessReaders::default();
    let claude = reader(Harness::ClaudeCode, "c1", Vec::new());
    readers.register(claude).unwrap();
    let dsh = reader(Harness::Dsh, "d1", vec![warning]);
    readers.register(dsh).unwrap();
    Workspace::with_readers(readers)
}

fn run(args: &[&str]) -> CommandOutput {
    let command = CliArgs::try_parse_from(args).unwrap().command;
    run_command(&mut workspace(), command).unwrap()
}

#[test]
#[ignore = "pending impl"]
fn cli_lists_filtered_sessions_as_json() {
    let output = run(&["ygg", "sessions", "--harness", "dsh", "--json"]);
    let session = json!({ "key": "dsh:d1", "harness": "dsh", "native_id": "d1", "project": "/p/ygg" });
    let warning = json!({ "harness": "dsh", "path": "/dsh/old", "detail": "unsupported format v2" });
    let expected = json!({ "sessions": [session], "warnings": [warning] });
    let parsed: Value = serde_json::from_str(&output.stdout).unwrap();
    assert_eq!(parsed, expected);
    assert_eq!(output.stderr, "");
}

#[test]
#[ignore = "pending impl"]
fn cli_shows_full_session_turns() {
    let text = run(&["ygg", "show", "claude:c1"]).stdout;
    let long = long_reply();
    let lines: Vec<String> = long.lines().map(|line| format!("    {line}")).collect();
    let reply = lines.join("\n");
    let expected = format!(
        "session claude:c1 (Claude Code, /p/ygg)\n  #1 prompt:\n    fix\n    the build\n  \
         #1 reply:\n{reply}\n  #2 prompt:\n    thanks\n  #2 reply:\n"
    );
    assert_eq!(text, expected);
    let json = run(&["ygg", "show", "claude:c1", "--json"]).stdout;
    let parsed: Value = serde_json::from_str(&json).unwrap();
    let expected = json!([
        { "id": 1, "prompt": "fix\nthe build", "reply": long },
        { "id": 2, "prompt": "thanks", "reply": "" },
    ]);
    assert_eq!(parsed["turns"], expected);
}

#[test]
fn cli_reads_only_known_harness_tokens() {
    let parse = |token: &str| CliArgs::try_parse_from(["ygg", "sessions", "--harness", token]);
    let claude = parse("claude").unwrap().command;
    assert!(matches!(claude, Command::Sessions { harness: Some(HarnessArg::Claude), .. }));
    let dsh = parse("dsh").unwrap().command;
    assert!(matches!(dsh, Command::Sessions { harness: Some(HarnessArg::Dsh), .. }));
    assert!(parse("cursor").is_err());
}
