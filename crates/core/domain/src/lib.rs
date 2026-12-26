//! The vocabulary of Yggdrasil: the agent graph's entities, and the ports usages inject.

mod domains {
    pub mod graph;
    pub mod harness;
}

pub use domains::graph;
pub use domains::harness;
