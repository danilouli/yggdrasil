use ygg_domain::graph::{
    AgentId, Edge, Graph, GraphError, GraphStore, ProjectId, Prompt, PromptId, Session, SessionId,
};

use super::{open_session, record_prompt};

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

fn session(id: u64, forked_from: Option<u64>) -> Session {
    Session {
        id: SessionId(id),
        agent: AgentId(1),
        project: ProjectId(1),
        forked_from: forked_from.map(PromptId),
    }
}

fn prompt(id: u64, session: u64) -> Prompt {
    Prompt {
        id: PromptId(id),
        session: SessionId(session),
        text: String::new(),
    }
}

#[test]
fn a_forked_conversation_is_recorded() {
    let mut store = FakeStore::default();
    open_session(&mut store, session(1, None)).unwrap();
    record_prompt(&mut store, prompt(1, 1)).unwrap();
    record_prompt(&mut store, prompt(2, 1)).unwrap();
    open_session(&mut store, session(2, Some(1))).unwrap();
    record_prompt(&mut store, prompt(3, 2)).unwrap();
    let edges = [
        Edge::Next {
            from: PromptId(1),
            to: PromptId(2),
        },
        Edge::Fork {
            from: PromptId(1),
            to: PromptId(3),
        },
    ];
    assert_eq!(store.0.sessions.len(), 2);
    assert_eq!(store.0.edges, edges);
}

#[test]
fn a_refused_change_leaves_the_store_untouched() {
    let mut store = FakeStore::default();
    open_session(&mut store, session(1, None)).unwrap();
    let before = store.0.clone();
    let result = record_prompt(&mut store, prompt(1, 9));
    assert_eq!(result, Err(GraphError::UnknownSession(SessionId(9))));
    assert_eq!(store.0, before);
}
