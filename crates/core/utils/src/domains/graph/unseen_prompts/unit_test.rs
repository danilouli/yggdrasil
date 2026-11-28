use ygg_domain::graph::{
    AgentId, Graph, GraphError, Merge, ProjectId, Prompt, PromptId, Session, SessionId,
};

use super::entry::unseen_prompts;

fn session(id: u64, forked_from: Option<u64>) -> Session {
    Session {
        id: SessionId(id),
        agent: AgentId(1),
        project: ProjectId(1),
        forked_from: forked_from.map(PromptId),
    }
}

fn merge(from: u64, up_to: u64, into: u64) -> Merge {
    Merge {
        from: SessionId(from),
        up_to: PromptId(up_to),
        into: PromptId(into),
    }
}

fn ids(ids: &[u64]) -> Vec<PromptId> {
    ids.iter().copied().map(PromptId).collect()
}

/// Main session 1 holds 1, 2, 3; forks 2 and 3 both fork at 2, and hold 4, 5 and 6.
fn main_and_two_forks() -> Graph {
    Graph {
        sessions: vec![session(1, None), session(2, Some(2)), session(3, Some(2))],
        prompts: [(1, 1), (2, 1), (3, 1), (4, 2), (5, 2), (6, 3)]
            .map(|(id, session)| Prompt {
                id: PromptId(id),
                session: SessionId(session),
                text: String::new(),
            })
            .to_vec(),
        merges: Vec::new(),
    }
}

fn unseen(graph: &Graph, from: u64, into: u64) -> Result<Vec<PromptId>, GraphError> {
    unseen_prompts(graph, SessionId(from), SessionId(into))
}

#[test]
fn a_fork_brings_its_parent_only_its_own_prompts() {
    assert_eq!(unseen(&main_and_two_forks(), 2, 1), Ok(ids(&[4, 5])));
}

#[test]
fn a_parent_brings_a_fork_what_it_added_after_the_fork_point() {
    assert_eq!(unseen(&main_and_two_forks(), 1, 2), Ok(ids(&[3])));
}

#[test]
fn sibling_forks_leave_out_what_they_both_inherited() {
    assert_eq!(unseen(&main_and_two_forks(), 3, 2), Ok(ids(&[6])));
}

#[test]
fn what_an_earlier_merge_brought_is_left_out() {
    let mut graph = main_and_two_forks();
    graph.prompts.push(Prompt {
        id: PromptId(7),
        session: SessionId(1),
        text: String::new(),
    });
    graph.merges.push(merge(2, 4, 7));
    assert_eq!(unseen(&graph, 2, 1), Ok(ids(&[5])));
}

#[test]
fn what_the_merged_session_had_merged_is_left_out_too() {
    let mut graph = main_and_two_forks();
    graph.prompts.push(Prompt {
        id: PromptId(7),
        session: SessionId(2),
        text: String::new(),
    });
    graph.merges.extend([merge(3, 6, 7), merge(2, 7, 3)]);
    assert_eq!(unseen(&graph, 3, 1), Ok(ids(&[])));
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
