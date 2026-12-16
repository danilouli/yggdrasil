use ygg_domain::graph::{Graph, GraphError, GraphStore, Prompt, Session, SessionId};
use ygg_memory_store::store::MemoryGraphStore;
use ygg_usages::recording::{open_session, record_prompt};

/// The recording usages bound to an in-memory store.
#[derive(Debug, Default)]
pub struct LocalWorkspace {
    store: MemoryGraphStore,
}

impl LocalWorkspace {
    /// Opens a session, or a fork when it names `forked_from`.
    ///
    /// # Errors
    ///
    /// See [`open_session`].
    pub fn open_session(&mut self, session: Session) -> Result<(), GraphError> {
        open_session(&mut self.store, session)
    }

    /// Records a prompt at the end of `session`.
    ///
    /// # Errors
    ///
    /// See [`record_prompt`].
    pub fn record_prompt(&mut self, session: SessionId, prompt: Prompt) -> Result<(), GraphError> {
        record_prompt(&mut self.store, session, prompt)
    }

    /// The current graph.
    pub fn graph(&self) -> Graph {
        self.store.load()
    }
}
