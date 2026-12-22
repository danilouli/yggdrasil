# What Claude Code and dsh store

Measured on one machine on 2026-12-22: Claude Code over 18 versions, dsh 0.2.2-rc.5 (DeepSeek Harness).

| | Claude Code | dsh |
| --- | --- | --- |
| Where | `~/.claude/projects/<cwd>/<session id>.jsonl` | `~/.dsh/sessions/--<cwd>--/<session id>/session.v4.jsonl.zstd` (`$DSH_HOME` moves it) |
| Encoding | JSON lines | JSON lines in Zstandard frames, or plain when compression is off |
| Size here | 656 MB, 191 files | 28 sessions, 75 MB decoded |
| Format | undocumented, no version of its own | documented and versioned: a header line, then events numbered by `seq` |
| Session's folder | `cwd` and `gitBranch` on each line | `cwd` in the header, no branch |
| A turn | no explicit bounds; `promptId` groups its lines (on 1,903 of 1,914 prompt lines) | `turn/start` and `turn/end` events |
| Subagents | own files, under a `subagents/` folder (122 files) | own sessions, with `parentSession` and `origin` in the header (10) |

dsh's format is described in its npm package, `@deepseek-ai/dsh`: `docs/persistence-catalog.md`, and the
READMEs of `dsh-session` and `dsh-session-persistence-jsonl` under `node_modules/@deepseek-ai/`.

Traps:

- **Not every user message is a prompt.** In Claude Code, 10,262 of 12,724 `user` lines carry a
  `tool_result`, and `isMeta` lines were not typed. In dsh, 184 turns hold 497 `user/message` events; each
  has a `source`.
- **A reply is spread out**: over several `assistant` lines in Claude Code (`text`, `thinking` and
  `tool_use` blocks), over one `assistant/message` per step in dsh.
- Claude Code's `parentUuid` makes a tree, not a list: many lines have several children.
- About 30 other Claude Code line types are bookkeeping, and new ones appear: skip unknown ones.
- A session may be read while its harness is writing it: the last line or frame can be cut short.
- Neither records a commit, so `Turn::commit` cannot be read from them directly.

## To decide

- The harness port: what it offers, in the domain's words, with nothing of either format in it.
- Which project: the current folder by default, or every project?
- `SessionId` and `TurnId` are numbers; harness session ids are strings, and may collide across harnesses.
- Are subagents sessions of the graph, part of the turn that started them, or left out?
- Older dsh formats (v0 to v3): read them, or refuse them clearly? Only v4 was found here.
- Which JSON and Zstandard crates the drivers may use (`.bloup/families.ts` lists the allowed ones).
- `Harness` needs `Dsh`. `Cursor` has no reader until `add-cursor`: keep it or drop it?
