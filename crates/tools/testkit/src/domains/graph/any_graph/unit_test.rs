use crate::domains::graph::sample;

use super::entry::any_graph;

#[test]
fn stays_within_its_sizes() {
    for graph in sample(&any_graph(), 200) {
        assert!(graph.sessions.len() <= 4);
        assert!(
            graph
                .sessions
                .iter()
                .all(|session| session.prompts.len() <= 3)
        );
        assert!(graph.merges.len() <= 3);
    }
}

#[test]
fn gives_sessions_with_and_without_prompts() {
    let graphs = sample(&any_graph(), 200);
    let sessions: Vec<_> = graphs.iter().flat_map(|graph| &graph.sessions).collect();
    assert!(sessions.iter().any(|session| session.prompts.is_empty()));
    assert!(sessions.iter().any(|session| !session.prompts.is_empty()));
}

#[test]
fn gives_graphs_with_and_without_merges() {
    let graphs = sample(&any_graph(), 200);
    assert!(graphs.iter().any(|graph| graph.merges.is_empty()));
    assert!(graphs.iter().any(|graph| !graph.merges.is_empty()));
}
