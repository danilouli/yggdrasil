use proptest::prelude::*;
use ygg_domain::graph::{Graph, Prompt, SessionId};
use ygg_testkit::graph::{ID_RANGE, any_graph, any_prompt};

use super::entry::append_prompt;

fn any_graph_session_and_prompt() -> impl Strategy<Value = (Graph, SessionId, Prompt)> {
    (any_graph(), ID_RANGE.prop_map(SessionId), any_prompt())
}

proptest! {
    #[test]
    fn adds_exactly_the_prompt_or_nothing(
        (mut graph, session, prompt) in any_graph_session_and_prompt(),
    ) {
        let before = graph.clone();
        if append_prompt(&mut graph, session, prompt.clone()).is_ok() {
            let mut expected = before;
            let target = expected.sessions.iter_mut().find(|known| known.id == session);
            target.unwrap().prompts.push(prompt);
            prop_assert_eq!(graph, expected);
        } else {
            prop_assert_eq!(graph, before);
        }
    }
}
