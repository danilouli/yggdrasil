use proptest::collection::vec;
use proptest::prelude::*;

use crate::domains::graph::{GraphStep, any_prompt, any_session};

/// Any sequence of up to 12 steps. Over the small [`ID_RANGE`](crate::graph::ID_RANGE), applying
/// them both accepts and refuses changes: a property sees growth and refusals alike.
pub fn any_graph_steps() -> impl Strategy<Value = Vec<GraphStep>> {
    let step = prop_oneof![
        any_session().prop_map(GraphStep::AddSession),
        any_prompt().prop_map(GraphStep::AppendPrompt),
    ];
    vec(step, 0..=12)
}
