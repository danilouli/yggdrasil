//! Shared proptest generators for property tests. A dev-dependency only (see `.bloup/families.ts`).

mod domains {
    pub mod graph;
}

pub use domains::graph;
