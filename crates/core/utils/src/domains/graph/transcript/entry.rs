use ygg_domain::graph::{Graph, Session, SessionId, TurnId, TurnRef};

fn find(graph: &Graph, session: SessionId) -> Option<&Session> {
    graph.sessions.iter().find(|known| known.id == session)
}

/// The session a fork of `session` started from, and the turn it forked at, when that session
/// holds it.
fn parent(graph: &Graph, session: SessionId) -> Option<(SessionId, Option<TurnId>)> {
    let point = find(graph, session)?.forked_from?;
    let parent = find(graph, point.session)?;
    let held = parent.turns.iter().any(|turn| turn.id == point.turn);
    held.then_some((point.session, Some(point.turn)))
}

/// The turns of `session` itself, in order, up to and including `up_to` when it is one of them.
fn own_turns(graph: &Graph, session: SessionId, up_to: Option<TurnId>) -> Vec<TurnRef> {
    let Some(known) = find(graph, session) else {
        return Vec::new();
    };
    let mut turns = Vec::new();
    for turn in &known.turns {
        turns.push(TurnRef {
            session,
            turn: turn.id,
        });
        if Some(turn.id) == up_to {
            break;
        }
    }
    turns
}

/// The turns the harness of `session` holds in its context, in order: what it inherited from
/// the sessions it forked from, up to each fork point, then its own turns, up to and including
/// `up_to` when it is one of them. Empty for an unknown session. A cycle of forks, which
/// `add_session` never builds, is followed once around.
pub fn transcript(graph: &Graph, session: SessionId, up_to: Option<TurnId>) -> Vec<TurnRef> {
    let mut chain = vec![(session, up_to)];
    while let Some((parent, fork)) = parent(graph, chain[chain.len() - 1].0) {
        if chain.iter().any(|&(known, _)| known == parent) {
            break;
        }
        chain.push((parent, fork));
    }
    let parts = chain.iter().rev();
    parts
        .flat_map(|&(id, up_to)| own_turns(graph, id, up_to))
        .collect()
}
