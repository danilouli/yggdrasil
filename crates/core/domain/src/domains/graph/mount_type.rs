/// Whether a session is live in its harness, or kept only as its trace in Yggdrasil.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Mount {
    /// The session exists in its harness and can run.
    Mounted,
    /// The session was removed from its harness; its trace is kept, to mount it back later.
    Unmounted,
}
