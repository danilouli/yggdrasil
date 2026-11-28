use proptest::prelude::*;
use ygg_domain::graph::{Graph, Prompt};
use ygg_testkit::graph::{any_graph, any_prompt};

use super::entry::append_prompt;

fn any_graph_and_prompt() -> impl Strategy<Value = (Graph, Prompt)> {
    (any_graph(), any_prompt())
}

proptest! {
    #[test]
    fn adds_exactly_the_prompt_or_nothing((mut graph, prompt) in any_graph_and_prompt()) {
        let before = graph.clone();
        if append_prompt(&mut graph, prompt.clone()).is_ok() {
            let mut expected = before;
            expected.prompts.push(prompt);
            prop_assert_eq!(graph, expected);
        } else {
            prop_assert_eq!(graph, before);
        }
    }
}
