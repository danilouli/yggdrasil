use super::CommitId;

/// Identifies one turn within its session; [`TurnRef`](super::TurnRef) names it in the graph.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct TurnId(pub u64);

/// One turn of a session: a prompt, and what the agent did in reply.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Turn {
    pub id: TurnId,
    /// What was sent to the agent.
    pub prompt: String,
    /// The agent's answer, as text. Its tool calls are not kept yet.
    pub reply: String,
    /// The commit the project's code was at when the turn ran; `None` outside a repository.
    pub commit: Option<CommitId>,
}
