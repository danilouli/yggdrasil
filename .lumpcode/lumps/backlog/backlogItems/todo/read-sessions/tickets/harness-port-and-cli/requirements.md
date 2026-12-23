# Requirements: Harness port, registry, usages, and agent CLI

| Field | Value |
| --- | --- |
| **Backlog** | priority **20** · type **feature** (ticket 2 of [read-sessions](../../requirements.md)) |
| **Status** | Pending implementation |
| **Depends on** | `prepare-headless-model` |
| **Crates** | `ygg-domain` (`core/domain`), `ygg-utils` (`core/utils`), `ygg-usages` (`core/usages`), `ygg-headless` (`operators`), `ygg-cli` (`apps`). |

## Problem statement and motivation

Ticket 1 prepares the renamed `ygg-headless` SDK and Layer 1 model (`Prompt`, `Reply`, `Project`, `Harness { ClaudeCode, Dsh }`). Before either real harness adapter is built, the port, registry, graph ingestion usages, headless `Workspace` wiring, and agent-facing CLI (`ygg sessions` and `ygg show`) need to exist end-to-end so both harness tickets plug cleanly into one verified boundary.

## Goals

- Define the `HarnessReader` port and its data/error/warning types in `ygg-domain::harness`.
- Implement `HarnessReaders` in `ygg-utils::harness` as the sole owner of duplicate-reader rejection and `Harness` → `&dyn HarnessReader` routing.
- Implement `ingest_session` in `ygg-utils::graph` as the sole owner of project reuse/creation and sequential `SessionId` / `TurnId` allocation when importing a `HarnessSession`.
- Implement `discover_sessions` and `import_session` in `ygg-usages::ingestion`, and expose them on `ygg-headless::Workspace`.
- Replace the hardcoded CLI demo in `ygg-cli` with `ygg sessions` and `ygg show`, supporting `--project`, `--harness`, and `--json`, with full lossless turn output.

## Non-goals

- Reading real `~/.claude` or `~/.dsh` files on disk (`claude-code-reader` and `dsh-reader` register the real readers in `Workspace::default()`).
- Putting `serde` in `core/domain` (wire JSON DTOs live in `ygg-cli`).

## Proposed behavior and UX

Shared port, registry, usage and `Workspace` signatures are in [../../types.md](../../types.md). CLI-only shapes live in [types.md](types.md).

### CLI syntax and behavior

```text
ygg sessions [--project <dir>] [--harness claude|dsh] [--json]
ygg show <harness>:<native-id> [--json]
```

- **Harness token parsing (`claude` / `dsh`):** `claude` maps to `Harness::ClaudeCode`, `dsh` maps to `Harness::Dsh`. Any other token fails with a clear usage error and non-zero exit code.
- **`ygg sessions`:**
  - Calls `workspace.discover_sessions()`.
  - If `--harness` is set, keeps only handles with that `Harness`.
  - If `--project <dir>` is set, compares each handle's `project` against `<dir>` (canonicalizing both when the paths exist on disk, falling back to lexical path equality when a path does not exist, e.g. in tests or moved folders).
  - Text output: one line per session (`<harness>:<native-id>  <project>`). Non-fatal `warnings` print to stderr (`warning [<harness>] <path>: <detail>`).
  - `--json` output: prints `SessionsOutput` JSON on stdout (`{ "sessions": [...], "warnings": [...] }`); nothing written to stderr for warnings.
- **`ygg show <harness>:<native-id>`:**
  - Parses `<harness>:<native-id>` (splitting on the first `:`). Invalid syntax exits non-zero with a clear message.
  - Calls `workspace.discover_sessions()`, locates the handle matching `(harness, native_id)` (or fails with `HarnessReaderError::NotFound`), and calls `workspace.import_session(&handle)`.
  - Text output: header line naming `<harness>:<native-id>`, harness display name (`Claude Code` / `dsh`), and project path, followed by every turn's **complete** `prompt.content` and `reply.content` with no truncation.
  - `--json` output: prints `ShowOutput` JSON on stdout (`{ "handle": ..., "session_id": ..., "turns": [...] }`) with complete `prompt` and `reply` strings.
- **No demo leftover:** `demo_step_type.rs`, `demo_steps_const.rs`, `seed_demo/`, and `render_graph/` are removed from `ygg-cli`.

### Core invariants

- **`HarnessReaders::register`:** returns `Err(HarnessReaderError::DuplicateReader(h))` if a reader for `h` is already registered; preserves registration order in `all()`.
- **`HarnessReaders::get`:** returns `Err(HarnessReaderError::NoReader(h))` when no reader is registered for `h`.
- **`ingest_session`:**
  - Reuses an existing `Project.id` if `graph.projects` already contains an entry with `project.path == read.handle.project`; otherwise appends `Project { id: ProjectId(max + 1), path }` (starting at `1`).
  - Allocates `SessionId(max + 1)` (starting at `1`).
  - Numbers turns `TurnId(1..=n)` in order, with `commit: None`, `forked_from: None`, `mount: Mount::Mounted`.
- **`discover_sessions`:** merges `sessions` and `warnings` across all registered readers in registration order; propagates the first fatal `Err(HarnessReaderError)`.
- **`import_session`:** routes via `readers.get(handle.harness)?`, reads via `reader.read_session(handle)?`, ingests into the loaded `Graph`, saves the updated `Graph`, and returns the new `SessionId`. On error, the store is untouched.

## Technical approach

1. **Workspace `Cargo.toml`:** pin `clap` (with `derive` feature), `serde` (with `derive` feature), and `serde_json` in `[workspace.dependencies]`.
2. **`ygg-domain`:** add new `harness` domain (`harness_session_type.rs`, `harness_reader_error_type.rs`, `harness_reader_port.rs`, `mod.rs`) and export it from `src/lib.rs`.
3. **`ygg-utils`:**
   - Add `harness` domain with logic atom `harness_readers` (`HarnessReaders`) + `scenarios.yml` / `int_test.rs`.
   - Add logic atom `ingest_session` to `graph` domain (+ `properties.yml` / `property_test.rs`).
4. **`ygg-usages`:** add `ingestion` domain with logic atoms `discover_sessions` and `import_session` + `scenarios.yml` / `int_test.rs`.
5. **`ygg-headless`:** add `ygg-utils` dependency; extend `Workspace` with `readers: HarnessReaders`, `Workspace::with_readers`, `discover_sessions`, and `import_session` (`Workspace::default()` starts with empty `HarnessReaders` until tickets 3 and 4 register the real readers).
6. **`ygg-cli`:** add `clap`, `serde`, `serde_json` dependencies; replace `overview` domain with `commands` domain holding CLI arg types, wire DTO types, and atoms for running `sessions` and `show` against a `&mut Workspace` (so tests inject fake readers without touching disk). Update `src/main.rs` crate doc and entry point.

## Testing strategy

- **Unit tests (`unit_test.rs`, 100% line & region coverage per atom):**
  - `harness_readers`: register multiple harnesses, reject duplicate, look up present and missing harness, preserve registration order.
  - `ingest_session`: empty graph allocates `ProjectId(1)` / `SessionId(1)` / `TurnId(1..=n)`; second session on same project reuses `ProjectId`; second session on new project allocates next `ProjectId` and `SessionId`; empty turns list produces empty `Session::turns`.
  - `discover_sessions`: zero readers, multiple readers merging sessions + warnings, fatal error propagation.
  - `import_session`: happy path saves session + project; `NoReader` and `read_session` errors leave `GraphStore` untouched.
  - `workspace`: `default()`, `with_readers`, `discover_sessions`, `import_session`.
  - `ygg-cli::commands`: harness token parsing (`claude`, `dsh`, invalid), session key parsing (`claude:id`, `dsh:id:with:colon`, missing colon, unknown harness), `--project` / `--harness` filtering, text & JSON formatting for `sessions` and `show`, error handling for missing session.
- **Properties (`ygg-utils::graph::ingest_session/properties.yml` + `property_test.rs`):**
  - `ingested_sessions_keep_unique_ids_and_projects`: ingesting any sequence of `HarnessSession`s produces distinct `SessionId`s, distinct `ProjectId`s with one `Project` per unique path, and exact turn counts matching inputs.
- **Scenarios (`scenarios.yml` + `int_test.rs`):**
  - `ygg-utils::harness`: `registry_routes_by_harness_and_rejects_duplicates`.
  - `ygg-usages::ingestion`: `discover_and_import_across_two_harnesses`.
  - `ygg-headless::workspace`: `workspace_discovers_and_imports_from_injected_readers`.
  - `ygg-cli::commands`: `cli_lists_filtered_sessions_as_json` and `cli_shows_full_session_turns`.

## Acceptance criteria

- `ygg sessions --help` and `ygg show --help` document all subcommands and flags cleanly.
- `ygg sessions` and `ygg show` work end-to-end against injected fake `ClaudeCode` and `Dsh` readers in both text and `--json` modes, returning full untruncated prompts and replies and surfacing warnings without aborting.
- No reader lookup (`iter().find(...)`) exists outside `ygg-utils::harness::HarnessReaders`, and no imported-session ID allocation exists outside `ygg-utils::graph::ingest_session`.
- `npm run check` passes across the workspace.
