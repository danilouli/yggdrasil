use ygg_domain::graph::{
    AgentId, Graph, GraphError, ProjectId, Prompt, PromptId, Session, SessionId,
};

use super::entry::append_prompt;

fn session(id: u64) -> Session {
    Session {
        id: SessionId(id),
        agent: AgentId(1),
        project: ProjectId(1),
        forked_from: None,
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
fn appends_prompts_in_the_order_they_were_sent() {
    let mut graph = Graph::default();
    graph.sessions.push(session(1));
    assert_eq!(append_prompt(&mut graph, prompt(1, 1)), Ok(()));
    assert_eq!(append_prompt(&mut graph, prompt(2, 1)), Ok(()));
    assert_eq!(graph.prompts, [prompt(1, 1), prompt(2, 1)]);
}

#[test]
fn refuses_an_unknown_session() {
    let mut graph = Graph::default();
    let result = append_prompt(&mut graph, prompt(1, 9));
    assert_eq!(result, Err(GraphError::UnknownSession(SessionId(9))));
    assert_eq!(graph.prompts, []);
}

#[test]
fn refuses_a_taken_prompt_id() {
    let mut graph = Graph::default();
    graph.sessions.push(session(1));
    append_prompt(&mut graph, prompt(1, 1)).unwrap();
    let result = append_prompt(&mut graph, prompt(1, 1));
    assert_eq!(result, Err(GraphError::DuplicatePrompt(PromptId(1))));
    assert_eq!(graph.prompts, [prompt(1, 1)]);
}
