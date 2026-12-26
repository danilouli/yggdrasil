use ygg_domain::graph::{
    Graph, GraphError, GraphStore, Harness, Mount, ProjectId, Prompt, Reply, Session, SessionId,
    Turn, TurnId, TurnRef,
};

use super::{open_session, record_turn};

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

fn session(id: u64, forked_from: Option<TurnRef>) -> Session {
    Session {
        id: SessionId(id),
        harness: Harness::ClaudeCode,
        mount: Mount::Mounted,
        project: ProjectId(1),
        forked_from,
        turns: Vec::new(),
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
fn a_forked_conversation_is_recorded() {
    let mut store = FakeStore::default();
    let fork_point = TurnRef {
        session: SessionId(1),
        turn: TurnId(1),
    };
    open_session(&mut store, session(1, None)).unwrap();
    record_turn(&mut store, SessionId(1), turn(1)).unwrap();
    record_turn(&mut store, SessionId(1), turn(2)).unwrap();
    open_session(&mut store, session(2, Some(fork_point))).unwrap();
    record_turn(&mut store, SessionId(2), turn(1)).unwrap();
    let mut main = session(1, None);
    main.turns = vec![turn(1), turn(2)];
    let mut fork = session(2, Some(fork_point));
    fork.turns = vec![turn(1)];
    assert_eq!(store.0.sessions, [main, fork]);
}

#[test]
fn a_refused_change_leaves_the_store_untouched() {
    let mut store = FakeStore::default();
    open_session(&mut store, session(1, None)).unwrap();
    let before = store.0.clone();
    let result = record_turn(&mut store, SessionId(9), turn(1));
    assert_eq!(result, Err(GraphError::UnknownSession(SessionId(9))));
    assert_eq!(store.0, before);
}
