# Architecture

Yggdrasil is an agent development environment whose main view is one graph of every agent's work:
**a prompt is a node**, a **session** groups a chain of prompts (`Next` edges), and a session can be
a **fork** of another session's prompt (`Fork` edge). Sessions of different agents and projects live
in the same graph.

The architecture follows [Bloup](../Bloup)'s atomic layout, loosened for a start: clean separation of
concerns, small atomic files, a one-way dependency direction. The rules are checked, not just written:
see [Checks](#checks).

## Crate families

Every crate is `crates/<family>/<name>/`, except the four core crates at `crates/core/<part>/`.

| Family | For | Here today |
| --- | --- | --- |
| `core/extensions` | Small generic helpers with no domain meaning | `ygg-extensions` |
| `core/domain` | The vocabulary: entities, ids, errors, and the **ports** usages inject. Types only | `ygg-domain` |
| `core/utils` | Pure business rules over domain types: values in, values out | `ygg-utils` |
| `core/usages` | Business flows taking their ports as arguments | `ygg-usages` |
| `libs/*` | Shared technical or UI code (graph layout, widgets) | — |
| `drivers/*` | I/O and heavy crates, no domain type (PTY, file watching, SQLite, transcript parsing) | — |
| `injectables/*` | Implementations of domain ports, no secret | `ygg-memory-store` |
| `operators/*` | The only place usages meet their injectables | `ygg-local` |
| `apps/*` | What a user runs: the CLI now, the graph UI later | `ygg-cli` (`ygg`) |
| `tools/*` | Developer helpers that never decide what gets accepted | — |

Bloup's `connectors`, `capabilities` and `guards` families are not used yet: nothing holds a secret.
The guards are the bca traits and scopes in `.bloup/` (TypeScript, since bca is).

### Dependency direction

```mermaid
flowchart BT
  domain[core/domain] --> extensions[core/extensions]
  utils[core/utils] --> domain
  usages[core/usages] --> utils
  drivers --> extensions
  injectables --> utils
  injectables --> drivers
  operators --> usages
  operators --> injectables
  libs --> utils
  apps --> operators
  apps --> libs
```

An arrow means "may depend on" and implies what is below it in core. **[.bloup/families.ts](.bloup/families.ts)
is the source of truth** (it also lists which crates.io crates each family may use; core takes none).
Apps never depend on usages directly: they get them bound from an operator.

## Atoms

Code lives in atoms under `src/domains/<domain>/`. Outside, a crate has only its declared entry
(`src/lib.rs` or `src/main.rs`), which wires modules and does nothing else:

```rust
mod domains {
    pub mod graph;
}

pub use domains::graph;
```

```
src/domains/<domain>/
  mod.rs              # the domain's public surface: `mod x;` + `pub use x::...;`
  scenarios.yml       # the domain's integration scenarios (see below)
  int_test.rs         # one #[test] per scenario, `#[cfg(test)] mod int_test;`
  <name>_type.rs      # file atom: types and port traits, no function body, no impl
  <name>_const.rs     # file atom: literal constants
  <name>/             # folder atom (logic)
    mod.rs            #   barrel: `mod entry;`, `#[cfg(test)] mod unit_test;`, `pub use entry::...;`
    entry.rs          #   the atom's one primary item
    unit_test.rs      #   required
    proof.rs          #   optional Kani proof harnesses, `#[cfg(kani)] mod proof;`
  domains/            # optional subdomains, same grammar
```

### Scenarios

A domain that holds a logic atom has a `scenarios.yml` and an `int_test.rs` (a domain of types only
may have both, never just one):

```yaml
scenarios:
  - id: a_fork_continues_from_its_fork_point     # = the name of its #[test] fn
    title: a forked session continues from the prompt it forked at
    then: The fork's first prompt gets a Fork edge from the fork point, and its second a Next edge.
```

`int_test.rs` holds exactly one `#[test] fn <id>` per scenario, and no other test. It goes through
the domain's public surface (`use super::{...}`) and runs the atoms together; `unit_test.rs` tests one
atom alone.

Names are `snake_case`. Import a domain through its `mod.rs` re-exports (`ygg_domain::graph::Prompt`).
Every Rust file stays under the line limit in [.bloup/limits.ts](.bloup/limits.ts); function size and
complexity ceilings are in [clippy.toml](clippy.toml).

## Checks

| What | Where |
| --- | --- |
| Atom shapes, domain grammar, every atom declared in its `mod.rs`, file length | `.bloup/traits/` (bca traits) |
| Scenarios: `scenarios.yml` well formed, one int test per scenario | `.bloup/traits/scenarios/` |
| Every `.rs` file is an entry or part of an atom | `.bloup/scopes/rustSources.ts` |
| Family dependency direction and allowed external crates | `.bloup/scopes/crateDependencies.ts` |
| Each logic atom's `entry.rs` fully run (lines and regions) by its own `unit_test.rs` alone | `.bloup/quality/` (`cargo llvm-cov`, threshold in `.bloup/limits.ts`) |
| Format, lints (clippy pedantic), tests | `cargo fmt`, `cargo clippy`, `cargo test` |
| Proofs | `cargo kani` |

`npm run check` runs all but the proofs; `npm run verify` runs the proofs.

Atom coverage counts **regions**, not only lines: `foo()?` is one line but two regions, and the
error path must run too. Logic that no test can reach is a design smell; split it out (the CLI demo
keeps its data in `demo_steps_const.rs` so `seed_demo` can be fed refused steps). The coverage of the
integration tests is not measured yet.

Each run saves its per-atom numbers (lines, regions, unrun lines) to `.bloup/.cache/coverage.json`.
`npm run coverage:html` is for exploring, not gating: it runs every test of the workspace together and
writes a page per file, each line colored by its run count, to `target/llvm-cov/html/index.html`.

## Formal verification

**Kani** first: a bounded model checker. A harness in `proof.rs` reads like a test whose inputs are
`kani::any()`, and Kani proves its assertions (and the absence of panics and overflows) for *every*
input within the loop bounds. It needs no annotations in production code and runs on stable Rust.
Its limit is bounds: it proves "for all graphs up to this size", which suits the small pure atoms of
`core/utils` and `core/extensions`.

**Creusot** later, for the few algorithms that deserve an unbounded proof (graph merge, layout
invariants): `#[requires]`/`#[ensures]` contracts in `entry.rs`, proven through Why3. It is more
powerful and much more demanding (a pinned nightly, Why3 and SMT solvers, ghost code, loop invariants).
**Verus** was set aside: it asks for code written in its own dialect, which works against learning
plain Rust.
