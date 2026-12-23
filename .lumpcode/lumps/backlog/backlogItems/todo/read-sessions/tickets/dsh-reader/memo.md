# Facts for dsh-reader

Verified on 2026-12-22 against `@deepseek-ai/dsh` `0.2.2-rc.5` (`docs/persistence-catalog.md`,
`dsh-session/README.md`, and `dsh-session-persistence-jsonl/README.md`).

- **Root directory:** `$DSH_HOME/sessions` when `$DSH_HOME` is set and non-empty, else `$HOME/.dsh/sessions`.
- **Directory layout:** `<root>/<project-dir>/<session-dir>/<file>`, where `<project-dir>` is `--<normalized-cwd>--` (or `_no-cwd`) and `<session-dir>` is `<encoded-id>`.
- **Canonical filenames:** `session.jsonl[.zstd]` (v0), `session.v1.jsonl[.zstd]` (v1), `session.v2.jsonl[.zstd]` (v2), `session.v3.jsonl[.zstd]` (v3), `session.v4.jsonl[.zstd]` (v4), `session.v<N>.jsonl[.zstd]` (future). Runtime picks the numerically highest generation.
- **Physical encoding:** concatenated independent Zstandard frames (frame 1 contains only the header line; each later frame contains one append batch), or plain newline-delimited UTF-8 JSONL when compression is off.
- **Header line (`HeaderLine`):** `{ type: "session", version: 4, id: string, createdAt: number, cwd?: string, isSeeded: boolean, delegationDepth: number, parentSession?: string, origin?: "rewind" | "side" | "subagent", agentPreset?: string }`.
- **Event envelope:** `{ type: string, seq: number, time: number, data: ..., surfaceOp?: "append" | { op: "replace", startSeq, endSeq }, ignorable?: true }`.
- **Turns & messages:**
  - `turn/start` (`{ turn }`) and `turn/end` (`{ turn, reason }`) bound each turn.
  - `user/message` (`surfaceOp: "append"`, `data: { id, role: "user", content: ContentBlock[], source: { kind: string, ... } }`): human prompts have `source.kind == "user"`; injected context uses other `kind` values (`runtime-context`, `skill-catalog`, `compact-checkpoint`, `goal`, `hooks-*`, etc.).
  - `assistant/message` (`surfaceOp: "append"`, `data: { turn, step, message: { id, role: "assistant", content: ContentBlock[], source }, stream, usage?, interrupted? }`): assembled reply for one step (`assistant/attempt` is failed/retried and not model history).
  - `TextBlock`: `{ type: "text", text: string }` inside `ContentBlock[]`.
