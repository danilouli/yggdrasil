use super::entry::push_unique;

#[test]
fn adds_an_absent_item() {
    let mut items = vec![1, 2];
    assert!(push_unique(&mut items, 3));
    assert_eq!(items, [1, 2, 3]);
}

#[test]
fn keeps_a_present_item_once() {
    let mut items = vec![1, 2];
    assert!(!push_unique(&mut items, 2));
    assert_eq!(items, [1, 2]);
}
