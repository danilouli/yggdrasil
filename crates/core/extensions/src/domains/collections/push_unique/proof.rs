use super::entry::push_unique;

fn no_duplicates(items: &[u8]) -> bool {
    items
        .iter()
        .enumerate()
        .all(|(index, item)| !items[..index].contains(item))
}

fn any_unique_items_and_item() -> (Vec<u8>, u8) {
    let items = kani::vec::any_vec::<u8, 3>();
    kani::assume(no_duplicates(&items));
    (items, kani::any())
}

/// See `pushed_item_is_held_once` in properties.yml.
#[kani::proof]
#[kani::unwind(5)]
fn pushed_item_is_held_once() {
    let (mut items, item) = any_unique_items_and_item();
    let was_there = items.contains(&item);
    let added = push_unique(&mut items, item);
    assert_eq!(added, !was_there);
    let first = items.iter().position(|&held| held == item);
    assert!(first.is_some());
    assert_eq!(first, items.iter().rposition(|&held| held == item));
}
