use ygg_domain::graph::{Graph, GraphError, GraphStore, Session, SessionId, Turn};
use ygg_domain::harness::{DiscoveredSessions, HarnessReaderError, SessionHandle};
use ygg_memory_store::store::MemoryGraphStore;
use ygg_usages::recording::{open_session, record_turn};
use ygg_utils::harness::HarnessReaders;

/// Headless Yggdrasil SDK: usages bound to the store and registered harness readers.
pub struct Workspace {
    store: MemoryGraphStore,
    readers: HarnessReaders,
}

impl Default for Workspace {
    /// Wires the in-memory store with the built-in harness readers (none yet).
    fn default() -> Self {
        Self::with_readers(HarnessReaders::default())
    }
}

impl Workspace {
    /// Builds a workspace with an explicit reader registry (for tests and custom UIs).
    pub fn with_readers(readers: HarnessReaders) -> Self {
        Self {
            store: MemoryGraphStore::default(),
            readers,
        }
    }

    /// Discovers sessions across all registered harnesses.
    ///
    /// # Errors
    ///
    /// See [`discover_sessions`](ygg_usages::ingestion::discover_sessions).
    pub fn discover_sessions(&self) -> Result<DiscoveredSessions, HarnessReaderError> {
        todo!("pending impl: {}", self.readers.all().len())
    }

    /// Reads and imports `handle` into the workspace graph, returning its assigned `SessionId`.
    ///
    /// # Errors
    ///
    /// See [`import_session`](ygg_usages::ingestion::import_session).
    pub fn import_session(
        &mut self,
        handle: &SessionHandle,
    ) -> Result<SessionId, HarnessReaderError> {
        todo!("pending impl: {handle:?} into {:?}", self.store.load())
    }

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
