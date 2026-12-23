Implement backlog item `{{TASK_NAME}}`.

## Task

{{TASK}}

## Reference files

Read these before editing any code:
- @AGENTS.md
- @ARCHITECTURE.md
- @.agents/memory/testing.md
{{CONTEXT_FILES}}

## Rules for `impl`

1. **Follow the spec and scope.** Match every contract in `requirements.md` and `types.md` (both the ticket and its umbrella parent when present). When `expect.yml` is present, follow `.agents/skills/radius-impl/SKILL.md`: stay close to its listed files, symbols, and sizes (re-run `node .agents/skills/radius-expect/scripts/validate-expect.mjs --expect <expect>` first if earlier tickets landed).
2. **Tests.** {{TEST_IMPL_NOTE}}
3. **Full verification.** Make `npm run check` pass completely: `cargo fmt --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, `bloup check`, **100% atom line and region coverage** (`.bloup/limits.ts` — remember `foo()?` has two regions, so every error path must be tested), and `npm run typecheck`.
4. **Small, atomic code.** Respect `.bloup/families.ts`, `.bloup/limits.ts` (`maxLines`), and `clippy.toml` (`cognitive-complexity`, function length, argument count). Put domain ports in `*_port.rs` and data types in `*_type.rs`.
5. **No private data.** Never copy real user transcripts into the repo; use minimal synthetic fixtures in temporary directories.
6. **Do not run `npm run verify`** (Kani proofs are slow and run manually). If you add or change a `proof.rs` or code it proves, mention it clearly in your final summary.
7. **Do not edit `requirements.md`** unless an unavoidable contradiction prevents implementation.
