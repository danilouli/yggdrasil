use proptest::prelude::*;

use super::entry::push_unique;

fn first_occurrences(items: Vec<u8>) -> Vec<u8> {
    let mut unique = Vec::new();
    for item in items {
        if !unique.contains(&item) {
            unique.push(item);
        }
    }
    unique
}

fn any_items_and_item() -> impl Strategy<Value = (Vec<u8>, u8)> {
    (prop::collection::vec(any::<u8>(), 0..=64), any::<u8>())
}

/// Lists without duplicates by construction, rather than filtering random lists.
fn any_unique_items_and_item() -> impl Strategy<Value = (Vec<u8>, u8)> {
    (
        prop::collection::vec(any::<u8>(), 0..=64).prop_map(first_occurrences),
        any::<u8>(),
    )
}

proptest! {
    #[test]
    fn pushed_item_is_held_once((mut items, item) in any_unique_items_and_item()) {
        let was_there = items.contains(&item);
        let added = push_unique(&mut items, item);
        prop_assert_eq!(added, !was_there);
        let first = items.iter().position(|&held| held == item);
        prop_assert!(first.is_some());
        prop_assert_eq!(first, items.iter().rposition(|&held| held == item));
    }

    #[test]
    fn pushing_twice_equals_pushing_once((mut items, item) in any_items_and_item()) {
        push_unique(&mut items, item);
        let once = items.clone();
        prop_assert!(!push_unique(&mut items, item));
        prop_assert_eq!(items, once);
    }
}
