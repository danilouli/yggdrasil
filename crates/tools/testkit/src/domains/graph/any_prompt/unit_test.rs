use crate::domains::graph::{ID_RANGE, sample};

use super::entry::any_prompt;

#[test]
fn draws_ids_from_the_range_and_short_texts() {
    for prompt in sample(&any_prompt(), 200) {
        assert!(ID_RANGE.contains(&prompt.id.0));
        assert!(ID_RANGE.contains(&prompt.session.0));
        assert!(prompt.text.len() <= 4);
    }
}
