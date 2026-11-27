use ygg_domain::graph::{GraphError, GraphStore, Session};
use ygg_utils::graph::add_session;

/// Opens `session` in the stored graph: a fork when it names `forked_from`.
///
/// # Errors
///
/// The errors of [`add_session`]. The store is left untouched on error.
pub fn open_session(store: &mut impl GraphStore, session: Session) -> Result<(), GraphError> {
    let mut graph = store.load();
    add_session(&mut graph, session)?;
    store.save(graph);
    Ok(())
}
