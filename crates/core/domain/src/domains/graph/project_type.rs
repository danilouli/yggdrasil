use std::path::PathBuf;

/// Identifies one project (a repository or working folder) agents work on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ProjectId(pub u64);

/// One project known to the graph, tying its numeric id to its folder on disk.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Project {
    pub id: ProjectId,
    pub path: PathBuf,
}
