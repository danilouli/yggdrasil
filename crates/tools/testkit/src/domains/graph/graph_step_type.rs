use ygg_domain::graph::{Session, SessionId, Turn};

/// One change to a graph, as data. A property applies it with the function under test, so the
/// generator never relies on the code it helps test.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GraphStep {
    AddSession(Session),
    /// Append the turn to the end of that session.
    AppendTurn(SessionId, Turn),
}
