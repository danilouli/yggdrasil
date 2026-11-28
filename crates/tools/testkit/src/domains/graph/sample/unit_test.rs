use super::entry::sample;

#[test]
fn gives_the_requested_number_of_values() {
    assert_eq!(sample(&(0_u8..10), 20).len(), 20);
}

#[test]
fn gives_the_same_values_on_every_run() {
    assert_eq!(sample(&(0_u8..10), 20), sample(&(0_u8..10), 20));
}
