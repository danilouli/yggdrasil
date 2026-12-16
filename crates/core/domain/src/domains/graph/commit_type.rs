/// Identifies one commit of a project's repository: the state of the code a turn ran on.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct CommitId(pub String);
