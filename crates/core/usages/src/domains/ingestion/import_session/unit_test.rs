use ygg_domain::graph::{
    Graph, GraphStore, Harness, Mount, ProjectId, Prompt, Reply, Session, SessionId, Turn, TurnId,
};
use ygg_domain::harness::{
    DiscoveredSessions, HarnessReader, HarnessReaderError, HarnessSession, HarnessTurn,
    SessionHandle,
};
use ygg_utils::harness::HarnessReaders;

use super::entry::import_session;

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

/// A Claude Code reader whose `read_session` answers `read`, whatever the handle.
struct ReadingReader {
    read: Result<HarnessSession, HarnessReaderError>,
}

impl HarnessReader for ReadingReader {
    fn harness(&self) -> Harness {
        Harness::ClaudeCode
    }
    fn list_sessions(&self) -> Result<DiscoveredSessions, HarnessReaderError> {
        unreachable!("import never lists sessions")
    }
    fn read_session(&self, _handle: &SessionHandle) -> Result<HarnessSession, HarnessReaderError> {
        self.read.clone()
    }
}

fn handle(harness: Harness) -> SessionHandle {
    SessionHandle {
        harness,
        native_id: "abc".to_owned(),
        project: "/p/ygg".into(),
    }
}

fn prompt() -> Prompt {
    Prompt {
        content: "fix it".to_owned(),
    }
}

fn read(harness: Harness) -> HarnessSession {
    let (prompt, reply) = (prompt(), Reply::default());
    HarnessSession {
        handle: handle(harness),
        turns: vec![HarnessTurn { prompt, reply }],
    }
}

fn not_found() -> HarnessReaderError {
    HarnessReaderError::NotFound {
        harness: Harness::ClaudeCode,
        native_id: "abc".to_owned(),
    }
}

fn readers_with(read: Result<HarnessSession, HarnessReaderError>) -> HarnessReaders {
    let mut readers = HarnessReaders::default();
    readers.register(ReadingReader { read }).unwrap();
    readers
}

#[test]
#[ignore = "pending impl"]
fn saves_the_imported_session_and_its_project() {
    let mut store = FakeStore::default();
    let readers = readers_with(Ok(read(Harness::ClaudeCode)));
    let id = import_session(&mut store, &readers, &handle(Harness::ClaudeCode));
    assert_eq!(id, Ok(SessionId(1)));
    assert_eq!(store.0.projects.len(), 1);
    let turn = Turn {
        id: TurnId(1),
        prompt: prompt(),
        reply: Reply::default(),
        commit: None,
    };
    let session = Session {
        id: SessionId(1),
        harness: Harness::ClaudeCode,
        project: ProjectId(1),
        forked_from: None,
        mount: Mount::Mounted,
        turns: vec![turn],
    };
    assert_eq!(store.0.sessions, [session]);
}

#[test]
#[ignore = "pending impl"]
fn refuses_a_harness_with_no_reader_leaving_the_store_untouched() {
    let mut store = FakeStore::default();
    let readers = readers_with(Ok(read(Harness::Dsh)));
    let result = import_session(&mut store, &readers, &handle(Harness::Dsh));
    assert_eq!(result, Err(HarnessReaderError::NoReader(Harness::Dsh)));
    assert_eq!(store.0, Graph::default());
}

#[test]
#[ignore = "pending impl"]
fn passes_on_a_read_error_leaving_the_store_untouched() {
    let mut store = FakeStore::default();
    let readers = readers_with(Err(not_found()));
    let result = import_session(&mut store, &readers, &handle(Harness::ClaudeCode));
    assert_eq!(result, Err(not_found()));
    assert_eq!(store.0, Graph::default());
}
