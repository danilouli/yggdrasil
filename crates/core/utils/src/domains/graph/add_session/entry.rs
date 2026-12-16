use ygg_domain::graph::{Graph, GraphError, PromptRef, Session};

/// Whether the graph holds the prompt `point` names: its session is known and holds that id.
fn holds(graph: &Graph, point: PromptRef) -> bool {
    let session = graph
        .sessions
        .iter()
        .find(|known| known.id == point.session);
    session.is_some_and(|known| known.prompts.iter().any(|prompt| prompt.id == point.prompt))
}

/// Adds `session` to `graph`, with no prompt yet. A session with `forked_from` is a fork.
///
/// # Errors
///
/// [`GraphError::DuplicateSession`] when the id is taken, [`GraphError::SessionNotEmpty`] when the
/// session already holds prompts, and [`GraphError::UnknownPrompt`] when it forks from a prompt
/// the graph does not hold.
pub fn add_session(graph: &mut Graph, session: Session) -> Result<(), GraphError> {
    if graph.sessions.iter().any(|known| known.id == session.id) {
        return Err(GraphError::DuplicateSession(session.id));
    }
    if !session.prompts.is_empty() {
        return Err(GraphError::SessionNotEmpty(session.id));
    }
    if let Some(point) = session.forked_from
        && !holds(graph, point)
    {
        return Err(GraphError::UnknownPrompt(point));
    }
    graph.sessions.push(session);
    Ok(())
}
