use ygg_domain::graph::{Graph, GraphError, Prompt, PromptRef, SessionId};

/// Appends `prompt` to the end of `session`.
///
/// # Errors
///
/// [`GraphError::UnknownSession`] when `session` is not in the graph, and
/// [`GraphError::DuplicatePrompt`] when the session already holds a prompt with that id.
pub fn append_prompt(
    graph: &mut Graph,
    session: SessionId,
    prompt: Prompt,
) -> Result<(), GraphError> {
    let Some(known) = graph.sessions.iter_mut().find(|known| known.id == session) else {
        return Err(GraphError::UnknownSession(session));
    };
    if known.prompts.iter().any(|held| held.id == prompt.id) {
        let taken = PromptRef {
            session,
            prompt: prompt.id,
        };
        return Err(GraphError::DuplicatePrompt(taken));
    }
    known.prompts.push(prompt);
    Ok(())
}
