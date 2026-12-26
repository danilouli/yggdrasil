use ygg_domain::graph::{
    Graph, GraphError, Harness, Mount, ProjectId, Prompt, Reply, Session, SessionId, Turn, TurnId,
    TurnRef,
};

use super::entry::add_session;

fn at(session: u64, turn: u64) -> TurnRef {
    TurnRef {
        session: SessionId(session),
        turn: TurnId(turn),
    }
}

fn session(id: u64, forked_from: Option<TurnRef>) -> Session {
    Session {
        id: SessionId(id),
        harness: Harness::ClaudeCode,
        mount: Mount::Mounted,
        project: ProjectId(1),
        forked_from,
        turns: Vec::new(),
    }
}

/// Session 1 holding turn 7.
fn one_turn() -> Graph {
    let mut main = session(1, None);
    main.turns.push(Turn {
        id: TurnId(7),
        prompt: Prompt::default(),
        reply: Reply::default(),
        commit: None,
    });
    Graph {
        projects: Vec::new(),
        sessions: vec![main],
        merges: Vec::new(),
    }
}

#[test]
fn adds_a_new_session() {
    let mut graph = Graph::default();
    assert_eq!(add_session(&mut graph, session(1, None)), Ok(()));
    assert_eq!(graph.sessions, [session(1, None)]);
}

#[test]
fn refuses_a_taken_id() {
    let mut graph = Graph::default();
    graph.sessions.push(session(1, None));
    let result = add_session(&mut graph, session(1, None));
    assert_eq!(result, Err(GraphError::DuplicateSession(SessionId(1))));
}

#[test]
fn refuses_a_session_that_already_holds_turns() {
    let mut graph = one_turn();
    let mut full = session(2, None);
    full.turns.push(Turn {
        id: TurnId(1),
        prompt: Prompt::default(),
        reply: Reply::default(),
        commit: None,
    });
    let result = add_session(&mut graph, full);
    assert_eq!(result, Err(GraphError::SessionNotEmpty(SessionId(2))));
    assert_eq!(graph, one_turn());
}

#[test]
fn forks_from_a_known_turn() {
    let mut graph = one_turn();
    assert_eq!(add_session(&mut graph, session(2, Some(at(1, 7)))), Ok(()));
}

#[test]
fn refuses_a_fork_from_a_turn_its_session_does_not_hold() {
    let mut graph = one_turn();
    let result = add_session(&mut graph, session(2, Some(at(1, 8))));
    assert_eq!(result, Err(GraphError::UnknownTurn(at(1, 8))));
    assert_eq!(graph, one_turn());
}

#[test]
fn refuses_a_fork_from_an_unknown_session() {
    let mut graph = one_turn();
    let result = add_session(&mut graph, session(2, Some(at(9, 7))));
    assert_eq!(result, Err(GraphError::UnknownTurn(at(9, 7))));
}
