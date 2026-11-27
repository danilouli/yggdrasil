use ygg_domain::graph::{
    AgentId, Graph, GraphError, GraphStore, ProjectId, Prompt, PromptId, Session, SessionId,
};

use super::entry::record_prompt;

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

fn prompt(id: u64, session: u64) -> Prompt {
    Prompt {
        id: PromptId(id),
        session: SessionId(session),
        text: String::new(),
    }
}

#[test]
fn saves_the_recorded_prompt() {
    let mut store = FakeStore::default();
    store.0.sessions.push(Session {
        id: SessionId(1),
        agent: AgentId(1),
        project: ProjectId(1),
        forked_from: None,
    });
    assert_eq!(record_prompt(&mut store, prompt(1, 1)), Ok(()));
    assert_eq!(store.0.prompts, [prompt(1, 1)]);
}

#[test]
fn leaves_the_store_untouched_on_error() {
    let mut store = FakeStore::default();
    let result = record_prompt(&mut store, prompt(1, 9));
    assert_eq!(result, Err(GraphError::UnknownSession(SessionId(9))));
    assert_eq!(store.0.prompts, []);
}
