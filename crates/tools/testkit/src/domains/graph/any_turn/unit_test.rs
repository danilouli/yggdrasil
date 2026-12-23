use crate::domains::graph::{ID_RANGE, sample};

use super::entry::any_turn;

#[test]
fn draws_ids_from_the_range_and_short_texts() {
    for turn in sample(&any_turn(), 200) {
        assert!(ID_RANGE.contains(&turn.id.0));
        assert!(turn.prompt.content.len() <= 4 && turn.reply.content.len() <= 4);
    }
}

#[test]
fn gives_turns_with_and_without_a_commit() {
    let turns = sample(&any_turn(), 200);
    assert!(turns.iter().any(|turn| turn.commit.is_some()));
    assert!(turns.iter().any(|turn| turn.commit.is_none()));
}
