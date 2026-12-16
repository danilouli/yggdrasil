use ygg_domain::graph::{Graph, GraphError, Session, TurnRef};

/// Whether the graph holds the turn `point` names: its session is known and holds that id.
fn holds(graph: &Graph, point: TurnRef) -> bool {
    let session = graph
        .sessions
        .iter()
        .find(|known| known.id == point.session);
    session.is_some_and(|known| known.turns.iter().any(|turn| turn.id == point.turn))
}

/// Adds `session` to `graph`, with no turn yet. A session with `forked_from` is a fork.
///
/// # Errors
///
/// [`GraphError::DuplicateSession`] when the id is taken, [`GraphError::SessionNotEmpty`] when the
/// session already holds turns, and [`GraphError::UnknownTurn`] when it forks from a turn
/// the graph does not hold.
pub fn add_session(graph: &mut Graph, session: Session) -> Result<(), GraphError> {
    if graph.sessions.iter().any(|known| known.id == session.id) {
        return Err(GraphError::DuplicateSession(session.id));
    }
    if !session.turns.is_empty() {
        return Err(GraphError::SessionNotEmpty(session.id));
    }
    if let Some(point) = session.forked_from
        && !holds(graph, point)
    {
        return Err(GraphError::UnknownTurn(point));
    }
    graph.sessions.push(session);
    Ok(())
}
