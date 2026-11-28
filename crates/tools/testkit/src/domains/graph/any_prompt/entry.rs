use proptest::prelude::*;
use ygg_domain::graph::{Prompt, PromptId, SessionId};

use crate::domains::graph::ID_RANGE;

/// Any prompt: id and session from [`ID_RANGE`], and a short lowercase text.
pub fn any_prompt() -> impl Strategy<Value = Prompt> {
    (ID_RANGE, ID_RANGE, "[a-z]{0,4}").prop_map(|(id, session, text)| Prompt {
        id: PromptId(id),
        session: SessionId(session),
        text,
    })
}
