use ygg_domain::graph::{AgentId, Edge, Graph, ProjectId, Prompt, PromptId, Session, SessionId};

use super::entry::render_graph;

fn session(id: u64, forked_from: Option<u64>) -> Session {
    Session {
        id: SessionId(id),
        agent: AgentId(id),
        project: ProjectId(1),
        forked_from: forked_from.map(PromptId),
    }
}

fn prompt(id: u64, session: u64, text: &str) -> Prompt {
    Prompt {
        id: PromptId(id),
        session: SessionId(session),
        text: text.to_owned(),
    }
}

#[test]
fn renders_sessions_prompts_and_both_kinds_of_edge() {
    let (one, two, three) = (PromptId(1), PromptId(2), PromptId(3));
    let graph = Graph {
        sessions: vec![session(1, None), session(2, Some(1))],
        prompts: vec![prompt(1, 1, "hi"), prompt(2, 1, "go"), prompt(3, 2, "fork")],
        edges: vec![
            Edge::Next { from: one, to: two },
            Edge::Fork {
                from: one,
                to: three,
            },
        ],
    };
    let expected = "session 1 (agent 1)\n  #1 hi\n  #2 go\n\
                    session 2 (agent 2, forked from #1)\n  #3 fork\n\
                    edges\n  #1 -> #2\n  #1 => #3 (fork)\n";
    assert_eq!(render_graph(&graph), expected);
}
