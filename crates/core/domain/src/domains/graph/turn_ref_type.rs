use super::{SessionId, TurnId};

/// Names one turn anywhere in the graph: turn ids are unique within their session only, so a
/// turn is found through its session.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct TurnRef {
    pub session: SessionId,
    pub turn: TurnId,
}
