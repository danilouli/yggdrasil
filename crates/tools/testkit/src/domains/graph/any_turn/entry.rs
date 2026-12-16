use proptest::prelude::*;
use ygg_domain::graph::{Turn, TurnId};

use crate::domains::graph::ID_RANGE;

/// Any turn: an id from [`ID_RANGE`], and a short lowercase text.
pub fn any_turn() -> impl Strategy<Value = Turn> {
    (ID_RANGE, "[a-z]{0,4}").prop_map(|(id, text)| Turn {
        id: TurnId(id),
        text,
    })
}
