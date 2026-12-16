use ygg_domain::graph::{
    AgentId, Graph, ProjectId, Prompt, PromptId, PromptRef, Session, SessionId,
};

use super::entry::transcript;

fn at(session: u64, prompt: u64) -> PromptRef {
    PromptRef {
        session: SessionId(session),
        prompt: PromptId(prompt),
    }
}

fn session(id: u64, forked_from: Option<(u64, u64)>, prompts: &[u64]) -> Session {
    Session {
        id: SessionId(id),
        agent: AgentId(1),
        project: ProjectId(1),
        forked_from: forked_from.map(|(session, prompt)| at(session, prompt)),
        prompts: prompts
            .iter()
            .map(|&id| Prompt {
                id: PromptId(id),
                text: String::new(),
            })
            .collect(),
    }
}

fn graph(sessions: Vec<Session>) -> Graph {
    Graph {
        sessions,
        merges: Vec::new(),
    }
}

/// Session 1 holds 1, 2, 3; session 2 forks at 2 and holds 1, 2; session 3 forks at 2's 1 and
/// holds 1. Prompt ids repeat across sessions, as harnesses number them per conversation.
fn three_generations() -> Graph {
    graph(vec![
        session(1, None, &[1, 2, 3]),
        session(2, Some((1, 2)), &[1, 2]),
        session(3, Some((2, 1)), &[1]),
    ])
}

#[test]
fn a_root_session_holds_its_own_prompts() {
    let held = transcript(&three_generations(), SessionId(1), None);
    assert_eq!(held, [at(1, 1), at(1, 2), at(1, 3)]);
}

#[test]
fn a_fork_holds_its_parents_prompts_up_to_each_fork_point() {
    let held = transcript(&three_generations(), SessionId(3), None);
    assert_eq!(held, [at(1, 1), at(1, 2), at(2, 1), at(3, 1)]);
}

#[test]
fn stops_at_up_to() {
    let held = transcript(&three_generations(), SessionId(2), Some(PromptId(1)));
    assert_eq!(held, [at(1, 1), at(1, 2), at(2, 1)]);
}

#[test]
fn an_unknown_session_holds_nothing() {
    assert_eq!(transcript(&three_generations(), SessionId(9), None), []);
}

#[test]
fn a_fork_from_an_unknown_prompt_holds_only_its_own() {
    let mut graph = three_generations();
    graph.sessions.push(session(4, Some((1, 9)), &[7]));
    graph.sessions.push(session(5, Some((9, 1)), &[8]));
    assert_eq!(transcript(&graph, SessionId(4), None), [at(4, 7)]);
    assert_eq!(transcript(&graph, SessionId(5), None), [at(5, 8)]);
}

#[test]
fn a_cycle_of_forks_is_followed_once() {
    let graph = graph(vec![
        session(1, Some((2, 2)), &[1]),
        session(2, Some((1, 1)), &[2]),
    ]);
    assert_eq!(transcript(&graph, SessionId(1), None), [at(2, 2), at(1, 1)]);
}
