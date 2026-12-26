use std::path::PathBuf;

use ygg_domain::graph::{Graph, GraphStore, Harness, Mount, Project, ProjectId, Session, SessionId};

use super::MemoryGraphStore;

fn graph_of(sessions: u64) -> Graph {
    let mut graph = Graph::default();
    graph.projects.push(Project {
        id: ProjectId(1),
        path: PathBuf::from("/project"),
    });
    graph.sessions.extend((1..=sessions).map(|id| Session {
        id: SessionId(id),
        harness: Harness::ClaudeCode,
        mount: Mount::Mounted,
        project: ProjectId(1),
        forked_from: None,
        turns: Vec::new(),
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
