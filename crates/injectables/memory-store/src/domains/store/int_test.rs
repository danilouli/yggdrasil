use ygg_domain::graph::{AgentId, Graph, GraphStore, ProjectId, Session, SessionId};

use super::MemoryGraphStore;

fn graph_of(sessions: u64) -> Graph {
    let mut graph = Graph::default();
    graph.sessions.extend((1..=sessions).map(|id| Session {
        id: SessionId(id),
        agent: AgentId(1),
        project: ProjectId(1),
        forked_from: None,
        prompts: Vec::new(),
    }));
    graph
}

#[test]
fn the_store_returns_the_last_saved_graph() {
    let mut store = MemoryGraphStore::default();
    store.save(graph_of(1));
    store.save(graph_of(2));
    assert_eq!(store.load(), graph_of(2));
}
