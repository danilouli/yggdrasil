use super::{any_graph, any_graph_steps, sample};

#[test]
fn the_same_seed_gives_the_same_graphs_and_steps() {
    assert_eq!(sample(&any_graph(), 10), sample(&any_graph(), 10));
    assert_eq!(
        sample(&any_graph_steps(), 10),
        sample(&any_graph_steps(), 10)
    );
}
