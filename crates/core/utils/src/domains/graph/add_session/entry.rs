use ygg_domain::graph::{Graph, GraphError, Session};

/// Adds `session` to `graph`. A session with `forked_from` is a fork.
///
/// # Errors
///
/// [`GraphError::DuplicateSession`] when the id is taken, and
/// [`GraphError::UnknownPrompt`] when it forks from a prompt the graph does not hold.
pub fn add_session(graph: &mut Graph, session: Session) -> Result<(), GraphError> {
    if graph.sessions.iter().any(|known| known.id == session.id) {
        return Err(GraphError::DuplicateSession(session.id));
    }
    if let Some(prompt) = session.forked_from
        && !graph.prompts.iter().any(|known| known.id == prompt)
    {
        return Err(GraphError::UnknownPrompt(prompt));
    }
    graph.sessions.push(session);
    Ok(())
}
