use ygg_domain::graph::{
    AgentId, Graph, GraphError, ProjectId, Prompt, PromptId, PromptRef, Session, SessionId,
};

use super::entry::add_session;

fn at(session: u64, prompt: u64) -> PromptRef {
    PromptRef {
        session: SessionId(session),
        prompt: PromptId(prompt),
    }
}

fn session(id: u64, forked_from: Option<PromptRef>) -> Session {
    Session {
        id: SessionId(id),
        agent: AgentId(1),
        project: ProjectId(1),
        forked_from,
        prompts: Vec::new(),
    }
}

/// Session 1 holding prompt 7.
fn one_prompt() -> Graph {
    let mut main = session(1, None);
    main.prompts.push(Prompt {
        id: PromptId(7),
        text: String::new(),
    });
    Graph {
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
fn refuses_a_session_that_already_holds_prompts() {
    let mut graph = one_prompt();
    let mut full = session(2, None);
    full.prompts.push(Prompt {
        id: PromptId(1),
        text: String::new(),
    });
    let result = add_session(&mut graph, full);
    assert_eq!(result, Err(GraphError::SessionNotEmpty(SessionId(2))));
    assert_eq!(graph, one_prompt());
}

#[test]
fn forks_from_a_known_prompt() {
    let mut graph = one_prompt();
    assert_eq!(add_session(&mut graph, session(2, Some(at(1, 7)))), Ok(()));
}

#[test]
fn refuses_a_fork_from_a_prompt_its_session_does_not_hold() {
    let mut graph = one_prompt();
    let result = add_session(&mut graph, session(2, Some(at(1, 8))));
    assert_eq!(result, Err(GraphError::UnknownPrompt(at(1, 8))));
    assert_eq!(graph, one_prompt());
}

#[test]
fn refuses_a_fork_from_an_unknown_session() {
    let mut graph = one_prompt();
    let result = add_session(&mut graph, session(2, Some(at(9, 7))));
    assert_eq!(result, Err(GraphError::UnknownPrompt(at(9, 7))));
}
