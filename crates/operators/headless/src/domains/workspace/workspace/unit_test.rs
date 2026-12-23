use ygg_domain::graph::{
    Harness, Mount, ProjectId, Prompt, Reply, Session, SessionId, Turn, TurnId,
};

use super::entry::Workspace;

#[test]
fn records_a_session_of_two_turns() {
    let mut workspace = Workspace::default();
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
        prompt: Prompt::default(),
        reply: Reply::default(),
        commit: None,
    });
    for turn in turns.clone() {
        workspace.record_turn(SessionId(1), turn).unwrap();
    }
    assert_eq!(workspace.graph().sessions[0].turns, turns);
}
