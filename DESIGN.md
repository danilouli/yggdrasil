# Design

What Yggdrasil is for, and the model it is built on. [ARCHITECTURE.md](ARCHITECTURE.md) says how the
code is laid out.

## The problems

Working with agent harnesses (Claude Code, dsh…), three things are hard today:

1. **Split, then merge back.** A conversation reaches two questions, A and B. Each deserves its own
   conversation, going deep without polluting the other; once both are resolved, what they found
   should come back into one conversation.
2. **Move a branch to another harness.** Taking question A to another harness means writing a handoff file by
   hand, and carrying the result back the same way.
3. **Follow it all.** With branches and merges across harnesses and projects, nobody can tell any
   more what came from where.

## The model

**Yggdrasil is the source of truth for every session; a harness is where a session runs for a
while.** As in git, where the object store holds history and a working copy is where you edit:

| Yggdrasil | git |
| --- | --- |
| a session's trace | the history in the object store |
| a session mounted in a harness | a working copy |
| mount / unmount | checkout / clean the working copy |
| fork / merge | branch / merge |

- **A session** is one conversation on one project, a node of the graph.
- **Its trace** is what Yggdrasil keeps of it: its turns, lossless, whether it is live or not.
- **A turn** is one prompt and what the agent did in reply. Forks and merges point at turns.
- **A fork** starts a new session from a turn of another: it inherits the history up to and
  including that turn. A turn can be forked any number of times; the original goes on.
- **A merge** brings into a session what another one knows that it does not (the shared history and
  what earlier merges brought are left out), as a new turn of the target. Merges are context only:
  nothing is rewritten.
- **Mounting** a session into a harness builds that harness's context from the trace, adapted to it
  and possibly compacted, so the session can run there. Any session can be mounted into any harness
  Yggdrasil has an adapter for: moving a branch to another harness is a mount.
- **Unmounting** removes a session that is no longer used from its harness, and keeps its trace.
  Mounting it back later resumes it.
- **The graph** holds every session of every project, with the forks and merges between them.

## Three layers

Yggdrasil is an Agentic Development Environment (ADE) built in three layers, each on the one
before:

1. **The headless SDK (`ygg-headless`).** A Rust library holding the whole model: the graph, the
   harness adapters, storage. It draws nothing; every UI and tool is built on it.
2. **The desktop ADE (`ygg-desktop`).** The visual graph workspace, where a person follows and drives
   sessions. Custom UIs can be built on the same headless SDK.
3. **The agent-facing CLI (`ygg`).** Structured, progressive and lossless output on top of
   `ygg-headless`, so agents and scripts can inspect and drive Yggdrasil reliably: cheap listings
   first, full content on demand, never truncated.

## Principles

- **Harness agnostic, proven by two.** Whatever touches a harness is built for at least two at once,
  Claude Code and dsh (DeepSeek Harness) to begin with, behind one port. What only one of them does
  stays in its adapter.
- **Traces are lossless.** Compacting a trace would lose information for good, and a session could
  never be mounted back as it was. Compaction is a **view computed at mount time**.
- **No repetition, by structure sharing.** A fork points at its fork point and never copies the
  history above it; a session's history is rebuilt from the graph when needed. Long texts can be
  stored once and referenced by their content hash.
- **Stable prefixes.** A compacted view is built once per fork point, so the sessions forked from it
  start from identical bytes; merges only append. Identical prefixes let the provider's prompt cache
  hold the shared history once for all the branches.
- **Two layers per trace.** The turns, common to every harness, are what merges, the graph view and
  mounts into another harness work with. Next to them, a reference to the harness's own transcript
  lets a session be mounted back into the same harness exactly, tool calls and all. Mounting into a
  different harness rewrites history into plain conversation: it is lossy by nature.
- **Verify before deleting.** Unmounting deletes from the harness. It first checks that the trace
  mounts back to the same conversation; until that round trip is proven for a harness, unmounting
  archives instead of deleting.
- **Know the world moved.** Each turn records the repo commit it ran on. A session mounted back long
  after can be told what changed since.

## Harnesses

Each harness gets an adapter, at the level it allows:

| Level | Means | Likely for |
| --- | --- | --- |
| native | the trace is written back as the harness's own session: exact | Claude Code (its session files and the Agent SDK), dsh (its documented session log) |
| injected | a new session, with the history injected as a prompt: lossy | any harness with no way in |
| read-only | traces are read, never mounted back | a harness before its adapter can write |

Some parts never move between harnesses: a model's signed thinking, harness-specific tool calls, the
harness's system prompt.

## Not built yet

The graph, its forks and merges, and the history and merge computations exist, over turns kept in
memory; each session names its harness and whether it is mounted, each turn its prompt, its reply as
text and its commit. Still to come: harness adapters, the reference to native transcripts, tool calls in turns,
compaction, deciding when a session is idle enough to unmount, persistent storage, the graph view.
