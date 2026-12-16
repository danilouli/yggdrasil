use super::{PromptId, SessionId};

/// Names one prompt anywhere in the graph: prompt ids are unique within their session only, so a
/// prompt is found through its session.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct PromptRef {
    pub session: SessionId,
    pub prompt: PromptId,
}
