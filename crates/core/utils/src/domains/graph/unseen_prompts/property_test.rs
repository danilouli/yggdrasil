use proptest::prelude::*;
use ygg_testkit::graph::any_graph;

use super::entry::unseen_prompts;

proptest! {
    #[test]
    fn a_session_has_nothing_unseen_for_itself(graph in any_graph()) {
        for session in &graph.sessions {
            prop_assert_eq!(unseen_prompts(&graph, session.id, session.id), Ok(Vec::new()));
        }
    }
}
