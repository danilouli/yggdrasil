use ygg_domain::graph::{
    Graph, GraphError, Harness, Merge, Mount, ProjectId, Prompt, Reply, Session, SessionId, Turn,
    TurnId, TurnRef,
};

use super::entry::unseen_turns;

fn at(session: u64, turn: u64) -> TurnRef {
    TurnRef {
        session: SessionId(session),
        turn: TurnId(turn),
    }
}

fn session(id: u64, forked_from: Option<TurnRef>, turns: &[u64]) -> Session {
    Session {
        id: SessionId(id),
        harness: Harness::ClaudeCode,
        mount: Mount::Mounted,
        project: ProjectId(1),
        forked_from,
        turns: turns
            .iter()
            .map(|&id| Turn {
                id: TurnId(id),
                prompt: Prompt::default(),
                reply: Reply::default(),
                commit: None,
            })
            .collect(),
    }
}

fn merge(from: TurnRef, into: TurnRef) -> Merge {
    Merge { from, into }
}

/// Main session 1 holds 1, 2, 3; forks 2 and 3 both fork at 1's 2; 2 holds 1, 2 and 3 holds 1.
fn main_and_two_forks() -> Graph {
    let fork_point = Some(at(1, 2));
    Graph {
        projects: Vec::new(),
        sessions: vec![
            session(1, None, &[1, 2, 3]),
            session(2, fork_point, &[1, 2]),
            session(3, fork_point, &[1]),
        ],
        merges: Vec::new(),
    }
}

/// Appends turn `turn` to session `session` of `graph`.
fn push(graph: &mut Graph, session: usize, turn: u64) {
    let turn = Turn {
        id: TurnId(turn),
        prompt: Prompt::default(),
        reply: Reply::default(),
        commit: None,
    };
    graph.sessions[session].turns.push(turn);
}

fn unseen(graph: &Graph, from: u64, into: u64) -> Result<Vec<TurnRef>, GraphError> {
    unseen_turns(graph, SessionId(from), SessionId(into))
}

#[test]
fn a_fork_brings_its_parent_only_its_own_turns() {
    let unseen = unseen(&main_and_two_forks(), 2, 1);
    assert_eq!(unseen, Ok(vec![at(2, 1), at(2, 2)]));
}

#[test]
fn a_parent_brings_a_fork_what_it_added_after_the_fork_point() {
    assert_eq!(unseen(&main_and_two_forks(), 1, 2), Ok(vec![at(1, 3)]));
}

#[test]
fn sibling_forks_leave_out_what_they_both_inherited() {
    assert_eq!(unseen(&main_and_two_forks(), 3, 2), Ok(vec![at(3, 1)]));
}

#[test]
fn what_an_earlier_merge_brought_is_left_out() {
    let mut graph = main_and_two_forks();
    push(&mut graph, 0, 4);
    graph.merges.push(merge(at(2, 1), at(1, 4)));
    assert_eq!(unseen(&graph, 2, 1), Ok(vec![at(2, 2)]));
}

#[test]
fn what_the_merged_session_had_merged_is_left_out_too() {
    let mut graph = main_and_two_forks();
    push(&mut graph, 1, 3);
    let merges = [merge(at(3, 1), at(2, 3)), merge(at(2, 3), at(1, 3))];
    graph.merges.extend(merges);
    assert_eq!(unseen(&graph, 3, 1), Ok(Vec::new()));
}

#[test]
fn refuses_an_unknown_source() {
    let result = unseen(&main_and_two_forks(), 9, 1);
    assert_eq!(result, Err(GraphError::UnknownSession(SessionId(9))));
}

#[test]
fn refuses_an_unknown_target() {
    let result = unseen(&main_and_two_forks(), 1, 9);
    assert_eq!(result, Err(GraphError::UnknownSession(SessionId(9))));
}
