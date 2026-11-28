use crate::domains::graph::sample;

use super::entry::any_graph;

#[test]
fn stays_within_its_sizes() {
    for graph in sample(&any_graph(), 200) {
        assert!(graph.sessions.len() <= 4);
        assert!(graph.prompts.len() <= 6);
        assert!(graph.merges.len() <= 3);
    }
}

#[test]
fn gives_graphs_with_and_without_merges() {
    let graphs = sample(&any_graph(), 200);
    assert!(graphs.iter().any(|graph| graph.merges.is_empty()));
    assert!(graphs.iter().any(|graph| !graph.merges.is_empty()));
}
