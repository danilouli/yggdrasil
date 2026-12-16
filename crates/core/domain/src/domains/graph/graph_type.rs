use super::{Merge, Session};

/// Every session and merge Yggdrasil knows about. A session is a node of the graph and holds its
/// prompts; its fork edge comes from [`Session::forked_from`](super::Session), its merge edges
/// from `merges`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Graph {
    pub sessions: Vec<Session>,
    pub merges: Vec<Merge>,
}
