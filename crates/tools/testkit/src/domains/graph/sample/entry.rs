use proptest::strategy::{Strategy, ValueTree};
use proptest::test_runner::TestRunner;

/// `count` values of `strategy`, the same ones on every run: for unit tests of generators.
///
/// # Panics
///
/// When `strategy` rejects every value it tries (a filter that never passes).
pub fn sample<S: Strategy>(strategy: &S, count: usize) -> Vec<S::Value> {
    let mut runner = TestRunner::deterministic();
    (0..count)
        .map(|_| {
            let tree = strategy.new_tree(&mut runner);
            tree.expect("the strategy generates values").current()
        })
        .collect()
}
