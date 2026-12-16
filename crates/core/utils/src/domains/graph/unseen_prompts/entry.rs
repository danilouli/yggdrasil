use std::collections::{HashMap, HashSet};

use ygg_domain::graph::{Graph, GraphError, PromptRef, SessionId};

use crate::domains::graph::transcript;

/// For each prompt a merge was injected as, where the merged transcripts stop: built once, so a
/// newly known prompt finds the merges it opens without scanning them all.
fn merges_by_target(graph: &Graph) -> HashMap<PromptRef, Vec<PromptRef>> {
    let mut by_target: HashMap<PromptRef, Vec<PromptRef>> = HashMap::new();
    for merge in &graph.merges {
        by_target.entry(merge.into).or_default().push(merge.from);
    }
    by_target
}

/// Every prompt `session` knows: its transcript, and for each merge injected into what it knows,
/// what the merged session knew up to that merge.
fn known_prompts(graph: &Graph, session: SessionId) -> HashSet<PromptRef> {
    let by_target = merges_by_target(graph);
    let mut known = HashSet::new();
    let mut pending = transcript(graph, session, None);
    while let Some(prompt) = pending.pop() {
        if !known.insert(prompt) {
            continue;
        }
        for source in by_target.get(&prompt).into_iter().flatten() {
            pending.extend(transcript(graph, source.session, Some(source.prompt)));
        }
    }
    known
}

fn check_known(graph: &Graph, session: SessionId) -> Result<(), GraphError> {
    if graph.sessions.iter().any(|known| known.id == session) {
        Ok(())
    } else {
        Err(GraphError::UnknownSession(session))
    }
}

/// The prompts of `from`'s transcript that session `into` does not know yet, in transcript order:
/// what merging `from` into `into` injects. The shared history (up to their common fork point)
/// and what earlier merges already brought are left out.
///
/// # Errors
///
/// [`GraphError::UnknownSession`] when `from` or `into` is not in the graph.
pub fn unseen_prompts(
    graph: &Graph,
    from: SessionId,
    into: SessionId,
) -> Result<Vec<PromptRef>, GraphError> {
    check_known(graph, from)?;
    check_known(graph, into)?;
    let known = known_prompts(graph, into);
    let mut unseen = transcript(graph, from, None);
    unseen.retain(|prompt| !known.contains(prompt));
    Ok(unseen)
}
