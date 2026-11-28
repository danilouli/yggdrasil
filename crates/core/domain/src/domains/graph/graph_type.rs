use super::{Merge, Prompt, Session};

/// Every session, prompt and merge Yggdrasil knows about. A session is a node of the graph; its
/// fork edge comes from [`Session::forked_from`](super::Session), its merge edges from `merges`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Graph {
    pub sessions: Vec<Session>,
    /// Every prompt, each session's in the order they were sent.
    pub prompts: Vec<Prompt>,
    pub merges: Vec<Merge>,
}
