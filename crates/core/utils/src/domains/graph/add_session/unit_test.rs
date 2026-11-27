use ygg_domain::graph::{
    AgentId, Graph, GraphError, ProjectId, Prompt, PromptId, Session, SessionId,
};

use super::entry::add_session;

fn session(id: u64, forked_from: Option<u64>) -> Session {
    Session {
        id: SessionId(id),
        agent: AgentId(1),
        project: ProjectId(1),
        forked_from: forked_from.map(PromptId),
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
fn forks_from_a_known_prompt() {
    let mut graph = Graph::default();
    graph.prompts.push(Prompt {
        id: PromptId(7),
        session: SessionId(1),
        text: String::new(),
    });
    assert_eq!(add_session(&mut graph, session(2, Some(7))), Ok(()));
}

#[test]
fn refuses_a_fork_from_an_unknown_prompt() {
    let mut graph = Graph::default();
    let result = add_session(&mut graph, session(2, Some(7)));
    assert_eq!(result, Err(GraphError::UnknownPrompt(PromptId(7))));
    assert_eq!(graph.sessions, []);
}
