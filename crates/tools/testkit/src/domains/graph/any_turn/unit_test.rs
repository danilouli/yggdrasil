use crate::domains::graph::{ID_RANGE, sample};

use super::entry::any_turn;

#[test]
fn draws_ids_from_the_range_and_short_texts() {
    for turn in sample(&any_turn(), 200) {
        assert!(ID_RANGE.contains(&turn.id.0));
        assert!(turn.text.len() <= 4);
    }
}
