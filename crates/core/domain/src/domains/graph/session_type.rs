use super::{Harness, Mount, ProjectId, Turn, TurnRef};

/// Identifies one session.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SessionId(pub u64);

/// One conversation on one project, a node of the graph. Its turns are its trace: what Yggdrasil
/// keeps of it, whether it is mounted in its harness or not.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Session {
    pub id: SessionId,
    /// The harness it runs in when mounted.
    pub harness: Harness,
    pub project: ProjectId,
    /// The turn this session branched from, when it is a fork: the fork starts with the
    /// transcript up to and including that turn.
    pub forked_from: Option<TurnRef>,
    pub mount: Mount,
    /// Its turns, in the order they ran.
    pub turns: Vec<Turn>,
}
