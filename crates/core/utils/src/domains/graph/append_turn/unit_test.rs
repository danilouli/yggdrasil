use ygg_domain::graph::{
    Graph, GraphError, Harness, Mount, ProjectId, Prompt, Reply, Session, SessionId, Turn, TurnId,
    TurnRef,
};

use super::entry::append_turn;

fn session(id: u64) -> Session {
    Session {
        id: SessionId(id),
        harness: Harness::ClaudeCode,
        mount: Mount::Mounted,
        project: ProjectId(1),
        forked_from: None,
        turns: Vec::new(),
    }
}

fn turn(id: u64) -> Turn {
    Turn {
        id: TurnId(id),
        prompt: Prompt {
            content: format!("turn {id}"),
        },
        reply: Reply::default(),
        commit: None,
    }
}

fn two_sessions() -> Graph {
    Graph {
        projects: Vec::new(),
        sessions: vec![session(1), session(2)],
        merges: Vec::new(),
    }
}

#[test]
fn appends_turns_in_the_order_they_were_sent() {
    let mut graph = two_sessions();
    assert_eq!(append_turn(&mut graph, SessionId(1), turn(1)), Ok(()));
    assert_eq!(append_turn(&mut graph, SessionId(1), turn(2)), Ok(()));
    assert_eq!(graph.sessions[0].turns, [turn(1), turn(2)]);
}

#[test]
fn refuses_an_unknown_session() {
    let mut graph = two_sessions();
    let result = append_turn(&mut graph, SessionId(9), turn(1));
    assert_eq!(result, Err(GraphError::UnknownSession(SessionId(9))));
    assert_eq!(graph, two_sessions());
}

#[test]
fn refuses_an_id_its_session_already_holds() {
    let mut graph = two_sessions();
    append_turn(&mut graph, SessionId(1), turn(1)).unwrap();
    let result = append_turn(&mut graph, SessionId(1), turn(1));
    let taken = TurnRef {
        session: SessionId(1),
        turn: TurnId(1),
    };
    assert_eq!(result, Err(GraphError::DuplicateTurn(taken)));
    assert_eq!(graph.sessions[0].turns, [turn(1)]);
}

#[test]
fn accepts_an_id_another_session_holds() {
    let mut graph = two_sessions();
    append_turn(&mut graph, SessionId(1), turn(1)).unwrap();
    assert_eq!(append_turn(&mut graph, SessionId(2), turn(1)), Ok(()));
    assert_eq!(graph.sessions[1].turns, [turn(1)]);
}
