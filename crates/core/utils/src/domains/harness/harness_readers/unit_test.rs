use ygg_domain::graph::Harness;
use ygg_domain::harness::{
    DiscoveredSessions, HarnessReader, HarnessReaderError, HarnessSession, SessionHandle,
};

use super::entry::HarnessReaders;

/// A reader that only names its harness: the registry never reads through it.
struct NamedReader(Harness);

impl HarnessReader for NamedReader {
    fn harness(&self) -> Harness {
        self.0
    }
    fn list_sessions(&self) -> Result<DiscoveredSessions, HarnessReaderError> {
        unreachable!("the registry never lists sessions")
    }
    fn read_session(&self, _handle: &SessionHandle) -> Result<HarnessSession, HarnessReaderError> {
        unreachable!("the registry never reads sessions")
    }
}

fn harnesses(readers: &HarnessReaders) -> Vec<Harness> {
    let all = readers.all().iter();
    all.map(|reader| reader.harness()).collect()
}

/// The harness of the reader `readers` finds for `harness`.
fn found(readers: &HarnessReaders, harness: Harness) -> Result<Harness, HarnessReaderError> {
    Ok(readers.get(harness)?.harness())
}

#[test]
#[ignore = "pending impl"]
fn starts_empty() {
    let readers = HarnessReaders::default();
    assert!(readers.all().is_empty());
}

#[test]
#[ignore = "pending impl"]
fn registers_readers_of_two_harnesses_in_order() {
    let mut readers = HarnessReaders::default();
    assert_eq!(readers.register(NamedReader(Harness::Dsh)), Ok(()));
    assert_eq!(readers.register(NamedReader(Harness::ClaudeCode)), Ok(()));
    assert_eq!(harnesses(&readers), [Harness::Dsh, Harness::ClaudeCode]);
}

#[test]
#[ignore = "pending impl"]
fn refuses_a_second_reader_for_the_same_harness() {
    let mut readers = HarnessReaders::default();
    readers.register(NamedReader(Harness::ClaudeCode)).unwrap();
    let result = readers.register(NamedReader(Harness::ClaudeCode));
    assert_eq!(
        result,
        Err(HarnessReaderError::DuplicateReader(Harness::ClaudeCode))
    );
    assert_eq!(harnesses(&readers), [Harness::ClaudeCode]);
}

#[test]
#[ignore = "pending impl"]
fn gets_the_reader_of_a_registered_harness() {
    let mut readers = HarnessReaders::default();
    readers.register(NamedReader(Harness::ClaudeCode)).unwrap();
    readers.register(NamedReader(Harness::Dsh)).unwrap();
    assert_eq!(found(&readers, Harness::Dsh), Ok(Harness::Dsh));
}

#[test]
#[ignore = "pending impl"]
fn refuses_to_get_a_harness_with_no_reader() {
    let mut readers = HarnessReaders::default();
    readers.register(NamedReader(Harness::ClaudeCode)).unwrap();
    let missing = Err(HarnessReaderError::NoReader(Harness::Dsh));
    assert_eq!(found(&readers, Harness::Dsh), missing);
}

#[test]
#[ignore = "pending impl"]
fn refuses_to_get_from_an_empty_registry() {
    let readers = HarnessReaders::default();
    let missing = Err(HarnessReaderError::NoReader(Harness::Dsh));
    assert_eq!(found(&readers, Harness::Dsh), missing);
}
