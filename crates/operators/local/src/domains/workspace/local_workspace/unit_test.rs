use ygg_domain::graph::{AgentId, Edge, ProjectId, Prompt, PromptId, Session, SessionId};

use super::entry::LocalWorkspace;

#[test]
fn records_a_session_of_two_prompts() {
    let mut workspace = LocalWorkspace::default();
    workspace
        .open_session(Session {
            id: SessionId(1),
            agent: AgentId(1),
            project: ProjectId(1),
            forked_from: None,
        })
        .unwrap();
    for id in [1, 2] {
        let prompt = Prompt {
            id: PromptId(id),
            session: SessionId(1),
            text: String::new(),
        };
        workspace.record_prompt(prompt).unwrap();
    }
    let next = Edge::Next {
        from: PromptId(1),
        to: PromptId(2),
    };
    assert_eq!(workspace.graph().edges, [next]);
}
