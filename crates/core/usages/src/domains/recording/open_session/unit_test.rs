use ygg_domain::graph::{
    Graph, GraphError, GraphStore, Harness, Mount, ProjectId, Session, SessionId,
};

use super::entry::open_session;

#[derive(Default)]
struct FakeStore(Graph);

impl GraphStore for FakeStore {
    fn load(&self) -> Graph {
        self.0.clone()
    }
    fn save(&mut self, graph: Graph) {
        self.0 = graph;
    }
}

fn session(id: u64) -> Session {
    Session {
        id: SessionId(id),
        harness: Harness::ClaudeCode,
        mount: Mount::Mounted,
        project: ProjectId(1),
        forked_from: None,
        turns: Vec::new(),
    }
}

#[test]
fn saves_the_opened_session() {
    let mut store = FakeStore::default();
    assert_eq!(open_session(&mut store, session(1)), Ok(()));
    assert_eq!(store.0.sessions, [session(1)]);
}

#[test]
fn leaves_the_store_untouched_on_error() {
    let mut store = FakeStore::default();
    open_session(&mut store, session(1)).unwrap();
    let result = open_session(&mut store, session(1));
    assert_eq!(result, Err(GraphError::DuplicateSession(SessionId(1))));
    assert_eq!(store.0.sessions.len(), 1);
}
