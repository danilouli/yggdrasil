use ygg_domain::graph::{
    Graph, GraphError, Harness, Merge, Mount, ProjectId, Prompt, Reply, Session, SessionId, Turn,
    TurnId, TurnRef,
};

use super::{add_session, append_turn, transcript, unseen_turns};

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

fn send(graph: &mut Graph, session: u64, turn: u64) {
    let turn = Turn {
        id: TurnId(turn),
        prompt: Prompt {
            content: format!("turn {turn}"),
        },
        reply: Reply::default(),
        commit: None,
    };
    append_turn(graph, SessionId(session), turn).unwrap();
}

/// Main session 1 sends 1 and 2, session 2 forks at 1's 1 and sends its own 1 and 2.
fn main_and_fork() -> Graph {
    let mut graph = Graph::default();
    add_session(&mut graph, session(1, None)).unwrap();
    send(&mut graph, 1, 1);
    send(&mut graph, 1, 2);
    add_session(&mut graph, session(2, Some(at(1, 1)))).unwrap();
    send(&mut graph, 2, 1);
    send(&mut graph, 2, 2);
    graph
}

#[test]
fn a_fork_continues_from_its_fork_point() {
    let graph = main_and_fork();
    let held = transcript(&graph, SessionId(2), None);
    assert_eq!(held, [at(1, 1), at(2, 1), at(2, 2)]);
}

#[test]
fn a_fork_of_an_unknown_turn_is_refused() {
    let mut graph = Graph::default();
    add_session(&mut graph, session(1, None)).unwrap();
    let before = graph.clone();
    let result = add_session(&mut graph, session(2, Some(at(1, 9))));
    assert_eq!(result, Err(GraphError::UnknownTurn(at(1, 9))));
    assert_eq!(graph, before);
}

#[test]
fn merging_a_fork_back_twice_injects_only_what_is_new() {
    let (fork, main) = (SessionId(2), SessionId(1));
    let mut graph = main_and_fork();
    assert_eq!(
        unseen_turns(&graph, fork, main),
        Ok(vec![at(2, 1), at(2, 2)])
    );
    send(&mut graph, 1, 3);
    graph.merges.push(Merge {
        from: at(2, 2),
        into: at(1, 3),
    });
    send(&mut graph, 2, 3);
    assert_eq!(unseen_turns(&graph, fork, main), Ok(vec![at(2, 3)]));
}
