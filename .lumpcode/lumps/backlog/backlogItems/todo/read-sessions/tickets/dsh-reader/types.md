# Types: dsh reader

Shared port types live in [../../types.md](../../types.md).
This file holds driver records (`ygg-dsh-transcript`) and the injectable reader (`ygg-dsh`).

## `ygg-dsh-transcript`: `transcript/raw_session_type.rs` (new)

```rust
use std::path::PathBuf;

/// Raw pointer to one top-level dsh v4 session file found during a directory scan.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RawDshHandle {
    pub session_id: String,
    pub cwd: PathBuf,
    pub file: PathBuf,
}

/// Non-fatal issue met while scanning a dsh session directory.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RawDshScanWarning {
    pub path: PathBuf,
    pub detail: String,
}

/// Result of scanning a dsh `sessions/` root directory.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RawDshScanResult {
    pub handles: Vec<RawDshHandle>,
    pub warnings: Vec<RawDshScanWarning>,
}

/// One extracted prompt/reply text pair from a dsh v4 session log.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RawDshTurn {
    pub prompt: String,
    pub reply: String,
}
```

## `ygg-dsh-transcript`: `transcript/driver_error_type.rs` (new)

```rust
/// Why reading dsh files failed at the driver layer (no domain types).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DshDriverError {
    NotFound(String),
    UnsupportedFormat(String),
    Io(String),
}
```

## `ygg-dsh-transcript`: `transcript/scan_sessions/entry.rs` (new)

```rust
use std::path::Path;

use crate::domains::transcript::{DshDriverError, RawDshScanResult};

/// Scans `<root>/*/*/`, selects the highest canonical generation, decodes only the header
/// line/frame, skips subagents, and collects handles plus warnings for unsupported or broken files.
/// A missing `root` returns an empty [`RawDshScanResult`].
pub fn scan_sessions(root: &Path) -> Result<RawDshScanResult, DshDriverError>;
```

## `ygg-dsh-transcript`: `transcript/read_session/entry.rs` (new)

```rust
use std::path::Path;

use crate::domains::transcript::{DshDriverError, RawDshTurn};

/// Parses every turn from one dsh v4 `.jsonl` or `.jsonl.zstd` file.
/// Refuses non-v4 headers with [`DshDriverError::UnsupportedFormat`]; ends cleanly on a
/// truncated trailing raw line or torn final Zstandard frame at EOF.
pub fn read_session(file: &Path) -> Result<Vec<RawDshTurn>, DshDriverError>;
```

## `ygg-dsh`: `reader/dsh_reader/entry.rs` (new)

```rust
use std::path::PathBuf;

use ygg_domain::harness::HarnessReader;

/// Injectable [`HarnessReader`] reading dsh v4 sessions from `<root>` (`$DSH_HOME/sessions` or `~/.dsh/sessions`).
#[derive(Clone, Debug)]
pub struct DshReader {
    root: PathBuf,
}

impl Default for DshReader {
    /// Targets `$DSH_HOME/sessions` when `DSH_HOME` is non-empty, else `$HOME/.dsh/sessions`.
    fn default() -> Self;
}

impl DshReader {
    /// Targets an explicit sessions directory (for tests and custom installations).
    pub fn new(root: PathBuf) -> Self;
}

impl HarnessReader for DshReader { /* ... */ }
```
