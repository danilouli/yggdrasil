use ygg_domain::graph::{AgentId, Graph, Merge, ProjectId, Prompt, PromptId, Session, SessionId};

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

fn fork_graph() -> Graph {
    Graph {
        sessions: vec![session(1, None), session(2, Some(1))],
        prompts: vec![prompt(1, 1, "hi"), prompt(2, 1, "go"), prompt(3, 2, "fork")],
        merges: Vec::new(),
    }
}

#[test]
fn renders_sessions_with_their_prompts_and_fork_points() {
    let expected = "session 1 (agent 1)\n  #1 hi\n  #2 go\n\
                    session 2 (agent 2, forked from #1)\n  #3 fork\n";
    assert_eq!(render_graph(&fork_graph()), expected);
}

#[test]
fn renders_merges_after_the_sessions() {
    let mut graph = fork_graph();
    graph.prompts.push(prompt(4, 1, "merged"));
    graph.merges.push(Merge {
        from: SessionId(2),
        up_to: PromptId(3),
        into: PromptId(4),
    });
    let text = render_graph(&graph);
    assert!(
        text.ends_with("\nmerges\n  session 2 up to #3 => #4\n"),
        "{text}"
    );
}
