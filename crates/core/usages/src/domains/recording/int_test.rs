use ygg_domain::graph::{
    AgentId, Graph, GraphError, GraphStore, ProjectId, Prompt, PromptId, PromptRef, Session,
    SessionId,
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

fn session(id: u64, forked_from: Option<PromptRef>) -> Session {
    Session {
        id: SessionId(id),
        agent: AgentId(1),
        project: ProjectId(1),
        forked_from,
        prompts: Vec::new(),
    }
}

fn prompt(id: u64) -> Prompt {
    Prompt {
        id: PromptId(id),
        text: String::new(),
    }
}

#[test]
fn a_forked_conversation_is_recorded() {
    let mut store = FakeStore::default();
    let fork_point = PromptRef {
        session: SessionId(1),
        prompt: PromptId(1),
    };
    open_session(&mut store, session(1, None)).unwrap();
    record_prompt(&mut store, SessionId(1), prompt(1)).unwrap();
    record_prompt(&mut store, SessionId(1), prompt(2)).unwrap();
    open_session(&mut store, session(2, Some(fork_point))).unwrap();
    record_prompt(&mut store, SessionId(2), prompt(1)).unwrap();
    let mut main = session(1, None);
    main.prompts = vec![prompt(1), prompt(2)];
    let mut fork = session(2, Some(fork_point));
    fork.prompts = vec![prompt(1)];
    assert_eq!(store.0.sessions, [main, fork]);
}

#[test]
fn a_refused_change_leaves_the_store_untouched() {
    let mut store = FakeStore::default();
    open_session(&mut store, session(1, None)).unwrap();
    let before = store.0.clone();
    let result = record_prompt(&mut store, SessionId(9), prompt(1));
    assert_eq!(result, Err(GraphError::UnknownSession(SessionId(9))));
    assert_eq!(store.0, before);
}
