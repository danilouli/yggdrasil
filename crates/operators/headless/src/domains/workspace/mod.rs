//! A workspace: the graph and the flows that change it.

#[cfg(test)]
mod int_test;
// The atom is named after its one item, `Workspace`, as its domain is.
#[allow(clippy::module_inception)]
mod workspace;

pub use workspace::Workspace;
