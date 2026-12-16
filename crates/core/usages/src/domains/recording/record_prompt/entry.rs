use ygg_domain::graph::{GraphError, GraphStore, Prompt, SessionId};
use ygg_utils::graph::append_prompt;

/// Records `prompt` at the end of `session` in the stored graph.
///
/// # Errors
///
/// The errors of [`append_prompt`]. The store is left untouched on error.
pub fn record_prompt(
    store: &mut impl GraphStore,
    session: SessionId,
    prompt: Prompt,
) -> Result<(), GraphError> {
    let mut graph = store.load();
    append_prompt(&mut graph, session, prompt)?;
    store.save(graph);
    Ok(())
}
