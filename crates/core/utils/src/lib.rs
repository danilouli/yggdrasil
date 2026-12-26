//! Pure business rules over the domain: values in, values out. No I/O.

mod domains {
    pub mod graph;
    pub mod harness;
}

pub use domains::graph;
pub use domains::harness;
