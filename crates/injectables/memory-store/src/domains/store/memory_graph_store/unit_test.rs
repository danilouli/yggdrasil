use ygg_domain::graph::{AgentId, Graph, GraphStore, ProjectId, Session, SessionId};

use super::entry::MemoryGraphStore;

#[test]
fn starts_empty() {
    assert_eq!(MemoryGraphStore::default().load(), Graph::default());
}

#[test]
fn loads_what_was_saved() {
    let mut graph = Graph::default();
    graph.sessions.push(Session {
        id: SessionId(1),
        agent: AgentId(1),
        project: ProjectId(1),
        forked_from: None,
        prompts: Vec::new(),
    });
    let mut store = MemoryGraphStore::default();
    store.save(graph.clone());
    assert_eq!(store.load(), graph);
}
