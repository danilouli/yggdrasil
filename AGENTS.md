# Agents

Read [ARCHITECTURE.md](ARCHITECTURE.md) before placing code: which crate family, which atom shape.

- **Smallest change.** No drive-by refactors or speculative files.
- **Atomic.** One primary item per atom; logic in a folder atom with its `unit_test.rs`; types in
  `*_type.rs`, domain ports in `*_port.rs`. New dependencies between crates follow `.bloup/families.ts`.
- **Test.** Practices in [.agents/memory/testing.md](.agents/memory/testing.md). Properties
  (single or metamorphic, sampled by proptest or proven by Kani) follow the `property-testing`
  skill (`.agents/skills/`); whether an atom deserves properties is your call.
- **Verify.** `npm run check` before calling work done (fmt, clippy, tests, bloup, coverage,
  typecheck). Do not run `npm run verify` (Kani proofs, slow): a person runs it occasionally. When
  you add or change a `proof.rs` or the code it proves, say so in your summary.
- **Backlog.** Work items are in `.lumpcode/lumps/backlog/backlogItems/todo/`, lowest `priority` first,
  done by hand for now (no worker runs them). Agree on an item's `requirements.md`, `types.md` and
  `expect.yml` with the user before coding, with the `specify` skill; `spec-format` says how items are
  written, parked and completed.
- **One source of truth.** Name a rule's file (`.bloup/families.ts`, `.bloup/limits.ts`,
  `clippy.toml`) instead of copying its values.
