use ygg_domain::graph::{AgentId, Edge, ProjectId, Prompt, PromptId, Session, SessionId};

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
    let agents: Vec<_> = graph.sessions.iter().map(|s| s.agent).collect();
    let fork = Edge::Fork {
        from: PromptId(1),
        to: PromptId(2),
    };
    assert_eq!(agents, [AgentId(1), AgentId(2)]);
    assert_eq!(graph.edges, [fork]);
}
