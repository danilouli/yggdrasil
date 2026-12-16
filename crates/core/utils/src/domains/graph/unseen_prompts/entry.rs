use ygg_domain::graph::{Graph, GraphError, Merge, PromptRef, SessionId};
use ygg_extensions::collections::push_unique;

use crate::domains::graph::transcript;

/// Every prompt `session` knows: its transcript, and for each merge injected into what it knows,
/// what the merged session knew up to that merge.
fn known_prompts(graph: &Graph, session: SessionId) -> Vec<PromptRef> {
    let mut known = transcript(graph, session, None);
    let mut followed: Vec<Merge> = Vec::new();
    let next = |known: &[PromptRef], followed: &[Merge]| {
        let mut merges = graph.merges.iter().copied();
        merges.find(|merge| known.contains(&merge.into) && !followed.contains(merge))
    };
    while let Some(merge) = next(&known, &followed) {
        followed.push(merge);
        let (source, up_to) = (merge.from.session, merge.from.prompt);
        for prompt in transcript(graph, source, Some(up_to)) {
            push_unique(&mut known, prompt);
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
