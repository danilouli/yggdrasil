use super::PromptRef;

/// Context merged from one session into another: the part of the transcript up to `from` that the
/// target did not know, injected into the target session as its prompt `into`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Merge {
    pub from: PromptRef,
    pub into: PromptRef,
}
