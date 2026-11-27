use super::PromptId;

/// A link between two prompt nodes.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Edge {
    /// `to` follows `from` in the same session.
    Next { from: PromptId, to: PromptId },
    /// `to` is the first prompt of a session forked at `from`.
    Fork { from: PromptId, to: PromptId },
}
