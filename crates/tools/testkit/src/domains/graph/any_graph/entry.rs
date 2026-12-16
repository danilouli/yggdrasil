use proptest::collection::vec;
use proptest::prelude::*;
use ygg_domain::graph::{Graph, Merge, Session};

use crate::domains::graph::{any_prompt, any_prompt_ref, any_session};

fn any_held_session() -> impl Strategy<Value = Session> {
    (any_session(), vec(any_prompt(), 0..=3))
        .prop_map(|(session, prompts)| Session { prompts, ..session })
}

fn any_merge() -> impl Strategy<Value = Merge> {
    (any_prompt_ref(), any_prompt_ref()).prop_map(|(from, into)| Merge { from, into })
}

/// Any graph, consistent or not: up to 4 sessions holding up to 3 prompts each, and 3 merges,
/// drawn independently. For properties that hold whatever a graph holds; for consistent graphs,
/// apply [`any_graph_steps`](crate::graph::any_graph_steps) instead.
pub fn any_graph() -> impl Strategy<Value = Graph> {
    let parts = (vec(any_held_session(), 0..=4), vec(any_merge(), 0..=3));
    parts.prop_map(|(sessions, merges)| Graph { sessions, merges })
}
