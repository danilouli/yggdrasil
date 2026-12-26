use ygg_domain::harness::{DiscoveredSessions, HarnessReaderError};
use ygg_utils::harness::HarnessReaders;

/// Discovers top-level sessions across every registered reader, merging sessions and warnings
/// in registration order.
///
/// # Errors
///
/// The first error a reader's `list_sessions` returns.
pub fn discover_sessions(
    readers: &HarnessReaders,
) -> Result<DiscoveredSessions, HarnessReaderError> {
    todo!("pending impl: {}", readers.all().len())
}
