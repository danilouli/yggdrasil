use ygg_domain::graph::Harness;
use ygg_domain::harness::{
    DiscoveredSessions, HarnessReader, HarnessReaderError, HarnessSession, SessionHandle,
};

use super::HarnessReaders;

/// A reader telling itself apart by `name`, in the native id of the one session it lists.
struct NamedReader {
    harness: Harness,
    name: &'static str,
}

impl HarnessReader for NamedReader {
    fn harness(&self) -> Harness {
        self.harness
    }
    fn list_sessions(&self) -> Result<DiscoveredSessions, HarnessReaderError> {
        let handle = SessionHandle {
            harness: self.harness,
            native_id: self.name.to_owned(),
            project: "/projects/ygg".into(),
        };
        Ok(DiscoveredSessions {
            sessions: vec![handle],
            warnings: Vec::new(),
        })
    }
    fn read_session(&self, _handle: &SessionHandle) -> Result<HarnessSession, HarnessReaderError> {
        unreachable!("routing never reads a session")
    }
}

/// The native id of the session listed by the reader `readers` routes `harness` to.
fn routed(readers: &HarnessReaders, harness: Harness) -> Result<String, HarnessReaderError> {
    let reader = readers.get(harness)?;
    Ok(reader.list_sessions()?.sessions[0].native_id.clone())
}

#[test]
#[ignore = "pending impl"]
fn registry_routes_by_harness_and_rejects_duplicates() {
    let mut readers = HarnessReaders::default();
    let reader = |harness, name| NamedReader { harness, name };
    let first = reader(Harness::ClaudeCode, "first");
    readers.register(first).unwrap();
    readers.register(reader(Harness::Dsh, "dsh")).unwrap();
    let refused = readers.register(reader(Harness::ClaudeCode, "second"));
    assert_eq!(
        refused,
        Err(HarnessReaderError::DuplicateReader(Harness::ClaudeCode))
    );
    assert_eq!(routed(&readers, Harness::ClaudeCode), Ok("first".into()));
    assert_eq!(routed(&readers, Harness::Dsh), Ok("dsh".into()));
    assert_eq!(readers.all().len(), 2);
}
