use super::{PromptRef, SessionId};

/// Why a change to the graph was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GraphError {
    DuplicateSession(SessionId),
    /// A new session must start empty: prompts are added with `append_prompt`.
    SessionNotEmpty(SessionId),
    DuplicatePrompt(PromptRef),
    UnknownSession(SessionId),
    UnknownPrompt(PromptRef),
}
