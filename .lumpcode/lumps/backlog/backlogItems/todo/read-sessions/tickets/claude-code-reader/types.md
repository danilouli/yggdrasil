# Types: Claude Code reader

Shared port types live in [../../types.md](../../types.md).
This file holds driver records (`ygg-claude-transcript`) and the injectable reader (`ygg-claude-code`).

## `ygg-claude-transcript`: `transcript/raw_session_type.rs` (new)

```rust
use std::path::PathBuf;

/// Raw pointer to one top-level Claude Code session file found during a directory scan.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RawClaudeHandle {
    pub session_id: String,
    pub cwd: PathBuf,
    pub file: PathBuf,
}

/// Non-fatal issue met while scanning a Claude Code `.jsonl` file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RawScanWarning {
    pub path: PathBuf,
    pub detail: String,
}

/// Result of scanning a Claude Code `projects/` root directory.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RawScanResult {
    pub handles: Vec<RawClaudeHandle>,
    pub warnings: Vec<RawScanWarning>,
}

/// One extracted prompt/reply text pair from a Claude Code JSONL file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RawClaudeTurn {
    pub prompt: String,
    pub reply: String,
}
```

## `ygg-claude-transcript`: `transcript/driver_error_type.rs` (new)

```rust
/// Why reading Claude Code files failed at the driver layer (no domain types).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ClaudeDriverError {
    NotFound(String),
    Io(String),
}
```

## `ygg-claude-transcript`: `transcript/scan_sessions/entry.rs` (new)

```rust
use std::path::Path;

use crate::domains::transcript::{ClaudeDriverError, RawScanResult};

/// Scans `<root>/*/*.jsonl` (skipping nested folders such as `subagents/`), peeking each file
/// only until the first `cwd` field. A missing `root` returns an empty [`RawScanResult`].
pub fn scan_sessions(root: &Path) -> Result<RawScanResult, ClaudeDriverError>;
```

## `ygg-claude-transcript`: `transcript/read_session/entry.rs` (new)

```rust
use std::path::Path;

use crate::domains::transcript::{ClaudeDriverError, RawClaudeTurn};

/// Parses every top-level prompt/reply turn from one Claude Code `.jsonl` file in file order.
/// A truncated final line at EOF ends cleanly; mid-file corrupt JSON returns [`ClaudeDriverError::Io`].
pub fn read_session(file: &Path) -> Result<Vec<RawClaudeTurn>, ClaudeDriverError>;
```

## `ygg-claude-code`: `reader/claude_code_reader/entry.rs` (new)

```rust
use std::path::PathBuf;

use ygg_domain::harness::HarnessReader;

/// Injectable [`HarnessReader`] reading Claude Code sessions from `<root>` (`~/.claude/projects` by default).
#[derive(Clone, Debug)]
pub struct ClaudeCodeReader {
    root: PathBuf,
}

impl Default for ClaudeCodeReader {
    /// Targets `$HOME/.claude/projects`.
    fn default() -> Self;
}

impl ClaudeCodeReader {
    /// Targets an explicit projects directory (for tests and custom installations).
    pub fn new(root: PathBuf) -> Self;
}

impl HarnessReader for ClaudeCodeReader { /* ... */ }
```
