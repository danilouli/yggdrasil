use ygg_domain::graph::{AgentId, ProjectId, Session, SessionId, Turn, TurnId};

use super::entry::LocalWorkspace;

#[test]
fn records_a_session_of_two_turns() {
    let mut workspace = LocalWorkspace::default();
    workspace
        .open_session(Session {
            id: SessionId(1),
            agent: AgentId(1),
            project: ProjectId(1),
            forked_from: None,
            turns: Vec::new(),
        })
        .unwrap();
    let turns = [1, 2].map(|id| Turn {
        id: TurnId(id),
        text: String::new(),
    });
    for turn in turns.clone() {
        workspace.record_turn(SessionId(1), turn).unwrap();
    }
    assert_eq!(workspace.graph().sessions[0].turns, turns);
}
