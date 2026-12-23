use super::{Merge, Project, Session};

/// Every project, session and merge Yggdrasil knows about. A session is a node of the graph and
/// holds its turns; its fork edge comes from [`Session::forked_from`](super::Session), its merge
/// edges from `merges`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Graph {
    pub projects: Vec<Project>,
    pub sessions: Vec<Session>,
    pub merges: Vec<Merge>,
}
