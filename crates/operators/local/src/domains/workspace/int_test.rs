use ygg_domain::graph::{AgentId, ProjectId, Prompt, PromptId, PromptRef, Session, SessionId};

use super::LocalWorkspace;

fn session(id: u64, agent: u64, forked_from: Option<PromptRef>) -> Session {
    Session {
        id: SessionId(id),
        agent: AgentId(agent),
        project: ProjectId(1),
        forked_from,
        prompts: Vec::new(),
    }
}

fn prompt(id: u64) -> Prompt {
    Prompt {
        id: PromptId(id),
        text: String::new(),
    }
}

#[test]
fn a_workspace_records_a_fork_by_another_agent() {
    let fork_point = PromptRef {
        session: SessionId(1),
        prompt: PromptId(1),
    };
    let mut workspace = LocalWorkspace::default();
    workspace.open_session(session(1, 1, None)).unwrap();
    workspace.record_prompt(SessionId(1), prompt(1)).unwrap();
    workspace
        .open_session(session(2, 2, Some(fork_point)))
        .unwrap();
    workspace.record_prompt(SessionId(2), prompt(1)).unwrap();
    let graph = workspace.graph();
    let forks: Vec<_> = graph
        .sessions
        .iter()
        .map(|s| (s.agent, s.forked_from))
        .collect();
    assert_eq!(forks, [(AgentId(1), None), (AgentId(2), Some(fork_point))]);
}
