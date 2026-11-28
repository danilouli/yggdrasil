use ygg_domain::graph::{AgentId, Graph, ProjectId, Prompt, PromptId, Session, SessionId};

use super::entry::transcript;

fn session(id: u64, forked_from: Option<u64>) -> Session {
    Session {
        id: SessionId(id),
        agent: AgentId(1),
        project: ProjectId(1),
        forked_from: forked_from.map(PromptId),
    }
}

fn prompt(id: u64, session: u64) -> Prompt {
    Prompt {
        id: PromptId(id),
        session: SessionId(session),
        text: String::new(),
    }
}

fn ids(ids: &[u64]) -> Vec<PromptId> {
    ids.iter().copied().map(PromptId).collect()
}

/// Session 1 holds 1, 2, 3; session 2 forks at 2 and holds 4, 5; session 3 forks at 4 and holds 6.
fn three_generations() -> Graph {
    Graph {
        sessions: vec![session(1, None), session(2, Some(2)), session(3, Some(4))],
        prompts: [(1, 1), (2, 1), (3, 1), (4, 2), (5, 2), (6, 3)]
            .map(|(id, session)| prompt(id, session))
            .to_vec(),
        merges: Vec::new(),
    }
}

#[test]
fn a_root_session_holds_its_own_prompts() {
    let graph = three_generations();
    assert_eq!(transcript(&graph, SessionId(1), None), ids(&[1, 2, 3]));
}

#[test]
fn a_fork_holds_its_parents_prompts_up_to_each_fork_point() {
    let graph = three_generations();
    assert_eq!(transcript(&graph, SessionId(3), None), ids(&[1, 2, 4, 6]));
}

#[test]
fn stops_at_up_to() {
    let graph = three_generations();
    let up_to = Some(PromptId(4));
    assert_eq!(transcript(&graph, SessionId(2), up_to), ids(&[1, 2, 4]));
}

#[test]
fn an_unknown_session_holds_nothing() {
    let graph = three_generations();
    assert_eq!(transcript(&graph, SessionId(9), None), []);
}

#[test]
fn a_fork_from_an_unknown_prompt_holds_only_its_own() {
    let mut graph = three_generations();
    graph.sessions.push(session(4, Some(9)));
    graph.prompts.push(prompt(7, 4));
    assert_eq!(transcript(&graph, SessionId(4), None), ids(&[7]));
}

#[test]
fn a_cycle_of_forks_is_followed_once() {
    let graph = Graph {
        sessions: vec![session(1, Some(2)), session(2, Some(1))],
        prompts: vec![prompt(1, 1), prompt(2, 2)],
        merges: Vec::new(),
    };
    assert_eq!(transcript(&graph, SessionId(1), None), ids(&[2, 1]));
}
