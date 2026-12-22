# Testing practices

How tests are written in Yggdrasil. Where each kind of test lives is in
[ARCHITECTURE.md](../../ARCHITECTURE.md); the threshold for atom coverage is in `.bloup/limits.ts`.

## The three kinds of test

| Kind | File | Asks | Inputs |
| --- | --- | --- | --- |
| Example | an atom's `unit_test.rs` | does this input give this exact output? | hand picked |
| Property | an atom's or a domain's `property_test.rs` (proptest) and `proof.rs` (Kani), declared in `properties.yml` | does a relation hold for every input? | generated (proptest) or symbolic (Kani) |
| Scenario | a domain's `int_test.rs` | does the domain do what `scenarios.yml` says? | hand picked |

A Kani proof is a property proven for *every* input within its bounds, not sampled.

Example tests come first and cover `entry.rs` on their own: the coverage check runs `unit_test`
only, so it stays deterministic. Properties come on top, where they are worth it.

## Example tests

- One behaviour per test, named after the behaviour: `refuses_a_duplicate_session`, not `test_2`.
- Assert on what the caller sees (the return value, the resulting state), never on how the code
  got there.
- Exact expected values, written out. If writing the expected value means re-implementing the
  function, that behaviour wants a property instead.
- Every error path gets its own test. `foo()?` is two regions; both must run.
- Small helpers (`session(1, None)`) keep a test readable; a helper that hides the input under test
  does not.

## Properties: a relation over n runs

A property runs the atom's function **n times** and checks a relation over the runs:

- **n = 1**: a relation between one input and its output. `push_unique(items, x)` leaves `x` in
  `items`, and grows `items` by at most one.
- **n ≥ 2** (metamorphic): related inputs, related outputs. You need not know the right answer for
  any one input, only how answers relate. Pushing `x` twice leaves `items` as pushing it once.

There is no separate kind to choose: the number of runs is whatever the relation needs. A later run's
input may come from an earlier run's output (idempotence, round trips), which is why the test body
both runs and checks: there is no separate check function.

### Is a property worth it?

Add one when the behaviour holds over a space of inputs too large to pick by hand, and the relation
is simpler than the code. Do not add one to restate an example test with random data. No check
decides this; you do, and you write down why in `properties.yml`.

Relations that often hold, as a checklist to think through:

| Relation | Shape | Here |
| --- | --- | --- |
| Invariant | the output always satisfies P | in a graph built by `add_session` and `append_turn`, every fork point is a turn it holds (domain) |
| Idempotence | f(f(x)) = f(x) | pushing twice = pushing once |
| Round trip | decode(encode(x)) = x | store `save` then `load` gives the graph back (one atom owns both) |
| Order independence | f(a then b) = f(b then a) | independent sessions added in either order |
| Refusal leaves no trace | f fails ⇒ state unchanged | a refused `add_session` leaves the graph as it was |
| Counting | \|f(x)\| = \|x\| + k | appending a turn adds exactly one turn |
| Monotonicity | bigger input ⇒ no smaller output | adding a session never removes a rendered line |

### Where a property lives

A property lives in the **smallest unit that contains every function it calls**, the same split as
`unit_test.rs` (one atom) and `int_test.rs` (the domain):

| The property calls… | Lives in | Example |
| --- | --- | --- |
| one atom's function | the atom | pushing twice = pushing once (`push_unique`) |
| one atom that owns both directions | the atom | `memory_graph_store`: `save` then `load`; its one primary item, the `GraphStore` impl, holds both |
| several atoms of one domain | the domain, next to `scenarios.yml` | `decode(encode(x)) = x` when `encode` and `decode` are two atoms; the fork point invariant above |
| atoms of several domains or crates | the domain that composes them | properties of `LocalWorkspace` in `operators/local` |

Both levels use the same files: `properties.yml`, with the `property_test.rs` and `proof.rs` it
lists. A domain's
properties go through the domain's `mod.rs` re-exports, as `int_test.rs` does: they test its contract,
not its internals.

A property about several atoms can sometimes be moved into one of them by building its input
directly (pushing a session into `graph.sessions` instead of calling `add_session`). Do that when the
property is about that one function; keep it in the domain when it is about how the functions work
together.

### Generators

- Generate **valid** inputs by construction, rather than random data filtered afterwards:
  `prop_assume!` that rejects most cases tests almost nothing.
- **Never generate with the code under test.** To get consistent graphs, generate *steps* as data
  (`ygg_testkit::graph::any_graph_steps`) and apply them in the property with the functions under
  test: a bug in `add_session` must not shape the inputs meant to find it.
- Draw ids from a small range (`ID_RANGE`), so values collide: duplicates, existing sessions, forks
  from existing turns. Wide random ids almost never meet, and the interesting paths never run.
- **Aim references** that name something by two ids or more (a fork point is a session *and* a
  turn): random ids almost never meet twice. `any_graph_steps` points most forks at a turn an
  earlier step sent, and most appends at a session an earlier step opened; before it did, 6 graphs
  in 1000 held a fork, and the fork properties passed on almost nothing. Measure how often your
  inputs reach the case a property is about.
- For properties that must hold on *any* graph, consistent or not, use a raw generator
  (`any_graph`): refusal and "nothing else changes" properties want those.
- Reuse `ygg-testkit` (`crates/tools/testkit`, dev-dependency only) before writing a generator. A
  generator only one atom uses stays in its `property_test.rs`; one a second atom needs moves to
  the testkit, as an atom with its unit test. The testkit holds proptest strategies only: a proof
  builds its inputs from `kani::any()` in its own `proof.rs`.
- Keep sizes small (a few sessions, a few turns). Bugs show up at small sizes, and shrinking
  finds the smallest failing case for you.

### Does the property catch anything?

A property that passed on its first run has not shown it can fail. Plant a bug in the code it
covers (skip a check, swap two fields) and run it: it should fail with a small shrunk input. If no
planted bug makes it fail, it checks too little, or its inputs never reach the case. A missed bug
often reveals a missing property: accepting a duplicate prompt id slipped past "one incoming edge
per prompt", and showed that "ids stay unique" had to be stated on its own.

### When a property fails

proptest shrinks the input and saves its seed under the crate's `proptest-regressions/`, in a path
mirroring the test's. **Commit that file**: the failure becomes a permanent case. Then fix the code, or, if the property
was wrong, fix the property and say so in its `why`.

### `properties.yml`

Every property of an atom or a domain is declared in its `properties.yml`, whichever file checks it:

```yaml
properties:
  - id: pushed_item_is_held_once         # its harness's fn name, in every file of checked_by
    why: callers keep lists free of duplicates with push_unique, and rely on finding what they pushed
    holds: pushing x into a list without duplicates leaves x in it exactly once, and returns
      true exactly when x was not there before
    inputs: any_unique_items_and_item    # the fn building the inputs, in every file of checked_by
    checked_by:                          # file: the scope that file checks the property over
      proof.rs: u8 items, every list of up to 3 items
      property_test.rs: u8 items, sampled lists of up to 64 items
```

- `why` says why the property deserves to exist; a reviewer reads it.
- `holds` is the claim, **hypotheses included** ("a list without duplicates"): in code, a generator
  that only builds such inputs, or `kani::assume`.
- Each scope is where that check stops: the types, the sizes, what is fixed. It is what the harness
  leaves out, written next to the claim. Say "every" for a proof and "sampled" for proptest.
- bloup checks the match: each listed file exists, is wired in `mod.rs`, and holds exactly one harness
  per property that lists it plus its `inputs` fn; no harness is left undeclared.

## Properties or a proof

proptest samples, Kani proves. They rarely cover the same inputs, so choose per property:

| Checked by | When |
| --- | --- |
| `proof.rs` alone | small pure logic, where small sizes say all (few branches, integers, short lists) |
| `property_test.rs` alone | data too heavy for Kani: strings, maps, deep structures, large graphs |
| both | a proof over small sizes, plus sampling at sizes the proof cannot afford |

List both only with a wider scope for proptest: over the same inputs, a proof leaves sampling
nothing to find.

### Proofs are slow, and their time is not predictable

Kani turns the harness into one logic formula and asks a solver whether any input breaks it. Its
time follows the formula's shape, not the number of inputs: about 10⁵⁷ inputs proved in 12 s here,
4 × 10⁹ in 31 s. What grows the formula:

- loops, copied `unwind` times, and loops inside loops;
- heap: `Vec` growth, `String`, pointers, and **freeing** them: end a proof with `std::mem::forget` on
  what it built (`append_turn` went from past 60 s to a few seconds);
- symbolic lengths: `any_vec` puts every length in the formula at once.

So: make only the inputs that matter symbolic, keep the bounds as small as still says something, and
prefer a one-pass assertion to a nested one when they are equivalent under the hypothesis. bloup holds
every proof to `maxUnwind` and `maxSymbolicLen` in `.bloup/limits.ts`; `npm run verify` fails a proof
past `proofTimeoutSeconds`.

### Proofs are run occasionally, not in the loop

`npm run check` checks how proofs are written, never runs them. `npm run verify` runs them, with the
timeout, and records each verdict and time in `.bloup/.cache/proofs.json`: a person runs it before a
merge or a milestone. An agent writes and changes proofs, but stops at `npm run check`.
