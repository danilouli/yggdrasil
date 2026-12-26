use ygg_domain::graph::{GraphStore, SessionId};
use ygg_domain::harness::{HarnessReaderError, SessionHandle};
use ygg_utils::harness::HarnessReaders;

/// Reads `handle` through its registered reader and saves the imported session into `store`.
///
/// # Errors
///
/// [`HarnessReaderError::NoReader`] when no reader serves the handle's harness, and the errors of
/// its reader's `read_session`. The store is left untouched on error.
pub fn import_session(
    store: &mut impl GraphStore,
    readers: &HarnessReaders,
    handle: &SessionHandle,
) -> Result<SessionId, HarnessReaderError> {
    todo!("pending impl: {:?}", (store.load(), readers.all().len(), handle))
}
