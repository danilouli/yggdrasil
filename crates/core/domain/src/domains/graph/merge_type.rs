use super::TurnRef;

/// Context merged from one session into another: the part of the transcript up to `from` that the
/// target did not know, injected into the target session as its turn `into`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Merge {
    pub from: TurnRef,
    pub into: TurnRef,
}
