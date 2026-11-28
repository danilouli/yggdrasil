use proptest::prelude::*;
use ygg_domain::graph::{Graph, Session};
use ygg_testkit::graph::{any_graph, any_session};

use super::entry::add_session;

fn any_graph_and_session() -> impl Strategy<Value = (Graph, Session)> {
    (any_graph(), any_session())
}

proptest! {
    #[test]
    fn adds_exactly_the_session_or_nothing((mut graph, session) in any_graph_and_session()) {
        let before = graph.clone();
        if add_session(&mut graph, session.clone()).is_ok() {
            let mut expected = before;
            expected.sessions.push(session);
            prop_assert_eq!(graph, expected);
        } else {
            prop_assert_eq!(graph, before);
        }
    }
}
