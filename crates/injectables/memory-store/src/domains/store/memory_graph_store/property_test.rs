use proptest::prelude::*;
use ygg_domain::graph::{Graph, GraphStore};
use ygg_testkit::graph::any_graph;

use super::entry::MemoryGraphStore;

fn any_two_graphs() -> impl Strategy<Value = (Graph, Graph)> {
    (any_graph(), any_graph())
}

proptest! {
    #[test]
    fn load_returns_what_was_saved(graph in any_graph()) {
        let mut store = MemoryGraphStore::default();
        store.save(graph.clone());
        prop_assert_eq!(store.load(), graph);
    }

    #[test]
    fn saving_again_replaces_the_graph((first, second) in any_two_graphs()) {
        let mut twice = MemoryGraphStore::default();
        twice.save(first);
        twice.save(second.clone());
        let mut once = MemoryGraphStore::default();
        once.save(second);
        prop_assert_eq!(twice.load(), once.load());
    }
}
