use ygg_domain::graph::{Graph, GraphError, SessionId, Turn, TurnRef};

/// Appends `turn` to the end of `session`.
///
/// # Errors
///
/// [`GraphError::UnknownSession`] when `session` is not in the graph, and
/// [`GraphError::DuplicateTurn`] when the session already holds a turn with that id.
pub fn append_turn(graph: &mut Graph, session: SessionId, turn: Turn) -> Result<(), GraphError> {
    let Some(known) = graph.sessions.iter_mut().find(|known| known.id == session) else {
        return Err(GraphError::UnknownSession(session));
    };
    if known.turns.iter().any(|held| held.id == turn.id) {
        let taken = TurnRef {
            session,
            turn: turn.id,
        };
        return Err(GraphError::DuplicateTurn(taken));
    }
    known.turns.push(turn);
    Ok(())
}
