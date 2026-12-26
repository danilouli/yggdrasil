use crate::domains::graph::Harness;

use super::{DiscoveredSessions, HarnessReaderError, HarnessSession, SessionHandle};

/// Port: reads live top-level sessions from one harness without ever writing to its files.
pub trait HarnessReader {
    /// Which harness this reader serves.
    fn harness(&self) -> Harness;
    /// Cheaply discovers sessions across all projects. Missing root directory returns empty `Ok`.
    fn list_sessions(&self) -> Result<DiscoveredSessions, HarnessReaderError>;
    /// Reads every turn of `handle` in full. A truncated trailing line or frame ends cleanly.
    fn read_session(&self, handle: &SessionHandle) -> Result<HarnessSession, HarnessReaderError>;
}
