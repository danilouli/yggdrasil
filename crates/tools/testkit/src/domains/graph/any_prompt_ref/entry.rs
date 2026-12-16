use proptest::prelude::*;
use ygg_domain::graph::{PromptId, PromptRef, SessionId};

use crate::domains::graph::ID_RANGE;

/// Any reference to a prompt: its session and its id, both from [`ID_RANGE`].
pub fn any_prompt_ref() -> impl Strategy<Value = PromptRef> {
    (ID_RANGE, ID_RANGE).prop_map(|(session, prompt)| PromptRef {
        session: SessionId(session),
        prompt: PromptId(prompt),
    })
}
