use ygg_domain::graph::{GraphError, GraphStore, Prompt};
use ygg_utils::graph::append_prompt;

/// Records `prompt` at the end of its session in the stored graph.
///
/// # Errors
///
/// The errors of [`append_prompt`]. The store is left untouched on error.
pub fn record_prompt(store: &mut impl GraphStore, prompt: Prompt) -> Result<(), GraphError> {
    let mut graph = store.load();
    append_prompt(&mut graph, prompt)?;
    store.save(graph);
    Ok(())
}
