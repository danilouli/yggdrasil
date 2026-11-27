use ygg_domain::graph::{
    AgentId, Edge, Graph, GraphError, ProjectId, Prompt, PromptId, Session, SessionId,
};

use super::entry::append_prompt;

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
        text: format!("prompt {id}"),
    }
}

#[test]
fn the_first_prompt_of_a_root_session_has_no_edge() {
    let mut graph = Graph::default();
    graph.sessions.push(session(1, None));
    assert_eq!(append_prompt(&mut graph, prompt(1, 1)), Ok(()));
    assert_eq!(graph.edges, []);
}

#[test]
fn links_a_prompt_to_the_previous_one_of_its_session() {
    let mut graph = Graph::default();
    graph.sessions.push(session(1, None));
    append_prompt(&mut graph, prompt(1, 1)).unwrap();
    append_prompt(&mut graph, prompt(2, 1)).unwrap();
    let next = Edge::Next {
        from: PromptId(1),
        to: PromptId(2),
    };
    assert_eq!(graph.edges, [next]);
}

#[test]
fn links_the_first_prompt_of_a_fork_to_its_fork_point() {
    let mut graph = Graph::default();
    graph
        .sessions
        .extend([session(1, None), session(2, Some(1))]);
    append_prompt(&mut graph, prompt(1, 1)).unwrap();
    append_prompt(&mut graph, prompt(2, 2)).unwrap();
    let fork = Edge::Fork {
        from: PromptId(1),
        to: PromptId(2),
    };
    assert_eq!(graph.edges, [fork]);
}

#[test]
fn refuses_an_unknown_session() {
    let mut graph = Graph::default();
    let result = append_prompt(&mut graph, prompt(1, 9));
    assert_eq!(result, Err(GraphError::UnknownSession(SessionId(9))));
}

#[test]
fn refuses_a_taken_prompt_id() {
    let mut graph = Graph::default();
    graph.sessions.push(session(1, None));
    append_prompt(&mut graph, prompt(1, 1)).unwrap();
    let result = append_prompt(&mut graph, prompt(1, 1));
    assert_eq!(result, Err(GraphError::DuplicatePrompt(PromptId(1))));
}
