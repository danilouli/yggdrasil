use proptest::collection::vec;
use proptest::prelude::*;
use ygg_domain::graph::{Edge, Graph, PromptId};

use crate::domains::graph::{ID_RANGE, any_prompt, any_session};

fn any_edge() -> impl Strategy<Value = Edge> {
    (any::<bool>(), ID_RANGE, ID_RANGE).prop_map(|(fork, from, to)| {
        let (from, to) = (PromptId(from), PromptId(to));
        if fork {
            Edge::Fork { from, to }
        } else {
            Edge::Next { from, to }
        }
    })
}

/// Any graph, consistent or not: up to 4 sessions, 6 prompts and 6 edges, drawn independently.
/// For properties that hold whatever a graph holds; for consistent graphs, apply
/// [`any_graph_steps`](crate::graph::any_graph_steps) instead.
pub fn any_graph() -> impl Strategy<Value = Graph> {
    let parts = (
        vec(any_session(), 0..=4),
        vec(any_prompt(), 0..=6),
        vec(any_edge(), 0..=6),
    );
    parts.prop_map(|(sessions, prompts, edges)| Graph {
        sessions,
        prompts,
        edges,
    })
}
