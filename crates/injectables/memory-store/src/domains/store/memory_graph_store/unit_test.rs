use ygg_domain::graph::{Graph, GraphStore, Harness, Mount, ProjectId, Session, SessionId};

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
        harness: Harness::ClaudeCode,
        mount: Mount::Mounted,
        project: ProjectId(1),
        forked_from: None,
        turns: Vec::new(),
    });
    let mut store = MemoryGraphStore::default();
    store.save(graph.clone());
    assert_eq!(store.load(), graph);
}
