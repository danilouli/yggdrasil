Implement backlog item `{{TASK_NAME}}` directly (smallest clean change).

## Task

{{TASK}}

## Reference files

Read these before editing any code:
- @AGENTS.md
- @ARCHITECTURE.md
- @.agents/memory/testing.md
{{CONTEXT_FILES}}

## Rules for `directImpl`

1. Make the smallest clean change that completes the task; no drive-by refactors.
2. Follow `.bloup/families.ts`, `.bloup/limits.ts`, and `clippy.toml`. Put domain ports in `*_port.rs` and data types in `*_type.rs`.
3. Add or update unit tests and scenarios so every logic atom keeps 100% line and region coverage, and `npm run check` passes completely.
4. Do not run `npm run verify` (Kani). If you touch a `proof.rs` or code it proves, call it out in your summary.
