# Architecture

Yggdrasil keeps the trace of every agent session, of every harness and project, in one graph:
sessions are its nodes, linked by forks and merges, and a session is mounted into a harness (Claude
Code, dsh…) to run. The model and its principles are in [DESIGN.md](DESIGN.md); this file is how
the code is laid out. In code, the model is `ygg-domain`'s `graph` domain: a `Session` names its
`harness` and `mount` state and holds its `turns` (its trace), a `TurnRef` names a turn in the graph,
a `Merge` links two turns.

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
| `drivers/*` | I/O and heavy crates, no domain type (PTY, file watching, SQLite, reading and writing harness transcripts) | — |
| `injectables/*` | Implementations of domain ports, no secret (the store; later, one adapter per harness) | `ygg-memory-store` |
| `operators/*` | The only place usages meet their injectables; `ygg-headless` is the headless SDK every UI and tool builds on | `ygg-headless` |
| `apps/*` | What a user or an agent runs: the agent-facing CLI, the desktop ADE | `ygg-cli` (`ygg`), `ygg-desktop` |
| `tools/*` | Developer helpers that never decide what gets accepted; reach other crates only as dev-dependencies | `ygg-testkit` (shared proptest generators) |

Bloup's `connectors`, `capabilities` and `guards` families are not used yet: nothing holds a secret.
The guards are the bloup traits and scopes in `.bloup/` (TypeScript, since bloup is).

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

`[dev-dependencies]` are checked too. A crate's tests may use what the crate may use, plus the
dev-only families (`devOnly` in `families.ts`: `tools`), plus any crates.io crate (`proptest`). No
family lists `tools` in its normal dependencies, so test helpers never reach production code.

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
  properties.yml      # optional: properties of several atoms together (see Properties)
  property_test.rs    #   proptest harnesses it lists, `#[cfg(test)] mod property_test;`
  proof.rs            #   Kani harnesses it lists, `#[cfg(kani)] mod proof;`
  <name>_type.rs      # file atom: structs and enums, no function body, no impl (no trait in core/domain)
  <name>_port.rs      # file atom: one domain port (pub trait with signatures only), core/domain only
  <name>_const.rs     # file atom: literal constants
  <name>/             # folder atom (logic)
    mod.rs            #   barrel: `mod entry;`, `#[cfg(test)] mod unit_test;`, `pub use entry::...;`
    entry.rs          #   the atom's one primary item
    unit_test.rs      #   required
    properties.yml    #   optional: the atom's properties (see Properties)
    property_test.rs  #   proptest harnesses it lists, `#[cfg(test)] mod property_test;`
    proof.rs          #   Kani harnesses it lists, `#[cfg(kani)] mod proof;`
  domains/            # optional subdomains, same grammar
```

### Scenarios

A domain that holds a logic atom has a `scenarios.yml` and an `int_test.rs` (a domain of types only
may have both, never just one):

```yaml
scenarios:
  - id: a_fork_continues_from_its_fork_point     # = the name of its #[test] fn
    title: a forked session continues from the turn it forked at
    then: The fork's transcript holds its parent's turns up to the fork point, then its own.
```

`int_test.rs` holds exactly one `#[test] fn <id>` per scenario, and no other test. It goes through
the domain's public surface (`use super::{...}`) and runs the atoms together; `unit_test.rs` tests one
atom alone.

### Properties

A property is a relation that holds for every input, over one run or several (metamorphic). Each is
declared in the `properties.yml` of the smallest unit holding every function it calls, an atom or a
domain, with its `why`, its claim (`holds`), its `inputs` fn and, per file checking it, the scope:

```yaml
properties:
  - id: pushed_item_is_held_once
    why: callers keep lists free of duplicates with push_unique, and rely on finding what they pushed
    holds: pushing x into a list without duplicates leaves x in it exactly once, and returns
      true exactly when x was not there before
    inputs: any_unique_items_and_item
    checked_by:
      proof.rs: u8 items, every list of up to 3 items            # Kani: proven
      property_test.rs: u8 items, sampled lists of up to 64 items  # proptest: sampled
```

Each listed file holds exactly one harness per property (`#[test] fn <id>` or `#[kani::proof] fn
<id>`) and the `inputs` fn; no harness goes undeclared. Properties are optional: whether one is worth
writing is a judgment, guided by [.agents/memory/testing.md](.agents/memory/testing.md).

Names are `snake_case`. Import a domain through its `mod.rs` re-exports (`ygg_domain::graph::Turn`).
Every Rust file stays under the line limit in [.bloup/limits.ts](.bloup/limits.ts); function size and
complexity ceilings are in [clippy.toml](clippy.toml).

## Checks

| What | Where |
| --- | --- |
| Atom shapes, domain grammar, every atom declared in its `mod.rs`, file length | `.bloup/traits/` (bloup traits) |
| Scenarios: `scenarios.yml` well formed, one int test per scenario | `.bloup/traits/scenarios/` |
| Properties: `properties.yml` well formed, one harness per property in each file it lists; proofs within the unwind and length limits | `.bloup/traits/properties/` (limits in `.bloup/limits.ts`) |
| Every `.rs` file is an entry or part of an atom | `.bloup/scopes/rustSources.ts` |
| Family dependency direction and allowed external crates | `.bloup/scopes/crateDependencies.ts` |
| Each logic atom's `entry.rs` fully run (lines and regions) by its own `unit_test.rs` alone | `.bloup/quality/` (`cargo llvm-cov`, threshold in `.bloup/limits.ts`) |
| Format, lints (clippy pedantic), tests | `cargo fmt`, `cargo clippy`, `cargo test` |
| Proofs proven, each within a timeout | `.bloup/quality/verify.ts` (`cargo kani`, timeout in `.bloup/limits.ts`) |

`npm run check` runs all but the proofs, and is the loop agents work in. `npm run verify` runs the
proofs, which take seconds to minutes each: a person runs it occasionally (before a merge, a
milestone). It records each proof's verdict and time in `.bloup/.cache/proofs.json`, and Kani's full
output in `.bloup/.cache/verify.log`.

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
input within the loop bounds. It needs no annotations in production code, and the code stays on
stable Rust (`cargo kani` brings its own pinned nightly).
Its limit is bounds: it proves "for all graphs up to this size", which suits the small pure atoms of
`core/utils` and `core/extensions`. A proof is a property checked by `proof.rs`, declared in
`properties.yml` with the scope it covers. Its time follows the shape of the formula Kani builds,
not the number of inputs, and cannot be predicted: bloup bounds the shape (`maxUnwind`,
`maxSymbolicLen`), and `npm run verify` stops each proof at `proofTimeoutSeconds`.

**Creusot** later, for the few algorithms that deserve an unbounded proof (graph merge, layout
invariants): `#[requires]`/`#[ensures]` contracts in `entry.rs`, proven through Why3. It is more
powerful and much more demanding (a pinned nightly, Why3 and SMT solvers, ghost code, loop invariants).
**Verus** was set aside: it asks for code written in its own dialect, which works against learning
plain Rust.
