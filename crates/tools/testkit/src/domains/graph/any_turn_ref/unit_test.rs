use crate::domains::graph::{ID_RANGE, sample};

use super::entry::any_turn_ref;

#[test]
fn draws_both_ids_from_the_range() {
    for point in sample(&any_turn_ref(), 200) {
        assert!(ID_RANGE.contains(&point.session.0));
        assert!(ID_RANGE.contains(&point.turn.0));
    }
}
