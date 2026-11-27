use super::SessionId;

/// Identifies one prompt node.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct PromptId(pub u64);

/// One prompt sent to an agent: a node of the graph.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Prompt {
    pub id: PromptId,
    pub session: SessionId,
    pub text: String,
}
