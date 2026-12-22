---
name: spec-format
description: How this repo stores and writes work items (the backlog lump, desc.yml, tickets, memo.md, requirements.md, types.md, expect.yml, depth levels, parking, completing). Loaded by specify, write-tickets, write-requirements and radius-expect; use it directly when filing, editing or completing a backlog item.
---

# Spec format (this repo)

The method skills (`specify`, `write-tickets`, `write-requirements`) speak of *destinations*, *items*,
*groups*, *dependencies*, *depths* and *run paths*. This file maps those words to this repo. When the
backlog layout changes, change this file only.

## Destination

One lump, `backlog`, for every kind of work:
`.lumpcode/lumps/backlog/backlogItems/<todo|keep|completed>/<name>/`.

- `todo/`: scheduled, lowest `priority` first.
- `keep/`: parked. Kept, not scheduled; its `dependsOn` is not checked.
- `completed/`: done.

Items are done by hand, in a session with the user: no lumpcode worker runs them.

## Where existing work lives (grounding, verifying)

- `DESIGN.md`: the product's model and principles. A spec that goes against one changes it openly.
- `ARCHITECTURE.md`: which crate family, which atom shape. `.bloup/families.ts` and `.bloup/limits.ts`
  hold the rules themselves.
- `.agents/memory/`: practices (testing).
- Items: `todo/`, `keep/` and `completed/` above, with their `memo.md`.
- Work done since an item was written: `git log` on the crates it touches.

## Item, group, dependency

- **Item**: a folder whose `desc.yml` is the only required file.
- **Group**: an umbrella item with children at `todo/<parent>/tickets/<ticket>/`. The umbrella holds the
  general spec and has no stage of its own; it is done when every ticket is.
- **Dependency**: `dependsOn` lists item names; between sibling tickets, the bare ticket name.
- **Name**: kebab-case, equals the folder name, stable, must not end in `_req`, `_testPlan` or
  `_testImpl`.

```yaml
# yaml-language-server: $schema=https://lumpcode.com/schemas/featureBacklogDesc.schema.json
name: <kebab-name>
task: >-
  One to three sentences: what this item makes work, from the user's side. Point at the extra files
  when there are some.
priority: 10        # lower runs sooner; steps of 10 leave room between items
stages: [manualReq, testImpl, impl]
dependsOn:          # omit when nothing blocks
  - <item-name>
```

## Depths

| Depth | Files | Means |
| --- | --- | --- |
| **Captured** | `desc.yml` | the need is known, nothing is decided |
| **Noted** | + `memo.md` | dated facts, what is decided, what is still to decide |
| **Specified** | + `requirements.md`, `types.md`, `expect.yml` | fully decided, no open question; ready to implement |

Which file goes where, for something Specified:

| | `requirements.md` | `types.md` | `expect.yml` |
| --- | --- | --- | --- |
| Item with no tickets | yes | yes | yes |
| Umbrella | yes, the general spec | yes, shared by its tickets | **never** |
| Ticket | only when it decides something the umbrella does not | only for shapes no other ticket sees | yes |

So `types.md` is required at the top level of an item, and `expect.yml` at the lowest: what gets
implemented. A `[directImpl]` item needs none of the three.

Other files (a diagram) only when agreed. Once an item is Specified, its `memo.md` keeps
only the facts the spec relies on: the decisions move to `requirements.md`.

## Run path (`stages`)

| Stage | Does |
| --- | --- |
| `manualReq` | `requirements.md` is written with the user before any code |
| `testImpl` | the tests come first, for review: scenarios, properties, example tests |
| `impl` | the implementation |
| `directImpl` | straight to code, no `requirements.md` (instead of the three above) |

Default: `[manualReq, testImpl, impl]`. Drop `testImpl` when tests first would not pay off; use
`[directImpl]` only when the task needs no spec (a small fix, a rename). Agree on it with the user.

## Park, delete, merge, complete

- **Park**: move the folder from `todo/` to `keep/`. To schedule it again, move it back.
- **Delete**: remove the folder. **Merge**: fold the task and files into the target item, then delete.
- **Complete**: once it is implemented and `npm run check` passes, move the folder to `completed/` and
  add `completedAt: <ISO timestamp>` to its `desc.yml`.

When a name goes away, fix every `dependsOn` that held it. After any change to items, `npx lumpcode
lump-plan backlog --contexts` must say the lump is valid.

## types.md shape

The interfaces the item adds or changes, precise enough to review before any code. It holds Rust types,
port traits, error enums and the signatures of public atoms, and any format that outlives a run (a SQL
schema, a CLI's usage). `requirements.md` says why and links here; it does not repeat a signature.

```markdown
# Types: <title>

## `ygg-domain`: `graph/<name>_type.rs` (new)
```

- One section per file, with its crate and `new`, `changed` or `removed`. For a changed type, show the
  fields that change and `// ...existing fields`.
- Rust as it would compile, with doc comments, and **no function bodies**.
- Private helpers stay out. An item that changes no interface says so in one line.
- The code follows this file: when a shape has to change on the way, change both together.

## expect.yml in this repo

The format and method are in `radius-expect`; `radius-impl` implements one, `radius-drift` measures the
result. What is particular here:

- **Count atoms, not files**, to judge whether a slice fits in one head: a logic atom is 3 to 6 files
  (`mod.rs`, `entry.rs`, `unit_test.rs`, `properties.yml`, `property_test.rs`, `proof.rs`). List each
  one. Past about 8 atoms, or two intents, split into tickets.
- List the wiring too: the domain's `mod.rs`, `scenarios.yml` with `int_test.rs`, `Cargo.toml`,
  `.bloup/families.ts` for a new dependency.
- Leave out generated files (`Cargo.lock`, `proptest-regressions/`).
- **It goes stale as other items land.** Write it last. If something landed since, run
  `radius-expect`'s validator again, and fix the expect with the user, before implementing.
- `radius-drift` compares commits with `main`: work on a branch, or pass `--base <commit>`.

## requirements.md shape

Keep this order and these headings; drop the ones that do not apply.

```markdown
# Requirements: <title>

| Field | Value |
| --- | --- |
| **Backlog** | priority **<n>** · type **<feature, fix, refactor...>** |
| **Status** | <Pending implementation, ...> |
| **Depends on** | <items, or none> |
| **Crates** | <crates touched or created, with their family; which stay unchanged> |

## Problem statement and motivation
## Goals
## Non-goals
## Proposed behavior and UX
## Technical approach
## Testing strategy
## Docs updates
## Acceptance criteria
```

- **Proposed behavior**: what the user sees, with CLI output as an example, and when each error of
  `types.md` happens.
- **Technical approach**: name each new atom, its crate, and any new dependency (`.bloup/families.ts`).
  For anything touching a harness: what the port says, and what stays in each adapter, for every harness
  `DESIGN.md` starts with.
- **Testing strategy**: scenario ids (`scenarios.yml`), properties worth adding (`properties.yml`), and
  how real harness files are stood in for. Never copy real transcripts into the repo: they are private.
- **Acceptance criteria**: include `npm run check`, and `npm run verify` when a proof or what it proves
  changes (a person runs it).

A group's general spec, in the umbrella folder, adds a ticket map:

```markdown
## Tickets

| Order | Ticket | Delivers | Depth |
| --- | --- | --- | --- |
```

## Style

Match sibling items. Plain words, relative links to real files. Commit only when the user asks.
