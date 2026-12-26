use serde_json::{Value, json};
use ygg_domain::graph::{
    Harness, Mount, ProjectId, Prompt, Reply, Session, SessionId, Turn, TurnId,
};
use ygg_domain::harness::SessionHandle;

use super::entry::format_show;

fn handle(harness: Harness) -> SessionHandle {
    SessionHandle {
        harness,
        native_id: "a1b2c3".to_owned(),
        project: "/Users/me/Projects/Yggdrasil".into(),
    }
}

fn turn(id: u64, prompt: &str, reply: &str) -> Turn {
    Turn {
        id: TurnId(id),
        prompt: Prompt {
            content: prompt.to_owned(),
        },
        reply: Reply {
            content: reply.to_owned(),
        },
        commit: None,
    }
}

fn session(harness: Harness, turns: Vec<Turn>) -> Session {
    Session {
        id: SessionId(3),
        harness,
        project: ProjectId(1),
        forked_from: None,
        mount: Mount::Mounted,
        turns,
    }
}

fn fixed() -> Turn {
    let reply = "I checked coverage.ts and fixed the path filter.";
    turn(1, "Fix the flaky coverage script", reply)
}

#[test]
#[ignore = "pending impl"]
fn text_names_the_session_then_prints_each_turn_in_full() {
    let session = session(Harness::ClaudeCode, vec![fixed()]);
    let output = format_show(&handle(Harness::ClaudeCode), &session, false);
    let expected = "session claude:a1b2c3 (Claude Code, /Users/me/Projects/Yggdrasil)\n  \
                    #1 prompt:\n    Fix the flaky coverage script\n  \
                    #1 reply:\n    I checked coverage.ts and fixed the path filter.\n";
    assert_eq!(output.stdout, expected);
    assert_eq!(output.stderr, "");
}

#[test]
#[ignore = "pending impl"]
fn text_indents_every_line_and_prints_no_line_for_an_empty_reply() {
    let turns = vec![turn(1, "one\ntwo", ""), turn(2, "next", "ok")];
    let session = session(Harness::Dsh, turns);
    let output = format_show(&handle(Harness::Dsh), &session, false);
    let expected = "session dsh:a1b2c3 (dsh, /Users/me/Projects/Yggdrasil)\n  \
                    #1 prompt:\n    one\n    two\n  #1 reply:\n  \
                    #2 prompt:\n    next\n  #2 reply:\n    ok\n";
    assert_eq!(output.stdout, expected);
}

#[test]
#[ignore = "pending impl"]
fn text_never_truncates_a_long_prompt() {
    let long = "x".repeat(20_000);
    let session = session(Harness::ClaudeCode, vec![turn(1, &long, "done")]);
    let output = format_show(&handle(Harness::ClaudeCode), &session, false);
    assert!(output.stdout.contains(&format!("    {long}\n")));
}

#[test]
#[ignore = "pending impl"]
fn json_holds_the_handle_session_id_and_every_turn_verbatim() {
    let turns = vec![fixed(), turn(2, "multi\nline\n", "")];
    let session = session(Harness::ClaudeCode, turns);
    let output = format_show(&handle(Harness::ClaudeCode), &session, true);
    let expected = json!({
        "handle": {
            "key": "claude:a1b2c3",
            "harness": "claude",
            "native_id": "a1b2c3",
            "project": "/Users/me/Projects/Yggdrasil",
        },
        "session_id": 3,
        "turns": [
            {
                "id": 1,
                "prompt": "Fix the flaky coverage script",
                "reply": "I checked coverage.ts and fixed the path filter.",
            },
            { "id": 2, "prompt": "multi\nline\n", "reply": "" },
        ],
    });
    let parsed: Value = serde_json::from_str(&output.stdout).unwrap();
    assert_eq!(parsed, expected);
    assert_eq!(output.stderr, "");
}
