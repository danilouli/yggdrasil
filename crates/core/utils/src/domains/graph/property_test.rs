use proptest::prelude::*;
use ygg_domain::graph::{Graph, Merge, Prompt, PromptId, SessionId};
use ygg_testkit::graph::{GraphStep, any_graph_steps};

use super::{add_session, append_prompt, transcript, unseen_prompts};

/// Applies one step with the functions under test; a refused step leaves the graph as it was.
fn apply(graph: &mut Graph, step: GraphStep) {
    let _refused = match step {
        GraphStep::AddSession(session) => add_session(graph, session),
        GraphStep::AppendPrompt(prompt) => append_prompt(graph, prompt),
    };
}

fn build(steps: Vec<GraphStep>) -> Graph {
    let mut graph = Graph::default();
    for step in steps {
        apply(&mut graph, step);
    }
    graph
}

fn all_distinct(ids: &[u64]) -> bool {
    ids.iter()
        .enumerate()
        .all(|(index, id)| !ids[..index].contains(id))
}

/// Steps building a graph, and two picks among its sessions (taken modulo their number).
fn any_graph_steps_and_two_picks() -> impl Strategy<Value = (Vec<GraphStep>, usize, usize)> {
    (any_graph_steps(), 0..4_usize, 0..4_usize)
}

/// Records the merge of everything `from` knows into `into`, as a fresh prompt of `into`.
fn merge_all(graph: &mut Graph, from: SessionId, into: SessionId) {
    let Some(&up_to) = transcript(graph, from, None).last() else {
        return;
    };
    let injected = PromptId(100 + graph.merges.len() as u64);
    let prompt = Prompt {
        id: injected,
        session: into,
        text: String::new(),
    };
    append_prompt(graph, prompt).unwrap();
    graph.merges.push(Merge {
        from,
        up_to,
        into: injected,
    });
}

proptest! {
    #[test]
    fn every_fork_point_is_a_known_prompt(steps in any_graph_steps()) {
        let mut graph = Graph::default();
        for step in steps {
            apply(&mut graph, step);
            let forks = graph.sessions.iter().filter_map(|session| session.forked_from);
            let held = |id| graph.prompts.iter().any(|prompt: &Prompt| prompt.id == id);
            prop_assert!(forks.clone().all(held));
        }
    }

    #[test]
    fn ids_stay_unique(steps in any_graph_steps()) {
        let graph = build(steps);
        let sessions: Vec<u64> = graph.sessions.iter().map(|session| session.id.0).collect();
        let prompts: Vec<u64> = graph.prompts.iter().map(|prompt| prompt.id.0).collect();
        prop_assert!(all_distinct(&sessions));
        prop_assert!(all_distinct(&prompts));
    }

    #[test]
    fn a_fork_merged_into_its_parent_brings_only_its_own_prompts(steps in any_graph_steps()) {
        let graph = build(steps);
        for fork in &graph.sessions {
            let Some(point) = fork.forked_from else { continue };
            let parent = graph.prompts.iter().find(|prompt| prompt.id == point).unwrap().session;
            let own: Vec<PromptId> = graph.prompts.iter()
                .filter(|prompt| prompt.session == fork.id).map(|prompt| prompt.id).collect();
            prop_assert_eq!(unseen_prompts(&graph, fork.id, parent), Ok(own));
        }
    }

    #[test]
    fn after_a_merge_nothing_is_left_to_merge(
        (steps, from, into) in any_graph_steps_and_two_picks(),
    ) {
        let mut graph = build(steps);
        let ids: Vec<SessionId> = graph.sessions.iter().map(|session| session.id).collect();
        if ids.is_empty() {
            return Ok(());
        }
        let (from, into) = (ids[from % ids.len()], ids[into % ids.len()]);
        merge_all(&mut graph, from, into);
        prop_assert_eq!(unseen_prompts(&graph, from, into), Ok(Vec::new()));
    }
}
