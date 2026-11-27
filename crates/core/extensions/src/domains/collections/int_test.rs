use super::push_unique;

#[test]
fn pushing_twice_keeps_one_copy() {
    let mut items = Vec::new();
    assert!(push_unique(&mut items, "a"));
    assert!(!push_unique(&mut items, "a"));
    assert_eq!(items, ["a"]);
}
