use proptest::prelude::*;
use ygg_domain::graph::{Graph, Merge, Prompt, PromptId, PromptRef, Session, SessionId};
use ygg_testkit::graph::{GraphStep, any_graph, any_graph_steps};

use super::{add_session, append_prompt, transcript, unseen_prompts};

/// Applies one step with the functions under test; a refused step leaves the graph as it was.
fn apply(graph: &mut Graph, step: GraphStep) {
    let _refused = match step {
        GraphStep::AddSession(session) => add_session(graph, session),
        GraphStep::AppendPrompt(session, prompt) => append_prompt(graph, session, prompt),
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

fn holds(graph: &Graph, point: PromptRef) -> bool {
    let session = graph
        .sessions
        .iter()
        .find(|known| known.id == point.session);
    session.is_some_and(|known| known.prompts.iter().any(|prompt| prompt.id == point.prompt))
}

/// The session's own prompts, as references, in order.
fn own(session: &Session) -> Vec<PromptRef> {
    let prompts = session.prompts.iter();
    prompts
        .map(|prompt| PromptRef {
            session: session.id,
            prompt: prompt.id,
        })
        .collect()
}

/// Steps building a graph, and two picks among its sessions (taken modulo their number).
fn any_graph_steps_and_two_picks() -> impl Strategy<Value = (Vec<GraphStep>, usize, usize)> {
    (any_graph_steps(), 0..4_usize, 0..4_usize)
}

/// Steps building a graph, and three picks among its sessions (taken modulo their number).
fn any_graph_steps_and_three_picks() -> impl Strategy<Value = (Vec<GraphStep>, [usize; 3])> {
    (any_graph_steps(), [0..4_usize, 0..4_usize, 0..4_usize])
}

/// The sessions `picks` name, taken modulo their number; none in an empty graph.
fn pick(graph: &Graph, picks: [usize; 3]) -> Option<[SessionId; 3]> {
    let ids: Vec<SessionId> = graph.sessions.iter().map(|session| session.id).collect();
    (!ids.is_empty()).then(|| picks.map(|index| ids[index % ids.len()]))
}

/// Every ordered pair of the graph's sessions, a session with itself included.
fn known_pairs(graph: &Graph) -> Vec<(SessionId, SessionId)> {
    let ids: Vec<SessionId> = graph.sessions.iter().map(|session| session.id).collect();
    let pairs = ids
        .iter()
        .flat_map(|&from| ids.iter().map(move |&into| (from, into)));
    pairs.collect()
}

/// Whether `part` is `whole` with some items left out, the rest in the same order.
fn is_subsequence(part: &[PromptRef], whole: &[PromptRef]) -> bool {
    let mut rest = whole.iter();
    part.iter().all(|item| rest.any(|held| held == item))
}

/// Records the merge of everything `from` knows into `into`, as a fresh prompt of `into`.
fn merge_all(graph: &mut Graph, from: SessionId, into: SessionId) {
    let Some(&up_to) = transcript(graph, from, None).last() else {
        return;
    };
    let injected = PromptId(100 + graph.merges.len() as u64);
    let prompt = Prompt {
        id: injected,
        text: String::new(),
    };
    append_prompt(graph, into, prompt).unwrap();
    let into = PromptRef {
        session: into,
        prompt: injected,
    };
    graph.merges.push(Merge { from: up_to, into });
}

proptest! {
    #[test]
    fn every_fork_point_is_a_known_prompt(steps in any_graph_steps()) {
        let mut graph = Graph::default();
        for step in steps {
            apply(&mut graph, step);
            let mut forks = graph.sessions.iter().filter_map(|session| session.forked_from);
            prop_assert!(forks.all(|point| holds(&graph, point)));
        }
    }

    #[test]
    fn ids_stay_unique(steps in any_graph_steps()) {
        let graph = build(steps);
        let sessions: Vec<u64> = graph.sessions.iter().map(|session| session.id.0).collect();
        prop_assert!(all_distinct(&sessions));
        for session in &graph.sessions {
            let prompts: Vec<u64> = session.prompts.iter().map(|prompt| prompt.id.0).collect();
            prop_assert!(all_distinct(&prompts));
        }
    }

    #[test]
    fn a_fork_holds_its_parents_transcript_up_to_the_fork_point_then_its_own(
        steps in any_graph_steps(),
    ) {
        let graph = build(steps);
        for fork in &graph.sessions {
            let Some(point) = fork.forked_from else { continue };
            let mut expected = transcript(&graph, point.session, None);
            let cut = expected.iter().position(|&held| held == point).unwrap();
            expected.truncate(cut + 1);
            expected.extend(own(fork));
            prop_assert_eq!(transcript(&graph, fork.id, None), expected);
        }
    }

    #[test]
    fn a_fork_merged_into_its_parent_brings_only_its_own_prompts(steps in any_graph_steps()) {
        let graph = build(steps);
        for fork in &graph.sessions {
            let Some(point) = fork.forked_from else { continue };
            prop_assert_eq!(unseen_prompts(&graph, fork.id, point.session), Ok(own(fork)));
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

    #[test]
    fn unseen_prompts_follow_the_source_transcript(graph in any_graph()) {
        for (from, into) in known_pairs(&graph) {
            let unseen = unseen_prompts(&graph, from, into).unwrap();
            prop_assert!(is_subsequence(&unseen, &transcript(&graph, from, None)));
        }
    }

    #[test]
    fn unseen_prompts_are_not_in_the_target_transcript(graph in any_graph()) {
        for (from, into) in known_pairs(&graph) {
            let target = transcript(&graph, into, None);
            let unseen = unseen_prompts(&graph, from, into).unwrap();
            prop_assert!(unseen.iter().all(|prompt| !target.contains(prompt)));
        }
    }

    #[test]
    fn a_merge_never_adds_unseen_prompts((steps, picks) in any_graph_steps_and_three_picks()) {
        let mut graph = build(steps);
        let Some([from, into, merged]) = pick(&graph, picks) else { return Ok(()) };
        let before = unseen_prompts(&graph, from, into).unwrap();
        merge_all(&mut graph, merged, into);
        let after = unseen_prompts(&graph, from, into).unwrap();
        prop_assert!(is_subsequence(&after, &before));
    }

    #[test]
    fn a_merge_passes_on_what_earlier_merges_brought(
        (steps, picks) in any_graph_steps_and_three_picks(),
    ) {
        let mut graph = build(steps);
        let Some([first, middle, last]) = pick(&graph, picks) else { return Ok(()) };
        merge_all(&mut graph, first, middle);
        merge_all(&mut graph, middle, last);
        prop_assert_eq!(unseen_prompts(&graph, first, last), Ok(Vec::new()));
    }
}
