use super::entry::push_unique;

/// For every pair of values, the pushed value ends up in the list exactly once,
/// and `push_unique` reports an addition only when the values differ.
#[kani::proof]
#[kani::unwind(4)]
fn the_pushed_item_is_held_exactly_once() {
    let first: u8 = kani::any();
    let second: u8 = kani::any();
    let mut items = vec![first];
    let added = push_unique(&mut items, second);
    assert_eq!(added, first != second);
    assert_eq!(items.iter().filter(|&&item| item == second).count(), 1);
}
