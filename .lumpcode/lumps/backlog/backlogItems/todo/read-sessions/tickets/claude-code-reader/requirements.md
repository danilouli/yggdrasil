# Requirements: Claude Code reader

| Field | Value |
| --- | --- |
| **Backlog** | priority **30** · type **feature** (ticket 3 of [read-sessions](../../requirements.md)) |
| **Status** | Pending implementation |
| **Depends on** | `harness-port-and-cli` |
| **Crates** | `ygg-claude-transcript` (new, `drivers`), `ygg-claude-code` (new, `injectables`), `ygg-headless` (`operators`). |

## Problem statement and motivation

With `HarnessReader`, `HarnessReaders`, and the agent CLI wired in ticket 2, Yggdrasil needs its first real harness adapter so `ygg sessions` and `ygg show` discover and read real Claude Code sessions from `~/.claude/projects/` without ever writing to them.

## Goals

- Add `"crates/drivers/*"` to workspace `Cargo.toml`.
- Build `ygg-claude-transcript` (`drivers`) to scan `~/.claude/projects/*/*.jsonl` and parse Claude Code JSONL transcripts into raw driver structs (no `ygg-domain` types).
- Build `ygg-claude-code` (`injectables`) implementing `HarnessReader` for `Harness::ClaudeCode` on top of `ygg-claude-transcript`.
- Register `ClaudeCodeReader::default()` in `ygg-headless::Workspace::default()`.

## Non-goals

- Reading subagent files under `<project>/<session-id>/subagents/` (skipped cleanly).
- Extracting `thinking`, `tool_use`, `tool_result`, non-text prompt attachments, or Layer 2 UUID/line spans (`keep-turn-details`).
- Reconstructing `parentUuid` trees or linking `derived-from` / `continued-in` forks (`link-forks`).

## Proposed behavior and UX

Shared port contracts are in [../../types.md](../../types.md); driver and adapter types are in [types.md](types.md).

### Discovery (`list_sessions`)

- Root directory: `$HOME/.claude/projects` by default (configurable via `ClaudeCodeReader::new(root: PathBuf)` for tests and custom locations).
- If the root directory does not exist, returns empty `Ok(DiscoveredSessions::default())`.
- Scans one directory level under `root` (`<root>/<project-dir>/*.jsonl`):
  - Only top-level `*.jsonl` files inside each `<project-dir>` are inspected; nested folders such as `subagents/` are never traversed.
  - `native_id` is the file stem (`<session-id>`).
  - Peeks lines sequentially until the first JSON line with a non-empty string `cwd` field; stops reading immediately once `cwd` is found (does not decode the rest of the file).
  - If a `.jsonl` file cannot be opened, contains only invalid JSON, or has no `cwd` field, skips it and appends a `HarnessReaderWarning` with the file path and reason; never aborts scanning other files.

### Reading one session (`read_session`)

- Locates `<native_id>.jsonl` across `<root>/*/` (matching the file whose `cwd` equals `handle.project`, or failing with `HarnessReaderError::NotFound` if absent).
- Reads lines in **file order** (never writes or locks the file):
  - **Truncated trailing line:** if the final line at EOF is incomplete JSON (no valid parse on the last line), stops cleanly and returns all turns parsed before it.
  - **Mid-file malformed JSON:** returns `Err(HarnessReaderError::Io { harness: Harness::ClaudeCode, detail })`.
  - **Unknown line types** (bookkeeping lines, ~30+ known and future types): skipped silently.
  - **Sidechains:** lines with `isSidechain == true` are skipped.
  - **Prompts:** a line with `type == "user"`, `isMeta != true`, and `isSidechain != true` whose `message.content` contains user text:
    - If `message.content` is a JSON string, uses it directly (if non-empty).
    - If `message.content` is a JSON array of blocks, collects `text` from blocks with `type == "text"` and joins non-empty texts with `\n\n`. Lines carrying only `tool_result` (or non-text blocks) are not prompts and are skipped.
  - **Replies:** a line with `type == "assistant"` and `isSidechain != true` whose `message.content` array contains blocks with `type == "text"` (ignoring `thinking`, `tool_use`, and other block types).
  - **Grouping replies into turns:**
    - When a prompt carries a `promptId`, assistant text blocks carrying that same `promptId` append to that turn's reply (joined with `\n\n`).
    - When `promptId` is absent (older Claude Code versions), assistant text blocks attach to the most recent open turn until the next prompt.
    - Assistant lines appearing before any prompt are ignored.
    - A prompt with no assistant text yet (live or aborted turn) still yields a turn with an empty reply (`""`).

## Technical approach

1. **Workspace `Cargo.toml`:** add `"crates/drivers/*"` to `[workspace] members`, and add `ygg-claude-transcript` and `ygg-claude-code` to `[workspace.dependencies]`.
2. **`crates/drivers/claude-transcript` (`ygg-claude-transcript`, `drivers`):**
   - Domain `transcript` with file atoms for raw types (`raw_session_type.rs`, `driver_error_type.rs`) and two logic atoms:
     - `scan_sessions`: walks `<root>/*/*.jsonl`, peeks `cwd`, collects raw handles and per-file warnings.
     - `read_session`: parses one `.jsonl` file in file order applying the prompt/reply/`promptId`/truncated-tail rules above.
   - Dependencies: `serde`, `serde_json` (no `ygg-domain`).
3. **`crates/injectables/claude-code` (`ygg-claude-code`, `injectables`):**
   - Domain `reader` with one logic atom `claude_code_reader` (`ClaudeCodeReader`) implementing `HarnessReader` for `Harness::ClaudeCode`, translating driver structs/errors into `ygg-domain::harness` types and resolving default root `$HOME/.claude/projects`.
   - Dependencies: `ygg-domain`, `ygg-claude-transcript` (zero external crates).
4. **`crates/operators/headless` (`ygg-headless`, `operators`):**
   - Depend on `ygg-claude-code`; register `ClaudeCodeReader::default()` inside `Workspace::default()`.

## Testing strategy

- **Synthetic fixtures only:** every test creates temporary directories under `std::env::temp_dir()` (cleaned up via drop or unique dirs) with hand-crafted minimal JSONL lines — never copying real user transcripts.
- **Driver unit tests (`ygg-claude-transcript`, 100% line & region coverage):**
  - `scan_sessions`: missing root returns empty; multiple project dirs return handles with `cwd` peeked without reading whole file; `subagents/*.jsonl` ignored; file with no `cwd` or corrupt header produces a warning without aborting sibling files.
  - `read_session`: string prompt + array prompt; `isMeta: true`, `isSidechain: true`, and `tool_result`-only user lines skipped; unknown bookkeeping line types skipped; multi-line assistant `text` blocks grouped by `promptId` (and fallback without `promptId`) ignoring `thinking` and `tool_use`; live prompt with empty reply; truncated final JSON line at EOF tolerated cleanly; mid-file corrupt JSON returns error; missing file returns not-found error.
- **Injectable unit & scenario tests (`ygg-claude-code`):**
  - `claude_code_reader`: maps handles, turns, warnings, `NotFound`, and `Io` errors into `ygg-domain::harness` types; `default()` resolves root without panicking.
  - Scenario `claude_code_scans_and_reads_synthetic_project`: full `list_sessions` → `read_session` round trip through `HarnessReader`.
- **Operator test (`ygg-headless`):**
  - Verify `Workspace::default()` has a registered `Harness::ClaudeCode` reader.

## Acceptance criteria

- Running `ygg sessions --harness claude` against real `~/.claude/projects/` discovers top-level sessions across projects, skips `subagents/`, and finishes without decoding full transcripts.
- Running `ygg show claude:<id>` prints every turn's complete prompt and reply (and `--json` emits valid `ShowOutputDto`) without modifying any file under `~/.claude/`.
- `ygg-claude-transcript` has zero dependency on `ygg-domain`, and `ygg-claude-code` has zero external crate dependencies (verified by bloup).
- `npm run check` passes across the workspace.
