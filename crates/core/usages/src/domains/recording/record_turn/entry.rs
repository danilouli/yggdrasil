use ygg_domain::graph::{GraphError, GraphStore, SessionId, Turn};
use ygg_utils::graph::append_turn;

/// Records `turn` at the end of `session` in the stored graph.
///
/// # Errors
///
/// The errors of [`append_turn`]. The store is left untouched on error.
pub fn record_turn(
    store: &mut impl GraphStore,
    session: SessionId,
    turn: Turn,
) -> Result<(), GraphError> {
    let mut graph = store.load();
    append_turn(&mut graph, session, turn)?;
    store.save(graph);
    Ok(())
}
