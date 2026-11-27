use ygg_domain::graph::{
    AgentId, Edge, Graph, GraphError, ProjectId, Prompt, PromptId, Session, SessionId,
};

use super::{add_session, append_prompt};

fn session(id: u64, forked_from: Option<u64>) -> Session {
    Session {
        id: SessionId(id),
        agent: AgentId(id),
        project: ProjectId(1),
        forked_from: forked_from.map(PromptId),
    }
}

fn prompt(id: u64, session: u64) -> Prompt {
    Prompt {
        id: PromptId(id),
        session: SessionId(session),
        text: format!("prompt {id}"),
    }
}

fn next(from: u64, to: u64) -> Edge {
    Edge::Next {
        from: PromptId(from),
        to: PromptId(to),
    }
}

#[test]
fn a_session_grows_a_chain_of_prompts() {
    let mut graph = Graph::default();
    add_session(&mut graph, session(1, None)).unwrap();
    for id in 1..=3 {
        append_prompt(&mut graph, prompt(id, 1)).unwrap();
    }
    assert_eq!(graph.edges, [next(1, 2), next(2, 3)]);
}

#[test]
fn a_fork_continues_from_its_fork_point() {
    let mut graph = Graph::default();
    add_session(&mut graph, session(1, None)).unwrap();
    append_prompt(&mut graph, prompt(1, 1)).unwrap();
    add_session(&mut graph, session(2, Some(1))).unwrap();
    append_prompt(&mut graph, prompt(2, 2)).unwrap();
    append_prompt(&mut graph, prompt(3, 2)).unwrap();
    let fork = Edge::Fork {
        from: PromptId(1),
        to: PromptId(2),
    };
    assert_eq!(graph.edges, [fork, next(2, 3)]);
}

#[test]
fn a_fork_of_an_unknown_prompt_is_refused() {
    let mut graph = Graph::default();
    add_session(&mut graph, session(1, None)).unwrap();
    let before = graph.clone();
    let result = add_session(&mut graph, session(2, Some(9)));
    assert_eq!(result, Err(GraphError::UnknownPrompt(PromptId(9))));
    assert_eq!(graph, before);
}
