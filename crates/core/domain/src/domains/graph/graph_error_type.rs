use super::{PromptId, SessionId};

/// Why a change to the graph was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GraphError {
    DuplicateSession(SessionId),
    DuplicatePrompt(PromptId),
    UnknownSession(SessionId),
    UnknownPrompt(PromptId),
}
