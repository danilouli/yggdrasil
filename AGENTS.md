# Agents

Read [ARCHITECTURE.md](ARCHITECTURE.md) before placing code: which crate family, which atom shape.

- **Smallest change.** No drive-by refactors or speculative files.
- **Atomic.** One primary item per atom; logic in a folder atom with its `unit_test.rs`; types and
  ports in `*_type.rs`. New dependencies between crates follow `.bloup/families.ts`.
- **Verify.** `npm run check` before calling work done (fmt, clippy, tests, bca, typecheck).
  `npm run verify` when you touch a `proof.rs` or the code it proves (needs Kani installed).
- **One source of truth.** Name a rule's file (`.bloup/families.ts`, `.bloup/limits.ts`,
  `clippy.toml`) instead of copying its values.
