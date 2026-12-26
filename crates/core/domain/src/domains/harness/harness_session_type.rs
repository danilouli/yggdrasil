use std::path::PathBuf;

use crate::domains::graph::{Harness, Prompt, Reply};

/// Cheap pointer to one top-level session on disk, returned by discovery without decoding turns.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct SessionHandle {
    pub harness: Harness,
    pub native_id: String,
    pub project: PathBuf,
}

/// One turn read from a harness, before it enters the graph.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HarnessTurn {
    pub prompt: Prompt,
    pub reply: Reply,
}

/// Full read-only snapshot of one session read from a harness.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HarnessSession {
    pub handle: SessionHandle,
    pub turns: Vec<HarnessTurn>,
}

/// Non-fatal problem encountered while scanning a harness directory.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HarnessReaderWarning {
    pub harness: Harness,
    pub path: PathBuf,
    pub detail: String,
}

/// Result of discovering sessions in one or more harnesses.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DiscoveredSessions {
    pub sessions: Vec<SessionHandle>,
    pub warnings: Vec<HarnessReaderWarning>,
}
