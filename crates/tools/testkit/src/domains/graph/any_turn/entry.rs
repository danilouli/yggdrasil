use proptest::prelude::*;
use ygg_domain::graph::{CommitId, Prompt, Reply, Turn, TurnId};

use crate::domains::graph::ID_RANGE;

/// Any turn: an id from [`ID_RANGE`], a short lowercase prompt and reply, and a short commit id or
/// none.
pub fn any_turn() -> impl Strategy<Value = Turn> {
    let commit = prop::option::of("[0-9a-f]{2}".prop_map(CommitId));
    let parts = (ID_RANGE, "[a-z]{0,4}", "[a-z]{0,4}", commit);
    parts.prop_map(|(id, prompt, reply, commit)| Turn {
        id: TurnId(id),
        prompt: Prompt { content: prompt },
        reply: Reply { content: reply },
        commit,
    })
}
