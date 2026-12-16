use proptest::prelude::*;
use ygg_domain::graph::{Graph, SessionId, Turn};
use ygg_testkit::graph::{ID_RANGE, any_graph, any_turn};

use super::entry::append_turn;

fn any_graph_session_and_turn() -> impl Strategy<Value = (Graph, SessionId, Turn)> {
    (any_graph(), ID_RANGE.prop_map(SessionId), any_turn())
}

proptest! {
    #[test]
    fn adds_exactly_the_turn_or_nothing(
        (mut graph, session, turn) in any_graph_session_and_turn(),
    ) {
        let before = graph.clone();
        if append_turn(&mut graph, session, turn.clone()).is_ok() {
            let mut expected = before;
            let target = expected.sessions.iter_mut().find(|known| known.id == session);
            target.unwrap().turns.push(turn);
            prop_assert_eq!(graph, expected);
        } else {
            prop_assert_eq!(graph, before);
        }
    }
}
