/// Pushes `item` unless an equal item is already in `items`.
///
/// Returns `true` when `item` was added.
pub fn push_unique<T: PartialEq>(items: &mut Vec<T>, item: T) -> bool {
    if items.contains(&item) {
        return false;
    }
    items.push(item);
    true
}
