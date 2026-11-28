use ygg_domain::graph::Edge;

use crate::domains::graph::sample;

use super::entry::any_graph;

#[test]
fn stays_within_its_sizes() {
    for graph in sample(&any_graph(), 200) {
        assert!(graph.sessions.len() <= 4);
        assert!(graph.prompts.len() <= 6);
        assert!(graph.edges.len() <= 6);
    }
}

#[test]
fn gives_both_kinds_of_edge() {
    let edges: Vec<Edge> = sample(&any_graph(), 200)
        .into_iter()
        .flat_map(|graph| graph.edges)
        .collect();
    assert!(edges.iter().any(|edge| matches!(edge, Edge::Next { .. })));
    assert!(edges.iter().any(|edge| matches!(edge, Edge::Fork { .. })));
}
