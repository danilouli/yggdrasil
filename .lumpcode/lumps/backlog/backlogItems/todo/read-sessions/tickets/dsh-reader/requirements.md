# Requirements: dsh reader

| Field | Value |
| --- | --- |
| **Backlog** | priority **40** · type **feature** (ticket 4 of [read-sessions](../../requirements.md)) |
| **Status** | Pending implementation |
| **Depends on** | `harness-port-and-cli` |
| **Crates** | `ygg-dsh-transcript` (new, `drivers`), `ygg-dsh` (new, `injectables`), `ygg-headless` (`operators`). |

## Problem statement and motivation

With `HarnessReader`, `HarnessReaders`, and the agent CLI wired in ticket 2, Yggdrasil needs its second real harness adapter — for DeepSeek Harness (`dsh`) v4 logs — so both Claude Code and dsh sessions appear side by side behind one port in `ygg sessions` and `ygg show`, proving the port stays harness-agnostic.

## Goals

- Pin `zstd` in workspace `Cargo.toml` (and ensure `"crates/drivers/*"` is present in `[workspace] members` if `claude-code-reader` has not landed yet).
- Build `ygg-dsh-transcript` (`drivers`) to scan `$DSH_HOME/sessions` (default `~/.dsh/sessions`) and parse dsh v4 Zstandard-compressed and uncompressed JSONL session logs into raw driver structs (no `ygg-domain` types).
- Build `ygg-dsh` (`injectables`) implementing `HarnessReader` for `Harness::Dsh` on top of `ygg-dsh-transcript`.
- Register `DshReader::default()` in `ygg-headless::Workspace::default()`.

## Non-goals

- Supporting historical dsh transcript versions `v0`–`v3` or future versions `v5+` (refused clearly with `UnsupportedFormat` / scan warning).
- Reading subagent sessions (`parentSession` set or `origin == "subagent"`).
- Extracting `reasoning`, `tool-call`, `tool/result`, `image`, `file`, `assistant/attempt`, or Layer 2 `seq` spans (`keep-turn-details`).
- Detecting copied-prefix forks via `isSeeded` / `session/end-seed` (`link-forks`).

## Proposed behavior and UX

Shared port contracts are in [../../types.md](../../types.md); driver and adapter types are in [types.md](types.md). Verified dsh v4 format facts are recorded in [memo.md](memo.md).

### Discovery (`list_sessions`)

- Root directory: `$DSH_HOME/sessions` when `DSH_HOME` is set and non-empty, otherwise `$HOME/.dsh/sessions` (configurable via `DshReader::new(root: PathBuf)` for tests and custom locations).
- If the root directory does not exist, returns empty `Ok(DiscoveredSessions::default())`.
- Scans `<root>/<project-dir>/<session-dir>/` (two directory levels under `root`):
  - Inside each `<session-dir>`, identifies canonical session files matching `session.jsonl`, `session.jsonl.zstd`, `session.v<N>.jsonl`, or `session.v<N>.jsonl.zstd` (where `session.jsonl*` is version `0`).
  - Selects the **numerically highest generation** (if both `.jsonl.zstd` and `.jsonl` exist at the same version, prefers `.jsonl.zstd`). Ignores directories with no canonical session file (such as lock-only or empty folders).
  - If the selected generation version is not `4` (e.g. `v0`–`v3` or `v5+`), records a `HarnessReaderWarning` naming the file path and unsupported version and skips it without aborting other sessions.
  - Decodes **only the header line** (first Zstandard frame for `.zstd`, first line for plain `.jsonl` — never decompresses event frames during discovery):
    - Expects JSON with `type == "session"` and `version == 4`; otherwise records a `HarnessReaderWarning` and skips it.
    - If `parentSession` is `Some(_)` or `origin == Some("subagent")`, skips the session silently (subagent).
    - If `cwd` is absent or empty (e.g. `_no-cwd`), records a `HarnessReaderWarning` and skips it.
    - Otherwise emits `SessionHandle { harness: Harness::Dsh, native_id: header.id, project: PathBuf::from(cwd) }`.
  - Any per-file I/O, corrupt Zstandard header frame, or invalid JSON header records a `HarnessReaderWarning` without aborting sibling sessions.

### Reading one session (`read_session`)

- Locates the session directory whose highest canonical generation matches `handle.native_id` and `handle.project` (failing with `HarnessReaderError::NotFound` if absent).
- If the highest canonical generation is not `v4`, or the header does not have `type == "session"` and `version == 4`, returns `Err(HarnessReaderError::UnsupportedFormat { harness: Harness::Dsh, detail })`.
- Decodes the full stream sequentially after the header (never writes or acquires `session.lock`):
  - **Concatenated Zstandard frames (`.jsonl.zstd`):** decodes frame by frame across the entire file.
  - **Truncated tail on a live session:** an incomplete final raw JSON line (plain `.jsonl`) or a torn final Zstandard frame (`.jsonl.zstd`) at EOF ends cleanly — every complete JSONL event decoded before the cut-off is kept.
  - **Mid-file corruption:** malformed JSON on a non-final line or a corrupt committed Zstandard frame before EOF returns `Err(HarnessReaderError::Io { harness: Harness::Dsh, detail })`.
- **Turn extraction:**
  - `type == "turn/start"` opens a new turn accumulator.
  - `type == "user/message"` inside an open turn: only accepted when `surfaceOp == "append"` AND `data.source.kind == "user"`. Extracts every `ContentBlock` in `data.content` with `type == "text"` and appends non-empty `text` values (joined by `\n\n` if multiple appear in one turn). All other `source.kind` values (`runtime-context`, `skill-catalog`, `compact-checkpoint`, `goal`, `hooks-*`, etc.) and `surfaceOp: { op: "replace", ... }` compaction replacements are ignored.
  - `type == "assistant/message"` inside an open turn: only accepted when `surfaceOp == "append"`. Extracts every `ContentBlock` in `data.message.content` with `type == "text"` (ignoring `reasoning`, `tool-call`, `image`, `file`, etc.) and appends non-empty `text` values across all steps of the turn (joined by `\n\n`).
  - `type == "turn/end"` closes the open turn and emits a `RawDshTurn` if a user prompt was collected (turns with no user prompt, such as empty/cancelled turns, are omitted).
  - If EOF (including a truncated live tail) arrives while a turn is open and already has a user prompt, emits that in-progress turn with whatever reply text was collected so far (`""` if none yet).
  - All other event types (`step/*`, `tool/*`, `assistant/attempt`, `request/*`, `compaction/*`, `system/message`, `developer/message`, unknown/plugin types) are skipped silently.

## Technical approach

1. **Workspace `Cargo.toml`:** pin `zstd` in `[workspace.dependencies]`, ensure `"crates/drivers/*"` is in `[workspace] members`, and add `ygg-dsh-transcript` and `ygg-dsh` to `[workspace.dependencies]`.
2. **`crates/drivers/dsh-transcript` (`ygg-dsh-transcript`, `drivers`):**
   - Domain `transcript` with file atoms (`raw_session_type.rs`, `driver_error_type.rs`) and two logic atoms:
     - `scan_sessions`: walks `<root>/*/*/`, selects highest generation, peeks header frame/line only, filters subagents, collects raw handles and warnings.
     - `read_session`: decodes plain or multi-frame Zstd v4 stream, handles truncated trailing line/frame, and extracts turns via `turn/start`..`turn/end`, `user/message` (`source.kind == "user"`), and `assistant/message`.
   - Dependencies: `serde`, `serde_json`, `zstd` (no `ygg-domain`).
3. **`crates/injectables/dsh` (`ygg-dsh`, `injectables`):**
   - Domain `reader` with one logic atom `dsh_reader` (`DshReader`) implementing `HarnessReader` for `Harness::Dsh`, translating driver structs/errors (including `UnsupportedFormat`) into `ygg-domain::harness` types and resolving `$DSH_HOME/sessions` / `$HOME/.dsh/sessions`.
   - Dependencies: `ygg-domain`, `ygg-dsh-transcript` (zero external crates).
4. **`crates/operators/headless` (`ygg-headless`, `operators`):**
   - Depend on `ygg-dsh`; register `DshReader::default()` inside `Workspace::default()`.

## Testing strategy

- **Synthetic fixtures only:** every test builds temporary directories with synthetic plain JSONL and multi-frame Zstandard-compressed fixtures (using `zstd::stream::encode_all` in test helpers to build real concatenated frames) — never copying real user sessions.
- **Driver unit tests (`ygg-dsh-transcript`, 100% line & region coverage):**
  - `scan_sessions`: missing root returns empty; reads both `.v4.jsonl.zstd` (multi-frame, verifying only frame 1 is needed) and uncompressed `.v4.jsonl`; selects highest generation when `v3` and `v4` coexist; emits warning for `v0`–`v3` or `v5+` only folders; skips subagents (`parentSession` or `origin == "subagent"`); emits warning for corrupt header or missing `cwd` without aborting sibling sessions.
  - `read_session`: multi-turn session with multi-step `assistant/message` text blocks joined by `\n\n`; ignores `reasoning`/`tool-call` blocks, `assistant/attempt`, compaction `surfaceOp: { op: "replace" }`, and non-`"user"` `user/message` sources (`runtime-context`, `skill-catalog`, `compact-checkpoint`); emits open in-progress turn at EOF with empty reply; tolerates truncated trailing raw line and torn final Zstd frame; rejects `v0`–`v3` / bad header with `UnsupportedFormat`; rejects mid-file corrupt JSON or corrupt committed Zstd frame with `Io`; returns `NotFound` for missing file.
- **Injectable unit & scenario tests (`ygg-dsh`):**
  - `dsh_reader`: maps handles, turns, warnings, `NotFound`, `UnsupportedFormat`, and `Io` into `ygg-domain::harness` types; verifies `$DSH_HOME` override and default root resolution.
  - Scenario `dsh_scans_and_reads_synthetic_zstd_and_plain_sessions`: full `list_sessions` → `read_session` round trip over compressed and plain fixtures through `HarnessReader`.
- **Operator test (`ygg-headless`):**
  - Verify `Workspace::default()` registers both `Harness::ClaudeCode` (if present) and `Harness::Dsh`.

## Acceptance criteria

- Running `ygg sessions --harness dsh` against real `~/.dsh/sessions/` discovers top-level v4 sessions across projects, skips subagents, reports any `v0`–`v3` files as warnings, and finishes without decoding event frames.
- Running `ygg show dsh:<id>` prints every turn's complete prompt and reply (and `--json` emits valid `ShowOutputDto`) without modifying any file under `~/.dsh/`.
- `ygg-dsh-transcript` has zero dependency on `ygg-domain`, and `ygg-dsh` has zero external crate dependencies (verified by bloup).
- `npm run check` passes across the workspace.
