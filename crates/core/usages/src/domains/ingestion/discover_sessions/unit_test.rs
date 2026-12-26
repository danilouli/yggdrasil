use ygg_domain::graph::Harness;
use ygg_domain::harness::{
    DiscoveredSessions, HarnessReader, HarnessReaderError, HarnessReaderWarning, HarnessSession,
    SessionHandle,
};
use ygg_utils::harness::HarnessReaders;

use super::entry::discover_sessions;

/// A reader whose discovery answers `listed`.
struct ListingReader {
    harness: Harness,
    listed: Result<DiscoveredSessions, HarnessReaderError>,
}

impl HarnessReader for ListingReader {
    fn harness(&self) -> Harness {
        self.harness
    }
    fn list_sessions(&self) -> Result<DiscoveredSessions, HarnessReaderError> {
        self.listed.clone()
    }
    fn read_session(&self, _handle: &SessionHandle) -> Result<HarnessSession, HarnessReaderError> {
        unreachable!("discovery never reads a session")
    }
}

fn handle(harness: Harness, native_id: &str) -> SessionHandle {
    SessionHandle {
        harness,
        native_id: native_id.to_owned(),
        project: "/p/ygg".into(),
    }
}

fn warning(harness: Harness, detail: &str) -> HarnessReaderWarning {
    HarnessReaderWarning {
        harness,
        path: "/p/broken".into(),
        detail: detail.to_owned(),
    }
}

fn listing(harness: Harness, ids: &[&str], warnings: &[&str]) -> ListingReader {
    let sessions = ids.iter().map(|id| handle(harness, id)).collect();
    let warnings = warnings.iter().map(|w| warning(harness, w)).collect();
    ListingReader {
        harness,
        listed: Ok(DiscoveredSessions { sessions, warnings }),
    }
}

fn io_error(harness: Harness) -> HarnessReaderError {
    HarnessReaderError::Io {
        harness,
        detail: "permission denied".to_owned(),
    }
}

fn failing(harness: Harness) -> ListingReader {
    let listed = Err(io_error(harness));
    ListingReader { harness, listed }
}

#[test]
#[ignore = "pending impl"]
fn discovers_nothing_without_readers() {
    let readers = HarnessReaders::default();
    let nothing = DiscoveredSessions::default();
    assert_eq!(discover_sessions(&readers), Ok(nothing));
}

#[test]
#[ignore = "pending impl"]
fn merges_sessions_and_warnings_in_registration_order() {
    let mut readers = HarnessReaders::default();
    let dsh = listing(Harness::Dsh, &["d1"], &["v3 refused"]);
    readers.register(dsh).unwrap();
    let claude = listing(Harness::ClaudeCode, &["c1", "c2"], &["corrupt"]);
    readers.register(claude).unwrap();
    let expected = DiscoveredSessions {
        sessions: vec![
            handle(Harness::Dsh, "d1"),
            handle(Harness::ClaudeCode, "c1"),
            handle(Harness::ClaudeCode, "c2"),
        ],
        warnings: vec![
            warning(Harness::Dsh, "v3 refused"),
            warning(Harness::ClaudeCode, "corrupt"),
        ],
    };
    assert_eq!(discover_sessions(&readers), Ok(expected));
}

#[test]
#[ignore = "pending impl"]
fn propagates_a_reader_error() {
    let mut readers = HarnessReaders::default();
    let claude = listing(Harness::ClaudeCode, &["c1"], &[]);
    readers.register(claude).unwrap();
    readers.register(failing(Harness::Dsh)).unwrap();
    assert_eq!(discover_sessions(&readers), Err(io_error(Harness::Dsh)));
}

#[test]
#[ignore = "pending impl"]
fn propagates_the_first_reader_error() {
    let mut readers = HarnessReaders::default();
    readers.register(failing(Harness::Dsh)).unwrap();
    readers.register(failing(Harness::ClaudeCode)).unwrap();
    assert_eq!(discover_sessions(&readers), Err(io_error(Harness::Dsh)));
}
