use ygg_domain::graph::{Harness, Mount, ProjectId, Session, SessionId, Turn, TurnId};

use super::entry::LocalWorkspace;

#[test]
fn records_a_session_of_two_turns() {
    let mut workspace = LocalWorkspace::default();
    workspace
        .open_session(Session {
            id: SessionId(1),
            harness: Harness::ClaudeCode,
            mount: Mount::Mounted,
            project: ProjectId(1),
            forked_from: None,
            turns: Vec::new(),
        })
        .unwrap();
    let turns = [1, 2].map(|id| Turn {
        id: TurnId(id),
        prompt: String::new(),
        reply: String::new(),
        commit: None,
    });
    for turn in turns.clone() {
        workspace.record_turn(SessionId(1), turn).unwrap();
    }
    assert_eq!(workspace.graph().sessions[0].turns, turns);
}
