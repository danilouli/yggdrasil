use serde_json::{Value, json};
use ygg_domain::graph::Harness;
use ygg_domain::harness::{DiscoveredSessions, HarnessReaderWarning, SessionHandle};

use crate::domains::commands::CommandOutput;

use super::entry::format_sessions;

fn handle(harness: Harness, native_id: &str) -> SessionHandle {
    SessionHandle {
        harness,
        native_id: native_id.to_owned(),
        project: "/Users/me/Projects/Yggdrasil".into(),
    }
}

fn discovered() -> DiscoveredSessions {
    let warning = HarnessReaderWarning {
        harness: Harness::Dsh,
        path: "/home/me/.dsh/sessions/old".into(),
        detail: "unsupported format v3".to_owned(),
    };
    DiscoveredSessions {
        sessions: vec![
            handle(Harness::ClaudeCode, "a1b2c3"),
            handle(Harness::Dsh, "f9e8d7"),
        ],
        warnings: vec![warning],
    }
}

fn parsed(output: &CommandOutput) -> Value {
    serde_json::from_str(&output.stdout).unwrap()
}

#[test]
#[ignore = "pending impl"]
fn text_lists_one_aligned_line_per_session() {
    let output = format_sessions(&discovered(), false);
    let expected = "claude:a1b2c3  /Users/me/Projects/Yggdrasil\n\
                    dsh:f9e8d7     /Users/me/Projects/Yggdrasil\n";
    assert_eq!(output.stdout, expected);
}

#[test]
#[ignore = "pending impl"]
fn text_prints_warnings_on_stderr() {
    let output = format_sessions(&discovered(), false);
    let expected = "warning [dsh] /home/me/.dsh/sessions/old: unsupported format v3\n";
    assert_eq!(output.stderr, expected);
}

#[test]
#[ignore = "pending impl"]
fn text_of_nothing_discovered_is_empty() {
    let output = format_sessions(&DiscoveredSessions::default(), false);
    let expected = CommandOutput {
        stdout: String::new(),
        stderr: String::new(),
    };
    assert_eq!(output, expected);
}

#[test]
#[ignore = "pending impl"]
fn json_holds_sessions_and_warnings_and_leaves_stderr_empty() {
    let output = format_sessions(&discovered(), true);
    let project = "/Users/me/Projects/Yggdrasil";
    let expected = json!({
        "sessions": [
            {
                "key": "claude:a1b2c3",
                "harness": "claude",
                "native_id": "a1b2c3",
                "project": project,
            },
            { "key": "dsh:f9e8d7", "harness": "dsh", "native_id": "f9e8d7", "project": project },
        ],
        "warnings": [{
            "harness": "dsh",
            "path": "/home/me/.dsh/sessions/old",
            "detail": "unsupported format v3",
        }],
    });
    assert_eq!(parsed(&output), expected);
    assert_eq!(output.stderr, "");
}

#[test]
#[ignore = "pending impl"]
fn json_of_nothing_discovered_holds_empty_lists() {
    let output = format_sessions(&DiscoveredSessions::default(), true);
    assert_eq!(parsed(&output), json!({ "sessions": [], "warnings": [] }));
}
