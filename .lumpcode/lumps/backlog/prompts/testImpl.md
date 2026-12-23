Write the test implementation for backlog item `{{TASK_NAME}}`.

## Task

{{TASK}}

## Reference files

Read these before writing any code:
- @AGENTS.md
- @ARCHITECTURE.md
- @.agents/memory/testing.md
{{CONTEXT_FILES}}

## Rules for `testImpl`

1. **Match the contracts.** Create or update the declared type/port/const atoms (`*_type.rs`, `*_port.rs`, `*_const.rs`) and `todo!()` stub logic atoms (`entry.rs`) so all new tests compile against the exact signatures in `types.md` (ticket and umbrella). Stay within `expect.yml` when present.
2. **Write the full test suite first.** Write unit tests (`unit_test.rs` covering every behavior and every `?` error path), integration scenarios (`scenarios.yml` + `int_test.rs`), and any declared properties (`properties.yml` + `property_test.rs` / `proof.rs`).
3. **Keep the test run green.** Mark new tests that hit `todo!()` stubs with `#[ignore = "pending impl"]` so `cargo test --workspace` passes now (`impl` will unignore them and make 100% coverage pass).
4. **No private data.** Never copy real user transcripts from `~/.claude` or `~/.dsh`; build minimal synthetic fixtures in temporary directories.
5. **Respect architecture & lint ceilings.** Follow `.bloup/families.ts`, `.bloup/limits.ts`, and `clippy.toml` (`-D warnings`). Validation runs `npm run check:rust && npm run check:arch && npm run typecheck` (skipping `check:coverage` until `impl`).
6. **Do not run `npm run verify`** (Kani proofs are run manually).
