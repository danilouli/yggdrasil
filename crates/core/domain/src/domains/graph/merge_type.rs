use super::{PromptId, SessionId};

/// Context merged from one session into another: the part of `from`'s transcript the target did
/// not know, up to `up_to`, injected into the target session as its prompt `into`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Merge {
    pub from: SessionId,
    pub up_to: PromptId,
    pub into: PromptId,
}
