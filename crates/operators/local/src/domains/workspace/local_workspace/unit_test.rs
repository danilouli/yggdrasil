use ygg_domain::graph::{AgentId, ProjectId, Prompt, PromptId, Session, SessionId};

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
            prompts: Vec::new(),
        })
        .unwrap();
    let prompts = [1, 2].map(|id| Prompt {
        id: PromptId(id),
        text: String::new(),
    });
    for prompt in prompts.clone() {
        workspace.record_prompt(SessionId(1), prompt).unwrap();
    }
    assert_eq!(workspace.graph().sessions[0].prompts, prompts);
}
