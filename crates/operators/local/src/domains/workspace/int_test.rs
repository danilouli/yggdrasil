use ygg_domain::graph::{AgentId, ProjectId, Session, SessionId, Turn, TurnId, TurnRef};

use super::LocalWorkspace;

fn session(id: u64, agent: u64, forked_from: Option<TurnRef>) -> Session {
    Session {
        id: SessionId(id),
        agent: AgentId(agent),
        project: ProjectId(1),
        forked_from,
        turns: Vec::new(),
    }
}

fn turn(id: u64) -> Turn {
    Turn {
        id: TurnId(id),
        text: String::new(),
    }
}

#[test]
fn a_workspace_records_a_fork_by_another_agent() {
    let fork_point = TurnRef {
        session: SessionId(1),
        turn: TurnId(1),
    };
    let mut workspace = LocalWorkspace::default();
    workspace.open_session(session(1, 1, None)).unwrap();
    workspace.record_turn(SessionId(1), turn(1)).unwrap();
    workspace
        .open_session(session(2, 2, Some(fork_point)))
        .unwrap();
    workspace.record_turn(SessionId(2), turn(1)).unwrap();
    let graph = workspace.graph();
    let forks: Vec<_> = graph
        .sessions
        .iter()
        .map(|s| (s.agent, s.forked_from))
        .collect();
    assert_eq!(forks, [(AgentId(1), None), (AgentId(2), Some(fork_point))]);
}
