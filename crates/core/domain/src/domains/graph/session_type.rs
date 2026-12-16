use super::{AgentId, ProjectId, Prompt, PromptRef};

/// Identifies one session.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SessionId(pub u64);

/// One conversation of one agent on one project, a node of the graph: a chain of prompts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Session {
    pub id: SessionId,
    pub agent: AgentId,
    pub project: ProjectId,
    /// The prompt this session branched from, when it is a fork: the fork starts with the
    /// transcript up to and including that prompt.
    pub forked_from: Option<PromptRef>,
    /// Its prompts, in the order they were sent.
    pub prompts: Vec<Prompt>,
}
