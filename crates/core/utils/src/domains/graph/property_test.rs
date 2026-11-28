use proptest::prelude::*;
use ygg_domain::graph::{Edge, Graph, PromptId};
use ygg_testkit::graph::{GraphStep, any_graph_steps};

use super::{add_session, append_prompt};

/// Applies one step with the functions under test; a refused step leaves the graph as it was.
fn apply(graph: &mut Graph, step: GraphStep) {
    let _refused = match step {
        GraphStep::AddSession(session) => add_session(graph, session),
        GraphStep::AppendPrompt(prompt) => append_prompt(graph, prompt),
    };
}

fn ends(edge: &Edge) -> (PromptId, PromptId) {
    match *edge {
        Edge::Next { from, to } | Edge::Fork { from, to } => (from, to),
    }
}

fn holds(graph: &Graph, id: PromptId) -> bool {
    graph.prompts.iter().any(|prompt| prompt.id == id)
}

fn all_distinct(ids: &[u64]) -> bool {
    ids.iter()
        .enumerate()
        .all(|(index, id)| !ids[..index].contains(id))
}

proptest! {
    #[test]
    fn any_steps_keep_edges_between_known_prompts(steps in any_graph_steps()) {
        let mut graph = Graph::default();
        for step in steps {
            apply(&mut graph, step);
            let edges = graph.edges.iter().map(ends);
            prop_assert!(edges.clone().all(|(from, to)| holds(&graph, from) && holds(&graph, to)));
        }
    }

    #[test]
    fn every_prompt_has_at_most_one_incoming_edge(steps in any_graph_steps()) {
        let mut graph = Graph::default();
        for step in steps {
            apply(&mut graph, step);
        }
        for prompt in &graph.prompts {
            let incoming = graph.edges.iter().filter(|edge| ends(edge).1 == prompt.id);
            prop_assert!(incoming.count() <= 1);
        }
    }

    #[test]
    fn ids_stay_unique(steps in any_graph_steps()) {
        let mut graph = Graph::default();
        for step in steps {
            apply(&mut graph, step);
        }
        let sessions: Vec<u64> = graph.sessions.iter().map(|session| session.id.0).collect();
        let prompts: Vec<u64> = graph.prompts.iter().map(|prompt| prompt.id.0).collect();
        prop_assert!(all_distinct(&sessions));
        prop_assert!(all_distinct(&prompts));
    }
}
