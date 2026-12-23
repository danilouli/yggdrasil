# Requirements: Read sessions

| Field | Value |
| --- | --- |
| **Backlog** | priority **10** · type **feature** |
| **Status** | Pending implementation (4 tickets) |
| **Depends on** | none |
| **Crates** | `ygg-domain` (`core/domain`), `ygg-utils` (`core/utils`), `ygg-usages` (`core/usages`), `ygg-claude-transcript` & `ygg-dsh-transcript` (`drivers`), `ygg-claude-code` & `ygg-dsh` (`injectables`), `ygg-headless` (renamed from `ygg-local`, `operators`), `ygg-cli` (`apps`), `ygg-testkit` (`tools`). Unchanged: `ygg-extensions`, `ygg-memory-store`, `ygg-desktop`. |

## Problem statement and motivation

Yggdrasil is an Agentic Development Environment (ADE) split into three layers:

1. **Headless Rust SDK (`ygg-headless`)** — all headless graph, harness and storage machinery, zero rendering, consumed by every UI and tool.
2. **Desktop ADE (`ygg-desktop`)** — the visual graph workspace, extensible with custom UIs built on the same headless SDK.
3. **Agent-facing CLI (`ygg`)** — structured, progressive, lossless CLI on top of `ygg-headless` so agents and scripts can inspect and drive Yggdrasil reliably.

Today, `ygg` only prints a hardcoded demo graph, `ygg-domain` models `Cursor` (which will not be added) instead of `Dsh`, and no harness adapter exists. Real sessions on disk span hundreds of megabytes across many projects (656 MB across 191 Claude Code files and 75 MB decoded across 28 dsh sessions on one machine; see [memo.md](memo.md)). Decoding every transcript up front would stall a multi-project ADE and flood an agent's context window, while silently truncating turns would break lossless inspection.

## Goals

- Establish the three-layer architecture in code and docs (`ygg-headless`, `ygg-desktop`, agent-first `ygg`), dropping `Harness::Cursor` and adding `Harness::Dsh`.
- Prepare Layer 1 turn and project types (`Prompt { content }`, `Reply { content }`, `Project { id, path }` on `Graph`) so future items (`keep-turn-details`, `link-forks`, `persist-the-graph`) extend them additively.
- Define one read-only harness port (`HarnessReader`) with two-step access — cheap discovery (`list_sessions`) across all projects and on-demand lossless reading (`read_session`) — plus one registry (`HarnessReaders`) that enforces at most one reader per `Harness` and owns reader lookup.
- Read real top-level sessions from Claude Code and dsh v4 behind `HarnessReader`, never writing to harness files.
- Replace the hardcoded CLI demo with progressive, lossless agent-ready commands: `ygg sessions` and `ygg show`.

## Non-goals

- Writing, mounting, unmounting or deleting harness files (`mount-sessions`).
- Linking forked sessions or deduplicating shared prefixes (`link-forks`).
- Capturing tool calls, thinking blocks, non-text prompt attachments (images, links) or Layer 2 native turn locators (`keep-turn-details`).
- Persisting the graph to SQLite across CLI runs (`persist-the-graph`).
- Reading subagent sessions (skipped cleanly in both adapters; parked in `keep/read-subagents/`).
- Supporting older dsh transcript formats `v0`–`v3` (refused with a clear error/warning).
- Drawing sessions in `ygg-desktop` (`show-the-graph`).

## Proposed behavior and UX

All Rust types, port traits, error enums and public atom signatures live in [types.md](types.md).

### Two-step multi-project reading

1. **Discover (`list_sessions`):** Scans every registered harness across all projects using only directory layout and header peeks (no full transcript decoding). Returns `DiscoveredSessions { sessions, warnings }`:
   - A missing harness directory (e.g. `~/.dsh/sessions` absent) returns empty `sessions` and `warnings` (`Ok`), never an error.
   - A single unreadable, corrupt or unsupported (`dsh` `v0`–`v3`) file is recorded in `warnings` and skipped so the remaining sessions still load.
   - Subagent sessions (`subagents/` in Claude Code, `parentSession.is_some()` in dsh) are skipped without warning.
2. **Read & import (`read_session` / `import_session`):** Reads one `SessionHandle` in full, extracts every turn's full `Prompt { content }` and `Reply { content }` with no truncation, registers or reuses its `Project` in `Graph`, and inserts the `Session` (`Mount::Mounted`, `forked_from: None`, sequential `SessionId` and `TurnId`s `1..=n`, `Turn::commit: None`).
   - A truncated trailing JSON line (Claude Code) or trailing Zstd frame (dsh) while the harness is mid-write is treated as clean EOF: every complete turn parsed before the cut-off is returned.
   - An in-progress turn (prompt sent, no assistant text yet) is kept with an empty `Reply { content: "" }`.
   - Unknown line or event types are skipped silently.

### CLI (`ygg`)

```text
ygg sessions [--project <dir>] [--harness claude|dsh] [--json]
ygg show <harness>:<native-id> [--json]
```

- Harness tokens in CLI flags and session keys are `claude` (`Harness::ClaudeCode`) and `dsh` (`Harness::Dsh`).
- `ygg sessions` prints discovered handles across all projects (or filtered by `--project` / `--harness`), never decoding full turn bodies:
  ```text
  claude:a1b2c3  /Users/me/Projects/Yggdrasil
  dsh:f9e8d7     /Users/me/Projects/Yggdrasil
  ```
- `ygg show claude:a1b2c3` discovers the matching handle, imports it into `Workspace`, and prints every turn's **complete** prompt and reply with no truncation:
  ```text
  session claude:a1b2c3 (Claude Code, /Users/me/Projects/Yggdrasil)
    #1 prompt:
      Fix the flaky coverage script
    #1 reply:
      I checked coverage.ts and fixed the path filter.
  ```
- `--json` emits structured JSON on stdout (`{ "sessions": [...], "warnings": [...] }` for `sessions`; `{ "handle": {...}, "session_id": ..., "turns": [...] }` for `show`).
- Non-fatal scan warnings go to stderr in text mode and into `"warnings"` in `--json` mode.

### Error mapping

| Error (`HarnessReaderError`) | When it happens |
| --- | --- |
| `DuplicateReader(harness)` | `HarnessReaders::register` receives a second reader for the same `Harness`. |
| `NoReader(harness)` | `HarnessReaders::get` / `import_session` asks for a `Harness` with no registered reader. |
| `NotFound { harness, native_id }` | `read_session` or `ygg show` cannot find that session on disk. |
| `UnsupportedFormat { harness, detail }` | `read_session` targets an unsupported format version (such as dsh `v0`–`v3`) or invalid header. |
| `Io { harness, detail }` | Unrecoverable filesystem or malformed mid-file error when reading the target root or session. |

## Technical approach

### Crate layout and external dependencies

Per `.bloup/families.ts`, `core/*`, `injectables` and `operators` take no external crates, while `drivers` and `apps` may use external crates pinned in workspace `Cargo.toml` (which also gains `"crates/drivers/*"` in `[workspace] members`):

| Crate | Family | External crates | Role |
| --- | --- | --- | --- |
| `crates/core/domain` (`ygg-domain`) | `core/domain` | none | `Harness`, `Prompt`, `Reply`, `Project`, `Graph`, `HarnessReader` port & types |
| `crates/core/utils` (`ygg-utils`) | `core/utils` | none | `harness::HarnessReaders` registry; `graph::ingest_session` pure graph insertion |
| `crates/core/usages` (`ygg-usages`) | `core/usages` | none | `ingestion::discover_sessions`, `ingestion::import_session` |
| `crates/drivers/claude-transcript` (`ygg-claude-transcript`) | `drivers` | `serde`, `serde_json` | Raw Claude Code JSONL directory scan & turn parsing (no domain types) |
| `crates/drivers/dsh-transcript` (`ygg-dsh-transcript`) | `drivers` | `serde`, `serde_json`, `zstd` | Raw dsh v4 JSONL/Zstd directory scan & turn parsing (no domain types) |
| `crates/injectables/claude-code` (`ygg-claude-code`) | `injectables` | none | `ClaudeCodeReader` implementing `HarnessReader` |
| `crates/injectables/dsh` (`ygg-dsh`) | `injectables` | none | `DshReader` implementing `HarnessReader` |
| `crates/operators/headless` (`ygg-headless`, renamed from `ygg-local`) | `operators` | none | `Workspace` wiring `MemoryGraphStore` + `HarnessReaders` (`ClaudeCodeReader`, `DshReader`) |
| `crates/apps/cli` (`ygg-cli`) | `apps` | `clap`, `serde`, `serde_json` | Agent-facing `ygg` CLI and wire JSON DTOs (decoupled from `ygg-domain`) |

### Port vs adapter boundary and canonical owners

- **Port (`ygg-domain::harness::HarnessReader`):** harness-agnostic discovery and full-session reading only; nothing of JSONL, Zstd, `promptId`, `isMeta`, `seq`, or disk paths leaks into core.
- **Registry invariant & lookup owner:** `ygg-utils::harness::HarnessReaders` is the sole owner of duplicate-reader rejection and `Harness` → `&dyn HarnessReader` routing. No usage or operator reimplements reader lookup.
- **Graph ID & project allocation owner:** `ygg-utils::graph::ingest_session` is the sole owner of finding/creating `Project` by path and assigning sequential `SessionId` and `TurnId`s for imported sessions.
- **Claude Code adapter (`ygg-claude-transcript` + `ygg-claude-code`):** owns `~/.claude/projects/` root resolution, top-level `.jsonl` scanning (skipping `subagents/`), header `cwd` peeking, `isMeta` / `isSidechain` / `tool_result` filtering, `promptId` grouping (with sequential fallback), file-order handling of `parentUuid` trees, and truncated-tail EOF handling.
- **dsh adapter (`ygg-dsh-transcript` + `ygg-dsh`):** owns `$DSH_HOME` / `~/.dsh/sessions/` root resolution, Zstd + plain JSONL v4 decoding, header-only discovery, `parentSession` subagent skipping, `v0`–`v3` refusal/warnings, `turn/start`..`turn/end` boundaries, `user/message` `source` filtering, and truncated Zstd frame EOF handling.

## Testing strategy

- **No private transcripts in the repo:** all driver and injectable tests use tiny synthetic fixtures built in temporary directories (never real `~/.claude` or `~/.dsh` files).
- **Unit tests (`unit_test.rs`):** 100% line and region coverage for every new logic atom (`harness_readers`, `ingest_session`, `discover_sessions`, `import_session`, driver scanners/parsers, injectable adapters, `Workspace`, CLI parsers/renderers), including every error variant and truncated-tail path.
- **Integration scenarios (`scenarios.yml` + `int_test.rs`):**
  - `ygg-utils::harness`: registering readers, rejecting duplicates, looking up missing harnesses.
  - `ygg-usages::ingestion`: discovering across multiple fake harnesses with mixed warnings and importing one session into `Graph` with project reuse.
  - `ygg-headless::workspace`: `Workspace::with_readers` end-to-end discovery and import.
  - `ygg-claude-code` & `ygg-dsh`: full scan → read round trips against synthetic fixture directories (including live truncated tails, subagents, unknown records, and v0–v3 warnings).
  - `ygg-cli`: `ygg sessions` and `ygg show` in text and `--json` modes against injected fake readers.
- **Properties (`properties.yml`):**
  - `ygg-utils::graph::ingest_session`: proptest property that ingesting any sequence of `HarnessSession`s produces unique `SessionId`s, unique `ProjectId`s with one `Project` per distinct path, and `turns.len()` matching the input turns.
- **Existing tests & proofs updated in ticket 1:** `ygg-testkit`, `ygg-utils` tests and `append_turn/proof.rs`, `ygg-usages` recording tests, `ygg-memory-store` tests, `ygg-headless` workspace tests, and `ygg-cli` overview tests updated for `Dsh`, `Prompt`/`Reply`, `Project` on `Graph`, and `ygg-headless`.

## Docs updates

- [DESIGN.md](../../../../../DESIGN.md): document the three-layer split (`ygg-headless` Rust SDK → `ygg-desktop` extensible ADE + `ygg` agent-first CLI), and drop Cursor references.
- [ARCHITECTURE.md](../../../../../ARCHITECTURE.md): update `operators/*` table entry from `ygg-local` to `ygg-headless`, note `ygg-cli`'s role as an agent-facing CLI, and drop Cursor examples.
- `.agents/memory/testing.md`: update `LocalWorkspace` / `operators/local` reference to `Workspace` / `operators/headless`.
- `crates/apps/cli/src/main.rs`: update crate doc from temporary demo to agent-facing CLI.

## Tickets

| Order | Ticket | Delivers | Depth |
| --- | --- | --- | --- |
| 1 | [prepare-headless-model](tickets/prepare-headless-model/desc.yml) | Rename `ygg-local` → `ygg-headless` (`Workspace`), drop `Cursor`, add `Dsh`, wrap `Prompt`/`Reply`, add `Project` on `Graph`, update docs and existing tests | Specified |
| 2 | [harness-port-and-cli](tickets/harness-port-and-cli/desc.yml) | `HarnessReader` port, `HarnessReaders` registry, `ingest_session`, `discover_sessions` + `import_session`, `Workspace` wiring, and `ygg sessions` / `ygg show` (`--project`, `--harness`, `--json`) | Specified |
| 3 | [claude-code-reader](tickets/claude-code-reader/desc.yml) | `ygg-claude-transcript` driver + `ygg-claude-code` injectable registered in `Workspace::default()`, making real Claude Code sessions live in `ygg` | Specified |
| 4 | [dsh-reader](tickets/dsh-reader/desc.yml) | `ygg-dsh-transcript` driver + `ygg-dsh` injectable registered in `Workspace::default()`, making real dsh v4 sessions live alongside Claude Code | Specified |

## Acceptance criteria

- `ygg sessions` lists real top-level Claude Code and dsh sessions across all projects without decoding full transcripts, supports `--project`, `--harness`, and `--json`, and surfaces per-file scan warnings without aborting.
- `ygg show <harness>:<native-id>` prints every turn's complete prompt and reply (and supports `--json`) with no truncation and without modifying any harness file.
- `ygg-usages` and `ygg-headless` route harnesses exclusively through `HarnessReader` and `HarnessReaders`; no harness format detail leaks into `core/*`, and no second reader lookup exists outside `HarnessReaders`.
- `npm run check` passes across the entire workspace after every ticket.
- `npm run verify` is run by a person after `prepare-headless-model` because `append_turn/proof.rs` is updated for `Prompt` / `Reply` / `Graph::projects`.
