use ygg_domain::graph::{Graph, PromptId, PromptRef, Session, SessionId};

fn find(graph: &Graph, session: SessionId) -> Option<&Session> {
    graph.sessions.iter().find(|known| known.id == session)
}

/// The session a fork of `session` started from, and the prompt it forked at, when that session
/// holds it.
fn parent(graph: &Graph, session: SessionId) -> Option<(SessionId, Option<PromptId>)> {
    let point = find(graph, session)?.forked_from?;
    let parent = find(graph, point.session)?;
    let held = parent
        .prompts
        .iter()
        .any(|prompt| prompt.id == point.prompt);
    held.then_some((point.session, Some(point.prompt)))
}

/// The prompts of `session` itself, in order, up to and including `up_to` when it is one of them.
fn own_prompts(graph: &Graph, session: SessionId, up_to: Option<PromptId>) -> Vec<PromptRef> {
    let Some(known) = find(graph, session) else {
        return Vec::new();
    };
    let mut prompts = Vec::new();
    for prompt in &known.prompts {
        prompts.push(PromptRef {
            session,
            prompt: prompt.id,
        });
        if Some(prompt.id) == up_to {
            break;
        }
    }
    prompts
}

/// The prompts the harness of `session` holds in its context, in order: what it inherited from
/// the sessions it forked from, up to each fork point, then its own prompts, up to and including
/// `up_to` when it is one of them. Empty for an unknown session. A cycle of forks, which
/// `add_session` never builds, is followed once around.
pub fn transcript(graph: &Graph, session: SessionId, up_to: Option<PromptId>) -> Vec<PromptRef> {
    let mut chain = vec![(session, up_to)];
    while let Some((parent, fork)) = parent(graph, chain[chain.len() - 1].0) {
        if chain.iter().any(|&(known, _)| known == parent) {
            break;
        }
        chain.push((parent, fork));
    }
    let parts = chain.iter().rev();
    parts
        .flat_map(|&(id, up_to)| own_prompts(graph, id, up_to))
        .collect()
}
