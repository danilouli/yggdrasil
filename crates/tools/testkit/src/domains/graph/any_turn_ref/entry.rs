use proptest::prelude::*;
use ygg_domain::graph::{SessionId, TurnId, TurnRef};

use crate::domains::graph::ID_RANGE;

/// Any reference to a turn: its session and its id, both from [`ID_RANGE`].
pub fn any_turn_ref() -> impl Strategy<Value = TurnRef> {
    (ID_RANGE, ID_RANGE).prop_map(|(session, turn)| TurnRef {
        session: SessionId(session),
        turn: TurnId(turn),
    })
}
