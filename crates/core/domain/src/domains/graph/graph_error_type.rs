use super::{SessionId, TurnRef};

/// Why a change to the graph was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GraphError {
    DuplicateSession(SessionId),
    /// A new session must start empty: turns are added with `append_turn`.
    SessionNotEmpty(SessionId),
    DuplicateTurn(TurnRef),
    UnknownSession(SessionId),
    UnknownTurn(TurnRef),
}
