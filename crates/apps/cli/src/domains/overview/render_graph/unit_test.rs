use ygg_domain::graph::{
    AgentId, Graph, Merge, ProjectId, Prompt, PromptId, PromptRef, Session, SessionId,
};

use super::entry::render_graph;

fn at(session: u64, prompt: u64) -> PromptRef {
    PromptRef {
        session: SessionId(session),
        prompt: PromptId(prompt),
    }
}

fn session(id: u64, forked_from: Option<PromptRef>, prompts: &[(u64, &str)]) -> Session {
    Session {
        id: SessionId(id),
        agent: AgentId(id),
        project: ProjectId(1),
        forked_from,
        prompts: prompts
            .iter()
            .map(|&(id, text)| Prompt {
                id: PromptId(id),
                text: text.to_owned(),
            })
            .collect(),
    }
}

fn fork_graph() -> Graph {
    Graph {
        sessions: vec![
            session(1, None, &[(1, "hi"), (2, "go")]),
            session(2, Some(at(1, 1)), &[(1, "fork")]),
        ],
        merges: Vec::new(),
    }
}

#[test]
fn renders_sessions_with_their_prompts_and_fork_points() {
    let expected = "session 1 (agent 1)\n  #1 hi\n  #2 go\n\
                    session 2 (agent 2, forked from session 1 #1)\n  #1 fork\n";
    assert_eq!(render_graph(&fork_graph()), expected);
}

#[test]
fn renders_merges_after_the_sessions() {
    let mut graph = fork_graph();
    graph.sessions[0].prompts.push(Prompt {
        id: PromptId(3),
        text: "merged".to_owned(),
    });
    graph.merges.push(Merge {
        from: at(2, 1),
        into: at(1, 3),
    });
    let text = render_graph(&graph);
    let merges = "\nmerges\n  session 2 #1 => session 1 #3\n";
    assert!(text.ends_with(merges), "{text}");
}
