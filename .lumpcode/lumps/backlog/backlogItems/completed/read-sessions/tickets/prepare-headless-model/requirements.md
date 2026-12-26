# Requirements: Prepare headless SDK and Layer 1 model

| Field | Value |
| --- | --- |
| **Backlog** | priority **10** · type **refactor** (ticket 1 of [read-sessions](../../requirements.md)) |
| **Status** | Pending implementation |
| **Depends on** | none |
| **Crates** | `ygg-domain` (`core/domain`), `ygg-utils` (`core/utils`), `ygg-usages` (`core/usages`), `ygg-memory-store` (`injectables`), `ygg-headless` (renamed from `ygg-local`, `operators`), `ygg-cli` (`apps`), `ygg-testkit` (`tools`). |

## Problem statement and motivation

Before adding the `HarnessReader` port and real adapters, the workspace needs a mechanical prefactor so the operator crate reflects the three-layer architecture (`ygg-headless` SDK → `ygg-desktop` ADE + `ygg` agent CLI) and `ygg-domain` holds the Layer 1 shapes (`Harness { ClaudeCode, Dsh }`, `Prompt`, `Reply`, `Project` on `Graph`).

## Goals

- Rename `crates/operators/local` (`ygg-local`, `LocalWorkspace`) to `crates/operators/headless` (`ygg-headless`, `Workspace`).
- Replace `Harness::Cursor` with `Harness::Dsh`.
- Wrap `Turn::prompt` and `Turn::reply` in `Prompt { content: String }` and `Reply { content: String }`.
- Add `Project { id: ProjectId, path: PathBuf }` and `Graph::projects: Vec<Project>`.
- Update `DESIGN.md`, `ARCHITECTURE.md`, `.agents/memory/testing.md`, and all existing tests, scenarios, proptest generators, and Kani proofs so the workspace stays green.

## Non-goals

- Adding `HarnessReader`, `HarnessReaders`, ingestion usages, drivers, or replacing the CLI demo (`harness-port-and-cli` and later tickets).

## Proposed behavior and UX

All updated Rust type definitions live in [../../types.md](../../types.md). Existing runtime behavior is unchanged except that the CLI demo forks into `dsh` instead of `Cursor` until ticket 2 replaces the demo.

## Technical approach

Follow [expect.yml](expect.yml):

1. Update `ygg-domain::graph` (`harness_type.rs`, `turn_type.rs`, `project_type.rs`, `graph_type.rs`, `mod.rs`) to match [../../types.md](../../types.md).
2. Move `crates/operators/local/` to `crates/operators/headless/`, rename package `ygg-local` → `ygg-headless` in `Cargo.toml` and workspace `Cargo.toml`, and rename `LocalWorkspace` → `Workspace`.
3. Update `ygg-testkit` (`any_session`, `any_turn`, `any_graph`), existing unit/integration/property tests, `crates/core/utils/src/domains/graph/append_turn/proof.rs`, and `ygg-cli` (`ygg-headless` dependency, `Dsh`, `Prompt`/`Reply`).
4. Update docs: `DESIGN.md` (three-layer split, remove Cursor), `ARCHITECTURE.md` (`ygg-headless`, agent CLI role, remove Cursor), `.agents/memory/testing.md` (`Workspace` / `operators/headless`).

## Testing strategy

- No new behaviors are introduced; all existing unit tests, integration scenarios (`ygg-headless::workspace` and `ygg-cli::overview` updated from Cursor to `dsh`), proptests, and `ygg-testkit` tests must pass.
- `crates/core/utils/src/domains/graph/append_turn/proof.rs` is updated for `Prompt`, `Reply`, and `Graph::projects` (a person runs `npm run verify` after implementation).

## Acceptance criteria

- No references to `ygg-local`, `LocalWorkspace`, or `Harness::Cursor` remain in `crates/`, `Cargo.toml`, `DESIGN.md`, `ARCHITECTURE.md`, or `.agents/memory/testing.md`.
- `npm run check` passes across the workspace.
- `npm run verify` is run by a person to re-confirm `append_turn/proof.rs`.
