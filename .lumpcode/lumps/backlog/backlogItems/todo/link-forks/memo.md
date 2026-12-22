# How forks show in Claude Code and dsh

Measured on one machine on 2026-12-22.

**Claude Code records them** (69 sessions, subagents left out):

- A `derived-from` line names the sessions this one comes from, and how (`via`): `compact` 24 times,
  `subprocess` 8, `background` 4, `fork` 2. A `continued-in` line names the session that follows (2).
- 4 pairs of sessions hold the same messages, with the same `uuid` (57, 57, 64 and 256 of them), and all 4
  are linked by those records. 9 other links share no message: they are not forks in our sense.
- A `compact_boundary` line marks a compaction inside a session (36), and names what it preserved.

**dsh does not.** Per its `dsh-session` README, a fork copies the source's events "without recording a
source relationship". The header's `isSeeded` says that a session has inherited history, and the last
`session/end-seed` event marks where it ends. `parentSession` is for subagents; older forks may have used it.
So the source has to be found by comparing the copied events with other sessions. None of the 28 sessions
here is a fork: make one to check this before relying on it.

## To decide

- What an adapter hands over: a known source, or only an inherited prefix for a shared rule to match.
- Which `via` values are a fork, and what the others are in the graph.
- The fork point when it falls inside a turn: dsh closes that turn as `forked`; ours points at a whole turn.
- What a dsh fork is when its source is gone.
- What a compaction is in a trace that is meant to be lossless.
