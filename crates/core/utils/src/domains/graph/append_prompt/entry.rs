use ygg_domain::graph::{Edge, Graph, GraphError, Prompt};

/// Appends `prompt` to the end of its session and links it to what came before:
/// the session's previous prompt, or else the prompt the session forked from.
///
/// # Errors
///
/// [`GraphError::UnknownSession`] when the prompt's session is not in the graph, and
/// [`GraphError::DuplicatePrompt`] when its id is taken.
pub fn append_prompt(graph: &mut Graph, prompt: Prompt) -> Result<(), GraphError> {
    let session = graph
        .sessions
        .iter()
        .find(|known| known.id == prompt.session)
        .ok_or(GraphError::UnknownSession(prompt.session))?;
    if graph.prompts.iter().any(|known| known.id == prompt.id) {
        return Err(GraphError::DuplicatePrompt(prompt.id));
    }
    let previous = graph
        .prompts
        .iter()
        .rev()
        .find(|known| known.session == prompt.session);
    let edge = match previous {
        Some(previous) => Some(Edge::Next {
            from: previous.id,
            to: prompt.id,
        }),
        None => session.forked_from.map(|from| Edge::Fork {
            from,
            to: prompt.id,
        }),
    };
    graph.edges.extend(edge);
    graph.prompts.push(prompt);
    Ok(())
}
