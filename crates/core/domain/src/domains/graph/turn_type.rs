/// Identifies one turn within its session; [`TurnRef`](super::TurnRef) names it in the graph.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct TurnId(pub u64);

/// One turn of a session: the prompt sent to its agent.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Turn {
    pub id: TurnId,
    pub text: String,
}
