use super::{Edge, Prompt, Session};

/// Every session, prompt and edge Yggdrasil knows about.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Graph {
    pub sessions: Vec<Session>,
    pub prompts: Vec<Prompt>,
    pub edges: Vec<Edge>,
}
