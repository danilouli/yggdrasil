use super::CommitId;

/// Identifies one turn within its session; [`TurnRef`](super::TurnRef) names it in the graph.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct TurnId(pub u64);

/// What was sent to the agent in a turn. Richer parts (images, attachments) will grow here.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Prompt {
    pub content: String,
}

/// What the agent answered in a turn. Tool calls and richer parts will grow here.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Reply {
    pub content: String,
}

/// One turn of a session: a prompt, and what the agent did in reply.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Turn {
    pub id: TurnId,
    pub prompt: Prompt,
    pub reply: Reply,
    /// The commit the project's code was at when the turn ran; `None` outside a repository.
    pub commit: Option<CommitId>,
}
