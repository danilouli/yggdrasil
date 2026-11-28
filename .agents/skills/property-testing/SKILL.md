---
name: property-testing
description: Add or change properties of a Yggdrasil logic atom or domain, single or metamorphic, checked by proptest (generated inputs) or Kani (proofs). Use when creating or changing a logic atom or a domain's logic, or when asked for property, generative, metamorphic tests or proofs.
---

# Property testing an atom or a domain

Read [.agents/memory/testing.md](../../memory/testing.md) first: it says what a property is (a
relation over n runs) and when one is worth adding.

## 1. Decide

List the relations the atom's function should satisfy, using the checklist in the practices.
Keep the ones that hold over a large input space and are simpler than the code. If none is worth
it, stop: properties are optional, and the example tests in `unit_test.rs` stand on their own.

Then place each one (see "Where a property lives" in the practices): it goes in the smallest unit
that contains every function it calls. One atom's function, or one atom owning both directions of a
round trip: the atom. Several atoms of a domain: the domain. Several domains or crates: the domain
that composes them.

Last, choose what checks each one (see "Properties or a proof"): `property_test.rs`, `proof.rs`,
or both with a wider scope for proptest.

## 2. Declare them in `properties.yml`

Next to the atom's `entry.rs`, or the domain's `scenarios.yml`, one entry per property:

```yaml
properties:
  - id: pushing_twice_equals_pushing_once  # the harness fn name, in every file of checked_by
    why: callers retry, so the same item can be pushed again; the list must not change
    holds: pushing x again right after pushing x returns false and leaves the list as it was
    inputs: any_items_and_item             # the inputs fn, in every file of checked_by
    checked_by:
      property_test.rs: u8 items, sampled lists of up to 64 items, duplicates allowed
```

- `id`: `snake_case`; the name of exactly one harness in each file it lists.
- `why`: why this property deserves to exist; a reviewer reads this.
- `holds`: the claim in words, hypotheses included.
- `inputs`: the fn that builds the inputs, defined in each listed file.
- `checked_by`: each file and the scope it checks over ("every" for a proof, "sampled" for
  proptest).

## 3. Write `property_test.rs` (proptest)

```rust
use proptest::prelude::*;

use super::entry::push_unique;

fn any_items_and_item() -> impl Strategy<Value = (Vec<u8>, u8)> {
    (prop::collection::vec(any::<u8>(), 0..=64), any::<u8>())
}

proptest! {
    #[test]
    fn pushing_twice_equals_pushing_once((mut items, item) in any_items_and_item()) {
        push_unique(&mut items, item);
        let once = items.clone();
        prop_assert!(!push_unique(&mut items, item));
        prop_assert_eq!(items, once);
    }
}
```

Wire it in `mod.rs` with `#[cfg(test)] mod property_test;`, and add `proptest` to the crate's
`[dev-dependencies]` (`proptest.workspace = true`, plus `ygg-testkit.workspace = true` to reuse its
generators).

Look in `ygg-testkit` (`crates/tools/testkit`) first: `any_session`, `any_prompt`, `any_graph` (any
graph, consistent or not), `any_graph_steps` (steps to apply with the code under test, for
consistent graphs). An `inputs` fn imported from it counts:
`use ygg_testkit::graph::any_graph;`. Never build inputs with the code under test. Use `prop_assert!`/`prop_assert_eq!`, not
`assert!`, so proptest reports the shrunk input cleanly.

## 4. Write `proof.rs` (Kani)

```rust
use super::entry::push_unique;

fn any_unique_items_and_item() -> (Vec<u8>, u8) {
    let items = kani::vec::any_vec::<u8, 3>(); // every list of up to 3 items
    kani::assume(no_duplicates(&items));       // the hypothesis in `holds`
    (items, kani::any())
}

/// See `pushed_item_is_held_once` in properties.yml.
#[kani::proof]
#[kani::unwind(5)]
fn pushed_item_is_held_once() {
    let (mut items, item) = any_unique_items_and_item();
    // ...run, then assert!
}
```

Wire it with `#[cfg(kani)] mod proof;`. Every proof declares `#[kani::unwind(n)]`; `n` and the
`any_vec` lengths stay within `.bloup/limits.ts`. Keep the formula small (see "Proofs are slow" in
the practices): symbolic only where it matters, one-pass assertions.

A domain's `property_test.rs` or `proof.rs` imports through the domain's re-exports (`use
super::{add_session, append_prompt};`), as `int_test.rs` does, never from an atom's `entry`.

## 5. Verify

Plant a bug in the code the property covers and run `cargo test -p <crate> -- property_test::`: it
must fail, with a small shrunk input. Undo the bug. If it does not fail, the property checks too
little, or a property is missing.

Then `npm run check`: it runs the proptest properties and checks every file against `properties.yml`. On
a proptest failure, read the shrunk input, then commit the `proptest-regressions/` file with the fix.

Do **not** run `npm run verify` in your loop: proofs take from seconds to minutes. A person runs it
occasionally. Say in your summary which proofs you added or changed, so they know to run it.
