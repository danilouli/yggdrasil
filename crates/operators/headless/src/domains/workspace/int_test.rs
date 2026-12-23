use ygg_domain::graph::{
    Harness, Mount, ProjectId, Prompt, Reply, Session, SessionId, Turn, TurnId, TurnRef,
};

use super::Workspace;

fn session(id: u64, harness: Harness, forked_from: Option<TurnRef>) -> Session {
    Session {
        id: SessionId(id),
        harness,
        project: ProjectId(1),
        forked_from,
        mount: Mount::Mounted,
        turns: Vec::new(),
    }
}

fn turn(id: u64) -> Turn {
    Turn {
        id: TurnId(id),
        prompt: Prompt::default(),
        reply: Reply::default(),
        commit: None,
    }
}

#[test]
fn a_claude_code_session_is_forked_into_dsh() {
    let fork_point = TurnRef {
        session: SessionId(1),
        turn: TurnId(1),
    };
    let mut workspace = Workspace::default();
    workspace
        .open_session(session(1, Harness::ClaudeCode, None))
        .unwrap();
    workspace.record_turn(SessionId(1), turn(1)).unwrap();
    let fork = session(2, Harness::Dsh, Some(fork_point));
    workspace.open_session(fork).unwrap();
    workspace.record_turn(SessionId(2), turn(1)).unwrap();
    let graph = workspace.graph();
    let forks: Vec<_> = graph
        .sessions
        .iter()
        .map(|s| (s.harness, s.forked_from))
        .collect();
    let expected = [
        (Harness::ClaudeCode, None),
        (Harness::Dsh, Some(fork_point)),
    ];
    assert_eq!(forks, expected);
}
