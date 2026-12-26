use ygg_domain::graph::{Graph, GraphError, GraphStore, Session, SessionId, Turn};
use ygg_memory_store::store::MemoryGraphStore;
use ygg_usages::recording::{open_session, record_turn};

/// Headless Yggdrasil SDK: the recording usages bound to an in-memory store.
#[derive(Debug, Default)]
pub struct Workspace {
    store: MemoryGraphStore,
}

impl Workspace {
    /// Opens a session, or a fork when it names `forked_from`.
    ///
    /// # Errors
    ///
    /// See [`open_session`].
    pub fn open_session(&mut self, session: Session) -> Result<(), GraphError> {
        open_session(&mut self.store, session)
    }

    /// Records a turn at the end of `session`.
    ///
    /// # Errors
    ///
    /// See [`record_turn`].
    pub fn record_turn(&mut self, session: SessionId, turn: Turn) -> Result<(), GraphError> {
        record_turn(&mut self.store, session, turn)
    }

    /// The current graph.
    pub fn graph(&self) -> Graph {
        self.store.load()
    }
}
