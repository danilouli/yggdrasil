use proptest::prelude::*;
use ygg_domain::graph::{Prompt, PromptId};

use crate::domains::graph::ID_RANGE;

/// Any prompt: an id from [`ID_RANGE`], and a short lowercase text.
pub fn any_prompt() -> impl Strategy<Value = Prompt> {
    (ID_RANGE, "[a-z]{0,4}").prop_map(|(id, text)| Prompt {
        id: PromptId(id),
        text,
    })
}
