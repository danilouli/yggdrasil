/// Identifies one agent: one running coding assistant (Claude Code, Codex, ...).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct AgentId(pub u64);
