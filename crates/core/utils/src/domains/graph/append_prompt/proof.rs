use ygg_domain::graph::{AgentId, Edge, Graph, ProjectId, Prompt, PromptId, Session, SessionId};

use super::entry::append_prompt;

fn session(id: u64, forked_from: Option<PromptId>) -> Session {
    Session {
        id: SessionId(id),
        agent: AgentId(1),
        project: ProjectId(1),
        forked_from,
    }
}

fn holds(graph: &Graph, id: PromptId) -> bool {
    graph.prompts.iter().any(|prompt| prompt.id == id)
}

fn edges_point_at_known_prompts(graph: &Graph) -> bool {
    graph.edges.iter().all(|edge| match *edge {
        Edge::Next { from, to } | Edge::Fork { from, to } => holds(graph, from) && holds(graph, to),
    })
}

/// Two sessions, the second forked from a prompt of the first, and any prompt to append.
fn any_graph_and_prompt() -> (Graph, Prompt) {
    let root = PromptId(kani::any());
    let mut graph = Graph::default();
    graph.sessions.push(session(0, None));
    graph.sessions.push(session(1, Some(root)));
    graph.prompts.push(Prompt {
        id: root,
        session: SessionId(0),
        text: String::new(),
    });
    let appended = Prompt {
        id: PromptId(kani::any()),
        session: SessionId(kani::any()),
        text: String::new(),
    };
    (graph, appended)
}

/// See `appending_keeps_edges_between_known_prompts` in properties.yml.
#[kani::proof]
#[kani::unwind(5)]
fn appending_keeps_edges_between_known_prompts() {
    let (mut graph, appended) = any_graph_and_prompt();
    let edges_before = graph.edges.len();
    let _ = append_prompt(&mut graph, appended);
    assert!(edges_point_at_known_prompts(&graph));
    assert!(graph.edges.len() <= edges_before + 1);
}
