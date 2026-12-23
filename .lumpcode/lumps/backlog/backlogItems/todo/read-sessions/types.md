# Types: Read sessions

Shared domain, utils, usages, and headless SDK interfaces across the `read-sessions` tickets.
Ticket-only shapes (CLI wire DTOs, raw driver records) live in each ticket's `types.md`.

## `ygg-domain`: `graph/harness_type.rs` (changed)

```rust
/// A harness a session runs in when it is mounted: where an agent works with its tools.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Harness {
    ClaudeCode,
    Dsh,
}
```

## `ygg-domain`: `graph/turn_type.rs` (changed)

```rust
use super::CommitId;

/// Identifies one turn within its session; [`TurnRef`](super::TurnRef) names it in the graph.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct TurnId(pub u64);

/// What was sent to the agent in a turn. Richer parts (images, attachments) will grow here.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Prompt {
    pub content: String,
}

/// What the agent answered in a turn. Tool calls and richer parts will grow here.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Reply {
    pub content: String,
}

/// One turn of a session: a prompt, and what the agent did in reply.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Turn {
    pub id: TurnId,
    pub prompt: Prompt,
    pub reply: Reply,
    /// The commit the project's code was at when the turn ran; `None` outside a repository.
    pub commit: Option<CommitId>,
}
```

## `ygg-domain`: `graph/project_type.rs` (changed)

```rust
use std::path::PathBuf;

/// Identifies one project (a repository or working folder) agents work on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ProjectId(pub u64);

/// One project known to the graph, tying its numeric id to its folder on disk.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Project {
    pub id: ProjectId,
    pub path: PathBuf,
}
```

## `ygg-domain`: `graph/graph_type.rs` (changed)

```rust
use super::{Merge, Project, Session};

/// Every project, session and merge Yggdrasil knows about.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Graph {
    pub projects: Vec<Project>,
    // ...existing fields (`sessions`, `merges`)
}
```

## `ygg-domain`: `harness/harness_session_type.rs` (new)

```rust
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
```

## `ygg-domain`: `harness/harness_reader_error_type.rs` (new)

```rust
use crate::domains::graph::Harness;

/// Why registering, routing or reading through a [`HarnessReader`](super::HarnessReader) failed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HarnessReaderError {
    /// A reader was already registered for this harness.
    DuplicateReader(Harness),
    /// No reader is registered for this harness.
    NoReader(Harness),
    /// The requested session was not found in the harness.
    NotFound { harness: Harness, native_id: String },
    /// The file uses an unsupported transcript version or invalid header (e.g. dsh v0–v3).
    UnsupportedFormat { harness: Harness, detail: String },
    /// Filesystem or mid-file decode failure while reading the harness.
    Io { harness: Harness, detail: String },
}
```

## `ygg-domain`: `harness/harness_reader_port.rs` (new)

```rust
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
```

## `ygg-utils`: `harness/harness_readers/entry.rs` (new)

```rust
use ygg_domain::graph::Harness;
use ygg_domain::harness::{HarnessReader, HarnessReaderError};

/// Canonical registry of [`HarnessReader`] ports: at most one reader per [`Harness`].
#[derive(Default)]
pub struct HarnessReaders {
    readers: Vec<Box<dyn HarnessReader>>,
}

impl HarnessReaders {
    /// Registers `reader`; refuses a second reader for the same [`Harness`].
    pub fn register(
        &mut self,
        reader: impl HarnessReader + 'static,
    ) -> Result<(), HarnessReaderError>;

    /// Every registered reader, in registration order.
    pub fn all(&self) -> &[Box<dyn HarnessReader>];

    /// Looks up the reader for `harness`, or returns [`HarnessReaderError::NoReader`].
    pub fn get(&self, harness: Harness) -> Result<&dyn HarnessReader, HarnessReaderError>;
}
```

## `ygg-utils`: `graph/ingest_session/entry.rs` (new)

```rust
use ygg_domain::graph::{Graph, SessionId};
use ygg_domain::harness::HarnessSession;

/// Inserts `read` into `graph`: reuses or creates its [`Project`](ygg_domain::graph::Project)
/// by path, allocates the next [`SessionId`], numbers turns `1..=n`, and returns the new id.
pub fn ingest_session(graph: &mut Graph, read: HarnessSession) -> SessionId;
```

## `ygg-usages`: `ingestion/discover_sessions/entry.rs` (new)

```rust
use ygg_domain::harness::{DiscoveredSessions, HarnessReaderError};
use ygg_utils::harness::HarnessReaders;

/// Discovers top-level sessions across every registered reader, merging sessions and warnings.
pub fn discover_sessions(readers: &HarnessReaders) -> Result<DiscoveredSessions, HarnessReaderError>;
```

## `ygg-usages`: `ingestion/import_session/entry.rs` (new)

```rust
use ygg_domain::graph::{GraphStore, SessionId};
use ygg_domain::harness::{HarnessReaderError, SessionHandle};
use ygg_utils::harness::HarnessReaders;

/// Reads `handle` through its registered reader and saves the imported session into `store`.
pub fn import_session(
    store: &mut impl GraphStore,
    readers: &HarnessReaders,
    handle: &SessionHandle,
) -> Result<SessionId, HarnessReaderError>;
```

## `ygg-headless`: `workspace/workspace/entry.rs` (renamed from `ygg-local`'s `local_workspace`)

```rust
use ygg_domain::graph::{Graph, GraphError, Session, SessionId, Turn};
use ygg_domain::harness::{DiscoveredSessions, HarnessReaderError, SessionHandle};
use ygg_memory_store::store::MemoryGraphStore;
use ygg_utils::harness::HarnessReaders;

/// Headless Yggdrasil SDK: usages bound to the store and registered harness readers.
pub struct Workspace {
    store: MemoryGraphStore,
    readers: HarnessReaders,
}

impl Default for Workspace {
    /// Wires the in-memory store with the built-in harness readers.
    fn default() -> Self;
}

impl Workspace {
    /// Builds a workspace with an explicit reader registry (for tests and custom UIs).
    pub fn with_readers(readers: HarnessReaders) -> Self;
    /// Discovers sessions across all registered harnesses.
    pub fn discover_sessions(&self) -> Result<DiscoveredSessions, HarnessReaderError>;
    /// Reads and imports `handle` into the workspace graph, returning its assigned `SessionId`.
    pub fn import_session(&mut self, handle: &SessionHandle) -> Result<SessionId, HarnessReaderError>;
    /// Opens a session, or a fork when it names `forked_from`.
    pub fn open_session(&mut self, session: Session) -> Result<(), GraphError>;
    /// Records a turn at the end of `session`.
    pub fn record_turn(&mut self, session: SessionId, turn: Turn) -> Result<(), GraphError>;
    /// Returns the current graph snapshot.
    pub fn graph(&self) -> Graph;
}
```
