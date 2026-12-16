use ygg_domain::graph::{
    AgentId, Graph, GraphError, ProjectId, Prompt, PromptId, PromptRef, Session, SessionId,
};

use super::entry::append_prompt;

fn session(id: u64) -> Session {
    Session {
        id: SessionId(id),
        agent: AgentId(1),
        project: ProjectId(1),
        forked_from: None,
        prompts: Vec::new(),
    }
}

fn prompt(id: u64) -> Prompt {
    Prompt {
        id: PromptId(id),
        text: format!("prompt {id}"),
    }
}

fn two_sessions() -> Graph {
    Graph {
        sessions: vec![session(1), session(2)],
        merges: Vec::new(),
    }
}

#[test]
fn appends_prompts_in_the_order_they_were_sent() {
    let mut graph = two_sessions();
    assert_eq!(append_prompt(&mut graph, SessionId(1), prompt(1)), Ok(()));
    assert_eq!(append_prompt(&mut graph, SessionId(1), prompt(2)), Ok(()));
    assert_eq!(graph.sessions[0].prompts, [prompt(1), prompt(2)]);
}

#[test]
fn refuses_an_unknown_session() {
    let mut graph = two_sessions();
    let result = append_prompt(&mut graph, SessionId(9), prompt(1));
    assert_eq!(result, Err(GraphError::UnknownSession(SessionId(9))));
    assert_eq!(graph, two_sessions());
}

#[test]
fn refuses_an_id_its_session_already_holds() {
    let mut graph = two_sessions();
    append_prompt(&mut graph, SessionId(1), prompt(1)).unwrap();
    let result = append_prompt(&mut graph, SessionId(1), prompt(1));
    let taken = PromptRef {
        session: SessionId(1),
        prompt: PromptId(1),
    };
    assert_eq!(result, Err(GraphError::DuplicatePrompt(taken)));
    assert_eq!(graph.sessions[0].prompts, [prompt(1)]);
}

#[test]
fn accepts_an_id_another_session_holds() {
    let mut graph = two_sessions();
    append_prompt(&mut graph, SessionId(1), prompt(1)).unwrap();
    assert_eq!(append_prompt(&mut graph, SessionId(2), prompt(1)), Ok(()));
    assert_eq!(graph.sessions[1].prompts, [prompt(1)]);
}
