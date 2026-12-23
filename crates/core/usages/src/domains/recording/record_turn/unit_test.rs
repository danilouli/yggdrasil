use ygg_domain::graph::{
    Graph, GraphError, GraphStore, Harness, Mount, ProjectId, Prompt, Reply, Session, SessionId,
    Turn, TurnId,
};

use super::entry::record_turn;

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

fn turn(id: u64) -> Turn {
    Turn {
        id: TurnId(id),
        prompt: Prompt::default(),
        reply: Reply::default(),
        commit: None,
    }
}

#[test]
fn saves_the_recorded_turn() {
    let mut store = FakeStore::default();
    store.0.sessions.push(Session {
        id: SessionId(1),
        harness: Harness::ClaudeCode,
        mount: Mount::Mounted,
        project: ProjectId(1),
        forked_from: None,
        turns: Vec::new(),
    });
    assert_eq!(record_turn(&mut store, SessionId(1), turn(1)), Ok(()));
    assert_eq!(store.0.sessions[0].turns, [turn(1)]);
}

#[test]
fn leaves_the_store_untouched_on_error() {
    let mut store = FakeStore::default();
    let result = record_turn(&mut store, SessionId(9), turn(1));
    assert_eq!(result, Err(GraphError::UnknownSession(SessionId(9))));
    assert_eq!(store.0, Graph::default());
}
