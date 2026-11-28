use proptest::prelude::*;
use ygg_domain::graph::{Edge, Graph, Prompt};
use ygg_testkit::graph::{any_graph, any_prompt};

use super::entry::append_prompt;

fn any_graph_and_prompt() -> impl Strategy<Value = (Graph, Prompt)> {
    (any_graph(), any_prompt())
}

fn target(edge: &Edge) -> u64 {
    match *edge {
        Edge::Next { to, .. } | Edge::Fork { to, .. } => to.0,
    }
}

proptest! {
    #[test]
    fn adds_the_prompt_and_at_most_one_edge_or_nothing((mut graph, prompt) in any_graph_and_prompt()) {
        let before = graph.clone();
        if append_prompt(&mut graph, prompt.clone()).is_err() {
            prop_assert_eq!(graph, before);
            return Ok(());
        }
        let (old_edges, new_edges) = graph.edges.split_at(before.edges.len());
        prop_assert_eq!(old_edges, &before.edges[..]);
        prop_assert!(new_edges.len() <= 1);
        prop_assert!(new_edges.iter().all(|edge| target(edge) == prompt.id.0));
        prop_assert_eq!(&graph.sessions, &before.sessions);
        let mut expected = before.prompts;
        expected.push(prompt);
        prop_assert_eq!(graph.prompts, expected);
    }
}
