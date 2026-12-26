//! Business flows: they load through injected ports, apply core rules, and save.

mod domains {
    pub mod ingestion;
    pub mod recording;
}

pub use domains::ingestion;
pub use domains::recording;
