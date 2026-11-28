use ygg_domain::graph::{Graph, GraphError, Prompt};

/// Appends `prompt` to the end of its session.
///
/// # Errors
///
/// [`GraphError::UnknownSession`] when the prompt's session is not in the graph, and
/// [`GraphError::DuplicatePrompt`] when its id is taken.
pub fn append_prompt(graph: &mut Graph, prompt: Prompt) -> Result<(), GraphError> {
    if !graph
        .sessions
        .iter()
        .any(|known| known.id == prompt.session)
    {
        return Err(GraphError::UnknownSession(prompt.session));
    }
    if graph.prompts.iter().any(|known| known.id == prompt.id) {
        return Err(GraphError::DuplicatePrompt(prompt.id));
    }
    graph.prompts.push(prompt);
    Ok(())
}
