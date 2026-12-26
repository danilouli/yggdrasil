use ygg_domain::graph::{Graph, SessionId};
use ygg_domain::harness::HarnessSession;

/// Inserts `read` into `graph`: reuses or creates its [`Project`](ygg_domain::graph::Project)
/// by path, allocates the next [`SessionId`], numbers turns `1..=n`, and returns the new id.
pub fn ingest_session(graph: &mut Graph, read: HarnessSession) -> SessionId {
    let pending = (graph.sessions.len(), read);
    todo!("pending impl: {pending:?}")
}
