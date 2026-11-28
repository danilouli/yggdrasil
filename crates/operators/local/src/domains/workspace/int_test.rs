use ygg_domain::graph::{AgentId, ProjectId, Prompt, PromptId, Session, SessionId};

use super::LocalWorkspace;

fn session(id: u64, agent: u64, forked_from: Option<u64>) -> Session {
    Session {
        id: SessionId(id),
        agent: AgentId(agent),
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

#[test]
fn a_workspace_records_a_fork_by_another_agent() {
    let mut workspace = LocalWorkspace::default();
    workspace.open_session(session(1, 1, None)).unwrap();
    workspace.record_prompt(prompt(1, 1)).unwrap();
    workspace.open_session(session(2, 2, Some(1))).unwrap();
    workspace.record_prompt(prompt(2, 2)).unwrap();
    let graph = workspace.graph();
    assert_eq!(
        graph.sessions,
        [session(1, 1, None), session(2, 2, Some(1))]
    );
}
