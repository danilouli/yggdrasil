use proptest::collection::vec;
use proptest::prelude::*;
use ygg_domain::graph::{Graph, Merge, PromptId, SessionId};

use crate::domains::graph::{ID_RANGE, any_prompt, any_session};

fn any_merge() -> impl Strategy<Value = Merge> {
    (ID_RANGE, ID_RANGE, ID_RANGE).prop_map(|(from, up_to, into)| Merge {
        from: SessionId(from),
        up_to: PromptId(up_to),
        into: PromptId(into),
    })
}

/// Any graph, consistent or not: up to 4 sessions, 6 prompts and 3 merges, drawn independently.
/// For properties that hold whatever a graph holds; for consistent graphs, apply
/// [`any_graph_steps`](crate::graph::any_graph_steps) instead.
pub fn any_graph() -> impl Strategy<Value = Graph> {
    let parts = (
        vec(any_session(), 0..=4),
        vec(any_prompt(), 0..=6),
        vec(any_merge(), 0..=3),
    );
    parts.prop_map(|(sessions, prompts, merges)| Graph {
        sessions,
        prompts,
        merges,
    })
}
